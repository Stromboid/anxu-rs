//! anxu-tui：案序的终端界面。
//!
//! 用法：`anxu-tui [--db anxu.db]`
//! 页面：工作台 / 项目 / 待办 / 知识库 / 资料库 / 通讯录 / 评审 / 画布 / 设置
//! 按键：Tab 或 → 下一页、← 上一页、↑↓ 选择、r 刷新、t 切主题、b 备份、q 退出。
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
    if let Err(e) = run_terminal(&mut app, &conn) {
        eprintln!("tui error: {e}");
        std::process::exit(1);
    }
}

fn run_terminal(app: &mut App, conn: &rusqlite::Connection) -> std::io::Result<()> {
    enable_raw_mode()?;
    execute!(stdout(), EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout());
    let mut terminal = Terminal::new(backend)?;
    let res = event_loop(&mut terminal, app, conn);
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    res
}

fn event_loop(
    terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>,
    app: &mut App,
    conn: &rusqlite::Connection,
) -> std::io::Result<()> {
    loop {
        terminal.draw(|f| ui::draw(f, app))?;
        if app.should_quit {
            break;
        }
        if event::poll(Duration::from_millis(250))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    handle_key(app, conn, key.code);
                }
            }
        }
    }
    Ok(())
}

/// 处理按键（纯逻辑，可单测）。
fn handle_key(app: &mut App, conn: &rusqlite::Connection, code: KeyCode) {
    app.toast = None;
    match code {
        KeyCode::Char('q') | KeyCode::Esc => app.should_quit = true,
        KeyCode::Tab | KeyCode::Right => app.set_page(app.page.next()),
        KeyCode::Left => app.set_page(app.page.prev()),
        KeyCode::Down | KeyCode::Char('j') => app.cursor_down(),
        KeyCode::Up | KeyCode::Char('k') => app.cursor_up(),
        KeyCode::Enter => app.detail = !app.detail,
        KeyCode::Char('f') => app.cycle_todo_filter(),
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
}
