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
    /// 画布（M3）：颜色 / 备注 / 卡片 / 连线 / 时间线
    Canvas {
        #[command(subcommand)]
        cmd: CanvasCmd,
    },
    /// 文件引用（M3）
    Fileref {
        #[command(subcommand)]
        cmd: FilerefCmd,
    },
    /// 存储位置（M3）
    Storage {
        #[command(subcommand)]
        cmd: StorageCmd,
    },
    /// 案头（M3）
    Desk {
        #[command(subcommand)]
        cmd: DeskCmd,
    },
    /// 附件与缩略图（M3）
    Attach {
        #[command(subcommand)]
        cmd: AttachCmd,
    },
    /// 应用设置（M4）：主题 / 限额 / 备份
    Settings {
        #[command(subcommand)]
        cmd: SettingsCmd,
    },
    /// 内置 MCP 服务（M5）：查看状态 / 设权限 / 换令牌 / 跑服务
    Mcp {
        #[command(subcommand)]
        cmd: McpCmd,
    },
}

#[derive(Subcommand)]
enum McpCmd {
    /// 查看 MCP 服务配置（权限 / 端口 / 令牌 / 地址）
    Status,
    /// 设置访问权限：off / read / write
    Mode { value: String },
    /// 设置端口（默认 37300）
    Port { value: u16 },
    /// 显示当前令牌
    Token,
    /// 换一个新令牌
    Rotate,
    /// 打印给 AI 客户端的 MCP 配置片段
    Config,
    /// 前台跑 HTTP 服务（127.0.0.1:<port>，POST /mcp）
    Serve,
}

#[derive(Subcommand)]
enum SettingsCmd {
    /// 列出全部 app_settings
    List,
    /// 读一个键
    Get { key: String },
    /// 写一个键（值按纯文本存）
    Set { key: String, value: String },
    /// 显示主题（system / light / dark）
    Theme,
    /// 设置主题（system / light / dark）
    SetTheme { value: String },
    /// 免费版限额与用量
    Limits,
    /// 备份数据库到指定路径（VACUUM INTO）
    Backup { path: String },
}

#[derive(Subcommand)]
enum AttachCmd {
    /// 把文件导入附件目录（attachments/），返回文件名
    Import {
        file: String,
        #[arg(long, default_value = "attachments")]
        dir: String,
    },
    /// 把一段文本存成附件
    Save {
        text: String,
        #[arg(long, default_value = "txt")]
        ext: String,
        #[arg(long, default_value = "attachments")]
        dir: String,
    },
    /// 清理：删掉不在 --keep 列表里的附件文件
    Prune {
        #[arg(long, default_value = "attachments")]
        dir: String,
        /// 仍然被引用的文件名（可多次传）
        #[arg(long = "keep")]
        keep: Vec<String>,
    },
    /// 生成图片缩略图（长边 ≤ 200px PNG）
    Thumb {
        file: String,
        #[arg(long, default_value = "attachments/thumbs")]
        dir: String,
    },
}

#[derive(Subcommand)]
enum FilerefCmd {
    Add {
        project: String,
        path: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        is_dir: bool,
        #[arg(long)]
        topic: Option<String>,
        #[arg(long)]
        anchor: Option<String>,
    },
    List {
        project: String,
    },
    /// 按 topic 过滤
    InTopic {
        topic: String,
    },
    Set {
        id: String,
        #[arg(long)]
        topic: Option<String>,
        #[arg(long)]
        path: Option<String>,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        note: Option<String>,
        #[arg(long)]
        anchor: Option<String>,
        #[arg(long)]
        sort_order: Option<f64>,
    },
    Delete {
        id: String,
    },
}

#[derive(Subcommand)]
enum StorageCmd {
    Add {
        project: String,
        #[arg(long, default_value = "local")]
        kind: String,
        name: String,
        uri: String,
        #[arg(long)]
        config: Option<String>,
    },
    List {
        project: String,
    },
    Set {
        id: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        uri: Option<String>,
        #[arg(long)]
        config: Option<String>,
    },
    Delete {
        id: String,
    },
}

