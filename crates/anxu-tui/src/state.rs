//! 界面状态与数据快照：不依赖终端，可单元测试。
use anxu_core::models::*;
use anxu_core::settings;
use rusqlite::Connection;

/// 九个页面（原版 14 个路由里的核心页 + 工作台/画布/设置）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Dashboard,
    Projects,
    Todos,
    Knowledge,
    Library,
    Contacts,
    Reviews,
    Canvas,
    Settings,
}

impl Page {
    pub const ALL: [Page; 9] = [
        Page::Dashboard,
        Page::Projects,
        Page::Todos,
        Page::Knowledge,
        Page::Library,
        Page::Contacts,
        Page::Reviews,
        Page::Canvas,
        Page::Settings,
    ];

    pub fn index(self) -> usize {
        Page::ALL.iter().position(|p| *p == self).unwrap_or(0)
    }

    pub fn next(self) -> Page {
        Page::ALL[(self.index() + 1) % Page::ALL.len()]
    }

    pub fn prev(self) -> Page {
        Page::ALL[(self.index() + Page::ALL.len() - 1) % Page::ALL.len()]
    }

    pub fn title(self) -> &'static str {
        match self {
            Page::Dashboard => "工作台",
            Page::Projects => "项目",
            Page::Todos => "待办",
            Page::Knowledge => "知识库",
            Page::Library => "资料库",
            Page::Contacts => "通讯录",
            Page::Reviews => "评审",
            Page::Canvas => "画布",
            Page::Settings => "设置",
        }
    }
}

/// 一页的行：标题 + 次要说明。
#[derive(Debug, Clone)]
pub struct Row {
    pub title: String,
    pub detail: String,
}

/// 工作台的统计数字。
#[derive(Debug, Clone, Default)]
pub struct Stats {
    pub projects: usize,
    pub todos_pending: i64,
    pub todos_total: usize,
    pub docs: usize,
    pub library: usize,
    pub contacts: usize,
    pub reviews: usize,
    pub cards: usize,
}

/// 画布页的快照：某个项目的卡片 / 连线 / 备注 / 时间线。
#[derive(Debug, Clone, Default)]
pub struct CanvasSnapshot {
    pub project_id: String,
    pub project_name: String,
    pub cards: Vec<CanvasCard>,
    pub lines: Vec<CanvasLine>,
    pub notes: Vec<CanvasNote>,
    pub times: Vec<CanvasTime>,
    pub colors: Vec<CanvasColor>,
}

/// 全部页面数据（每次刷新/切换页面时重载）。
#[derive(Debug, Clone, Default)]
pub struct Data {
    pub stats: Stats,
    pub projects: Vec<Project>,
    pub todos: Vec<Todo>,
    pub docs: Vec<KnowledgeDoc>,
    pub library: Vec<LibraryItem>,
    pub contacts: Vec<Contact>,
    pub reviews: Vec<(String, Review)>,
    pub canvas: CanvasSnapshot,
    pub settings: Vec<(String, String)>,
    pub theme: String,
    pub limits: Vec<(String, i64, i64)>,
}

/// 待办页筛选。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TodoFilter {
    All,
    Pending,
    Done,
}

impl TodoFilter {
    pub fn next(self) -> TodoFilter {
        match self {
            TodoFilter::All => TodoFilter::Pending,
            TodoFilter::Pending => TodoFilter::Done,
            TodoFilter::Done => TodoFilter::All,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            TodoFilter::All => "全部",
            TodoFilter::Pending => "未完成",
            TodoFilter::Done => "已完成",
        }
    }
}

/// 界面整体状态。
pub struct App {
    pub page: Page,
    pub cursor: usize,
    pub offset: usize,
    pub data: Data,
    pub canvas_project: usize,
    pub should_quit: bool,
    pub toast: Option<String>,
    /// 是否打开选中行的详情面板（Enter 切换）。
    pub detail: bool,
    pub todo_filter: TodoFilter,
}

impl App {
    pub fn new(conn: &Connection) -> anxu_core::Result<App> {
        let mut app = App {
            page: Page::Dashboard,
            cursor: 0,
            offset: 0,
            data: Data::default(),
            canvas_project: 0,
            should_quit: false,
            toast: None,
            detail: false,
            todo_filter: TodoFilter::All,
        };
        app.reload(conn)?;
        Ok(app)
    }

