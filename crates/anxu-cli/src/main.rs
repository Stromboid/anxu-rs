use clap::{Parser, Subcommand};
use rusqlite::Connection;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "anxu",
    version,
    about = "案序 (Anxu) — 本地优先的项目管理工具（Rust 重写）"
)]
struct Cli {
    /// 数据文件路径（默认 ./anxu.db）
    #[arg(long, global = true, default_value = "anxu.db")]
    db: PathBuf,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// 初始化数据文件
    Init,
    /// 项目
    Project {
        #[command(subcommand)]
        cmd: ProjectCmd,
    },
    /// 待办
    Todo {
        #[command(subcommand)]
        cmd: TodoCmd,
    },
    /// 知识库
    Knowledge {
        #[command(subcommand)]
        cmd: KnowledgeCmd,
    },
    /// 通讯录
    Contact {
        #[command(subcommand)]
        cmd: ContactCmd,
    },
    /// 资料库
    Library {
        #[command(subcommand)]
        cmd: LibraryCmd,
    },
    /// 评审
    Review {
        #[command(subcommand)]
        cmd: ReviewCmd,
    },
    /// 人员（M1）
    Person {
        #[command(subcommand)]
        cmd: PersonCmd,
    },
    /// 话题 / 网页链接（M1）
    Topic {
        #[command(subcommand)]
        cmd: TopicCmd,
    },
    /// 快速笔记（M1）
    Note {
        #[command(subcommand)]
        cmd: NoteCmd,
    },
    /// 提交记录（M1）
    Delivery {
        #[command(subcommand)]
        cmd: DeliveryCmd,
    },
    /// 文件清单（M1）
    Filelist {
        #[command(subcommand)]
        cmd: FilelistCmd,
    },
    /// 资料类型（M1）
    Libtype {
        #[command(subcommand)]
        cmd: LibtypeCmd,
    },
    /// 日程关联（M1）
    Schedulelink {
        #[command(subcommand)]
        cmd: SchedulelinkCmd,
    },
    /// 内容标记 / 回执（M1）
    Content {
        #[command(subcommand)]
        cmd: ContentCmd,
    },
    /// 版本组 / 版本成员（M1）
    Version {
        #[command(subcommand)]
        cmd: VersionCmd,
    },
}

