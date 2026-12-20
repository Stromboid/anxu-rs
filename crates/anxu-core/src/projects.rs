use crate::db::{new_id, now};
use crate::error::{AnxuError, Result};
use crate::models::Project;
use rusqlite::{params, Connection};

fn row_to_project(r: &rusqlite::Row) -> rusqlite::Result<Project> {
    Ok(Project {
        id: r.get(0)?,
        code: r.get(1)?,
        name: r.get(2)?,
        client: r.get(3)?,
        stage_id: r.get(4)?,
        owner_id: r.get(5)?,
        deal_status: r.get(6)?,
        progress: r.get(7)?,
        start_date: r.get(8)?,
        due_date: r.get(9)?,
        address: r.get(10)?,
        lng: r.get(11)?,
        lat: r.get(12)?,
        description: r.get(13)?,
        parent_id: r.get(14)?,
        geometry: r.get(15)?,
        pinned_at: r.get(16)?,
        color: r.get(17)?,
        extra: r.get(18)?,
        member_roles: r.get(19)?,
        type_id: r.get(20)?,
        created_at: r.get(21)?,
        updated_at: r.get(22)?,
    })
}

const COLS: &str = "id, code, name, client, stage_id, owner_id, deal_status, progress, start_date, due_date, address, lng, lat, description, parent_id, geometry, pinned_at, color, extra, member_roles, type_id, created_at, updated_at";

pub fn add(
    conn: &Connection,
    name: &str,
    client: Option<&str>,
    stage_id: Option<&str>,
) -> Result<Project> {
    let id = new_id();
    let t = now();
    conn.execute(
        "INSERT INTO projects (id, name, client, stage_id, created_at, updated_at) VALUES (?1,?2,?3,?4,?5,?5)",
        params![id, name, client, stage_id, t],
    )?;
    get(conn, &id)
}

pub fn get(conn: &Connection, id: &str) -> Result<Project> {
    let mut st = conn.prepare(&format!(
        "SELECT {COLS} FROM projects WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_project)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("project {id}"))),
    }
}

pub fn list(conn: &Connection) -> Result<Vec<Project>> {
    let mut st = conn.prepare(&format!(
        "SELECT {COLS} FROM projects WHERE deleted_at IS NULL ORDER BY created_at"
    ))?;
    let rows = st.query_map([], row_to_project)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub fn set_progress(conn: &Connection, id: &str, progress: i64) -> Result<Project> {
    if !(0..=100).contains(&progress) {
        return Err(AnxuError::Invalid("progress must be 0..=100".into()));
    }
    conn.execute(
        "UPDATE projects SET progress=?2, updated_at=?3 WHERE id=?1",
        params![id, progress, now()],
    )?;
    get(conn, id)
}

pub fn set_status(conn: &Connection, id: &str, status: &str) -> Result<Project> {
    let ok = ["negotiating", "won", "lost", "paused"].contains(&status);
    if !ok {
        return Err(AnxuError::Invalid(format!("deal_status: {status}")));
    }
    conn.execute(
        "UPDATE projects SET deal_status=?2, updated_at=?3 WHERE id=?1",
        params![id, status, now()],
    )?;
    get(conn, id)
}

/// 项目字段的可选更新（M0）。`None` = 不改；字符串传 `Some("")` 可清空。
#[derive(Debug, Default, Clone)]
pub struct ProjectPatch {
    pub name: Option<String>,
    pub client: Option<String>,
    pub stage_id: Option<String>,
    pub owner_id: Option<String>,
    pub start_date: Option<String>,
    pub due_date: Option<String>,
    pub address: Option<String>,
    pub description: Option<String>,
    pub lng: Option<f64>,
    pub lat: Option<f64>,
    pub color: Option<String>,
    pub type_id: Option<String>,
}

pub fn set_fields(conn: &Connection, id: &str, patch: &ProjectPatch) -> Result<Project> {
    // 先确认项目存在（否则返回 NotFound，而不是静默 0 行）。
    let _ = get(conn, id)?;
    let mut sets: Vec<&str> = Vec::new();
    if patch.name.is_some() {
        sets.push("name=?");
    }
    if patch.client.is_some() {
        sets.push("client=?");
    }
    if patch.stage_id.is_some() {
        sets.push("stage_id=?");
    }
    if patch.owner_id.is_some() {
        sets.push("owner_id=?");
    }
    if patch.start_date.is_some() {
        sets.push("start_date=?");
    }
    if patch.due_date.is_some() {
        sets.push("due_date=?");
    }
    if patch.address.is_some() {
        sets.push("address=?");
    }
    if patch.description.is_some() {
        sets.push("description=?");
    }
    if patch.lng.is_some() {
        sets.push("lng=?");
    }
    if patch.lat.is_some() {
        sets.push("lat=?");
    }
    if patch.color.is_some() {
        sets.push("color=?");
    }
    if patch.type_id.is_some() {
        sets.push("type_id=?");
    }
    if sets.is_empty() {
        return get(conn, id);
    }
    let sql = format!(
        "UPDATE projects SET {}, updated_at=? WHERE id=?",
        sets.join(", ")
    );
    let mut vals: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();
    if let Some(v) = &patch.name {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.client {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.stage_id {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.owner_id {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.start_date {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.due_date {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.address {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.description {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = patch.lng {
        vals.push(Box::new(v));
    }
    if let Some(v) = patch.lat {
        vals.push(Box::new(v));
    }
    if let Some(v) = &patch.color {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.type_id {
        vals.push(Box::new(v.clone()));
    }
    vals.push(Box::new(now()));
    vals.push(Box::new(id.to_string()));
    let refs: Vec<&dyn rusqlite::types::ToSql> = vals.iter().map(|b| b.as_ref()).collect();
    conn.execute(&sql, refs.as_slice())?;
    get(conn, id)
}

pub fn soft_delete(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE projects SET deleted_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    Ok(())
}