    pub fn set_page(&mut self, page: Page) {
        self.page = page;
        self.cursor = 0;
        self.offset = 0;
    }

    /// 重载所有数据快照。
    pub fn reload(&mut self, conn: &Connection) -> anxu_core::Result<()> {
        let projects = anxu_core::projects::list(conn)?;
        let todos = anxu_core::todos::list(conn, None)?;
        let docs = anxu_core::knowledge::list(conn)?;
        let library = anxu_core::library::list(conn)?;
        let contacts = anxu_core::contacts::list_contacts(conn)?;

        let mut reviews: Vec<(String, Review)> = Vec::new();
        for p in &projects {
            for r in anxu_core::reviews::list_for_project(conn, &p.id)? {
                reviews.push((p.name.clone(), r));
            }
        }

        let stats = Stats {
            projects: projects.len(),
            todos_pending: anxu_core::todos::pending_count(conn)?,
            todos_total: todos.len(),
            docs: docs.len(),
            library: library.len(),
            contacts: contacts.len(),
            reviews: reviews.len(),
            cards: 0,
        };

        // 画布：默认取第一个项目。
        if self.canvas_project >= projects.len() {
            self.canvas_project = 0;
        }
        let mut canvas = CanvasSnapshot::default();
        if let Some(p) = projects.get(self.canvas_project) {
            canvas.project_id = p.id.clone();
            canvas.project_name = p.name.clone();
            canvas.cards = anxu_core::canvas::list_cards(conn, &p.id)?;
            canvas.lines = anxu_core::canvas::list_lines(conn, &p.id)?;
            canvas.notes = anxu_core::canvas::list_notes(conn, &p.id)?;
            canvas.times = anxu_core::canvas::list_times(conn, &p.id)?;
            canvas.colors = anxu_core::canvas::list_colors(conn, &p.id)?;
            canvas.project_id = p.id.clone();
        }
        let mut stats = stats;
        stats.cards = canvas.cards.len();

        self.data = Data {
            stats,
            projects,
            todos,
            docs,
            library,
            contacts,
            reviews,
            canvas,
            settings: settings::list_settings(conn)?,
            theme: settings::theme(conn)?,
            limits: settings::limit_usage(conn)?,
        };
        // 光标越界时收回。
        let n = self.rows().len();
        if self.cursor >= n {
            self.cursor = n.saturating_sub(1);
        }
        Ok(())
    }

