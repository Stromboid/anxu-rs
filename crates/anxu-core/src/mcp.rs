//! M5: 内置 MCP 服务 —— 让外部智能体（WorkBuddy / Codex / Claude 等）连到案序的数据。
//!
//! 原版证据（report §4.5、第二轮 E）：本地 HTTP，`POST /mcp`，`Host: 127.0.0.1:<port>`，
//! `Authorization: Bearer <mcpToken>`，JSON-RPC 2.0。模式 `off` / `read` / `write`，
//! 端口默认 37300；令牌存 app_settings 的 `mcpToken`，另有 `mcpMode` / `mcpPort`。
//!
//! 这里只实现 **协议层**（JSON-RPC 的 initialize / tools/list / tools/call 三个方法）
//! 和最小工具表：read 模式能读项目 / 待办 / 知识库 / 资料库 / 通讯录，write 模式还能
//! 加待办、写一条知识。HTTP 收发由 `serve_once` 驱动（tiny_http），与传输解耦、可测。
use crate::error::{AnxuError, Result};
use crate::settings;
use rusqlite::Connection;
use serde_json::{json, Value};

/// 默认端口（原版 mcpPort 的缺省值）。
pub const DEFAULT_PORT: u16 = 37300;
/// 监听地址：只接受这台电脑上的连接。
pub const HOST: &str = "127.0.0.1";
/// 访问模式。
pub const MODES: &[&str] = &["off", "read", "write"];

/// 读一个 `mcpMode` 设置（缺省 off）。
pub fn mode(conn: &Connection) -> Result<String> {
    let v = settings::get_setting(conn, "mcpMode")?;
    let m = v
        .map(|s| {
            let t = s.trim().trim_matches('"').to_string();
            if MODES.contains(&t.as_str()) {
                t
            } else {
                "off".into()
            }
        })
        .unwrap_or_else(|| "off".into());
    Ok(m)
}

/// 设 `mcpMode`；非法值报错。
pub fn set_mode(conn: &Connection, m: &str) -> Result<String> {
    if !MODES.contains(&m) {
        return Err(AnxuError::Invalid(format!(
            "mcpMode 只能是 {MODES:?}，收到 {m}"
        )));
    }
    settings::set_setting(conn, "mcpMode", m)?;
    Ok(m.to_string())
}

/// 读端口（缺省 37300，值非法也回落到默认）。
pub fn port(conn: &Connection) -> Result<u16> {
    let v = settings::get_setting(conn, "mcpPort")?;
    let p = v
        .and_then(|s| s.trim().trim_matches('"').parse::<u32>().ok())
        .filter(|p| (1024..=65535).contains(p))
        .map(|p| p as u16)
        .unwrap_or(DEFAULT_PORT);
    Ok(p)
}

/// 设端口（1024–65535）。
pub fn set_port(conn: &Connection, p: u16) -> Result<u16> {
    if !(1024..=65535).contains(&p) {
        return Err(AnxuError::Invalid(format!("端口要在 1024–65535，收到 {p}")));
    }
    settings::set_setting(conn, "mcpPort", &p.to_string())?;
    Ok(p)
}

/// 取令牌；没有就生成一个（32 位十六进制），存 app_settings.mcpToken。
pub fn token(conn: &Connection) -> Result<String> {
    if let Some(t) = settings::get_setting(conn, "mcpToken")? {
        let t = t.trim().trim_matches('"').to_string();
        if !t.is_empty() {
            return Ok(t);
        }
    }
    let t = new_token();
    settings::set_setting(conn, "mcpToken", &t)?;
    Ok(t)
}

/// 换一个新令牌（原版「更换」）。
pub fn rotate_token(conn: &Connection) -> Result<String> {
    let t = new_token();
    settings::set_setting(conn, "mcpToken", &t)?;
    Ok(t)
}

fn new_token() -> String {
    // 用 uuid v4 的随机性：两段拼成 32 位十六进制。
    let a = uuid::Uuid::new_v4().simple().to_string();
    let b = uuid::Uuid::new_v4().simple().to_string();
    format!("{}{}", &a[..16], &b[..16])
}

/// 工具表：名字 / 说明 / 是否写操作。
pub const TOOLS: &[(&str, &str, bool)] = &[
    (
        "anxu_projects",
        "列出项目（id、名称、客户、进度、地址、经纬度）",
        false,
    ),
    ("anxu_todos", "列出待办（未完成优先）", false),
    ("anxu_knowledge", "列出知识库文档（标题 + 内容摘要）", false),
    (
        "anxu_search",
        "在知识库标题和正文里搜关键词（参数 q）",
        false,
    ),
    ("anxu_library", "列出资料库条目", false),
    ("anxu_contacts", "列出联系人", false),
    (
        "anxu_add_todo",
        "新增一条待办（参数 title，可选 project_id）—— 仅可读写模式",
        true,
    ),
    (
        "anxu_add_knowledge",
        "新增一篇知识库文档（参数 title，可选 content）—— 仅可读写模式",
        true,
    ),
];

