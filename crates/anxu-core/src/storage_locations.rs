//! M3.2: 存储位置 storage_locations —— 项目的文件放在哪（local / s3 / webdav）。
use crate::db::{new_id, now};
use crate::error::{AnxuError, Result};
use crate::models::StorageLocation;
use rusqlite::{params, Connection};

pub const KINDS: &[&str] = &["local", "s3", "webdav"];

const COLS: &str = "id, project_id, kind, name, uri, config, created_at, updated_at";

fn row_to(r: &rusqlite::Row) -> rusqlite::Result<StorageLocation> {
    Ok(StorageLocation {
        id: r.get(0)?,
        project_id: r.get(1)?,
        kind: r.get(2)?,
        name: r.get(3)?,
        uri: r.get(4)?,
        config: r.get(5)?,
        created_at: r.get(6)?,
        updated_at: r.get(7)?,
    })
}

pub fn add_storage_location(
    conn: &Connection,
    project_id: &str,
    kind: &str,
    name: &str,
    uri: &str,
    config: Option<&str>,
) -> Result<StorageLocation> {
    if !KINDS.contains(&kind) {
        return Err(AnxuError::Invalid(format!(
            "kind 只能是 {KINDS:?}，收到 {kind}"
        )));
    }
    let id = new_id();
    let t = now();
    conn.execute(
        "INSERT INTO storage_locations (id, project_id, kind, name, uri, config, created_at, updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?7)",
        params![id, project_id, kind, name, uri, config, t],
    )?;
    get_storage_location(conn, &id)
}

pub fn get_storage_location(conn: &Connection, id: &str) -> Result<StorageLocation> {
    let mut st = conn.prepare(&format!(
        "SELECT {COLS} FROM storage_locations WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("storage_location {id}"))),
    }
}

pub fn list_storage_locations(conn: &Connection, project_id: &str) -> Result<Vec<StorageLocation>> {
    let mut st = conn.prepare(&format!(
        "SELECT {COLS} FROM storage_locations WHERE project_id=?1 AND deleted_at IS NULL ORDER BY created_at"
    ))?;
    let rows = st.query_map([project_id], row_to)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub fn set_storage_location_fields(
    conn: &Connection,
    id: &str,
    name: Option<&str>,
    uri: Option<&str>,
    config: Option<&str>,
) -> Result<StorageLocation> {
    let cur = get_storage_location(conn, id)?;
    conn.execute(
        "UPDATE storage_locations SET name=?1, uri=?2, config=?3, updated_at=?4 WHERE id=?5",
        params![
            name.unwrap_or(&cur.name),
            uri.unwrap_or(&cur.uri),
            config.or(cur.config.as_deref()),
            now(),
            id
        ],
    )?;
    get_storage_location(conn, id)
}

pub fn delete_storage_location(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE storage_locations SET deleted_at=?2, updated_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    Ok(())
}
