//! 渲染层：把 App 的页面画到 ratatui Frame 上。
use crate::state::{App, Page};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::Frame;

/// 根据主题决定的主色。
fn accent(theme: &str) -> Color {
    match theme {
        "light" => Color::Blue,
        _ => Color::Cyan,
    }
}

pub fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // 顶部标签栏
            Constraint::Min(3),    // 主区：左导航 + 右内容
            Constraint::Length(1), // 底部提示
        ])
        .split(area);

    draw_tabs(frame, app, chunks[0]);
    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(14), Constraint::Min(20)])
        .split(chunks[1]);
    draw_nav(frame, app, body[0]);
    draw_content(frame, app, body[1]);
    draw_footer(frame, app, chunks[2]);
}

fn draw_tabs(frame: &mut Frame, app: &App, area: Rect) {
    let mut spans = Vec::new();
    for p in Page::ALL {
        let style = if p == app.page {
            Style::default()
                .fg(accent(&app.data.theme))
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        };
        spans.push(Span::styled(format!(" {} ", p.title()), style));
    }
    let title = format!(" 案序 · {}", app.page.title());
    frame.render_widget(
        Paragraph::new(Line::from(spans)).block(Block::default().borders(Borders::NONE)),
        area,
    );
    // 右上角显示主题
    let theme = format!("主题: {} ", app.data.theme);
    let w = title.chars().count() as u16 + 1;
    if area.width > w + theme.chars().count() as u16 {
        let r = Rect {
            x: area.width - theme.chars().count() as u16,
            y: area.y,
            width: theme.chars().count() as u16,
            height: 1,
        };
        frame.render_widget(Paragraph::new(theme), r);
    }
}

fn draw_nav(frame: &mut Frame, app: &App, area: Rect) {
    let items: Vec<ListItem> = Page::ALL
        .iter()
        .map(|p| {
            let mark = if *p == app.page { "▸ " } else { "  " };
            ListItem::new(format!("{}{}", mark, p.title()))
        })
        .collect();
    let block = Block::default().borders(Borders::ALL).title("导航");
    frame.render_widget(List::new(items).block(block), area);
}

fn draw_content(frame: &mut Frame, app: &App, area: Rect) {
    let title = match app.page {
        Page::Todos => format!("{} · 筛选: {}", app.page.title(), app.todo_filter.label()),
        Page::Canvas => format!(
            "{} · {} (n/p 切项目)",
            app.page.title(),
            app.data.canvas.project_name
        ),
        Page::Desk => format!("{} · 筛选: {}", app.page.title(), app.desk_filter.label()),
        Page::Agent => format!(
            "{} · {} · 端口 {} · {}",
            app.page.title(),
            app.data.agent.mode,
            app.data.agent.port,
            if app.data.agent.running {
                "运行中"
            } else {
                "未运行"
            }
        ),
        _ => app.page.title().to_string(),
    };
    let block = Block::default().borders(Borders::ALL).title(title);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    // detail 打开时把内容区垂直分成「列表 + 详情」两块。
    let detail = if app.detail && app.page != Page::Settings && !app.detail_lines().is_empty() {
        Some(app.detail_lines())
    } else {
        None
    };
    let list_area = if let Some(dl) = &detail {
        let want = (dl.len() as u16 + 2).min(inner.height.saturating_sub(3));
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(1), Constraint::Length(want)])
            .split(inner);
        let dblock = Block::default().borders(Borders::ALL).title("详情");
        frame.render_widget(
            Paragraph::new(dl.join("\n"))
                .wrap(Wrap { trim: false })
                .block(dblock),
            chunks[1],
        );
        chunks[0]
    } else {
        inner
    };

    let rows = app.rows();
    if rows.is_empty() {
        frame.render_widget(
            Paragraph::new("（空）").style(Style::default().fg(Color::DarkGray)),
            list_area,
        );
        return;
    }

    // 一屏能显示多少行：每行 1 行（标题 + 详情拼一行）。
    let h = list_area.height as usize;
    let start = if app.cursor >= h {
        app.cursor + 1 - h
    } else {
        0
    };
    let mut items: Vec<ListItem> = Vec::new();
    for (i, r) in rows.iter().enumerate().skip(start).take(h) {
        let marked = if i == app.cursor { "▶ " } else { "  " };
        let line = Line::from(vec![
            Span::styled(
                format!("{}{}", marked, r.title),
                Style::default().add_modifier(if i == app.cursor {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                }),
            ),
            Span::raw("  "),
            Span::styled(r.detail.clone(), Style::default().fg(Color::DarkGray)),
        ]);
        items.push(ListItem::new(line));
    }
    let mut state = ListState::default();
    state.select(Some(app.cursor.saturating_sub(start)));
    frame.render_stateful_widget(List::new(items), list_area, &mut state);

    // 设置页在列表下面附加信息
    if app.page == Page::Settings {
        let lines = settings_lines(app);
        if !lines.is_empty() {
            let lh = lines.len() as u16 + 2;
            if inner.height > lh + 2 {
                let r = Rect {
                    x: inner.x,
                    y: inner.y + inner.height - lh,
                    width: inner.width,
                    height: lh,
                };
                frame.render_widget(
                    Paragraph::new(lines.join("\n")).wrap(Wrap { trim: false }),
                    r,
                );
            }
        }
    }
}

fn settings_lines(app: &App) -> Vec<String> {
    let mut v = vec!["── 免费版限额 ──".to_string()];
    for (name, used, limit) in &app.data.limits {
        v.push(format!("  {name}: {used}/{limit}"));
    }
    if let Some((_, val)) = app.data.settings.iter().find(|(k, _)| k == "lastBackup") {
        v.push(format!("  上次备份: {val}"));
    }
    v
}

fn draw_footer(frame: &mut Frame, app: &App, area: Rect) {
    let hint = match app.page {
        Page::Notes => "Tab/→ 下页 · ↑↓ 选择 · Enter 详情 · a 新建 · p 置顶 · c 换色 · d 删除 · o 转待办 · r 刷新 · q 退出",
        Page::Desk => "Tab/→ 下页 · ↑↓ 选择 · Enter 详情 · f 筛选 · g 放好 · a 归档 · r 刷新 · q 退出",
        Page::Agent => "Tab/→ 下页 · s 启停 MCP · m 切权限(off/read/write) · k 换令牌 · ↑↓ 选择 · r 刷新 · q 退出",
        _ => "Tab/→ 下页 · ↑↓ 选择 · Enter 详情 · f 筛选 · r 刷新 · t 主题 · b 备份 · q 退出",
    };
    let text = match &app.toast {
        Some(t) => format!("{t}   |   {hint}"),
        None => hint.to_string(),
    };
    frame.render_widget(
        Paragraph::new(text).style(Style::default().fg(Color::DarkGray)),
        area,
    );
}
