//! anxu-tui：案序的终端界面。
//!
//! 用法：`anxu-tui [--db anxu.db]`
//! 页面：工作台 / 项目 / 待办 / 知识库 / 资料库 / 通讯录 / 评审 / 画布 / 笔记 / 案头 / 地图 / 智能体 / 设置
//! 按键：Tab 或 → 下一页、← 上一页、↑↓ 选择、r 刷新、t 切主题、b 备份、q 退出。
//! M5：笔记页 a 新建 · p 置顶 · c 换色 · d 删除 · o 转待办；案头页 g 放好 · a 归档 · f 筛选；
//!     智能体页 s 启停 MCP · m 切权限 · k 换令牌 · c 复制配置。
mod mcp_server;
mod state;
mod ui;

use clap::Parser;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io::stdout;
use std::path::PathBuf;
use std::time::Duration;

use state::App;

#[derive(Parser)]
#[command(name = "anxu-tui", version, about = "案序 (Anxu) — 终端界面")]
struct Args {
    /// 数据文件路径（默认 ./anxu.db）
    #[arg(long, default_value = "anxu.db")]
    db: PathBuf,
}

fn main() {
    let args = Args::parse();
    let conn = anxu_core::open(&args.db).expect("open db");
    let mut app = App::new(&conn).expect("load app");
    if let Err(e) = run_terminal(&mut app, &conn, &args.db) {
        eprintln!("tui error: {e}");
        std::process::exit(1);
    }
}

/// 本进程内跑着（或没跑）的 MCP HTTP 服务。
struct McpHandle {
    db: PathBuf,
    server: Option<mcp_server::McpServer>,
}

impl McpHandle {
    fn new(db: &std::path::Path) -> Self {
        McpHandle {
            db: db.to_path_buf(),
            server: None,
        }
    }
}

fn run_terminal(
    app: &mut App,
    conn: &rusqlite::Connection,
    db: &std::path::Path,
) -> std::io::Result<()> {
    enable_raw_mode()?;
    execute!(stdout(), EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout());
    let mut terminal = Terminal::new(backend)?;
    let mut mcp = McpHandle::new(db);
    let res = event_loop(&mut terminal, app, conn, &mut mcp);
    // 退出时关掉 MCP 服务（若开着）。
    if let Some(mut s) = mcp.server.take() {
        s.stop();
    }
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    res
}

fn event_loop(
    terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>,
    app: &mut App,
    conn: &rusqlite::Connection,
    mcp: &mut McpHandle,
) -> std::io::Result<()> {
    loop {
        terminal.draw(|f| ui::draw(f, app))?;
        if app.should_quit {
            break;
        }
        if event::poll(Duration::from_millis(250))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    handle_key_with_mcp(app, conn, mcp, key.code);
                }
            }
        }
    }
    Ok(())
}

/// 带 MCP 句柄的按键处理（智能体页的 s/m/k 需要它）。
fn handle_key_with_mcp(
    app: &mut App,
    conn: &rusqlite::Connection,
    mcp: &mut McpHandle,
    code: KeyCode,
) {
    if app.page == state::Page::Agent && code == KeyCode::Char('s') {
        app.toast = None;
        if mcp.server.is_some() {
            if let Some(mut s) = mcp.server.take() {
                s.stop();
            }
            app.mcp_running = false;
            app.mcp_addr.clear();
            let _ = app.reload(conn);
            app.toast = Some("智能体访问已关闭".into());
        } else {
            // 先把权限保证不是 off（否则服务起来也全拒）。
            match mcp_server::McpServer::start(&mcp.db, app.data.agent.port) {
                Ok(s) => {
                    app.mcp_addr = s.addr.clone();
                    app.mcp_running = true;
                    mcp.server = Some(s);
                    let _ = app.reload(conn);
                    app.toast = Some(format!("已开启 · {}", app.mcp_addr));
                }
                Err(e) => {
                    app.toast = Some(format!("没有开启成功：{e}"));
                }
            }
        }
        return;
    }
    if app.page == state::Page::Agent && code == KeyCode::Char('m') {
        app.toast = None;
        match app.cycle_mcp_mode(conn) {
            Ok(m) => app.toast = Some(format!("访问权限: {m}")),
            Err(e) => app.toast = Some(format!("切换失败: {e}")),
        }
        return;
    }
    if app.page == state::Page::Agent && code == KeyCode::Char('k') {
        app.toast = None;
        match app.rotate_mcp_token(conn) {
            Ok(_) => app.toast = Some("已更换令牌".into()),
            Err(e) => app.toast = Some(format!("换令牌失败: {e}")),
        }
        return;
    }
    if app.page == state::Page::Agent && code == KeyCode::Char('c') {
        app.toast = None;
        let cfg = mcp_server::client_config(app.data.agent.port, &app.data.agent.token);
        app.toast = Some(format!("客户端配置: {cfg}"));
        return;
    }
    // 把 MCP 服务的实时请求数写到智能体页快照里。
    if let Some(s) = &mcp.server {
        app.data.agent.requests = s.request_count();
    }
    handle_key(app, conn, code);
}