#[derive(Subcommand)]
#[allow(clippy::large_enum_variant)] // M0: Set 带十几二十个 Option 字段
enum ProjectCmd {
    Add {
        name: String,
        #[arg(long)]
        client: Option<String>,
    },
    List,
    Show {
        id: String,
    },
    Progress {
        id: String,
        value: i64,
    },
    Status {
        id: String,
        value: String,
    },
    /// 改项目字段（M0）：只改传了的那些
    Set {
        id: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        client: Option<String>,
        #[arg(long)]
        stage: Option<String>,
        #[arg(long)]
        owner: Option<String>,
        #[arg(long)]
        start_date: Option<String>,
        #[arg(long)]
        due_date: Option<String>,
        #[arg(long)]
        address: Option<String>,
        #[arg(long)]
        description: Option<String>,
        #[arg(long)]
        lng: Option<f64>,
        #[arg(long)]
        lat: Option<f64>,
        #[arg(long)]
        color: Option<String>,
        #[arg(long)]
        r#type: Option<String>,
    },
    Delete {
        id: String,
    },
    /// 项目成员（M1）
    Member {
        #[command(subcommand)]
        cmd: ProjectMemberCmd,
    },
    /// 项目联系人（M1）
    Contact {
        #[command(subcommand)]
        cmd: ProjectContactCmd,
    },
    /// 项目资料（M1）
    Lib {
        #[command(subcommand)]
        cmd: ProjectLibCmd,
    },
}
#[derive(Subcommand)]
enum ProjectMemberCmd {
    Add {
        project: String,
        person: String,
        #[arg(long)]
        role: Option<String>,
    },
    List {
        project: String,
    },
    Remove {
        project: String,
        person: String,
    },
}
#[derive(Subcommand)]
enum ProjectContactCmd {
    Add {
        project: String,
        contact: String,
        #[arg(long)]
        roles: Option<String>,
        #[arg(long)]
        note: Option<String>,
    },
    List {
        project: String,
    },
    Remove {
        id: String,
    },
}
#[derive(Subcommand)]
enum ProjectLibCmd {
    Add {
        project: String,
        item: String,
        #[arg(long)]
        note: Option<String>,
    },
    List {
        project: String,
    },
    Remove {
        id: String,
    },
}
#[derive(Subcommand)]
#[allow(clippy::large_enum_variant)] // M0: Set 带十几个 Option 字段
enum TodoCmd {
    Add {
        title: String,
        #[arg(long)]
        project: Option<String>,
    },
    List {
        #[arg(long)]
        project: Option<String>,
    },
    Done {
        id: String,
    },
    Undone {
        id: String,
    },
    /// 改待办字段（M0）：只改传了的那些
    Set {
        id: String,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        note: Option<String>,
        #[arg(long)]
        due_date: Option<String>,
        #[arg(long)]
        priority: Option<i64>,
        #[arg(long)]
        important: Option<bool>,
        #[arg(long)]
        start_date: Option<String>,
        #[arg(long)]
        start_time: Option<String>,
        #[arg(long)]
        end_time: Option<String>,
        #[arg(long)]
        progress: Option<i64>,
        #[arg(long)]
        stage: Option<String>,
        #[arg(long)]
        assignee: Option<String>,
        #[arg(long)]
        assignees: Option<String>,
        #[arg(long)]
        tags: Option<String>,
        #[arg(long)]
        parent: Option<String>,
        #[arg(long)]
        remind: Option<String>,
        /// M2.5: 提醒确认时间（remind_ack）
        #[arg(long)]
        remind_ack: Option<String>,
        /// M2.5: 稍后提醒时间（remind_snooze）
        #[arg(long)]
        remind_snooze: Option<String>,
    },
    /// M2.5: 给待办加子待办
    Sub {
        parent: String,
        title: String,
    },
    /// M2.5: 列出子待办
    Children {
        parent: String,
    },
    /// M2.5: 确认提醒
    Ack {
        id: String,
    },
    /// M2.5: 稍后提醒（until 为时间文本）
    Snooze {
        id: String,
        until: String,
    },
}
#[derive(Subcommand)]
enum KnowledgeCmd {
    Add {
        title: String,
        /// M2.1: 父文档 id（文档树）
        #[arg(long)]
        parent: Option<String>,
    },
    List,
    Write {
        id: String,
        text: String,
    },
    Search {
        q: String,
    },
    /// M2.1: 改父节点（父文档 id，空 = 移到根）
    Move {
        id: String,
        #[arg(long)]
        parent: Option<String>,
        #[arg(long = "to-root")]
        to_root: bool,
    },
    /// M2.1: 改标题
    Rename {
        id: String,
        title: String,
    },
    /// M2.1: 改排序
    Sort {
        id: String,
        order: f64,
    },
    /// M2.1: 改 icon / cover
    Icon {
        id: String,
        #[arg(long)]
        icon: Option<String>,
        #[arg(long)]
        cover: Option<String>,
    },
    /// M2.1: 列出某父节点下的直接子文档（不给 parent = 根）
    Children {
        #[arg(long)]
        parent: Option<String>,
    },
    /// M2.1: 删除文档
    Delete {
        id: String,
    },
    /// 知识库版本（M1）
    Version {
        #[command(subcommand)]
        cmd: KnowledgeVersionCmd,
    },
}
#[derive(Subcommand)]
enum KnowledgeVersionCmd {
    /// M2.2: 打快照（不给 content 时自动取文档当前正文）
    Add {
        doc: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        content: Option<String>,
        #[arg(long)]
        content_text: Option<String>,
    },
    List {
        doc: String,
    },
    /// M2.2: 回滚到某个快照
    Restore {
        id: String,
    },
    /// M2.2: 给快照改名
    Rename {
        id: String,
        name: String,
    },
}
#[derive(Subcommand)]
enum ContactCmd {
    Add {
        name: String,
        #[arg(long)]
        phone: Option<String>,
        #[arg(long)]
        org: Option<String>,
    },
    Org {
        name: String,
    },
    List,
    /// 改联系人字段（M0）：只改传了的那些
    Set {
        id: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        org: Option<String>,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        phone: Option<String>,
        #[arg(long)]
        tel: Option<String>,
        #[arg(long)]
        email: Option<String>,
        #[arg(long)]
        wechat: Option<String>,
        #[arg(long)]
        note: Option<String>,
        #[arg(long)]
        extra: Option<String>,
    },
}
#[derive(Subcommand)]
#[allow(clippy::large_enum_variant)] // Set 带十几个 Option 字段
enum LibraryCmd {
    Add {
        title: String,
        #[arg(long)]
        code: Option<String>,
        #[arg(long, default_value = "其他")]
        category: String,
    },
    /// M2.4: 列出资料（可按 type / status / category 筛选）
    List {
        #[arg(long)]
        type_id: Option<String>,
        #[arg(long)]
        status: Option<String>,
        #[arg(long)]
        category: Option<String>,
    },
    Search {
        q: String,
    },
    /// 改资料条目字段（M0）：只改传了的那些
    Set {
        id: String,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        code: Option<String>,
        #[arg(long)]
        category: Option<String>,
        #[arg(long)]
        status: Option<String>,
        #[arg(long)]
        replaced_by: Option<String>,
        #[arg(long)]
        issuer: Option<String>,
        #[arg(long)]
        effective_date: Option<String>,
        #[arg(long)]
        region: Option<String>,
        #[arg(long)]
        tags: Option<String>,
        #[arg(long)]
        note: Option<String>,
        /// M1.4: 资料类型 library_types(id)
        #[arg(long)]
        type_id: Option<String>,
    },
}
#[derive(Subcommand)]
enum ReviewCmd {
    Add {
        project: String,
        level: String,
    },
    List {
        project: String,
    },
    /// 改评审字段（M0）：只改传了的那些
    Set {
        id: String,
        #[arg(long)]
        level: Option<String>,
        #[arg(long)]
        status: Option<String>,
        #[arg(long)]
        review_date: Option<String>,
        #[arg(long)]
        location: Option<String>,
        #[arg(long)]
        opinion: Option<String>,
        #[arg(long)]
        sort_order: Option<f64>,
    },
    /// M2.3: 校验并设置评审状态（pending/passed/conditional/failed）
    Status {
        id: String,
        status: String,
    },
    /// M2.3: 评审参与人
    Participant {
        #[command(subcommand)]
        cmd: ReviewParticipantCmd,
    },
}

