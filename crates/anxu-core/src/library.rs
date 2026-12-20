use crate::db::{new_id, now};
use crate::error::{AnxuError, Result};
use crate::models::LibraryItem;
use rusqlite::{params, Connection};

fn row_to_item(r: &rusqlite::Row) -> rusqlite::Result<LibraryItem> {
    Ok(LibraryItem {
        id: r.get(0)?,
        code: r.get(1)?,
        title: r.get(2)?,
        category: r.get(3)?,
        status: r.get(4)?,
        replaced_by: r.get(5)?,
        issuer: r.get(6)?,
        effective_date: r.get(7)?,
        region: r.get(8)?,
        tags: r.get(9)?,
        note: r.get(10)?,
    })
}
const COLS: &str =
    "id, code, title, category, status, replaced_by, issuer, effective_date, region, tags, note";

pub fn add(
    conn: &Connection,
    title: &str,
    code: Option<&str>,
    category: &str,
) -> Result<LibraryItem> {
    let id = new_id();
    let t = now();
    conn.execute("INSERT INTO library_items (id,code,title,category,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?5)",
        params![id, code, title, category, t])?;
    get(conn, &id)
}

pub fn get(conn: &Connection, id: &str) -> Result<LibraryItem> {
    let mut st = conn.prepare(&format!(
        "SELECT {COLS} FROM library_items WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_item)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("library item {id}"))),
    }
}

pub fn list(conn: &Connection) -> Result<Vec<LibraryItem>> {
    let mut st = conn.prepare(&format!(
        "SELECT {COLS} FROM library_items WHERE deleted_at IS NULL ORDER BY category, code"
    ))?;
    let rows = st.query_map([], row_to_item)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub fn search(conn: &Connection, q: &str) -> Result<Vec<LibraryItem>> {
    let pat = format!("%{q}%");
    let mut st = conn.prepare(&format!("SELECT {COLS} FROM library_items WHERE deleted_at IS NULL AND (title LIKE ?1 OR code LIKE ?1) ORDER BY code"))?;
    let rows = st.query_map([pat], row_to_item)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}
