//! M1: 版本组 version_groups 的基础 CRUD（此前只有表，没有任何 API）。
use crate::db::{new_id, now};
use crate::error::{AnxuError, Result};
use crate::models::VersionGroup;
use rusqlite::{params, Connection};

fn row_to_vg(r: &rusqlite::Row) -> rusqlite::Result<VersionGroup> {
    Ok(VersionGroup {
        id: r.get(0)?,
        project_id: r.get(1)?,
        name: r.get(2)?,
        created_at: r.get(3)?,
        updated_at: r.get(4)?,
    })
}
const COLS: &str = "id, project_id, name, created_at, updated_at";

pub fn add(conn: &Connection, project_id: &str, name: &str) -> Result<VersionGroup> {
    let id = new_id();
    let t = now();
    conn.execute("INSERT INTO version_groups (id,project_id,name,created_at,updated_at) VALUES (?1,?2,?3,?4,?4)",
        params![id, project_id, name, t])?;
    get(conn, &id)
}

pub fn get(conn: &Connection, id: &str) -> Result<VersionGroup> {
    let mut st = conn.prepare(&format!(
        "SELECT {COLS} FROM version_groups WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_vg)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("version_group {id}"))),
    }
}

pub fn list(conn: &Connection, project_id: &str) -> Result<Vec<VersionGroup>> {
    let mut st = conn.prepare(&format!("SELECT {COLS} FROM version_groups WHERE project_id=?1 AND deleted_at IS NULL ORDER BY created_at"))?;
    let rows = st.query_map([project_id], row_to_vg)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub fn delete(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE version_groups SET deleted_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    Ok(())
}