#[derive(Subcommand)]
enum DeskCmd {
    /// 收一个条目进案头
    Add {
        path: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        size: Option<i64>,
        #[arg(long)]
        is_dir: bool,
        #[arg(long, default_value = "drop")]
        source: String,
        #[arg(long)]
        source_label: Option<String>,
        #[arg(long)]
        linked: bool,
    },
    /// 列案头条目（可按 status）
    List {
        #[arg(long)]
        status: Option<String>,
    },
    /// 案头汇总（按 placed_to 统计 archived）
    Summary,
    /// 放好：--to 去处文字（placed_to），--project 项目 id
    Place {
        id: String,
        #[arg(long = "to")]
        to: String,
        #[arg(long)]
        project: Option<String>,
        #[arg(long)]
        ref_project: Option<String>,
    },
    /// 归档（status → archived）
    Archive {
        id: String,
    },
    /// 改状态（new/placed/archived/gone/dropped）
    Status {
        id: String,
        status: String,
    },
    Note {
        id: String,
        note: String,
    },
    Delete {
        id: String,
    },
}

#[derive(Subcommand)]
enum CanvasCmd {
    /// 给画布节点设颜色（upsert）。node_key 如 project:<id> / topic:<id> / card:<id>
    Color {
        project: String,
        node_key: String,
        color: String,
    },
    /// 列项目画布的颜色
    Colors { project: String },
    /// 给节点写备注（upsert）
    Note {
        project: String,
        node_key: String,
        #[arg(long)]
        text: String,
        #[arg(long)]
        mentions: Option<String>,
    },
    /// 列项目画布的备注
    Notes { project: String },
    /// 画布卡片
    Card {
        #[command(subcommand)]
        cmd: CanvasCardCmd,
    },
    /// 画布连线
    Line {
        #[command(subcommand)]
        cmd: CanvasLineCmd,
    },
    /// 画布节点时间 / 置顶 / 排序
    Time {
        project: String,
        node_key: String,
        #[arg(long)]
        day: Option<String>,
        #[arg(long)]
        timeline: Option<bool>,
        #[arg(long)]
        reason: Option<String>,
        #[arg(long)]
        ord: Option<f64>,
        #[arg(long)]
        pin: Option<f64>,
    },
    /// 列项目画布的时间线设置
    Times { project: String },
}

#[derive(Subcommand)]
enum CanvasCardCmd {
    Add {
        project: String,
        content: String,
    },
    List {
        project: String,
    },
    /// 改卡片字段（只改传了的）
    Set {
        id: String,
        #[arg(long)]
        content: Option<String>,
        #[arg(long)]
        color: Option<String>,
        #[arg(long)]
        anchor: Option<String>,
        #[arg(long)]
        dx: Option<f64>,
        #[arg(long)]
        dy: Option<f64>,
        #[arg(long)]
        width: Option<f64>,
        #[arg(long)]
        collapsed: Option<bool>,
        #[arg(long)]
        kind: Option<String>,
        #[arg(long)]
        ref_id: Option<String>,
        #[arg(long)]
        doc_id: Option<String>,
        #[arg(long)]
        todo_id: Option<String>,
    },
    Delete {
        id: String,
    },
}

