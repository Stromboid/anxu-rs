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