/// 处理按键（纯逻辑，可单测）。
fn handle_key(app: &mut App, conn: &rusqlite::Connection, code: KeyCode) {
    app.toast = None;
    match code {
        KeyCode::Char('q') | KeyCode::Esc => app.should_quit = true,
        KeyCode::Tab | KeyCode::Right => app.set_page(app.page.next()),
        KeyCode::Left => app.set_page(app.page.prev()),
        KeyCode::Down | KeyCode::Char('j') => app.cursor_down(),
        // 智能体页的 k 是「换令牌」，先于通用的 k（上移）判断。
        KeyCode::Char('k') if app.page == crate::state::Page::Agent => {
            app.toast = None;
            match app.rotate_mcp_token(conn) {
                Ok(_) => app.toast = Some("已更换令牌".into()),
                Err(e) => app.toast = Some(format!("换令牌失败: {e}")),
            }
        }
        KeyCode::Up | KeyCode::Char('k') => app.cursor_up(),
        KeyCode::Enter => app.detail = !app.detail,
        KeyCode::Char('f') if app.page == crate::state::Page::Desk => app.cycle_desk_filter(),
        KeyCode::Char('f') => app.cycle_todo_filter(),
        // ── M5 笔记页 ──
        KeyCode::Char('c') if app.page == crate::state::Page::Notes => {
            app.toast = None;
            match app.cycle_note_color(conn) {
                Ok(Some(c)) => app.toast = Some(format!("便签颜色: {c}")),
                Ok(None) => app.toast = Some("没有便签".into()),
                Err(e) => app.toast = Some(format!("换色失败: {e}")),
            }
        }
        KeyCode::Char('p') if app.page == crate::state::Page::Notes => {
            app.toast = None;
            if let Err(e) = app.toggle_note_pin(conn) {
                app.toast = Some(format!("置顶失败: {e}"));
            }
        }
        KeyCode::Char('d') if app.page == crate::state::Page::Notes => {
            app.toast = None;
            if let Err(e) = app.delete_selected_note(conn) {
                app.toast = Some(format!("删除失败: {e}"));
            } else {
                app.toast = Some("已删除这张便签".into());
            }
        }
        KeyCode::Char('o') if app.page == crate::state::Page::Notes => {
            app.toast = None;
            match app.note_to_todo(conn) {
                Ok(Some(t)) => app.toast = Some(format!("已转成待办 {t}")),
                Ok(None) => app.toast = Some("没有便签".into()),
                Err(e) => app.toast = Some(format!("转待办失败: {e}")),
            }
        }
        KeyCode::Char('m') if app.page == crate::state::Page::Agent => {
            app.toast = None;
            match app.cycle_mcp_mode(conn) {
                Ok(m) => app.toast = Some(format!("访问权限: {m}")),
                Err(e) => app.toast = Some(format!("切换失败: {e}")),
            }
        }
        KeyCode::Char('a') if app.page == crate::state::Page::Notes => {
            // 新建一张空便签并把它选上（随后在详情里改内容需要编辑，这里只建）。
            match anxu_core::quick_notes::add(conn, "新便签") {
                Ok(n) => {
                    let _ = app.reload(conn);
                    if let Some(i) = app.data.notes.iter().position(|x| x.id == n.id) {
                        app.cursor = i;
                        app.detail = true;
                    }
                    app.toast = Some("已新建便签".into());
                }
                Err(e) => app.toast = Some(format!("新建失败: {e}")),
            }
        }
        // ── M5 案头页 ──
        KeyCode::Char('g') if app.page == crate::state::Page::Desk => {
            app.toast = None;
            let dest = app
                .desk_rows()
                .get(app.cursor)
                .map(|x| format!("案头/{}", x.name))
                .unwrap_or_else(|| "案头".into());
            match app.place_selected_desk(conn, &dest) {
                Ok(true) => app.toast = Some(format!("已放好到 {dest}")),
                Ok(false) => app.toast = Some("案头是空的".into()),
                Err(e) => app.toast = Some(format!("放好失败: {e}")),
            }
        }
        KeyCode::Char('a') if app.page == crate::state::Page::Desk => {
            app.toast = None;
            match app.archive_selected_desk(conn) {
                Ok(true) => app.toast = Some("已归档".into()),
                Ok(false) => app.toast = Some("案头是空的".into()),
                Err(e) => app.toast = Some(format!("归档失败: {e}")),
            }
        }
        KeyCode::Char('n') if app.page == crate::state::Page::Canvas => {
            let _ = app.canvas_next_project(conn);
        }
        KeyCode::Char('p') if app.page == crate::state::Page::Canvas => {
            let _ = app.canvas_prev_project(conn);
        }
        KeyCode::Char('r') => match app.reload(conn) {
            Ok(()) => app.toast = Some("已刷新".into()),
            Err(e) => app.toast = Some(format!("刷新失败: {e}")),
        },
        KeyCode::Char('t') => {
            let next = match app.data.theme.as_str() {
                "system" => "light",
                "light" => "dark",
                _ => "system",
            };
            match anxu_core::settings::set_theme(conn, next) {
                Ok(_) => {
                    let _ = app.reload(conn);
                    app.toast = Some(format!("主题: {next}"));
                }
                Err(e) => app.toast = Some(format!("主题失败: {e}")),
            }
        }
        KeyCode::Char('b') => {
            let p = backup_path();
            match anxu_core::settings::backup_to(conn, &p) {
                Ok(()) => {
                    let _ = app.reload(conn);
                    app.toast = Some(format!("已备份到 {}", p.display()));
                }
                Err(e) => app.toast = Some(format!("备份失败: {e}")),
            }
        }
        _ => {}
    }
}

