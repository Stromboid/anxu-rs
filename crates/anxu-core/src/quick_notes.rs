//! M1: 快速笔记 quick_notes。
use crate::db::{new_id, now};
use crate::error::{AnxuError, Result};
use crate::models::QuickNote;
use rusqlite::{params, Connection};

fn row_to_qn(r: &rusqlite::Row) -> rusqlite::Result<QuickNote> {
    Ok(QuickNote {
        id: r.get(0)?,
        content: r.get(1)?,
        color: r.get(2)?,
        pinned_at: r.get(3)?,
        created_at: r.get(4)?,
        updated_at: r.get(5)?,
    })
}
const COLS: &str = "id, content, color, pinned_at, created_at, updated_at";

pub fn add(conn: &Connection, content: &str) -> Result<QuickNote> {
    let id = new_id();
    let t = now();
    conn.execute(
        "INSERT INTO quick_notes (id,content,created_at,updated_at) VALUES (?1,?2,?3,?3)",
        params![id, content, t],
    )?;
    get(conn, &id)
}

pub fn get(conn: &Connection, id: &str) -> Result<QuickNote> {
    let mut st = conn.prepare(&format!(
        "SELECT {COLS} FROM quick_notes WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_qn)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("quick_note {id}"))),
    }
}

pub fn list(conn: &Connection) -> Result<Vec<QuickNote>> {
    let mut st = conn.prepare(&format!("SELECT {COLS} FROM quick_notes WHERE deleted_at IS NULL ORDER BY pinned_at IS NULL, pinned_at DESC, created_at DESC"))?;
    let rows = st.query_map([], row_to_qn)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub fn set_content(conn: &Connection, id: &str, content: &str) -> Result<QuickNote> {
    conn.execute(
        "UPDATE quick_notes SET content=?2, updated_at=?3 WHERE id=?1",
        params![id, content, now()],
    )?;
    get(conn, id)
}

pub fn delete(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE quick_notes SET deleted_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    Ok(())
}