    /// 当前页的行（供列表渲染 + 测试）。
    pub fn rows(&self) -> Vec<Row> {
        let d = &self.data;
        match self.page {
            Page::Dashboard => vec![
                Row {
                    title: "项目".into(),
                    detail: format!("{} 个", d.stats.projects),
                },
                Row {
                    title: "待办".into(),
                    detail: format!(
                        "未完成 {} / 共 {}",
                        d.stats.todos_pending, d.stats.todos_total
                    ),
                },
                Row {
                    title: "知识库".into(),
                    detail: format!("{} 篇", d.stats.docs),
                },
                Row {
                    title: "资料库".into(),
                    detail: format!("{} 条", d.stats.library),
                },
                Row {
                    title: "通讯录".into(),
                    detail: format!("{} 位联系人", d.stats.contacts),
                },
                Row {
                    title: "评审".into(),
                    detail: format!("{} 条", d.stats.reviews),
                },
                Row {
                    title: "画布卡片".into(),
                    detail: format!("{} 张（{}）", d.stats.cards, d.canvas.project_name),
                },
            ],
            Page::Projects => d
                .projects
                .iter()
                .map(|p| Row {
                    title: p.name.clone(),
                    detail: format!(
                        "{} · {} · {}%",
                        p.deal_status,
                        p.client.clone().unwrap_or_default(),
                        p.progress
                    ),
                })
                .collect(),
            Page::Todos => d
                .todos
                .iter()
                .filter(|t| match self.todo_filter {
                    TodoFilter::All => true,
                    TodoFilter::Pending => !t.done,
                    TodoFilter::Done => t.done,
                })
                .map(|t| Row {
                    title: format!("{} {}", if t.done { "☑" } else { "☐" }, t.title),
                    detail: format!(
                        "due {} · {}",
                        t.due_date.clone().unwrap_or_default(),
                        t.priority
                    ),
                })
                .collect(),
            Page::Knowledge => d
                .docs
                .iter()
                .map(|x| Row {
                    title: x.title.clone(),
                    detail: format!("{} 字", x.content_text.chars().count()),
                })
                .collect(),
            Page::Library => d
                .library
                .iter()
                .map(|x| Row {
                    title: x.title.clone(),
                    detail: format!("{} · {}", x.category, x.status),
                })
                .collect(),
            Page::Contacts => d
                .contacts
                .iter()
                .map(|c| Row {
                    title: c.name.clone(),
                    detail: c.phone.clone().unwrap_or_default(),
                })
                .collect(),
            Page::Reviews => d
                .reviews
                .iter()
                .map(|(pname, r)| Row {
                    title: format!("{} · {}", pname, r.level),
                    detail: format!(
                        "{} · {}",
                        r.status,
                        r.review_date.clone().unwrap_or_default()
                    ),
                })
                .collect(),
            Page::Canvas => {
                let c = &d.canvas;
                let mut rows = Vec::new();
                for card in &c.cards {
                    rows.push(Row {
                        title: card.content.clone(),
                        detail: format!("卡片 · {}", card.kind.clone().unwrap_or_default()),
                    });
                }
                for l in &c.lines {
                    rows.push(Row {
                        title: format!("{} → {}", l.source, l.target),
                        detail: format!("连线 · {}", l.label),
                    });
                }
                for n in &c.notes {
                    rows.push(Row {
                        title: n.node_key.clone(),
                        detail: n.note.clone(),
                    });
                }
                for t in &c.times {
                    rows.push(Row {
                        title: t.node_key.clone(),
                        detail: format!("时间线 · {}", t.day.clone().unwrap_or_default()),
                    });
                }
                rows
            }
            Page::Settings => vec![
                Row {
                    title: "主题".into(),
                    detail: d.theme.clone(),
                },
                Row {
                    title: "限额".into(),
                    detail: format!("{} 项", d.limits.len()),
                },
                Row {
                    title: "备份".into(),
                    detail: "按 b 备份到数据库同目录".into(),
                },
            ],
        }
    }

    pub fn cursor_down(&mut self) {
        let n = self.rows().len();
        if n > 0 && self.cursor + 1 < n {
            self.cursor += 1;
        }
    }

    pub fn cursor_up(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
        }
    }

    /// 画布页切到下一个项目（循环）。
    pub fn canvas_next_project(&mut self, conn: &Connection) -> anxu_core::Result<()> {
        if !self.data.projects.is_empty() {
            self.canvas_project = (self.canvas_project + 1) % self.data.projects.len();
            self.cursor = 0;
            self.reload(conn)?;
        }
        Ok(())
    }

    /// 画布页切到上一个项目（循环）。
    pub fn canvas_prev_project(&mut self, conn: &Connection) -> anxu_core::Result<()> {
        if !self.data.projects.is_empty() {
            self.canvas_project =
                (self.canvas_project + self.data.projects.len() - 1) % self.data.projects.len();
            self.cursor = 0;
            self.reload(conn)?;
        }
        Ok(())
    }

    /// 切到下一个待办筛选项（游标归零）。
    pub fn cycle_todo_filter(&mut self) {
        self.todo_filter = self.todo_filter.next();
        self.cursor = 0;
    }

    /// 选中行的详情（详情面板 / Enter）。没有选中则空。
    pub fn detail_lines(&self) -> Vec<String> {
        let d = &self.data;
        if self.cursor >= self.rows().len() {
            return Vec::new();
        }
        match self.page {
            Page::Projects => d
                .projects
                .get(self.cursor)
                .map(project_detail)
                .unwrap_or_default(),
            Page::Todos => d
                .todos
                .iter()
                .filter(|t| match self.todo_filter {
                    TodoFilter::All => true,
                    TodoFilter::Pending => !t.done,
                    TodoFilter::Done => t.done,
                })
                .nth(self.cursor)
                .map(todo_detail)
                .unwrap_or_default(),
            Page::Knowledge => d
                .docs
                .get(self.cursor)
                .map(knowledge_detail)
                .unwrap_or_default(),
            Page::Library => d
                .library
                .get(self.cursor)
                .map(library_detail)
                .unwrap_or_default(),
            Page::Contacts => d
                .contacts
                .get(self.cursor)
                .map(contact_detail)
                .unwrap_or_default(),
            Page::Reviews => d
                .reviews
                .get(self.cursor)
                .map(|(p, r)| review_detail(p, r))
                .unwrap_or_default(),
            Page::Canvas => canvas_detail(&d.canvas, self.cursor),
            _ => Vec::new(),
        }
    }
}

