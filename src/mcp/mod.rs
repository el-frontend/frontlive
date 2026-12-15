//! MCP sin sesiones HTTP. Una invitación por cliente, válida sólo para esta
//! ejecución del servidor. Las decisiones y órdenes se serializan en GPUI.
mod http;
mod tools;
pub use tools::{Channel, Chat, Format, Tool};

use http::{Reply, error, json as response, status};
use hyper::StatusCode;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    io,
    net::TcpListener,
    time::{Duration, Instant},
};
use tokio::sync::oneshot;

const PORT: u16 = if cfg!(test) { 0 } else { 47831 };
const VERSIONS: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26"];
const INVITATION_TTL: Duration = Duration::from_secs(600);
pub const MAX_CLIENTS: usize = 12;
type Key = [u8; 32];

fn digest(token: &str) -> Key {
    Sha256::digest(token.as_bytes()).into()
}

pub struct Request {
    key: Key,
    message: Value,
    reply: oneshot::Sender<Reply>,
}

impl Request {
    fn result(self, value: Value) {
        let _ = self.reply.send(response(json!({"jsonrpc":"2.0","id":self.message["id"],"result":value})));
    }

    fn error(self, code: i32, message: &str) {
        let _ = self.reply.send(error(&self.message["id"], code, message));
    }

    fn initialize(self) {
        let version = self.message["params"]["protocolVersion"].as_str().unwrap_or("");
        let version = VERSIONS.iter().copied().find(|&v| v == version).unwrap_or(VERSIONS[0]);
        self.result(json!({
            "protocolVersion":version, "capabilities":{"tools":{}},
            "serverInfo":{"name":"flive","version":env!("CARGO_PKG_VERSION")}
        }));
    }

    pub fn complete(self, result: Result<Value, &'static str>) {
        let failed = result.is_err();
        let text = match result {
            Ok(value) => value.to_string(),
            Err(e) => e.to_owned(),
        };
        self.result(json!({"content":[{"type":"text","text":text}],"isError":failed}));
    }
}

pub enum Event {
    Pending,
    Run(Tool, Request),
}

pub struct Client {
    pub id: u64,
    pub name: String,
    pub suffix: String,
    pub approved: bool,
    created: Instant,
    key: Key,
    pending: Option<Request>,
}

impl Client {
    pub fn waiting(&self) -> bool {
        !self.approved && !self.name.is_empty()
    }

    fn expired(&self) -> bool {
        !self.approved && self.created.elapsed() >= INVITATION_TTL
    }
}

pub struct Server {
    _listener: http::Listener,
    pub addr: std::net::SocketAddr,
    pub clients: Vec<Client>,
    next_id: u64,
}

impl Server {
    pub fn start() -> io::Result<(Self, async_channel::Receiver<Request>)> {
        Self::listen(TcpListener::bind(("127.0.0.1", PORT))?)
    }

    fn listen(socket: TcpListener) -> io::Result<(Self, async_channel::Receiver<Request>)> {
        let (tx, rx) = async_channel::bounded(24);
        Ok((Self { addr: socket.local_addr()?, _listener: http::listen(socket, tx)?, clients: vec![], next_id: 1 }, rx))
    }

    pub fn invite(&mut self) -> Option<String> {
        if self.clients.len() >= MAX_CLIENTS {
            return None;
        }
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).ok()?;
        let token: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        self.clients.push(Client {
            id: self.next_id,
            name: String::new(),
            suffix: token[58..].to_owned(),
            approved: false,
            created: Instant::now(),
            key: digest(&token),
            pending: None,
        });
        self.next_id += 1;
        Some(token)
    }

    pub fn expire(&mut self) -> bool {
        let count = self.clients.len();
        self.clients.retain(|c| !c.expired());
        count != self.clients.len()
    }

    pub fn approve(&mut self, id: u64) {
        if let Some(client) = self.clients.iter_mut().find(|c| c.id == id && c.waiting() && !c.expired()) {
            client.approved = true;
            if let Some(request) = client.pending.take() {
                request.initialize();
            }
        }
    }

    pub fn revoke(&mut self, id: u64) {
        let Some(index) = self.clients.iter().position(|c| c.id == id) else { return };
        let removed = self.clients.remove(index);
        if let Some(request) = removed.pending {
            let _ = request.reply.send(status(StatusCode::FORBIDDEN));
        }
    }

    pub fn dispatch(&mut self, request: Request) -> Option<Event> {
        if request.reply.is_closed() {
            return None;
        }
        let Some(client) = self.clients.iter_mut().find(|c| c.key == request.key && !c.expired()) else {
            let _ = request.reply.send(status(StatusCode::UNAUTHORIZED));
            return None;
        };
        let msg = &request.message;
        let method = msg["method"].as_str().unwrap_or_default();
        let params = &msg["params"];
        let valid_id = msg["id"].is_string() || msg["id"].is_i64() || msg["id"].is_u64();
        if msg["jsonrpc"] != "2.0" || method.is_empty() || msg.get("id").is_some() && !valid_id {
            let _ = request.reply.send(error(&Value::Null, -32600, "Invalid request"));
        } else if method == "initialize" && valid_id {
            let info = &params["clientInfo"];
            let name: String = info["name"]
                .as_str()
                .unwrap_or_default()
                .trim()
                .chars()
                .filter(|c| c.is_alphanumeric() || " ._-".contains(*c))
                .take(48)
                .collect();
            if name.trim().is_empty() || !params["protocolVersion"].is_string() || !params["capabilities"].is_object() {
                request.error(-32602, "Invalid initialization");
            } else if !client.name.is_empty() && client.name != name {
                let _ = request.reply.send(status(StatusCode::FORBIDDEN));
            } else if client.approved {
                request.initialize();
            } else {
                let first = client.name.is_empty();
                client.name = name;
                if let Some(previous) = client.pending.replace(request) {
                    let _ = previous.reply.send(status(StatusCode::CONFLICT));
                }
                if first {
                    return Some(Event::Pending);
                }
            }
        } else if !client.approved {
            let _ = request.reply.send(status(StatusCode::FORBIDDEN));
        } else if !valid_id {
            // Las notificaciones nunca ejecutan herramientas.
            let _ = request.reply.send(status(StatusCode::ACCEPTED));
        } else {
            match method {
                "ping" => request.result(json!({})),
                "tools/list" => request.result(tools::list()),
                "tools/call" => {
                    let arguments = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
                    let call = json!({"name":params["name"],"arguments":arguments});
                    match serde_json::from_value(call) {
                        Ok(tool) => return Some(Event::Run(tool, request)),
                        Err(_) => request.error(-32602, "Unknown tool or invalid arguments"),
                    }
                }
                _ => request.error(-32601, "Method not found"),
            }
        }
        None
    }
}

#[cfg(test)]
pub(crate) mod tests;