#[derive(Subcommand)]
enum ReviewParticipantCmd {
    /// M2.3: 加参与人（--contact 外部联系人或 --person 本单位人员，二选一）
    Add {
        review: String,
        #[arg(long)]
        contact: Option<String>,
        #[arg(long)]
        person: Option<String>,
        #[arg(long)]
        roles: Option<String>,
        #[arg(long)]
        note: Option<String>,
    },
    List {
        review: String,
    },
    Set {
        id: String,
        #[arg(long)]
        roles: Option<String>,
        #[arg(long)]
        note: Option<String>,
        #[arg(long)]
        sort_order: Option<f64>,
    },
    Delete {
        id: String,
    },
}

#[derive(Subcommand)]
enum PersonCmd {
    Add {
        name: String,
        #[arg(long)]
        phone: Option<String>,
        #[arg(long)]
        email: Option<String>,
    },
    List,
    Show {
        id: String,
    },
    Delete {
        id: String,
    },
}

#[derive(Subcommand)]
enum TopicCmd {
    Add {
        project: String,
        name: String,
        #[arg(long)]
        parent: Option<String>,
    },
    List {
        project: String,
    },
    Delete {
        id: String,
    },
    /// 网页链接
    Link {
        #[command(subcommand)]
        cmd: WebLinkCmd,
    },
}

#[derive(Subcommand)]
enum WebLinkCmd {
    Add {
        project: String,
        url: String,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        topic: Option<String>,
    },
    List {
        project: String,
    },
    Delete {
        id: String,
    },
}

#[derive(Subcommand)]
enum NoteCmd {
    Add { content: String },
    List,
    Set { id: String, content: String },
    Delete { id: String },
}

#[derive(Subcommand)]
enum DeliveryCmd {
    Add {
        project: String,
        title: String,
        #[arg(long, default_value = "zip")]
        method: String,
        #[arg(long)]
        sent_at: Option<String>,
    },
    List {
        project: String,
    },
    Delete {
        id: String,
    },
    Item {
        #[command(subcommand)]
        cmd: DeliveryItemCmd,
    },
}

#[derive(Subcommand)]
enum DeliveryItemCmd {
    Add {
        delivery: String,
        project: String,
        path: String,
        name: String,
        sent_name: String,
    },
    List {
        delivery: String,
    },
    Delete {
        id: String,
    },
}

#[derive(Subcommand)]
enum FilelistCmd {
    Add {
        project: String,
        anchor: String,
        #[arg(long, default_value = "")]
        name: String,
    },
    List {
        project: String,
    },
    Delete {
        id: String,
    },
    Item {
        #[command(subcommand)]
        cmd: FilelistItemCmd,
    },
}

#[derive(Subcommand)]
enum FilelistItemCmd {
    Add {
        project: String,
        list: String,
        path: String,
        #[arg(long, default_value = "")]
        name: String,
    },
    List {
        list: String,
    },
    Delete {
        id: String,
    },
}

#[derive(Subcommand)]
enum LibtypeCmd {
    Add { name: String },
    List,
    Delete { id: String },
}

#[derive(Subcommand)]
enum SchedulelinkCmd {
    Add {
        from: String,
        to: String,
        #[arg(long, default_value = "fs")]
        kind: String,
    },
    List,
    Delete {
        id: String,
    },
}

#[derive(Subcommand)]
enum ContentCmd {
    Mark {
        #[command(subcommand)]
        cmd: ContentMarkCmd,
    },
    Receipt {
        #[command(subcommand)]
        cmd: ContentReceiptCmd,
    },
}

#[derive(Subcommand)]
enum ContentMarkCmd {
    Add {
        peer: String,
        tbl: String,
        their_id: String,
        mine: String,
        their_hash: String,
        my_version: String,
        at: String,
    },
    List,
}

#[derive(Subcommand)]
enum ContentReceiptCmd {
    Add {
        peer: String,
        title: String,
        snapshot: String,
    },
    List,
    Undo {
        id: String,
    },
}

#[derive(Subcommand)]
enum VersionCmd {
    Group {
        #[command(subcommand)]
        cmd: VersionGroupCmd,
    },
    Member {
        #[command(subcommand)]
        cmd: VersionMemberCmd,
    },
}

#[derive(Subcommand)]
enum VersionGroupCmd {
    Add { project: String, name: String },
    List { project: String },
}

#[derive(Subcommand)]
enum VersionMemberCmd {
    Add {
        group: String,
        project: String,
        path: String,
        name: String,
    },
    List {
        group: String,
    },
    Status {
        id: String,
        status: String,
    },
    Delete {
        id: String,
    },
}

