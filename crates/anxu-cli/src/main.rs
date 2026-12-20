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
    },
}
#[derive(Subcommand)]
enum KnowledgeCmd {
    Add { title: String },
    List,
    Write { id: String, text: String },
    Search { q: String },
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
enum LibraryCmd {
    Add {
        title: String,
        #[arg(long)]
        code: Option<String>,
        #[arg(long, default_value = "其他")]
        category: String,
    },
    List,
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
                    }
                )?)?
            ),
        },
        Cmd::Knowledge { cmd } => match cmd {
            KnowledgeCmd::Add { title } => println!(
                "{}",
                serde_json::to_string(&anxu_core::knowledge::add(conn, &title, None)?)?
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
            LibraryCmd::List => {
                for i in anxu_core::library::list(conn)? {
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
        },
    }
    Ok(())
}