/// 根据 Authorization 头判断是否放行：必须是 `Bearer <token>`。
pub fn check_auth(auth_header: Option<&str>, token: &str) -> bool {
    match auth_header {
        Some(h) => h.trim() == format!("Bearer {token}"),
        None => false,
    }
}

/// 处理一次 JSON-RPC 请求体，返回 JSON-RPC 响应（字符串）。
/// `mode` 是 read/write（off 的连接不该走到这里）；`token_ok` 已在传输层判定。
pub fn handle_rpc(conn: &Connection, mode: &str, body: &str) -> String {
    let req: Value = match serde_json::from_str(body) {
        Ok(v) => v,
        Err(_) => return parse_error(),
    };
    let id = req.get("id").cloned().unwrap_or(Value::Null);
    let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");
    let params = req.get("params").cloned().unwrap_or(json!({}));
    let result = match method {
        "initialize" => json!({
            "protocolVersion": "2025-03-26",
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "anxu", "version": env!("CARGO_PKG_VERSION") }
        }),
        "notifications/initialized" => return String::new(),
        "tools/list" => json!({ "tools": tools_list(mode) }),
        "tools/call" => {
            let name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(json!({}));
            match call_tool(conn, mode, name, &args) {
                Ok(text) => json!({ "content": [ { "type": "text", "text": text } ] }),
                Err(e) => json!({ "isError": true, "content": [ { "type": "text", "text": e } ] }),
            }
        }
        _ => {
            return json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32601, "message": format!("未知方法: {method}") } }).to_string();
        }
    };
    json!({ "jsonrpc": "2.0", "id": id, "result": result }).to_string()
}

fn parse_error() -> String {
    json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": "JSON 解析失败" } })
        .to_string()
}

/// tools/list 的返回：read 模式给全部只读工具；write 模式再加写工具。
fn tools_list(mode: &str) -> Vec<Value> {
    TOOLS
        .iter()
        .filter(|(_, _, write)| !*write || mode == "write")
        .map(|(name, desc, _)| {
            json!({
                "name": name,
                "description": desc,
                "inputSchema": { "type": "object", "properties": {} }
            })
        })
        .collect()
}

fn call_tool(
    conn: &Connection,
    mode: &str,
    name: &str,
    args: &Value,
) -> std::result::Result<String, String> {
    match name {
        "anxu_projects" => {
            let list = crate::projects::list(conn).map_err(|e| e.to_string())?;
            Ok(serde_json::to_string(&list).unwrap_or_default())
        }
        "anxu_todos" => {
            let list = crate::todos::list(conn, None).map_err(|e| e.to_string())?;
            Ok(serde_json::to_string(&list).unwrap_or_default())
        }
        "anxu_knowledge" => {
            let list = crate::knowledge::list(conn).map_err(|e| e.to_string())?;
            Ok(serde_json::to_string(&list).unwrap_or_default())
        }
        "anxu_search" => {
            let q = args.get("q").and_then(|v| v.as_str()).unwrap_or("");
            let hits = crate::knowledge::search(conn, q).map_err(|e| e.to_string())?;
            Ok(serde_json::to_string(&hits).unwrap_or_default())
        }
        "anxu_library" => {
            let list = crate::library::list(conn).map_err(|e| e.to_string())?;
            Ok(serde_json::to_string(&list).unwrap_or_default())
        }
        "anxu_contacts" => {
            let list = crate::contacts::list_contacts(conn).map_err(|e| e.to_string())?;
            Ok(serde_json::to_string(&list).unwrap_or_default())
        }
        "anxu_add_todo" => {
            if mode != "write" {
                return Err(
                    "现在按只读运行，不能修改。请在智能体页把访问权限改成「可读写」".into(),
                );
            }
            let title = args.get("title").and_then(|v| v.as_str()).unwrap_or("");
            if title.trim().is_empty() {
                return Err("缺参数 title".into());
            }
            let pid = args.get("project_id").and_then(|v| v.as_str());
            let t = crate::todos::add(conn, title, pid).map_err(|e| e.to_string())?;
            Ok(serde_json::to_string(&t).unwrap_or_default())
        }
        "anxu_add_knowledge" => {
            if mode != "write" {
                return Err(
                    "现在按只读运行，不能修改。请在智能体页把访问权限改成「可读写」".into(),
                );
            }
            let title = args.get("title").and_then(|v| v.as_str()).unwrap_or("");
            if title.trim().is_empty() {
                return Err("缺参数 title".into());
            }
            let d = crate::knowledge::add(conn, title, None).map_err(|e| e.to_string())?;
            Ok(serde_json::to_string(&d).unwrap_or_default())
        }
        _ => Err(format!("未知工具: {name}")),
    }
}