fn project_detail(p: &Project) -> Vec<String> {
    vec![
        format!("项目: {}", p.name),
        format!("编号: {}", p.code.clone().unwrap_or_default()),
        format!("客户: {}", p.client.clone().unwrap_or_default()),
        format!("状态: {}  进度: {}%", p.deal_status, p.progress),
        format!("开始: {}", p.start_date.clone().unwrap_or_default()),
        format!("截止: {}", p.due_date.clone().unwrap_or_default()),
        format!("地址: {}", p.address.clone().unwrap_or_default()),
    ]
}

fn todo_detail(t: &Todo) -> Vec<String> {
    vec![
        format!("待办: {}", t.title),
        format!("完成: {}", t.done),
        format!("截止: {}", t.due_date.clone().unwrap_or_default()),
        format!("优先级: {}  重要: {}", t.priority, t.important),
        format!("备注: {}", t.note.clone().unwrap_or_default()),
    ]
}

fn knowledge_detail(x: &KnowledgeDoc) -> Vec<String> {
    let preview: String = x.content_text.chars().take(200).collect();
    vec![
        format!("文档: {}", x.title),
        format!("字数: {}", x.content_text.chars().count()),
        format!("摘要: {preview}"),
    ]
}

fn library_detail(x: &LibraryItem) -> Vec<String> {
    vec![
        format!("资料: {}", x.title),
        format!("编号: {}", x.code.clone().unwrap_or_default()),
        format!("类别: {}  状态: {}", x.category, x.status),
        format!("发布: {}", x.issuer.clone().unwrap_or_default()),
        format!("标签: {}", x.tags),
    ]
}

fn contact_detail(c: &Contact) -> Vec<String> {
    vec![
        format!("联系人: {}", c.name),
        format!("职务: {}", c.title.clone().unwrap_or_default()),
        format!("电话: {}", c.phone.clone().unwrap_or_default()),
        format!("邮箱: {}", c.email.clone().unwrap_or_default()),
        format!("微信: {}", c.wechat.clone().unwrap_or_default()),
    ]
}

fn review_detail(pname: &str, r: &Review) -> Vec<String> {
    vec![
        format!("评审: {pname} · {}", r.level),
        format!("状态: {}", r.status),
        format!("日期: {}", r.review_date.clone().unwrap_or_default()),
        format!("地点: {}", r.location.clone().unwrap_or_default()),
        format!("意见: {}", r.opinion.clone().unwrap_or_default()),
    ]
}

/// 画布页选中行的详情：卡片 / 连线 / 备注 / 时间线。
fn canvas_detail(c: &CanvasSnapshot, idx: usize) -> Vec<String> {
    let n_cards = c.cards.len();
    let n_lines = c.lines.len();
    let n_notes = c.notes.len();
    if idx < n_cards {
        let card = &c.cards[idx];
        return vec![
            format!("卡片: {}", card.content),
            format!("类型: {}", card.kind.clone().unwrap_or_default()),
            format!("颜色: {}", card.color.clone().unwrap_or_default()),
            format!("锚点: {}", card.anchor.clone().unwrap_or_default()),
            format!("位置: dx={} dy={}", card.dx, card.dy),
            format!("折叠: {}", card.collapsed),
        ];
    }
    let idx = idx.saturating_sub(n_cards);
    if idx < n_lines {
        let l = &c.lines[idx];
        return vec![
            format!("连线: {} → {}", l.source, l.target),
            format!("标签: {}", l.label),
            format!("箭头: {}", l.arrow),
        ];
    }
    let idx = idx.saturating_sub(n_lines);
    if idx < n_notes {
        let n = &c.notes[idx];
        return vec![format!("节点: {}", n.node_key), format!("备注: {}", n.note)];
    }
    let idx = idx.saturating_sub(n_notes);
    if idx < c.times.len() {
        let t = &c.times[idx];
        return vec![
            format!("节点: {}", t.node_key),
            format!("日期: {}", t.day.clone().unwrap_or_default()),
            format!("时间线: {}", t.timeline),
            format!("原因: {}", t.reason.clone().unwrap_or_default()),
        ];
    }
    Vec::new()
}
