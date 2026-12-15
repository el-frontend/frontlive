//! Un único endpoint Streamable HTTP. El runtime y sus conexiones viven sólo
//! mientras esté encendido el interruptor en Ajustes.
use super::Request;
use bytes::Bytes;
use http_body_util::{BodyExt, Full, Limited};
use hyper::{Method, Response, StatusCode, body::Incoming, header, server::conn::http1, service::service_fn};
use hyper_util::rt::TokioIo;
use serde_json::{Value, json};
use std::{convert::Infallible, io, net::TcpListener, sync::Arc, time::Duration};
use tokio::{
    runtime::Builder,
    sync::{Semaphore, oneshot},
    time::timeout,
};

pub type Reply = Response<Full<Bytes>>;

pub fn status(code: StatusCode) -> Reply {
    let mut response = Response::new(Full::new(Bytes::new()));
    *response.status_mut() = code;
    if code == StatusCode::UNAUTHORIZED {
        response
            .headers_mut()
            .insert(header::WWW_AUTHENTICATE, header::HeaderValue::from_static("Bearer realm=\"Flive\""));
    }
    response
}

pub fn json(body: Value) -> Reply {
    Response::builder()
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::CACHE_CONTROL, "no-store")
        .body(Full::new(Bytes::from(body.to_string())))
        .unwrap()
}

pub fn error(id: &Value, code: i32, message: &str) -> Reply {
    json(json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}}))
}

async fn handle(req: hyper::Request<Incoming>, port: u16, tx: async_channel::Sender<Request>) -> Reply {
    let headers = req.headers();
    // El cliente nativo no necesita CORS. Rechazar navegadores incluso si
    // llevan una clave. No admitir otro host detrás de un proxy.
    if headers.contains_key(header::ORIGIN)
        || !headers.get(header::HOST).is_some_and(|host| {
            host == format!("127.0.0.1:{port}").as_str() || host == format!("localhost:{port}").as_str()
        })
    {
        return status(StatusCode::FORBIDDEN);
    }
    if req.uri().path_and_query().map(|p| p.as_str()) != Some("/mcp") {
        return status(StatusCode::NOT_FOUND);
    }
    if req.method() != Method::POST {
        let mut res = status(StatusCode::METHOD_NOT_ALLOWED);
        res.headers_mut().insert(header::ALLOW, header::HeaderValue::from_static("POST"));
        return res;
    }
    let Some((scheme, token)) =
        headers.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()).and_then(|v| v.split_once(' '))
    else {
        return status(StatusCode::UNAUTHORIZED);
    };
    if !scheme.eq_ignore_ascii_case("Bearer")
        || token.len() != 64
        || headers.get_all(header::AUTHORIZATION).iter().count() != 1
    {
        return status(StatusCode::UNAUTHORIZED);
    }
    let key = super::digest(token);
    if !headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.split(';').next().unwrap_or("").trim().eq_ignore_ascii_case("application/json"))
    {
        return status(StatusCode::UNSUPPORTED_MEDIA_TYPE);
    }
    if let Some(version) = headers.get("mcp-protocol-version")
        && !super::VERSIONS.iter().any(|v| version == *v)
    {
        return status(StatusCode::BAD_REQUEST);
    }
    let Ok(body) = Limited::new(req.into_body(), 64 * 1024).collect().await else {
        return status(StatusCode::PAYLOAD_TOO_LARGE);
    };
    let Ok(message) = serde_json::from_slice::<Value>(&body.to_bytes()) else {
        return error(&Value::Null, -32700, "Parse error");
    };
    let wait = if message["method"] == "initialize" { 30 } else { 5 };
    let (reply, rx) = oneshot::channel();
    if tx.try_send(Request { key, message, reply }).is_err() {
        return status(StatusCode::SERVICE_UNAVAILABLE);
    }
    match timeout(Duration::from_secs(wait), rx).await {
        Ok(Ok(response)) => response,
        _ => status(StatusCode::SERVICE_UNAVAILABLE),
    }
}

pub struct Listener {
    stop: Option<oneshot::Sender<()>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.stop.take();
        if let Some(worker) = self.thread.take() {
            let _ = worker.join();
        }
    }
}

pub fn listen(socket: TcpListener, tx: async_channel::Sender<Request>) -> io::Result<Listener> {
    let port = socket.local_addr()?.port();
    socket.set_nonblocking(true)?;
    let runtime = Builder::new_current_thread().enable_all().build()?;
    let listener = {
        let _guard = runtime.enter();
        tokio::net::TcpListener::from_std(socket)?
    };
    let (stop, stopped) = oneshot::channel();
    let thread = std::thread::Builder::new().name("flive-mcp".into()).spawn(move || {
        runtime.spawn(async move {
            let slots = Arc::new(Semaphore::new(24));
            loop {
                let Ok((stream, _)) = listener.accept().await else {
                    tokio::time::sleep(Duration::from_millis(100)).await;
                    continue;
                };
                let Ok(permit) = slots.clone().try_acquire_owned() else { continue };
                let tx = tx.clone();
                tokio::spawn(async move {
                    let _permit = permit;
                    let service = service_fn(move |req| {
                        let tx = tx.clone();
                        async move { Ok::<_, Infallible>(handle(req, port, tx).await) }
                    });
                    let mut builder = http1::Builder::new();
                    builder.keep_alive(false).max_buf_size(16 * 1024);
                    let connection = builder.serve_connection(TokioIo::new(stream), service);
                    let _ = timeout(Duration::from_secs(40), connection).await;
                });
            }
        });
        let _ = runtime.block_on(stopped);
    })?;
    Ok(Listener { stop: Some(stop), thread: Some(thread) })
}
