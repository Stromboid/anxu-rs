//! 界面状态与数据快照：不依赖终端，可单元测试。
use anxu_core::models::*;
use anxu_core::settings;
use rusqlite::Connection;

/// 十三个页面（原版 14 个路由里的核心页 + 工作台/画布/设置 + M5 的地图/笔记/案头/智能体）。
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
    Notes,
    Desk,
    Map,
    Agent,
    Settings,
}

impl Page {
    pub const ALL: [Page; 13] = [
        Page::Dashboard,
        Page::Projects,
        Page::Todos,
        Page::Knowledge,
        Page::Library,
        Page::Contacts,
        Page::Reviews,
        Page::Canvas,
        Page::Notes,
        Page::Desk,
        Page::Map,
        Page::Agent,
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
            Page::Notes => "笔记",
            Page::Desk => "案头",
            Page::Map => "地图",
            Page::Agent => "智能体",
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

/// 智能体页快照（M5）：MCP 服务配置与运行态。
#[derive(Debug, Clone, Default)]
pub struct AgentSnapshot {
    /// off / read / write
    pub mode: String,
    pub port: u16,
    pub token: String,
    /// 服务是否在本进程里跑着
    pub running: bool,
    /// 实际监听地址（如 127.0.0.1:37300）
    pub listening: String,
    /// 本次运行处理过的请求数
    pub requests: u64,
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
    pub notes: Vec<QuickNote>,
    pub desk: Vec<DeskItem>,
    pub agent: AgentSnapshot,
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

/// 案头页的筛选：全部 / 还没放好（new） / 已放好（placed/archived）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeskFilter {
    All,
    Pending,
    Placed,
}

impl DeskFilter {
    pub fn next(self) -> DeskFilter {
        match self {
            DeskFilter::All => DeskFilter::Pending,
            DeskFilter::Pending => DeskFilter::Placed,
            DeskFilter::Placed => DeskFilter::All,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            DeskFilter::All => "全部",
            DeskFilter::Pending => "待放",
            DeskFilter::Placed => "已放好",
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
    pub desk_filter: DeskFilter,
    /// MCP 服务是否在跑（run 里由 event_loop 设真实的 true/false）。
    pub mcp_running: bool,
    /// 本进程内 MCP 服务的实际监听地址。
    pub mcp_addr: String,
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
            desk_filter: DeskFilter::All,
            mcp_running: false,
            mcp_addr: String::new(),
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

        // M5：笔记本 / 案头 / 智能体 快照。
        let notes = anxu_core::quick_notes::list(conn)?;
        let desk = anxu_core::desk::list_desk_items(conn, None)?;
        let agent = AgentSnapshot {
            mode: anxu_core::mcp::mode(conn).unwrap_or_else(|_| "off".into()),
            port: anxu_core::mcp::port(conn).unwrap_or(anxu_core::mcp::DEFAULT_PORT),
            token: anxu_core::mcp::token(conn).unwrap_or_default(),
            running: self.mcp_running,
            listening: if self.mcp_running {
                self.mcp_addr.clone()
            } else {
                String::new()
            },
            requests: 0,
        };

        self.data = Data {
            stats,
            projects,
            todos,
            docs,
            library,
            contacts,
            reviews,
            canvas,
            notes,
            desk,
            agent,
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
            Page::Notes => d
                .notes
                .iter()
                .map(|n| Row {
                    title: if n.pinned_at.is_some() {
                        format!("📌 {}", first_line(&n.content))
                    } else {
                        first_line(&n.content)
                    },
                    detail: format!(
                        "{} · {} 字",
                        n.color.clone().unwrap_or_else(|| "默认".into()),
                        n.content.chars().count()
                    ),
                })
                .collect(),
            Page::Desk => self
                .desk_rows()
                .into_iter()
                .map(|x| Row {
                    title: x.name.clone(),
                    detail: format!(
                        "{} · {}{}",
                        x.status,
                        x.placed_to.clone().unwrap_or_default(),
                        if x.placed_to.is_some() {
                            String::new()
                        } else {
                            old_place(x)
                        }
                    ),
                })
                .collect(),
            Page::Map => map_rows(d),
            Page::Agent => vec![
                Row {
                    title: "访问权限".into(),
                    detail: d.agent.mode.clone(),
                },
                Row {
                    title: "运行状态".into(),
                    detail: if d.agent.running {
                        format!("运行中 · {}", d.agent.listening)
                    } else {
                        "未运行（按 s 启动）".into()
                    },
                },
                Row {
                    title: "端口".into(),
                    detail: d.agent.port.to_string(),
                },
                Row {
                    title: "令牌".into(),
                    detail: format!(
                        "{}…（按 c 看配置）",
                        &d.agent.token[..8.min(d.agent.token.len())]
                    ),
                },
                Row {
                    title: "本次运行请求数".into(),
                    detail: d.agent.requests.to_string(),
                },
            ],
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
            Page::Notes => d
                .notes
                .get(self.cursor)
                .map(note_detail)
                .unwrap_or_default(),
            Page::Desk => self
                .desk_rows()
                .get(self.cursor)
                .map(|x| desk_detail(x))
                .unwrap_or_default(),
            Page::Map => map_detail(&map_rows(d), self.cursor),
            Page::Agent => agent_detail(&d.agent),
            Page::Settings => Vec::new(),
            Page::Dashboard => Vec::new(),
        }
    }

    /// 案头页筛选后的行（rows() 和 detail_lines() 要同一份顺序）。
    pub fn desk_rows(&self) -> Vec<&DeskItem> {
        self.data
            .desk
            .iter()
            .filter(|x| match self.desk_filter {
                DeskFilter::All => true,
                DeskFilter::Pending => x.status == "new",
                DeskFilter::Placed => x.status == "placed" || x.status == "archived",
            })
            .collect()
    }

    /// 切到下一个案头筛选项（游标归零）。
    pub fn cycle_desk_filter(&mut self) {
        self.desk_filter = self.desk_filter.next();
        self.cursor = 0;
    }

    /// 当前选中的便签 id（笔记页）。
    pub fn selected_note(&self) -> Option<&QuickNote> {
        if self.page != Page::Notes {
            return None;
        }
        self.data.notes.get(self.cursor)
    }

    /// 笔记页：给选中的便签循环换色（默认 → yellow → orange → … → 默认）。
    pub fn cycle_note_color(&mut self, conn: &Connection) -> anxu_core::Result<Option<String>> {
        let Some(n) = self.selected_note() else {
            return Ok(None);
        };
        let id = n.id.clone();
        let cur = n.color.clone();
        let next: Option<&str> = match cur.as_deref() {
            None => Some(anxu_core::quick_notes::COLORS[0]),
            Some(c) => {
                let i = anxu_core::quick_notes::COLORS.iter().position(|x| *x == c);
                match i {
                    Some(j) if j + 1 < anxu_core::quick_notes::COLORS.len() => {
                        Some(anxu_core::quick_notes::COLORS[j + 1])
                    }
                    _ => None,
                }
            }
        };
        anxu_core::quick_notes::set_color(conn, &id, next)?;
        self.reload(conn)?;
        Ok(Some(next.unwrap_or("默认").to_string()))
    }

    /// 笔记页：置顶 / 取消置顶 选中的便签。
    pub fn toggle_note_pin(&mut self, conn: &Connection) -> anxu_core::Result<()> {
        let Some(n) = self.selected_note() else {
            return Ok(());
        };
        let id = n.id.clone();
        let on = n.pinned_at.is_none();
        anxu_core::quick_notes::set_pinned(conn, &id, on)?;
        self.reload(conn)?;
        Ok(())
    }

    /// 笔记页：删掉选中的便签。
    pub fn delete_selected_note(&mut self, conn: &Connection) -> anxu_core::Result<()> {
        let Some(n) = self.selected_note() else {
            return Ok(());
        };
        let id = n.id.clone();
        anxu_core::quick_notes::delete(conn, &id)?;
        self.reload(conn)?;
        Ok(())
    }

    /// 笔记页：把选中的便签转成待办。
    pub fn note_to_todo(&mut self, conn: &Connection) -> anxu_core::Result<Option<String>> {
        let Some(n) = self.selected_note() else {
            return Ok(None);
        };
        let id = n.id.clone();
        let t = anxu_core::quick_notes::to_todo(conn, &id)?;
        self.reload(conn)?;
        Ok(Some(t.title))
    }

    /// 案头页：把选中的条目放好到 placed_to（改 status=placed）。
    pub fn place_selected_desk(
        &mut self,
        conn: &Connection,
        placed_to: &str,
    ) -> anxu_core::Result<bool> {
        let Some(it) = self.desk_rows().get(self.cursor).map(|x| (*x).clone()) else {
            return Ok(false);
        };
        anxu_core::desk::place_desk_item(conn, &it.id, placed_to, None, None)?;
        self.reload(conn)?;
        Ok(true)
    }

    /// 案头页：把选中的条目归档。
    pub fn archive_selected_desk(&mut self, conn: &Connection) -> anxu_core::Result<bool> {
        let Some(it) = self.desk_rows().get(self.cursor).map(|x| (*x).clone()) else {
            return Ok(false);
        };
        anxu_core::desk::archive_desk_item(conn, &it.id)?;
        self.reload(conn)?;
        Ok(true)
    }

    /// 智能体页：循环切换访问权限 off → read → write → off。
    pub fn cycle_mcp_mode(&mut self, conn: &Connection) -> anxu_core::Result<String> {
        let cur = self.data.agent.mode.as_str();
        let next = match cur {
            "off" => "read",
            "read" => "write",
            _ => "off",
        };
        anxu_core::mcp::set_mode(conn, next)?;
        self.reload(conn)?;
        Ok(next.to_string())
    }

    /// 智能体页：换令牌。
    pub fn rotate_mcp_token(&mut self, conn: &Connection) -> anxu_core::Result<String> {
        let t = anxu_core::mcp::rotate_token(conn)?;
        self.reload(conn)?;
        Ok(t)
    }
}

/// 第一行文本（便签标题用），太长截断到 60 字。
pub fn first_line(s: &str) -> String {
    let l = s.lines().next().unwrap_or("").trim();
    let t: String = l.chars().take(60).collect();
    if t.is_empty() {
        "（空便签）".into()
    } else {
        t
    }
}

fn old_place(x: &DeskItem) -> String {
    if let Some(p) = &x.placed_to {
        format!(" → {p}")
    } else if let Some(p) = &x.note {
        format!(" · 备注: {p}")
    } else {
        String::new()
    }
}

/// 地图页的行：有坐标的项目在前（按经度、纬度排序，聚成一个「定位」列表），
/// 没有坐标的项目列在「未定位」。不需要网络。
pub fn map_rows(d: &Data) -> Vec<Row> {
    let mut located: Vec<&Project> = d
        .projects
        .iter()
        .filter(|p| p.lng.is_some() && p.lat.is_some())
        .collect();
    located.sort_by(|a, b| {
        a.lng
            .partial_cmp(&b.lng)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(
                a.lat
                    .partial_cmp(&b.lat)
                    .unwrap_or(std::cmp::Ordering::Equal),
            )
    });
    let mut rows: Vec<Row> = located
        .iter()
        .map(|p| Row {
            title: format!("📍 {}", p.name),
            detail: format!(
                "({:.5}, {:.5}) {}",
                p.lng.unwrap_or_default(),
                p.lat.unwrap_or_default(),
                p.address.clone().unwrap_or_default()
            ),
        })
        .collect();
    for p in d
        .projects
        .iter()
        .filter(|p| p.lng.is_none() || p.lat.is_none())
    {
        rows.push(Row {
            title: format!("○ {}", p.name),
            detail: format!("未定位 · {}", p.address.clone().unwrap_or_default()),
        });
    }
    rows
}

fn map_detail(rows: &[Row], idx: usize) -> Vec<String> {
    match rows.get(idx) {
        Some(r) => vec![
            format!("地图条目: {}", r.title),
            format!("坐标/地址: {}", r.detail),
            "提示: 在项目页选中项目可看详情；坐标用 anxu project set --lng --lat 写。".into(),
        ],
        None => Vec::new(),
    }
}

fn note_detail(n: &QuickNote) -> Vec<String> {
    vec![
        format!("便签: {}", first_line(&n.content)),
        format!("颜色: {}", n.color.clone().unwrap_or_else(|| "默认".into())),
        format!("置顶: {}", n.pinned_at.as_deref().unwrap_or("否")),
        format!("全文: {}", n.content),
    ]
}

fn desk_detail(x: &DeskItem) -> Vec<String> {
    vec![
        format!("案头条目: {}", x.name),
        format!("路径: {}", x.path),
        format!("状态: {}", x.status),
        format!(
            "来源: {} · {}",
            x.source,
            x.source_label.clone().unwrap_or_default()
        ),
        format!("大小: {}", x.size.unwrap_or_default()),
        format!("去处: {}", x.placed_to.clone().unwrap_or_default()),
        format!("备注: {}", x.note.clone().unwrap_or_default()),
    ]
}

fn agent_detail(a: &AgentSnapshot) -> Vec<String> {
    vec![
        format!("访问权限: {}", a.mode),
        format!("端口: {}", a.port),
        format!("令牌: {}", a.token),
        format!(
            "状态: {}",
            if a.running {
                format!("运行中 · {}", a.listening)
            } else {
                "未运行".into()
            }
        ),
        format!("本次运行请求数: {}", a.requests),
        "提示: s 启停服务 · m 切权限（off/read/write） · k 换令牌 · c 看客户端配置".into(),
    ]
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
