//! M1: 资料类型 library_types。
use crate::db::{new_id, now};
use crate::error::{AnxuError, Result};
use crate::models::LibraryType;
use rusqlite::{params, Connection};

fn row_to_lt(r: &rusqlite::Row) -> rusqlite::Result<LibraryType> {
    Ok(LibraryType {
        id: r.get(0)?,
        name: r.get(1)?,
        features: r.get(2)?,
        fields: r.get(3)?,
        categories: r.get(4)?,
        sort_order: r.get(5)?,
        created_at: r.get(6)?,
        updated_at: r.get(7)?,
    })
}
const COLS: &str = "id, name, features, fields, categories, sort_order, created_at, updated_at";

pub fn add(conn: &Connection, name: &str) -> Result<LibraryType> {
    let id = new_id();
    let t = now();
    conn.execute(
        "INSERT INTO library_types (id,name,created_at,updated_at) VALUES (?1,?2,?3,?3)",
        params![id, name, t],
    )?;
    get(conn, &id)
}

pub fn get(conn: &Connection, id: &str) -> Result<LibraryType> {
    let mut st = conn.prepare(&format!(
        "SELECT {COLS} FROM library_types WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_lt)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("library_type {id}"))),
    }
}

pub fn list(conn: &Connection) -> Result<Vec<LibraryType>> {
    let mut st = conn.prepare(&format!(
        "SELECT {COLS} FROM library_types WHERE deleted_at IS NULL ORDER BY sort_order, name"
    ))?;
    let rows = st.query_map([], row_to_lt)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub fn set_json_fields(
    conn: &Connection,
    id: &str,
    features: Option<&str>,
    fields: Option<&str>,
    categories: Option<&str>,
) -> Result<LibraryType> {
    let _ = get(conn, id)?;
    conn.execute(
        "UPDATE library_types SET features=COALESCE(?2,features), fields=COALESCE(?3,fields), categories=COALESCE(?4,categories), updated_at=?5 WHERE id=?1",
        params![id, features, fields, categories, now()],
    )?;
    get(conn, id)
}

pub fn delete(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE library_types SET deleted_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    Ok(())
}