fn main() {
    let cli = Cli::parse();
    let conn = match &cli.cmd {
        Cmd::Init => {
            anxu_core::open(&cli.db).expect("init db");
            println!("initialized {}", cli.db.display());
            return;
        }
        _ => anxu_core::open(&cli.db).expect("open db"),
    };
    if let Err(e) = run(&conn, cli.cmd) {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn run(conn: &Connection, cmd: Cmd) -> anxu_core::Result<()> {
    match cmd {
        Cmd::Init => {}
        Cmd::Project { cmd } => match cmd {
            ProjectCmd::Add { name, client } => println!(
                "{}",
                serde_json::to_string(&anxu_core::projects::add(
                    conn,
                    &name,
                    client.as_deref(),
                    None
                )?)?
            ),
            ProjectCmd::List => {
                for p in anxu_core::projects::list(conn)? {
                    println!("{}\t{}\t{}\t{}%", p.id, p.name, p.deal_status, p.progress);
                }
            }
            ProjectCmd::Show { id } => println!(
                "{}",
                serde_json::to_string(&anxu_core::projects::get(conn, &id)?)?
            ),
            ProjectCmd::Progress { id, value } => println!(
                "{}",
                serde_json::to_string(&anxu_core::projects::set_progress(conn, &id, value)?)?
            ),
            ProjectCmd::Status { id, value } => println!(
                "{}",
                serde_json::to_string(&anxu_core::projects::set_status(conn, &id, &value)?)?
            ),
            ProjectCmd::Set {
                id,
                name,
                client,
                stage,
                owner,
                start_date,
                due_date,
                address,
                description,
                lng,
                lat,
                color,
                r#type,
            } => println!(
                "{}",
                serde_json::to_string(&anxu_core::projects::set_fields(
                    conn,
                    &id,
                    &anxu_core::projects::ProjectPatch {
                        name,
                        client,
                        stage_id: stage,
                        owner_id: owner,
                        start_date,
                        due_date,
                        address,
                        description,
                        lng,
                        lat,
                        color,
                        type_id: r#type,
                    }
                )?)?
            ),
            ProjectCmd::Delete { id } => {
                anxu_core::projects::soft_delete(conn, &id)?;
                println!("deleted {id}");
            }
            ProjectCmd::Member { cmd } => match cmd {
                ProjectMemberCmd::Add {
                    project,
                    person,
                    role,
                } => println!(
                    "{}",
                    serde_json::to_string(&anxu_core::people::add_member(
                        conn,
                        &project,
                        &person,
                        role.as_deref()
                    )?)?
                ),
                ProjectMemberCmd::List { project } => {
                    for m in anxu_core::people::list_members(conn, &project)? {
                        println!(
                            "{}\t{}\t{}",
                            m.project_id,
                            m.person_id,
                            m.role.unwrap_or_default()
                        );
                    }
                }
                ProjectMemberCmd::Remove { project, person } => {
                    anxu_core::people::remove_member(conn, &project, &person)?;
                    println!("removed {person} from {project}");
                }
            },
            ProjectCmd::Contact { cmd } => match cmd {
                ProjectContactCmd::Add {
                    project,
                    contact,
                    roles,
                    note,
                } => println!(
                    "{}",
                    serde_json::to_string(&anxu_core::project_links::add_project_contact(
                        conn,
                        &project,
                        &contact,
                        roles.as_deref(),
                        note.as_deref()
                    )?)?
                ),
                ProjectContactCmd::List { project } => {
                    for c in anxu_core::project_links::list_project_contacts(conn, &project)? {
                        println!("{}\t{}\t{}", c.id, c.contact_id, c.roles);
                    }
                }
                ProjectContactCmd::Remove { id } => {
                    anxu_core::project_links::delete_project_contact(conn, &id)?;
                    println!("deleted {id}");
                }
            },
            ProjectCmd::Lib { cmd } => match cmd {
                ProjectLibCmd::Add {
                    project,
                    item,
                    note,
                } => println!(
                    "{}",
                    serde_json::to_string(&anxu_core::project_links::add_project_library(
                        conn,
                        &project,
                        &item,
                        note.as_deref()
                    )?)?
                ),
                ProjectLibCmd::List { project } => {
                    for l in anxu_core::project_links::list_project_library(conn, &project)? {
                        println!("{}\t{}", l.id, l.item_id);
                    }
                }
                ProjectLibCmd::Remove { id } => {
                    anxu_core::project_links::delete_project_library(conn, &id)?;
                    println!("deleted {id}");
                }
            },
        },
        Cmd::Todo { cmd } => match cmd {
            TodoCmd::Add { title, project } => println!(
                "{}",
                serde_json::to_string(&anxu_core::todos::add(conn, &title, project.as_deref())?)?
            ),
            TodoCmd::List { project } => {
                for t in anxu_core::todos::list(conn, project.as_deref())? {
                    println!(
                        "{}\t{}\t{}\t{}",
                        t.id,
                        if t.done { "✓" } else { "·" },
                        t.title,
                        t.due_date.unwrap_or_default()
                    );
                }
            }
            TodoCmd::Done { id } => println!(
                "{}",
                serde_json::to_string(&anxu_core::todos::set_done(conn, &id, true)?)?
            ),
            TodoCmd::Undone { id } => println!(
                "{}",
                serde_json::to_string(&anxu_core::todos::set_done(conn, &id, false)?)?
            ),
            TodoCmd::Set {
                id,
                title,
                note,
                due_date,
                priority,
                important,
                start_date,
                start_time,
                end_time,
                progress,
                stage,
                assignee,
                assignees,
                tags,
                parent,
                remind,
                remind_ack,
                remind_snooze,
            } => println!(
                "{}",
                serde_json::to_string(&anxu_core::todos::set_fields(
                    conn,
                    &id,
                    &anxu_core::todos::TodoPatch {
                        title,
                        note,
                        due_date,
                        priority,
                        important,
                        start_date,
                        start_time,
                        end_time,
                        progress,
                        stage_id: stage,
                        assignee_id: assignee,
                        assignees,
                        tags,
                        parent_id: parent,
                        remind,
                        remind_ack,
                        remind_snooze,
                    }
                )?)?
            ),
            TodoCmd::Sub { parent, title } => println!(
                "{}",
                serde_json::to_string(&anxu_core::todos::add_subtask(conn, &parent, &title)?)?
            ),
            TodoCmd::Children { parent } => {
                for t in anxu_core::todos::list_children(conn, &parent)? {
                    println!("{}\t{}\t{}", t.id, t.title, if t.done { "✓" } else { "·" });
                }
            }
            TodoCmd::Ack { id } => println!(
                "{}",
                serde_json::to_string(&anxu_core::todos::ack_remind(conn, &id)?)?
            ),
            TodoCmd::Snooze { id, until } => println!(
                "{}",
                serde_json::to_string(&anxu_core::todos::snooze_remind(conn, &id, &until)?)?
            ),
        },
        Cmd::Knowledge { cmd } => match cmd {
            KnowledgeCmd::Add { title, parent } => println!(
                "{}",
                serde_json::to_string(&anxu_core::knowledge::add(
                    conn,
                    &title,
                    parent.as_deref()
                )?)?
            ),
            KnowledgeCmd::List => {
                for d in anxu_core::knowledge::list(conn)? {
                    println!("{}\t{}", d.id, d.title);
                }
            }
            KnowledgeCmd::Write { id, text } => println!(
                "{}",
                serde_json::to_string(&anxu_core::knowledge::set_content(conn, &id, "", &text)?)?
            ),
            KnowledgeCmd::Search { q } => {
                for d in anxu_core::knowledge::search(conn, &q)? {
                    println!("{}\t{}", d.id, d.title);
                }
            }
            KnowledgeCmd::Move {
                id,
                parent,
                to_root,
            } => {
                let p = if to_root { None } else { parent.as_deref() };
                println!(
                    "{}",
                    serde_json::to_string(&anxu_core::knowledge::set_parent(conn, &id, p)?)?
                );
            }
            KnowledgeCmd::Rename { id, title } => println!(
                "{}",
                serde_json::to_string(&anxu_core::knowledge::set_title(conn, &id, &title)?)?
            ),
            KnowledgeCmd::Sort { id, order } => println!(
                "{}",
                serde_json::to_string(&anxu_core::knowledge::set_sort_order(conn, &id, order)?)?
            ),
            KnowledgeCmd::Icon { id, icon, cover } => println!(
                "{}",
                serde_json::to_string(&anxu_core::knowledge::set_icon_cover(
                    conn,
                    &id,
                    icon.as_deref(),
                    cover.as_deref()
                )?)?
            ),
            KnowledgeCmd::Children { parent } => {
                for d in anxu_core::knowledge::children(conn, parent.as_deref())? {
                    println!("{}\t{}", d.id, d.title);
                }
            }
            KnowledgeCmd::Delete { id } => {
                anxu_core::knowledge::soft_delete(conn, &id)?;
                println!("deleted {id}");
            }
            KnowledgeCmd::Version { cmd } => match cmd {
                KnowledgeVersionCmd::Add {
                    doc,
                    name,
                    content,
                    content_text,
                } => {
                    let kv = if content.is_none() && content_text.is_none() {
                        anxu_core::versions::snapshot_knowledge_doc(conn, &doc, name.as_deref())?
                    } else {
                        anxu_core::versions::add_knowledge_version(
                            conn,
                            &doc,
                            content.as_deref(),
                            content_text.as_deref().unwrap_or(""),
                            name.as_deref(),
                        )?
                    };
                    println!("{}", serde_json::to_string(&kv)?);
                }
                KnowledgeVersionCmd::List { doc } => {
                    for v in anxu_core::versions::list_knowledge_versions(conn, &doc)? {
                        println!("{}\t{}", v.id, v.name.unwrap_or_default());
                    }
                }
                KnowledgeVersionCmd::Restore { id } => println!(
                    "{}",
                    serde_json::to_string(&anxu_core::versions::restore_knowledge_version(
                        conn, &id
                    )?)?
                ),
                KnowledgeVersionCmd::Rename { id, name } => println!(
                    "{}",
                    serde_json::to_string(&anxu_core::versions::rename_knowledge_version(
                        conn, &id, &name
                    )?)?
                ),
            },
        },
        Cmd::Contact { cmd } => match cmd {
            ContactCmd::Add { name, phone, org } => println!(
                "{}",
                serde_json::to_string(&anxu_core::contacts::add_contact(
                    conn,
                    &name,
                    phone.as_deref(),
                    org.as_deref()
                )?)?
            ),
            ContactCmd::Org { name } => println!(
                "{}",
                serde_json::to_string(&anxu_core::contacts::add_org(conn, &name)?)?
            ),
            ContactCmd::List => {
                for c in anxu_core::contacts::list_contacts(conn)? {
                    println!("{}\t{}\t{}", c.id, c.name, c.phone.unwrap_or_default());
                }
            }
            ContactCmd::Set {
                id,
                name,
                org,
                title,
                phone,
                tel,
                email,
                wechat,
                note,
                extra,
            } => println!(
                "{}",
                serde_json::to_string(&anxu_core::contacts::set_fields(
                    conn,
                    &id,
                    &anxu_core::contacts::ContactPatch {
                        name,
                        org_id: org,
                        title,
                        phone,
                        tel,
                        email,
                        wechat,
                        note,
                        extra,
                    }
                )?)?
            ),
        },
        Cmd::Library { cmd } => match cmd {
            LibraryCmd::Add {
                title,
                code,
                category,
            } => println!(
                "{}",
                serde_json::to_string(&anxu_core::library::add(
                    conn,
                    &title,
                    code.as_deref(),
                    &category
                )?)?
            ),
            LibraryCmd::List {
                type_id,
                status,
                category,
            } => {
                for i in anxu_core::library::filter(
                    conn,
                    type_id.as_deref(),
                    status.as_deref(),
                    category.as_deref(),
                )? {
                    println!("{}\t{}\t{}", i.id, i.code.unwrap_or_default(), i.title);
                }
            }
            LibraryCmd::Search { q } => {
                for i in anxu_core::library::search(conn, &q)? {
                    println!("{}\t{}", i.code.clone().unwrap_or_default(), i.title);
                }
            }
            LibraryCmd::Set {
                id,
                title,
                code,
                category,
                status,
                replaced_by,
                issuer,
                effective_date,
                region,
                tags,
                note,
                type_id,
            } => println!(
                "{}",
                serde_json::to_string(&anxu_core::library::set_fields(
                    conn,
                    &id,
                    &anxu_core::library::LibraryPatch {
                        title,
                        code,
                        category,
                        status,
                        replaced_by,
                        issuer,
                        effective_date,
                        region,
                        tags,
                        note,
                        type_id,
                    }
                )?)?
            ),
        },
        Cmd::Review { cmd } => match cmd {
            ReviewCmd::Add { project, level } => println!(
                "{}",
                serde_json::to_string(&anxu_core::reviews::add(conn, &project, &level)?)?
            ),
            ReviewCmd::List { project } => {
                for r in anxu_core::reviews::list_for_project(conn, &project)? {
                    println!("{}\t{}\t{}", r.id, r.level, r.status);
                }
            }
            ReviewCmd::Set {
                id,
                level,
                status,
                review_date,
                location,
                opinion,
                sort_order,
            } => println!(
                "{}",
                serde_json::to_string(&anxu_core::reviews::set_fields(
                    conn,
                    &id,
                    &anxu_core::reviews::ReviewPatch {
                        level,
                        status,
                        review_date,
                        location,
                        opinion,
                        sort_order,
                    }
                )?)?
            ),
            ReviewCmd::Status { id, status } => println!(
                "{}",
                serde_json::to_string(&anxu_core::reviews::set_status(conn, &id, &status)?)?
            ),
            ReviewCmd::Participant { cmd } => match cmd {
                ReviewParticipantCmd::Add {
                    review,
                    contact,
                    person,
                    roles,
                    note,
                } => println!(
                    "{}",
                    serde_json::to_string(&anxu_core::reviews::add_participant(
                        conn,
                        &review,
                        contact.as_deref(),
                        person.as_deref(),
                        roles.as_deref(),
                        note.as_deref()
                    )?)?
                ),
                ReviewParticipantCmd::List { review } => {
                    for p in anxu_core::reviews::list_participants(conn, &review)? {
                        println!(
                            "{}\t{}\t{}\t{}",
                            p.id,
                            p.contact_id.unwrap_or_default(),
                            p.person_id.unwrap_or_default(),
                            p.roles
                        );
                    }
                }
                ReviewParticipantCmd::Set {
                    id,
                    roles,
                    note,
                    sort_order,
                } => println!(
                    "{}",
                    serde_json::to_string(&anxu_core::reviews::set_participant_fields(
                        conn,
                        &id,
                        roles.as_deref(),
                        note.as_deref(),
                        sort_order
                    )?)?
                ),
                ReviewParticipantCmd::Delete { id } => {
                    anxu_core::reviews::delete_participant(conn, &id)?;
                    println!("deleted {id}");
                }
            },
        },
        Cmd::Person { cmd } => match cmd {
            PersonCmd::Add { name, phone, email } => println!(
                "{}",
                serde_json::to_string(&anxu_core::people::add(
                    conn,
                    &name,
                    phone.as_deref(),
                    email.as_deref()
                )?)?
            ),
            PersonCmd::List => {
                for p in anxu_core::people::list(conn)? {
                    println!("{}\t{}\t{}", p.id, p.name, p.phone.unwrap_or_default());
                }
            }
            PersonCmd::Show { id } => println!(
                "{}",
                serde_json::to_string(&anxu_core::people::get(conn, &id)?)?
            ),
            PersonCmd::Delete { id } => {
                anxu_core::people::soft_delete(conn, &id)?;
                println!("deleted {id}");
            }
        },
        Cmd::Topic { cmd } => match cmd {
            TopicCmd::Add {
                project,
                name,
                parent,
            } => println!(
                "{}",
                serde_json::to_string(&anxu_core::topics::add_topic(
                    conn,
                    &project,
                    &name,
                    parent.as_deref()
                )?)?
            ),
            TopicCmd::List { project } => {
                for t in anxu_core::topics::list_topics(conn, &project)? {
                    println!("{}\t{}\t{}", t.id, t.name, t.parent_id.unwrap_or_default());
                }
            }
            TopicCmd::Delete { id } => {
                anxu_core::topics::delete_topic(conn, &id)?;
                println!("deleted {id}");
            }
            TopicCmd::Link { cmd } => match cmd {
                WebLinkCmd::Add {
                    project,
                    url,
                    title,
                    topic,
                } => println!(
                    "{}",
                    serde_json::to_string(&anxu_core::topics::add_web_link(
                        conn,
                        &project,
                        &url,
                        title.as_deref(),
                        topic.as_deref()
                    )?)?
                ),
                WebLinkCmd::List { project } => {
                    for w in anxu_core::topics::list_web_links(conn, &project)? {
                        println!("{}\t{}\t{}", w.id, w.url, w.title);
                    }
                }
                WebLinkCmd::Delete { id } => {
                    anxu_core::topics::delete_web_link(conn, &id)?;
                    println!("deleted {id}");
                }
            },
        },
        Cmd::Note { cmd } => match cmd {
            NoteCmd::Add { content } => println!(
                "{}",
                serde_json::to_string(&anxu_core::quick_notes::add(conn, &content)?)?
            ),
            NoteCmd::List => {
                for n in anxu_core::quick_notes::list(conn)? {
                    println!("{}\t{}", n.id, n.content);
                }
            }
            NoteCmd::Set { id, content } => println!(
                "{}",
                serde_json::to_string(&anxu_core::quick_notes::set_content(conn, &id, &content)?)?
            ),
            NoteCmd::Delete { id } => {
                anxu_core::quick_notes::delete(conn, &id)?;
                println!("deleted {id}");
            }
        },
        Cmd::Delivery { cmd } => match cmd {
            DeliveryCmd::Add {
                project,
                title,
                method,
                sent_at,
            } => println!(
                "{}",
                serde_json::to_string(&anxu_core::deliveries::add_delivery(
                    conn,
                    &project,
                    &title,
                    &method,
                    sent_at.as_deref().unwrap_or("")
                )?)?
            ),
            DeliveryCmd::List { project } => {
                for d in anxu_core::deliveries::list_deliveries(conn, &project)? {
                    println!("{}\t{}\t{}", d.id, d.title, d.method);
                }
            }
            DeliveryCmd::Delete { id } => {
                anxu_core::deliveries::delete_delivery(conn, &id)?;
                println!("deleted {id}");
            }
            DeliveryCmd::Item { cmd } => match cmd {
                DeliveryItemCmd::Add {
                    delivery,
                    project,
                    path,
                    name,
                    sent_name,
                } => println!(
                    "{}",
                    serde_json::to_string(&anxu_core::deliveries::add_delivery_item(
                        conn, &delivery, &project, &path, &name, &sent_name
                    )?)?
                ),
                DeliveryItemCmd::List { delivery } => {
                    for i in anxu_core::deliveries::list_delivery_items(conn, &delivery)? {
                        println!("{}\t{}\t{}", i.id, i.sent_name, i.path);
                    }
                }
                DeliveryItemCmd::Delete { id } => {
                    anxu_core::deliveries::delete_delivery_item(conn, &id)?;
                    println!("deleted {id}");
                }
            },
        },
        Cmd::Filelist { cmd } => match cmd {
            FilelistCmd::Add {
                project,
                anchor,
                name,
            } => println!(
                "{}",
                serde_json::to_string(&anxu_core::file_lists::add_file_list(
                    conn, &project, &anchor, &name
                )?)?
            ),
            FilelistCmd::List { project } => {
                for f in anxu_core::file_lists::list_file_lists(conn, &project)? {
                    println!("{}\t{}\t{}", f.id, f.name, f.anchor);
                }
            }
            FilelistCmd::Delete { id } => {
                anxu_core::file_lists::delete_file_list(conn, &id)?;
                println!("deleted {id}");
            }
            FilelistCmd::Item { cmd } => match cmd {
                FilelistItemCmd::Add {
                    project,
                    list,
                    path,
                    name,
                } => println!(
                    "{}",
                    serde_json::to_string(&anxu_core::file_lists::add_file_list_item(
                        conn, &project, &list, &path, &name
                    )?)?
                ),
                FilelistItemCmd::List { list } => {
                    for i in anxu_core::file_lists::list_file_list_items(conn, &list)? {
                        println!("{}\t{}\t{}", i.id, i.name, i.path);
                    }
                }
                FilelistItemCmd::Delete { id } => {
                    anxu_core::file_lists::delete_file_list_item(conn, &id)?;
                    println!("deleted {id}");
                }
            },
        },
        Cmd::Libtype { cmd } => match cmd {
            LibtypeCmd::Add { name } => println!(
                "{}",
                serde_json::to_string(&anxu_core::library_types::add(conn, &name)?)?
            ),
            LibtypeCmd::List => {
                for t in anxu_core::library_types::list(conn)? {
                    println!("{}\t{}", t.id, t.name);
                }
            }
            LibtypeCmd::Delete { id } => {
                anxu_core::library_types::delete(conn, &id)?;
                println!("deleted {id}");
            }
        },
        Cmd::Schedulelink { cmd } => match cmd {
            SchedulelinkCmd::Add { from, to, kind } => println!(
                "{}",
                serde_json::to_string(&anxu_core::schedule_links::add(
                    conn,
                    &from,
                    &to,
                    Some(kind.as_str())
                )?)?
            ),
            SchedulelinkCmd::List => {
                for s in anxu_core::schedule_links::list(conn)? {
                    println!("{}\t{}\t{}\t{}", s.id, s.from_id, s.to_id, s.kind);
                }
            }
            SchedulelinkCmd::Delete { id } => {
                anxu_core::schedule_links::delete(conn, &id)?;
                println!("deleted {id}");
            }
        },
        Cmd::Content { cmd } => match cmd {
            ContentCmd::Mark { cmd } => match cmd {
                ContentMarkCmd::Add {
                    peer,
                    tbl,
                    their_id,
                    mine,
                    their_hash,
                    my_version,
                    at,
                } => println!(
                    "{}",
                    serde_json::to_string(&anxu_core::content::add_content_mark(
                        conn,
                        &peer,
                        &tbl,
                        &their_id,
                        &mine,
                        &their_hash,
                        &my_version,
                        &at
                    )?)?
                ),
                ContentMarkCmd::List => {
                    for m in anxu_core::content::list_content_marks(conn)? {
                        println!("{}\t{}\t{}\t{}", m.peer, m.tbl, m.their_id, m.mine);
                    }
                }
            },
            ContentCmd::Receipt { cmd } => match cmd {
                ContentReceiptCmd::Add {
                    peer,
                    title,
                    snapshot,
                } => println!(
                    "{}",
                    serde_json::to_string(&anxu_core::content::add_content_receipt(
                        conn, &peer, &title, &snapshot
                    )?)?
                ),
                ContentReceiptCmd::List => {
                    for r in anxu_core::content::list_content_receipts(conn)? {
                        println!("{}\t{}\t{}", r.id, r.title, r.peer);
                    }
                }
                ContentReceiptCmd::Undo { id } => println!(
                    "{}",
                    serde_json::to_string(&anxu_core::content::undo_content_receipt(conn, &id)?)?
                ),
            },
        },
        Cmd::Version { cmd } => match cmd {
            VersionCmd::Group { cmd } => match cmd {
                VersionGroupCmd::Add { project, name } => println!(
                    "{}",
                    serde_json::to_string(&anxu_core::version_groups::add(conn, &project, &name)?)?
                ),
                VersionGroupCmd::List { project } => {
                    for g in anxu_core::version_groups::list(conn, &project)? {
                        println!("{}\t{}", g.id, g.name);
                    }
                }
            },
            VersionCmd::Member { cmd } => match cmd {
                VersionMemberCmd::Add {
                    group,
                    project,
                    path,
                    name,
                } => println!(
                    "{}",
                    serde_json::to_string(&anxu_core::versions::add_version_member(
                        conn, &group, &project, &path, &name
                    )?)?
                ),
                VersionMemberCmd::List { group } => {
                    for m in anxu_core::versions::list_version_members(conn, &group)? {
                        println!("{}\t{}\t{}", m.id, m.name, m.status.unwrap_or_default());
                    }
                }
                VersionMemberCmd::Status { id, status } => println!(
                    "{}",
                    serde_json::to_string(&anxu_core::versions::set_version_member_status(
                        conn, &id, &status
                    )?)?
                ),
                VersionMemberCmd::Delete { id } => {
                    anxu_core::versions::delete_version_member(conn, &id)?;
                    println!("deleted {id}");
                }
            },
        },
    }
    Ok(())
}