fn backup_path() -> PathBuf {
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
    PathBuf::from(format!("anxu-backup-{stamp}.db"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{Page, TodoFilter};
    use ratatui::backend::TestBackend;

    fn test_app() -> (App, rusqlite::Connection) {
        let c = anxu_core::db::open_in_memory().unwrap();
        let p = anxu_core::projects::add(&c, "测试项目", Some("甲方"), None).unwrap();
        anxu_core::todos::add(&c, "写方案", Some(&p.id)).unwrap();
        anxu_core::knowledge::add(&c, "会议纪要", None).unwrap();
        let app = App::new(&c).unwrap();
        (app, c)
    }

    fn render(app: &App) -> String {
        let backend = TestBackend::new(100, 30);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| ui::draw(f, app)).unwrap();
        let buf = terminal.backend().buffer();
        let mut s = String::new();
        for y in 0..buf.area.height {
            let mut x = 0;
            while x < buf.area.width {
                let cell = &buf[(x, y)];
                let sym = cell.symbol();
                s.push_str(sym);
                // 宽字符（中文）占两格：跳过它右边那格（symbol 是空格的占位）。
                x += if sym.chars().count() == 1
                    && sym != " "
                    && is_wide(sym.chars().next().unwrap())
                {
                    2
                } else {
                    1
                };
            }
            s.push('\n');
        }
        s
    }

    /// 粗略判断是否是 CJK 全角字符（占两列）。
    fn is_wide(c: char) -> bool {
        matches!(c as u32, 0x1100..=0x115F | 0x2E80..=0xA4CF | 0xAC00..=0xD7A3 | 0xF900..=0xFAFF | 0xFE30..=0xFE4F | 0xFF00..=0xFF60 | 0xFFE0..=0xFFE6 | 0x20000..=0x3FFFD)
    }

    #[test]
    fn pages_cycle_and_dashboard_renders() {
        let (mut app, _c) = test_app();
        assert_eq!(app.page, Page::Dashboard);
        app.set_page(app.page.next());
        assert_eq!(app.page, Page::Projects);
        app.set_page(app.page.prev());
        assert_eq!(app.page, Page::Dashboard);
        let text = render(&app);
        assert!(text.contains("工作台"));
        assert!(text.contains("项目"));
        assert!(text.contains("1 个"));
    }

    #[test]
    fn projects_page_lists_data() {
        let (mut app, _c) = test_app();
        app.set_page(Page::Projects);
        let text = render(&app);
        assert!(text.contains("测试项目"));
        assert!(text.contains("negotiating"));
    }

    #[test]
    fn todos_page_and_cursor_move() {
        let (mut app, _c) = test_app();
        app.set_page(Page::Todos);
        let r = app.rows();
        assert_eq!(r.len(), 1);
        assert!(r[0].title.contains("写方案"));
        app.cursor_down();
        assert_eq!(app.cursor, 0);
        let text = render(&app);
        assert!(text.contains("待办"));
    }

    #[test]
    fn key_handling_cycles_pages() {
        let (mut app, c) = test_app();
        handle_key(&mut app, &c, KeyCode::Tab);
        assert_eq!(app.page, Page::Projects);
        handle_key(&mut app, &c, KeyCode::Right);
        assert_eq!(app.page, Page::Todos);
        handle_key(&mut app, &c, KeyCode::Left);
        assert_eq!(app.page, Page::Projects);
        handle_key(&mut app, &c, KeyCode::Char('q'));
        assert!(app.should_quit);
    }

    #[test]
    fn theme_toggle_key() {
        let (mut app, c) = test_app();
        assert_eq!(app.data.theme, "system");
        handle_key(&mut app, &c, KeyCode::Char('t'));
        assert_eq!(app.data.theme, "light");
        handle_key(&mut app, &c, KeyCode::Char('t'));
        assert_eq!(app.data.theme, "dark");
    }

    #[test]
    fn settings_page_shows_limits() {
        let (mut app, _c) = test_app();
        app.set_page(Page::Settings);
        let text = render(&app);
        assert!(text.contains("限额"));
        assert!(text.contains("projects"));
    }

    #[test]
    fn canvas_page_renders_cards() {
        let (mut app, c) = test_app();
        let pid = app.data.projects[0].id.clone();
        anxu_core::canvas::add_card(&c, &pid, "项目卡片").unwrap();
        app.reload(&c).unwrap();
        app.set_page(Page::Canvas);
        let text = render(&app);
        assert!(text.contains("项目卡片"));
    }

    #[test]
    fn detail_lines_and_enter_toggle() {
        let (mut app, c) = test_app();
        app.set_page(Page::Projects);
        let dl = app.detail_lines();
        assert!(dl[0].contains("测试项目"));
        handle_key(&mut app, &c, KeyCode::Enter);
        assert!(app.detail);
        let text = render(&app);
        assert!(text.contains("详情"));
        assert!(text.contains("客户"));
        handle_key(&mut app, &c, KeyCode::Enter);
        assert!(!app.detail);
    }

    #[test]
    fn todo_filter_cycles_and_filters_rows() {
        let (mut app, c) = test_app();
        app.set_page(Page::Todos);
        let t = app.data.todos[0].clone();
        anxu_core::todos::set_done(&c, &t.id, true).unwrap();
        app.reload(&c).unwrap();
        assert_eq!(app.todo_filter, TodoFilter::All);
        handle_key(&mut app, &c, KeyCode::Char('f'));
        assert_eq!(app.todo_filter, TodoFilter::Pending);
        assert!(app.rows().is_empty());
        handle_key(&mut app, &c, KeyCode::Char('f'));
        assert_eq!(app.todo_filter, TodoFilter::Done);
        assert_eq!(app.rows().len(), 1);
    }

    #[test]
    fn library_contacts_reviews_pages_render() {
        let c = anxu_core::db::open_in_memory().unwrap();
        let p = anxu_core::projects::add(&c, "评审项目", None, None).unwrap();
        anxu_core::library::add(&c, "用地分类标准", Some("GB 50137"), "国家标准").unwrap();
        anxu_core::contacts::add_contact(&c, "张三", Some("13800000000"), None).unwrap();
        anxu_core::reviews::add(&c, &p.id, "局审").unwrap();
        let mut app = App::new(&c).unwrap();

        app.set_page(Page::Library);
        assert!(render(&app).contains("用地分类标准"));
        app.set_page(Page::Contacts);
        assert!(render(&app).contains("张三"));
        app.set_page(Page::Reviews);
        let text = render(&app);
        assert!(text.contains("评审项目"));
        assert!(text.contains("局审"));
        app.set_page(Page::Knowledge);
        assert!(render(&app).contains("知识库"));
    }

    #[test]
    fn canvas_project_switching() {
        let c = anxu_core::db::open_in_memory().unwrap();
        let p1 = anxu_core::projects::add(&c, "项目一", None, None).unwrap();
        anxu_core::projects::add(&c, "项目二", None, None).unwrap();
        anxu_core::canvas::add_card(&c, &p1.id, "一号卡片").unwrap();
        let mut app = App::new(&c).unwrap();
        app.set_page(Page::Canvas);
        assert!(render(&app).contains("项目一"));
        assert!(render(&app).contains("一号卡片"));
        handle_key(&mut app, &c, KeyCode::Char('n'));
        assert_eq!(app.data.canvas.project_name, "项目二");
        assert!(app.data.canvas.cards.is_empty());
        handle_key(&mut app, &c, KeyCode::Char('n'));
        assert_eq!(app.data.canvas.project_name, "项目一");
        handle_key(&mut app, &c, KeyCode::Char('p'));
        assert_eq!(app.data.canvas.project_name, "项目二");
        let _ = p1;
    }

    // ── M5：笔记 / 案头 / 地图 / 智能体 ──

    #[test]
    fn notes_page_lists_and_colors() {
        let (mut app, c) = test_app();
        anxu_core::quick_notes::add(&c, "买牛奶").unwrap();
        app.reload(&c).unwrap();
        app.set_page(Page::Notes);
        let text = render(&app);
        assert!(text.contains("买牛奶"));
        handle_key(&mut app, &c, KeyCode::Char('c'));
        assert_eq!(app.data.notes[0].color.as_deref(), Some("yellow"));
        // 置顶后到第一行
        handle_key(&mut app, &c, KeyCode::Char('p'));
        assert!(app.data.notes[0].pinned_at.is_some());
    }

    #[test]
    fn notes_page_to_todo_and_delete() {
        let (mut app, c) = test_app();
        anxu_core::quick_notes::add(&c, "打电话\n问面积").unwrap();
        app.reload(&c).unwrap();
        app.set_page(Page::Notes);
        handle_key(&mut app, &c, KeyCode::Char('o'));
        assert!(app.data.todos.iter().any(|t| t.title == "打电话"));
        handle_key(&mut app, &c, KeyCode::Char('d'));
        assert!(app.data.notes.is_empty());
    }

    #[test]
    fn desk_page_filters_and_places() {
        let (mut app, c) = test_app();
        anxu_core::desk::add_desk_item(
            &c,
            "C:\\tmp\\a.pdf",
            "a.pdf",
            Some(10),
            false,
            "drop",
            None,
            false,
        )
        .unwrap();
        app.reload(&c).unwrap();
        app.set_page(Page::Desk);
        assert!(render(&app).contains("a.pdf"));
        assert_eq!(app.desk_rows().len(), 1);
        handle_key(&mut app, &c, KeyCode::Char('f'));
        assert_eq!(app.desk_filter, crate::state::DeskFilter::Pending);
        handle_key(&mut app, &c, KeyCode::Char('g'));
        assert_eq!(app.data.desk[0].status, "placed");
        // Pending 筛掉已放好的，切回「全部」再归档。
        handle_key(&mut app, &c, KeyCode::Char('f')); // Placed
        handle_key(&mut app, &c, KeyCode::Char('f')); // All
        assert_eq!(app.desk_filter, crate::state::DeskFilter::All);
        handle_key(&mut app, &c, KeyCode::Char('a'));
        assert_eq!(app.data.desk[0].status, "archived");
        assert_eq!(app.desk_rows().len(), 1);
    }

    #[test]
    fn map_page_lists_located_and_unlocated() {
        let (mut app, c) = test_app();
        let pid = app.data.projects[0].id.clone();
        anxu_core::projects::set_fields(
            &c,
            &pid,
            &anxu_core::projects::ProjectPatch {
                lng: Some(121.47),
                lat: Some(31.23),
                ..Default::default()
            },
        )
        .unwrap();
        anxu_core::projects::add(&c, "没坐标项目", None, None).unwrap();
        app.reload(&c).unwrap();
        app.set_page(Page::Map);
        let text = render(&app);
        assert!(text.contains("测试项目"));
        assert!(text.contains("没坐标项目"));
        assert!(text.contains("121.47000"));
        // 有坐标的在前、未定位的在后
        assert_eq!(app.rows()[0].title, "📍 测试项目");
        assert_eq!(app.rows()[1].title, "○ 没坐标项目");
    }

    #[test]
    fn agent_page_cycles_mode_and_token() {
        let (mut app, c) = test_app();
        app.set_page(Page::Agent);
        assert_eq!(app.data.agent.mode, "off");
        handle_key(&mut app, &c, KeyCode::Char('m'));
        assert_eq!(app.data.agent.mode, "read");
        handle_key(&mut app, &c, KeyCode::Char('m'));
        assert_eq!(app.data.agent.mode, "write");
        let t0 = app.data.agent.token.clone();
        handle_key(&mut app, &c, KeyCode::Char('k'));
        assert_ne!(app.data.agent.token, t0);
        let text = render(&app);
        assert!(text.contains("智能体"));
        assert!(text.contains("37300"));
    }

    #[test]
    fn dialog_separate_help_agent_keys() {
        // handle_key_with_mcp：智能体页 s 启停（用真实 db 文件路径；端口 0 用随机端口不可设 0，
        // 所以这里用临时端口 38200 起一把，起不来则跳过）。
        let dir = std::env::temp_dir().join(format!("anxu-tui-mcp-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let dbp = dir.join("t.db");
        let _ = std::fs::remove_file(&dbp);
        let c = anxu_core::db::open(&dbp).unwrap();
        // 随机挑一个高端口，避免和本机真实的 37300 冲突。
        let port = 40000 + (std::process::id() % 2000) as u16;
        anxu_core::mcp::set_port(&c, port).unwrap();
        let mut app = App::new(&c).unwrap();
        app.set_page(Page::Agent);
        let mut h = McpHandle::new(&dbp);
        handle_key_with_mcp(&mut app, &c, &mut h, KeyCode::Char('s'));
        assert!(app.mcp_running);
        handle_key_with_mcp(&mut app, &c, &mut h, KeyCode::Char('s'));
        assert!(!app.mcp_running);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
