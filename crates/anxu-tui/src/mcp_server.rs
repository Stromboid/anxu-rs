//! M5 智能体页的 HTTP 传输层：把 anxu_core::mcp 的 JSON-RPC 挂到 tiny_http 上。
//!
//! 服务跑在一个后台线程里，`McpServer::start` 起、`stop` 停；请求按 `POST /mcp` +
//! `Authorization: Bearer <token>` 判定（与 anxu_core::mcp::respond 一致）。
//! 因为 rusqlite::Connection 不是 Sync，线程里自己开一条到同一个 db 文件的连接。
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

/// 一个在后台线程里跑的 MCP HTTP 服务句柄。
pub struct McpServer {
    stop: Arc<AtomicBool>,
    pub requests: Arc<AtomicU64>,
    pub addr: String,
    handle: Option<JoinHandle<()>>,
}

impl McpServer {
    /// 在 `127.0.0.1:port` 起服务。db_path 是 TUI 打开的那个数据文件。
    pub fn start(db_path: &Path, port: u16) -> std::io::Result<McpServer> {
        let addr = format!("127.0.0.1:{port}");
        let server =
            tiny_http::Server::http(&addr).map_err(|e| std::io::Error::other(e.to_string()))?;
        let stop = Arc::new(AtomicBool::new(false));
        let requests = Arc::new(AtomicU64::new(0));
        let db = db_path.to_path_buf();
        let stop2 = stop.clone();
        let req2 = requests.clone();
        let handle = std::thread::spawn(move || {
            while !stop2.load(Ordering::Relaxed) {
                match server.recv_timeout(Duration::from_millis(200)) {
                    Ok(Some(mut request)) => {
                        let method = request.method().as_str().to_string();
                        let url = request.url().to_string();
                        let auth = request
                            .headers()
                            .iter()
                            .find(|h| h.field.equiv("Authorization"))
                            .map(|h| h.value.as_str().to_string());
                        let mut body = String::new();
                        let _ = std::io::Read::read_to_string(request.as_reader(), &mut body);
                        let (code, text) = {
                            match anxu_core::db::open(&db) {
                                Ok(conn) => {
                                    let mode = anxu_core::mcp::mode(&conn)
                                        .unwrap_or_else(|_| "off".into());
                                    let token = anxu_core::mcp::token(&conn).unwrap_or_default();
                                    if method != "POST" {
                                        (405, "{\"error\":\"只开放 POST /mcp\"}".to_string())
                                    } else {
                                        anxu_core::mcp::respond(
                                            &conn,
                                            &mode,
                                            &token,
                                            &url,
                                            auth.as_deref(),
                                            &body,
                                        )
                                    }
                                }
                                Err(e) => (500, format!("{{\"error\":\"{e}\"}}")),
                            }
                        };
                        req2.fetch_add(1, Ordering::Relaxed);
                        let header: tiny_http::Header = tiny_http::Header::from_bytes(
                            &b"Content-Type"[..],
                            &b"application/json; charset=utf-8"[..],
                        )
                        .unwrap();
                        let resp = tiny_http::Response::from_string(text)
                            .with_status_code(code)
                            .with_header(header);
                        let _ = request.respond(resp);
                    }
                    Ok(None) => {}
                    Err(_) => break,
                }
            }
        });
        Ok(McpServer {
            stop,
            requests,
            addr,
            handle: Some(handle),
        })
    }

    /// 停服务（等线程退出）。
    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }

    pub fn request_count(&self) -> u64 {
        self.requests.load(Ordering::Relaxed)
    }
}

impl Drop for McpServer {
    fn drop(&mut self) {
        self.stop();
    }
}

/// 客户端配置片段（原版智能体页的「配置」）：给用户贴到 AI 客户端的 MCP 配置里。
pub fn client_config(port: u16, token: &str) -> String {
    let mut m = serde_json::Map::new();
    let mut headers = serde_json::Map::new();
    headers.insert(
        "Authorization".to_string(),
        serde_json::Value::String(format!("Bearer {token}")),
    );
    let mut anxu = serde_json::Map::new();
    anxu.insert(
        "url".to_string(),
        serde_json::Value::String(format!("http://127.0.0.1:{port}/mcp")),
    );
    anxu.insert("headers".to_string(), serde_json::Value::Object(headers));
    let mut servers = serde_json::Map::new();
    servers.insert("anxu".to_string(), serde_json::Value::Object(anxu));
    m.insert("mcpServers".to_string(), serde_json::Value::Object(servers));
    serde_json::Value::Object(m).to_string()
}

fn _keep_path_import(_: PathBuf) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_and_stops_server() {
        let dir = std::env::temp_dir().join(format!("anxu-mcp-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let p = dir.join("mcp-test.db");
        let _ = std::fs::remove_file(&p);
        let c = anxu_core::db::open(&p).unwrap();
        anxu_core::mcp::set_mode(&c, "read").unwrap();
        let t = anxu_core::mcp::token(&c).unwrap();
        drop(c);
        let mut s = McpServer::start(&p, 0).unwrap();
        assert!(s.addr.starts_with("127.0.0.1:"));
        assert_eq!(s.request_count(), 0);
        s.stop();
        let _ = std::fs::remove_file(&p);
        let _ = t;
    }
}