#[derive(Subcommand)]
enum CanvasLineCmd {
    Add {
        project: String,
        source: String,
        target: String,
        #[arg(long)]
        label: Option<String>,
        #[arg(long)]
        arrow: Option<String>,
        #[arg(long)]
        color: Option<String>,
    },
    List {
        project: String,
    },
    Set {
        id: String,
        #[arg(long)]
        label: Option<String>,
        #[arg(long)]
        arrow: Option<String>,
        #[arg(long)]
        color: Option<String>,
    },
    Delete {
        id: String,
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
    Add {
        content: String,
    },
    List,
    Set {
        id: String,
        content: String,
    },
    Delete {
        id: String,
    },
    /// 设便签颜色（yellow/orange/pink/purple/blue/green/gray；传空清掉）
    Color {
        id: String,
        color: String,
    },
    /// 置顶 / 取消置顶
    Pin {
        id: String,
        #[arg(long)]
        off: bool,
    },
    /// 转成待办（第一行作标题，其余作备注）
    Totodo {
        id: String,
    },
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
    /// M3.4: 按 anchor 查清单
    ByAnchor {
        anchor: String,
    },
    /// M3.4: 改名
    Rename {
        id: String,
        name: String,
    },
    /// M3.4: 删清单（连同条目）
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
    /// M3.4: 改条目 path / name
    Set {
        id: String,
        #[arg(long)]
        path: Option<String>,
        #[arg(long)]
        name: Option<String>,
    },
    /// M3.4: 条目数
    Count {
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
    if let Err(e) = run(&conn, &cli.db, cli.cmd) {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn run(conn: &Connection, db_path: &std::path::Path, cmd: Cmd) -> anxu_core::Result<()> {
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
            NoteCmd::Color { id, color } => println!(
                "{}",
                serde_json::to_string(&anxu_core::quick_notes::set_color(
                    conn,
                    &id,
                    if color.is_empty() { None } else { Some(&color) }
                )?)?
            ),
            NoteCmd::Pin { id, off } => println!(
                "{}",
                serde_json::to_string(&anxu_core::quick_notes::set_pinned(conn, &id, !off)?)?
            ),
            NoteCmd::Totodo { id } => println!(
                "{}",
                serde_json::to_string(&anxu_core::quick_notes::to_todo(conn, &id)?)?
            ),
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
            FilelistCmd::ByAnchor { anchor } => {
                for f in anxu_core::file_lists::list_file_lists_by_anchor(conn, &anchor)? {
                    println!("{}\t{}\t{}", f.id, f.name, f.anchor);
                }
            }
            FilelistCmd::Rename { id, name } => println!(
                "{}",
                serde_json::to_string(&anxu_core::file_lists::rename_file_list(conn, &id, &name)?)?
            ),
            FilelistCmd::Delete { id } => {
                anxu_core::file_lists::delete_file_list_cascade(conn, &id)?;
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
                FilelistItemCmd::Set { id, path, name } => println!(
                    "{}",
                    serde_json::to_string(&anxu_core::file_lists::set_file_list_item_fields(
                        conn,
                        &id,
                        path.as_deref(),
                        name.as_deref()
                    )?)?
                ),
                FilelistItemCmd::Count { list } => {
                    println!(
                        "{}",
                        anxu_core::file_lists::count_file_list_items(conn, &list)?
                    );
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
        Cmd::Canvas { cmd } => match cmd {
            CanvasCmd::Color {
                project,
                node_key,
                color,
            } => println!(
                "{}",
                serde_json::to_string(&anxu_core::canvas::set_color(
                    conn, &project, &node_key, &color
                )?)?
            ),
            CanvasCmd::Colors { project } => {
                for c in anxu_core::canvas::list_colors(conn, &project)? {
                    println!("{}\t{}\t{}", c.id, c.node_key, c.color);
                }
            }
            CanvasCmd::Note {
                project,
                node_key,
                text,
                mentions,
            } => println!(
                "{}",
                serde_json::to_string(&anxu_core::canvas::set_note(
                    conn,
                    &project,
                    &node_key,
                    &text,
                    mentions.as_deref()
                )?)?
            ),
            CanvasCmd::Notes { project } => {
                for n in anxu_core::canvas::list_notes(conn, &project)? {
                    println!("{}\t{}\t{}", n.id, n.node_key, n.note);
                }
            }
            CanvasCmd::Card { cmd } => match cmd {
                CanvasCardCmd::Add { project, content } => println!(
                    "{}",
                    serde_json::to_string(&anxu_core::canvas::add_card(conn, &project, &content)?)?
                ),
                CanvasCardCmd::List { project } => {
                    for c in anxu_core::canvas::list_cards(conn, &project)? {
                        println!("{}\t{}\t{}", c.id, c.kind.unwrap_or_default(), c.content);
                    }
                }
                CanvasCardCmd::Set {
                    id,
                    content,
                    color,
                    anchor,
                    dx,
                    dy,
                    width,
                    collapsed,
                    kind,
                    ref_id,
                    doc_id,
                    todo_id,
                } => println!(
                    "{}",
                    serde_json::to_string(&anxu_core::canvas::set_card_fields(
                        conn,
                        &id,
                        &anxu_core::canvas::CardPatch {
                            content,
                            color,
                            anchor,
                            dx,
                            dy,
                            width,
                            collapsed,
                            kind,
                            ref_id,
                            doc_id,
                            todo_id,
                            mentions: None,
                        }
                    )?)?
                ),
                CanvasCardCmd::Delete { id } => {
                    anxu_core::canvas::delete_card(conn, &id)?;
                    println!("deleted {id}");
                }
            },
            CanvasCmd::Line { cmd } => match cmd {
                CanvasLineCmd::Add {
                    project,
                    source,
                    target,
                    label,
                    arrow,
                    color,
                } => {
                    let l = anxu_core::canvas::add_line(
                        conn,
                        &project,
                        &source,
                        &target,
                        label.as_deref(),
                        arrow.as_deref(),
                    )?;
                    let l = if color.is_some() {
                        anxu_core::canvas::set_line_fields(
                            conn,
                            &l.id,
                            None,
                            None,
                            color.as_deref(),
                        )?
                    } else {
                        l
                    };
                    println!("{}", serde_json::to_string(&l)?);
                }
                CanvasLineCmd::List { project } => {
                    for l in anxu_core::canvas::list_lines(conn, &project)? {
                        println!("{}\t{}\t{}\t{}", l.id, l.source, l.target, l.label);
                    }
                }
                CanvasLineCmd::Set {
                    id,
                    label,
                    arrow,
                    color,
                } => println!(
                    "{}",
                    serde_json::to_string(&anxu_core::canvas::set_line_fields(
                        conn,
                        &id,
                        label.as_deref(),
                        arrow.as_deref(),
                        color.as_deref()
                    )?)?
                ),
                CanvasLineCmd::Delete { id } => {
                    anxu_core::canvas::delete_line(conn, &id)?;
                    println!("deleted {id}");
                }
            },
            CanvasCmd::Time {
                project,
                node_key,
                day,
                timeline,
                reason,
                ord,
                pin,
            } => println!(
                "{}",
                serde_json::to_string(&anxu_core::canvas::set_time(
                    conn,
                    &project,
                    &node_key,
                    day.as_deref(),
                    timeline,
                    reason.as_deref(),
                    ord,
                    pin
                )?)?
            ),
            CanvasCmd::Times { project } => {
                for t in anxu_core::canvas::list_times(conn, &project)? {
                    println!(
                        "{}\t{}\t{}\t{}",
                        t.id,
                        t.node_key,
                        t.day.unwrap_or_default(),
                        t.timeline
                    );
                }
            }
        },
        Cmd::Fileref { cmd } => match cmd {
            FilerefCmd::Add {
                project,
                path,
                name,
                is_dir,
                topic,
                anchor,
            } => {
                let n = name.unwrap_or_else(|| {
                    path.rsplit(['/', '\\']).next().unwrap_or(&path).to_string()
                });
                println!(
                    "{}",
                    serde_json::to_string(&anxu_core::file_refs::add_file_ref(
                        conn,
                        &project,
                        &path,
                        &n,
                        is_dir,
                        topic.as_deref(),
                        anchor.as_deref()
                    )?)?
                )
            }
            FilerefCmd::List { project } => {
                for f in anxu_core::file_refs::list_file_refs(conn, &project)? {
                    println!(
                        "{}\t{}\t{}\t{}",
                        f.id,
                        f.name,
                        f.path,
                        if f.is_dir { "dir" } else { "file" }
                    );
                }
            }
            FilerefCmd::InTopic { topic } => {
                for f in anxu_core::file_refs::list_file_refs_in_topic(conn, &topic)? {
                    println!("{}\t{}\t{}", f.id, f.name, f.path);
                }
            }
            FilerefCmd::Set {
                id,
                topic,
                path,
                name,
                note,
                anchor,
                sort_order,
            } => println!(
                "{}",
                serde_json::to_string(&anxu_core::file_refs::set_file_ref_fields(
                    conn,
                    &id,
                    &anxu_core::file_refs::FileRefPatch {
                        topic_id: topic,
                        path,
                        name,
                        note,
                        anchor,
                        sort_order,
                        ..Default::default()
                    }
                )?)?
            ),
            FilerefCmd::Delete { id } => {
                anxu_core::file_refs::delete_file_ref(conn, &id)?;
                println!("deleted {id}");
            }
        },
        Cmd::Storage { cmd } => match cmd {
            StorageCmd::Add {
                project,
                kind,
                name,
                uri,
                config,
            } => println!(
                "{}",
                serde_json::to_string(&anxu_core::storage_locations::add_storage_location(
                    conn,
                    &project,
                    &kind,
                    &name,
                    &uri,
                    config.as_deref()
                )?)?
            ),
            StorageCmd::List { project } => {
                for s in anxu_core::storage_locations::list_storage_locations(conn, &project)? {
                    println!("{}\t{}\t{}\t{}\t{}", s.id, s.kind, s.name, s.uri, s.id);
                }
            }
            StorageCmd::Set {
                id,
                name,
                uri,
                config,
            } => println!(
                "{}",
                serde_json::to_string(&anxu_core::storage_locations::set_storage_location_fields(
                    conn,
                    &id,
                    name.as_deref(),
                    uri.as_deref(),
                    config.as_deref()
                )?)?
            ),
            StorageCmd::Delete { id } => {
                anxu_core::storage_locations::delete_storage_location(conn, &id)?;
                println!("deleted {id}");
            }
        },
        Cmd::Desk { cmd } => match cmd {
            DeskCmd::Add {
                path,
                name,
                size,
                is_dir,
                source,
                source_label,
                linked,
            } => {
                let n = name.unwrap_or_else(|| {
                    path.rsplit(['/', '\\']).next().unwrap_or(&path).to_string()
                });
                println!(
                    "{}",
                    serde_json::to_string(&anxu_core::desk::add_desk_item(
                        conn,
                        &path,
                        &n,
                        size,
                        is_dir,
                        &source,
                        source_label.as_deref(),
                        linked
                    )?)?
                )
            }
            DeskCmd::List { status } => {
                for d in anxu_core::desk::list_desk_items(conn, status.as_deref())? {
                    println!("{}\t{}\t{}\t{}", d.id, d.status, d.name, d.path);
                }
            }
            DeskCmd::Summary => {
                for (to, count, bytes) in anxu_core::desk::desk_summary(conn)? {
                    println!("{}\t{}\t{}", to, count, bytes);
                }
                println!("pending\t{}", anxu_core::desk::desk_pending_count(conn)?);
            }
            DeskCmd::Place {
                id,
                to,
                project,
                ref_project,
            } => println!(
                "{}",
                serde_json::to_string(&anxu_core::desk::place_desk_item(
                    conn,
                    &id,
                    &to,
                    project.as_deref(),
                    ref_project.as_deref()
                )?)?
            ),
            DeskCmd::Archive { id } => println!(
                "{}",
                serde_json::to_string(&anxu_core::desk::archive_desk_item(conn, &id)?)?
            ),
            DeskCmd::Status { id, status } => println!(
                "{}",
                serde_json::to_string(&anxu_core::desk::set_desk_status(conn, &id, &status)?)?
            ),
            DeskCmd::Note { id, note } => println!(
                "{}",
                serde_json::to_string(&anxu_core::desk::set_desk_note(conn, &id, &note)?)?
            ),
            DeskCmd::Delete { id } => {
                anxu_core::desk::delete_desk_item(conn, &id)?;
                println!("deleted {id}");
            }
        },
        Cmd::Attach { cmd } => match cmd {
            AttachCmd::Import { file, dir } => {
                let name = anxu_core::attachments::import_file(
                    std::path::Path::new(&dir),
                    std::path::Path::new(&file),
                )?;
                println!("{name}");
            }
            AttachCmd::Save { text, ext, dir } => {
                let name = anxu_core::attachments::save_bytes(
                    std::path::Path::new(&dir),
                    text.as_bytes(),
                    Some(&ext),
                )?;
                println!("{name}");
            }
            AttachCmd::Prune { dir, keep } => {
                let removed =
                    anxu_core::attachments::prune_attachments(std::path::Path::new(&dir), &keep)?;
                for r in removed {
                    println!("removed {r}");
                }
            }
            AttachCmd::Thumb { file, dir } => {
                let p = anxu_core::attachments::image_thumbnail(
                    std::path::Path::new(&file),
                    std::path::Path::new(&dir),
                )?;
                println!("{}", p.display());
            }
        },
        Cmd::Settings { cmd } => match cmd {
            SettingsCmd::List => {
                for (k, v) in anxu_core::settings::list_settings(conn)? {
                    println!("{k}\t{v}");
                }
            }
            SettingsCmd::Get { key } => match anxu_core::settings::get_setting(conn, &key)? {
                Some(v) => println!("{v}"),
                None => println!("(未设置)"),
            },
            SettingsCmd::Set { key, value } => {
                anxu_core::settings::set_setting(conn, &key, &value)?;
                println!("{key} = {value}");
            }
            SettingsCmd::Theme => println!("{}", anxu_core::settings::theme(conn)?),
            SettingsCmd::SetTheme { value } => {
                println!("{}", anxu_core::settings::set_theme(conn, &value)?)
            }
            SettingsCmd::Limits => {
                for (name, used, limit) in anxu_core::settings::limit_usage(conn)? {
                    println!("{name}\t{used}/{limit}");
                }
            }
            SettingsCmd::Backup { path } => {
                anxu_core::settings::backup_to(conn, std::path::Path::new(&path))?;
                println!("backup -> {path}");
            }
        },
        Cmd::Mcp { cmd } => match cmd {
            McpCmd::Status => {
                let mode = anxu_core::mcp::mode(conn)?;
                let port = anxu_core::mcp::port(conn)?;
                let token = anxu_core::mcp::token(conn)?;
                println!("mode	{mode}");
                println!("port	{port}");
                println!("token	{token}");
                println!("url	http://127.0.0.1:{port}/mcp");
            }
            McpCmd::Mode { value } => println!("{}", anxu_core::mcp::set_mode(conn, &value)?),
            McpCmd::Port { value } => println!("{}", anxu_core::mcp::set_port(conn, value)?),
            McpCmd::Token => println!("{}", anxu_core::mcp::token(conn)?),
            McpCmd::Rotate => println!("{}", anxu_core::mcp::rotate_token(conn)?),
            McpCmd::Config => {
                let port = anxu_core::mcp::port(conn)?;
                let token = anxu_core::mcp::token(conn)?;
                let mut url = "http://127.0.0.1:".to_string();
                url.push_str(&port.to_string());
                url.push_str("/mcp");
                let auth = "Bearer ".to_string() + &token;
                let mut h = serde_json::Map::new();
                h.insert("Authorization".to_string(), serde_json::Value::String(auth));
                let mut anxu = serde_json::Map::new();
                anxu.insert("url".to_string(), serde_json::Value::String(url));
                anxu.insert("headers".to_string(), serde_json::Value::Object(h));
                let mut servers = serde_json::Map::new();
                servers.insert("anxu".to_string(), serde_json::Value::Object(anxu));
                let mut root = serde_json::Map::new();
                root.insert("mcpServers".to_string(), serde_json::Value::Object(servers));
                println!("{}", serde_json::Value::Object(root));
            }
            McpCmd::Serve => {
                let port = anxu_core::mcp::port(conn)?;
                anxu_core::mcp::serve_blocking(db_path, port)
                    .map_err(|e| anxu_core::AnxuError::Invalid(format!("mcp serve: {e}")))?;
            }
        },
    }
    Ok(())
}
