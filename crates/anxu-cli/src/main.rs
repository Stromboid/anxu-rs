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
    Delete {
        id: String,
    },
}
#[derive(Subcommand)]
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
}
#[derive(Subcommand)]
enum ReviewCmd {
    Add { project: String, level: String },
    List { project: String },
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
        },
    }
    Ok(())
}