/// 收一个 HTTP 请求的头部，返回 (是否放行, 状态码提示)。给传输层用。
pub fn auth_gate(auth_header: Option<&str>, mode: &str, token: &str) -> Option<&'static str> {
    if mode == "off" {
        return Some("案序没有开启智能体访问");
    }
    if !check_auth(auth_header, token) {
        return Some("连接令牌不对");
    }
    None
}

/// tiny_http 的一个请求分发：POST /mcp 走 JSON-RPC，其他情况给错误。
pub fn respond(
    conn: &Connection,
    mode: &str,
    token: &str,
    path: &str,
    auth: Option<&str>,
    body: &str,
) -> (u16, String) {
    if let Some(msg) = auth_gate(auth, mode, token) {
        return (401, json!({ "error": msg }).to_string());
    }
    if path != "/mcp" {
        return (404, json!({ "error": "只开放 POST /mcp" }).to_string());
    }
    (200, handle_rpc(conn, mode, body))
}

/// 前台跑 HTTP 服务：绑定 127.0.0.1:<port>，只处理 POST /mcp（用 respond 的路由规则）。
/// 调用方负责 Ctrl-C 之类的退出。CLI 的 `anxu mcp serve` 用这个。
pub fn serve_blocking(db_path: &std::path::Path, port: u16) -> std::io::Result<()> {
    let addr = format!("{HOST}:{port}");
    let server =
        tiny_http::Server::http(&addr).map_err(|e| std::io::Error::other(e.to_string()))?;
    eprintln!("案序 MCP 服务已启动: http://{addr}/mcp");
    for request in server.incoming_requests() {
        let mut request = request;
        let method = request.method().as_str().to_string();
        let url = request.url().to_string();
        let auth = request
            .headers()
            .iter()
            .find(|h| h.field.equiv("Authorization"))
            .map(|h| h.value.as_str().to_string());
        let mut body = String::new();
        let _ = std::io::Read::read_to_string(request.as_reader(), &mut body);
        let (code, text) = match crate::db::open(db_path) {
            Ok(conn) => {
                let mode = mode(&conn).unwrap_or_else(|_| "off".into());
                let token = token(&conn).unwrap_or_default();
                if method != "POST" {
                    (405, "{\"error\":\"只开放 POST /mcp\"}".to_string())
                } else {
                    respond(&conn, &mode, &token, &url, auth.as_deref(), &body)
                }
            }
            Err(e) => (500, format!("{{\"error\":\"{e}\"}}")),
        };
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
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn conn() -> Connection {
        crate::db::open_in_memory().unwrap()
    }

    #[test]
    fn mode_and_port_roundtrip() {
        let c = conn();
        assert_eq!(mode(&c).unwrap(), "off");
        assert_eq!(port(&c).unwrap(), DEFAULT_PORT);
        set_mode(&c, "read").unwrap();
        assert_eq!(mode(&c).unwrap(), "read");
        assert!(set_mode(&c, "nope").is_err());
        set_port(&c, 37400).unwrap();
        assert_eq!(port(&c).unwrap(), 37400);
        assert!(set_port(&c, 80).is_err());
    }

    #[test]
    fn token_generated_and_rotates() {
        let c = conn();
        let t = token(&c).unwrap();
        assert_eq!(t.len(), 32);
        assert_eq!(token(&c).unwrap(), t);
        let t2 = rotate_token(&c).unwrap();
        assert_ne!(t, t2);
        assert_eq!(token(&c).unwrap(), t2);
    }

    #[test]
    fn read_mode_lists_tools_without_writers() {
        let c = conn();
        let resp = handle_rpc(
            &c,
            "read",
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#,
        );
        let v: Value = serde_json::from_str(&resp).unwrap();
        let names: Vec<&str> = v["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap())
            .collect();
        assert!(names.contains(&"anxu_projects"));
        assert!(!names.contains(&"anxu_add_todo"));
    }

    #[test]
    fn write_tool_refused_in_read_mode() {
        let c = conn();
        crate::projects::add(&c, "演示项目", None, None).unwrap();
        let body = r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"anxu_add_todo","arguments":{"title":"x"}}}"#;
        let v: Value = serde_json::from_str(&handle_rpc(&c, "read", body)).unwrap();
        assert_eq!(v["result"]["isError"], true);
        // write 模式可写
        let v: Value = serde_json::from_str(&handle_rpc(&c, "write", body)).unwrap();
        assert!(v["result"].get("isError").is_none());
        assert_eq!(crate::todos::list(&c, None).unwrap().len(), 1);
    }

    #[test]
    fn auth_gate_checks_token() {
        let c = conn();
        let t = token(&c).unwrap();
        assert!(auth_gate(None, "read", &t).is_some());
        assert!(auth_gate(Some("Bearer wrong"), "read", &t).is_some());
        assert!(auth_gate(Some(&format!("Bearer {t}")), "read", &t).is_none());
        assert!(auth_gate(Some(&format!("Bearer {t}")), "off", &t).is_some());
        let (code, _) = respond(&c, "read", &t, "/mcp", Some("Bearer nope"), "{}");
        assert_eq!(code, 401);
    }
}
