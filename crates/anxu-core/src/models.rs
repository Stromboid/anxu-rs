//! 领域模型：字段名与案序 2.4.1 的 SQLite 表一一对应（见 docs/SCHEMA.md）。
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stage {
    pub id: String,
    pub name: String,
    pub color: String,
    pub sort_order: i64,
    pub progress: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub code: Option<String>,
    pub name: String,
    pub client: Option<String>,
    pub stage_id: Option<String>,
    pub owner_id: Option<String>,
    /// negotiating / won / lost / paused
    pub deal_status: String,
    pub progress: i64,
    pub start_date: Option<String>,
    pub due_date: Option<String>,
    pub address: Option<String>,
    /// WGS-84
    pub lng: Option<f64>,
    pub lat: Option<f64>,
    pub description: Option<String>,
    pub parent_id: Option<String>,
    pub geometry: Option<String>,
    pub pinned_at: Option<String>,
    pub color: Option<String>,
    pub extra: String,
    pub member_roles: String,
    pub type_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Todo {
    pub id: String,
    pub project_id: Option<String>,
    pub title: String,
    pub note: Option<String>,
    pub done: bool,
    pub done_at: Option<String>,
    pub due_date: Option<String>,
    pub assignee_id: Option<String>,
    pub important: bool,
    pub sort_order: f64,
    pub start_date: Option<String>,
    pub progress: Option<i64>,
    pub stage_id: Option<String>,
    pub assignees: Option<String>,
    pub priority: i64,
    pub remind: Option<String>,
    pub remind_ack: Option<String>,
    pub remind_snooze: Option<String>,
    pub note_doc: Option<String>,
    pub tags: Option<String>,
    pub parent_id: Option<String>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeDoc {
    pub id: String,
    pub parent_id: Option<String>,
    pub title: String,
    pub icon: Option<String>,
    pub content: Option<String>,
    pub content_text: String,
    pub sort_order: f64,
    pub cover: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Organization {
    pub id: String,
    pub name: String,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Contact {
    pub id: String,
    pub name: String,
    pub org_id: Option<String>,
    pub title: Option<String>,
    pub phone: Option<String>,
    pub tel: Option<String>,
    pub email: Option<String>,
    pub wechat: Option<String>,
    pub note: Option<String>,
    pub extra: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LibraryItem {
    pub id: String,
    pub code: Option<String>,
    pub title: String,
    pub category: String,
    /// current / abolished / replaced
    pub status: String,
    pub replaced_by: Option<String>,
    pub issuer: Option<String>,
    pub effective_date: Option<String>,
    pub region: Option<String>,
    pub tags: String,
    pub note: Option<String>,
    pub file_path: Option<String>,
    pub file_name: Option<String>,
    pub file_size: Option<i64>,
    pub fingerprint: Option<String>,
    pub extra: String,
    pub source_path: Option<String>,
    pub extent: Option<String>,
    pub type_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Review {
    pub id: String,
    pub project_id: String,
    pub stage_id: Option<String>,
    pub level: String,
    pub status: String,
    pub review_date: Option<String>,
    pub location: Option<String>,
    pub opinion: Option<String>,
    pub sort_order: f64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionGroup {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Person {
    pub id: String,
    pub name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub note: Option<String>,
    pub extra: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// M2.3：评审参与人 review_participants。contact_id（外部联系人）与 person_id（本单位人员）二选一。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewParticipant {
    pub id: String,
    pub review_id: String,
    pub contact_id: Option<String>,
    pub person_id: Option<String>,
    pub roles: String,
    pub note: Option<String>,
    pub sort_order: f64,
    pub created_at: String,
    pub updated_at: String,
}

/// project_members：项目 ↔ 人员（role 为角色名）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectMember {
    pub project_id: String,
    pub person_id: String,
    pub role: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectContact {
    pub id: String,
    pub project_id: String,
    pub contact_id: String,
    pub roles: String,
    pub note: Option<String>,
    pub sort_order: f64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectLibrary {
    pub id: String,
    pub project_id: String,
    pub item_id: String,
    pub note: Option<String>,
    pub sort_order: f64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionMember {
    pub id: String,
    pub group_id: String,
    pub project_id: String,
    pub path: String,
    pub name: String,
    pub size: i64,
    pub modified: Option<i64>,
    pub file_id: Option<String>,
    pub fingerprint: Option<String>,
    pub status: Option<String>,
    pub note: Option<String>,
    pub seq: Option<f64>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeVersion {
    pub id: String,
    pub doc_id: String,
    pub content: Option<String>,
    pub content_text: String,
    pub name: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LibraryType {
    pub id: String,
    pub name: String,
    pub features: String,
    pub fields: String,
    pub categories: String,
    pub sort_order: f64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Topic {
    pub id: String,
    pub project_id: String,
    pub parent_id: Option<String>,
    pub name: String,
    pub sort_order: f64,
    pub shared: bool,
    pub anchor: Option<String>,
    pub numbered: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebLink {
    pub id: String,
    pub project_id: String,
    pub topic_id: Option<String>,
    pub url: String,
    pub title: String,
    pub sort_order: f64,
    pub anchor: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickNote {
    pub id: String,
    pub content: String,
    pub color: Option<String>,
    pub pinned_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleLink {
    pub id: String,
    pub from_id: String,
    pub to_id: String,
    pub kind: String,
    pub lag: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentMark {
    pub peer: String,
    pub tbl: String,
    pub their_id: String,
    pub mine: String,
    pub their_hash: String,
    pub my_version: String,
    pub at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentReceipt {
    pub id: String,
    pub at: String,
    pub peer: String,
    pub title: String,
    pub snapshot: String,
    pub undone_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Delivery {
    pub id: String,
    pub project_id: String,
    pub title: String,
    pub recipients: String,
    pub method: String,
    pub output: Option<String>,
    pub note: Option<String>,
    pub file_count: i64,
    pub total_size: i64,
    pub sent_at: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeliveryItem {
    pub id: String,
    pub delivery_id: String,
    pub project_id: String,
    pub path: String,
    pub name: String,
    pub sent_name: String,
    pub size: Option<i64>,
    pub modified: Option<i64>,
    pub fingerprint: Option<String>,
    pub version: Option<String>,
    pub sort: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileList {
    pub id: String,
    pub project_id: String,
    pub anchor: String,
    pub name: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileListItem {
    pub id: String,
    pub project_id: String,
    pub list_id: String,
    pub path: String,
    pub name: String,
    pub created_at: String,
    pub updated_at: String,
}

// -------- M3: 画布与文件 --------

/// M3.1: 画布节点颜色 canvas_colors（node_key 为节点 id / 路径）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CanvasColor {
    pub id: String,
    pub project_id: String,
    pub node_key: String,
    pub color: String,
    pub created_at: String,
    pub updated_at: String,
}

/// M3.1: 画布节点备注 canvas_notes。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CanvasNote {
    pub id: String,
    pub project_id: String,
    pub node_key: String,
    pub note: String,
    pub mentions: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// M3.1: 画布卡片 canvas_cards（文字卡片 / 文件卡片 / 待办卡片…）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CanvasCard {
    pub id: String,
    pub project_id: String,
    pub content: String,
    pub color: Option<String>,
    pub anchor: Option<String>,
    pub dx: f64,
    pub dy: f64,
    pub width: Option<f64>,
    pub ref_id: Option<String>,
    pub collapsed: bool,
    pub kind: Option<String>,
    pub doc: Option<String>,
    pub source: Option<String>,
    pub snippet: Option<String>,
    pub start: Option<f64>,
    pub doc_id: Option<String>,
    pub geo: Option<String>,
    pub mentions: Option<String>,
    pub todo_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// M3.1: 画布连线 canvas_lines（source → target 节点）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CanvasLine {
    pub id: String,
    pub project_id: String,
    pub source: String,
    pub target: String,
    pub label: String,
    pub arrow: String,
    pub color: Option<String>,
    pub label_at: Option<f64>,
    pub label_dx: Option<f64>,
    pub label_dy: Option<f64>,
    pub created_at: String,
    pub updated_at: String,
}

/// M3.1: 画布节点的日期 / 时间线 / 排序 / 置顶 canvas_times。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CanvasTime {
    pub id: String,
    pub project_id: String,
    pub node_key: String,
    pub day: Option<String>,
    pub timeline: bool,
    pub reason: Option<String>,
    pub ord: Option<f64>,
    pub pin: Option<f64>,
    pub created_at: String,
    pub updated_at: String,
}

/// M3.2: 文件引用 file_refs（项目里引用到的文件/文件夹）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileRef {
    pub id: String,
    pub project_id: String,
    pub topic_id: Option<String>,
    pub path: String,
    pub name: String,
    pub is_dir: bool,
    pub size: i64,
    pub modified: Option<i64>,
    pub file_id: Option<String>,
    pub fingerprint: Option<String>,
    pub note: Option<String>,
    pub sort_order: f64,
    pub anchor: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// M3.2: 存储位置 storage_locations（local / s3 / webdav）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageLocation {
    pub id: String,
    pub project_id: String,
    pub kind: String,
    pub name: String,
    pub uri: String,
    pub config: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// M3.2: 案头条目 desk_items。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeskItem {
    pub id: String,
    pub path: String,
    pub name: String,
    pub size: Option<i64>,
    pub is_dir: bool,
    pub source: String,
    pub source_label: Option<String>,
    pub linked: bool,
    pub origin: Option<String>,
    pub freed: i64,
    pub status: String,
    pub placed_to: Option<String>,
    pub placed_at: Option<String>,
    pub project_id: Option<String>,
    pub ref_project: Option<String>,
    pub note: Option<String>,
    pub group_id: Option<String>,
    pub received_at: String,
    pub created_at: String,
    pub updated_at: String,
}
