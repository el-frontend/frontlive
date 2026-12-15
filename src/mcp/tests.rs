use super::*;
use std::{
    io::{Read, Write},
    net::{SocketAddr, TcpStream},
    thread,
};

fn receive(rx: &async_channel::Receiver<Request>) -> Request {
    let deadline = Instant::now() + Duration::from_secs(6);
    loop {
        if let Ok(request) = rx.try_recv() {
            return request;
        }
        assert!(Instant::now() < deadline, "expected an HTTP request");
        thread::sleep(Duration::from_millis(2));
    }
}

pub(crate) fn initialize() -> Value {
    json!({"jsonrpc":"2.0","id":"hello","method":"initialize","params":{
        "protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"Director","version":"1"}
    }})
}

pub(crate) fn post(addr: SocketAddr, token: &str, extra: &str, message: Value) -> String {
    let mut stream = TcpStream::connect(addr).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let body = message.to_string();
    // Enviar también el cuerpo en la misma escritura. Al rechazar las
    // cabeceras, el servidor puede cerrar sin esperar a una segunda escritura.
    let request = format!(
        "POST /mcp HTTP/1.1\r\nHost: {addr}\r\nAuthorization: Bearer {token}\r\n{extra}Content-Type: application/json\r\nAccept: application/json, text/event-stream\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(request.as_bytes()).unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    response
}

#[test]
fn http_requires_approval_and_stops_on_drop() {
    let (mut server, rx) = Server::start().unwrap();
    let addr = server.addr;
    let token = server.invite().unwrap();
    assert!(post(addr, "bad", "", initialize()).starts_with("HTTP/1.1 401"));
    assert!(post(addr, &token, "Origin: https://example.org\r\n", initialize()).starts_with("HTTP/1.1 403"));
    assert!(post(addr, &token, "MCP-Protocol-Version: invalid\r\n", initialize()).starts_with("HTTP/1.1 400"));
    assert!(rx.is_empty());
    let init = {
        let token = token.clone();
        thread::spawn(move || post(addr, &token, "", initialize()))
    };
    assert!(matches!(server.dispatch(receive(&rx)), Some(Event::Pending)));
    assert!(server.clients[0].waiting());
    let client = thread::spawn(move || {
        let call = json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"get_status"}});
        assert!(post(addr, &token, "", call.clone()).starts_with("HTTP/1.1 403"));
        let result = init.join().unwrap();
        let body: Value = serde_json::from_str(result.split_once("\r\n\r\n").unwrap().1).unwrap();
        assert_eq!(body["result"]["protocolVersion"], "2025-06-18");
        let ready = json!({"jsonrpc":"2.0","method":"notifications/initialized"});
        assert!(post(addr, &token, "", ready).starts_with("HTTP/1.1 202"));
        let list = post(addr, &token, "", json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}));
        assert!(list.contains("set_banner"));
        assert!(post(addr, &token, "", call.clone()).contains("test_ok"));
        assert!(post(addr, &token, "", call).starts_with("HTTP/1.1 401"));
    });
    assert!(server.dispatch(receive(&rx)).is_none());
    server.approve(1);
    for _ in 0..2 {
        assert!(server.dispatch(receive(&rx)).is_none());
    }
    let Some(Event::Run(Tool::GetStatus {}, request)) = server.dispatch(receive(&rx)) else { panic!() };
    request.complete(Ok(json!({"test_ok":true})));
    server.revoke(1);
    assert!(server.dispatch(receive(&rx)).is_none());
    client.join().unwrap();
    drop(server);
    assert!(TcpStream::connect(addr).is_err());
}

fn request(token: &str, message: Value) -> (Request, oneshot::Receiver<Reply>) {
    let (reply, rx) = oneshot::channel();
    (Request { key: digest(token), message, reply }, rx)
}

#[test]
fn rejection_expiry_and_cancellation_never_grant_control() {
    let (mut server, _) = Server::start().unwrap();
    let token = server.invite().unwrap();
    let (init, rx) = request(&token, initialize());
    assert!(matches!(server.dispatch(init), Some(Event::Pending)));
    server.revoke(1);
    assert_eq!(rx.blocking_recv().unwrap().status(), StatusCode::FORBIDDEN);
    let (init, rx) = request(&token, initialize());
    assert!(server.dispatch(init).is_none());
    assert_eq!(rx.blocking_recv().unwrap().status(), StatusCode::UNAUTHORIZED);
    let token = server.invite().unwrap();
    let (init, rx) = request(&token, initialize());
    drop(rx);
    assert!(server.dispatch(init).is_none());
    server.approve(2);
    assert!(!server.clients[0].approved);
    server.clients[0].created -= INVITATION_TTL;
    assert!(server.expire());
    assert!(server.clients.is_empty());
}

#[test]
fn notifications_and_malformed_calls_do_not_run() {
    let (mut server, _) = Server::start().unwrap();
    let token = server.invite().unwrap();
    let (init, _reply) = request(&token, initialize());
    server.dispatch(init);
    server.approve(1);
    for message in [
        json!({"jsonrpc":"2.0","method":"tools/call","params":{"name":"set_recording","arguments":{"recording":true}}}),
        json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"set_recording","arguments":{"recording":"yes"}}}),
        json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"set_recording","arguments":{"recording":true,"path":"custom"}}}),
        json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"start_stream"}}),
    ] {
        let (req, _reply) = request(&token, message);
        assert!(server.dispatch(req).is_none());
    }
}
