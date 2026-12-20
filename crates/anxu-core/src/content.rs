//! M1: 内容标记 content_marks 与 内容回执 content_receipts。
use crate::db::{new_id, now};
use crate::error::{AnxuError, Result};
use crate::models::{ContentMark, ContentReceipt};
use rusqlite::{params, Connection};

fn row_to_mark(r: &rusqlite::Row) -> rusqlite::Result<ContentMark> {
    Ok(ContentMark {
        peer: r.get(0)?,
        tbl: r.get(1)?,
        their_id: r.get(2)?,
        mine: r.get(3)?,
        their_hash: r.get(4)?,
        my_version: r.get(5)?,
        at: r.get(6)?,
    })
}
const MARK_COLS: &str = "peer, tbl, their_id, mine, their_hash, my_version, at";

/// content_marks 的主键是 (peer, tbl, their_id)，重复时覆盖。
#[allow(clippy::too_many_arguments)] // 6 列主数据 + at
pub fn add_content_mark(
    conn: &Connection,
    peer: &str,
    tbl: &str,
    their_id: &str,
    mine: &str,
    their_hash: &str,
    my_version: &str,
    at: &str,
) -> Result<ContentMark> {
    conn.execute(
        "INSERT INTO content_marks (peer,tbl,their_id,mine,their_hash,my_version,at) VALUES (?1,?2,?3,?4,?5,?6,?7) ON CONFLICT(peer,tbl,their_id) DO UPDATE SET mine=excluded.mine, their_hash=excluded.their_hash, my_version=excluded.my_version, at=excluded.at",
        params![peer, tbl, their_id, mine, their_hash, my_version, at],
    )?;
    get_content_mark(conn, peer, tbl, their_id)
}

pub fn get_content_mark(
    conn: &Connection,
    peer: &str,
    tbl: &str,
    their_id: &str,
) -> Result<ContentMark> {
    let mut st = conn.prepare(&format!(
        "SELECT {MARK_COLS} FROM content_marks WHERE peer=?1 AND tbl=?2 AND their_id=?3"
    ))?;
    let mut rows = st.query_map(params![peer, tbl, their_id], row_to_mark)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!(
            "content_mark {peer}/{tbl}/{their_id}"
        ))),
    }
}

pub fn list_content_marks(conn: &Connection) -> Result<Vec<ContentMark>> {
    let mut st = conn.prepare(&format!(
        "SELECT {MARK_COLS} FROM content_marks ORDER BY at DESC"
    ))?;
    let rows = st.query_map([], row_to_mark)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

// ---- content_receipts ----

fn row_to_receipt(r: &rusqlite::Row) -> rusqlite::Result<ContentReceipt> {
    Ok(ContentReceipt {
        id: r.get(0)?,
        at: r.get(1)?,
        peer: r.get(2)?,
        title: r.get(3)?,
        snapshot: r.get(4)?,
        undone_at: r.get(5)?,
    })
}
const RECEIPT_COLS: &str = "id, at, peer, title, snapshot, undone_at";

pub fn add_content_receipt(
    conn: &Connection,
    peer: &str,
    title: &str,
    snapshot: &str,
) -> Result<ContentReceipt> {
    let id = new_id();
    let at = now();
    conn.execute(
        "INSERT INTO content_receipts (id,at,peer,title,snapshot) VALUES (?1,?2,?3,?4,?5)",
        params![id, at, peer, title, snapshot],
    )?;
    get_content_receipt(conn, &id)
}

pub fn get_content_receipt(conn: &Connection, id: &str) -> Result<ContentReceipt> {
    let mut st = conn.prepare(&format!(
        "SELECT {RECEIPT_COLS} FROM content_receipts WHERE id=?1"
    ))?;
    let mut rows = st.query_map([id], row_to_receipt)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("content_receipt {id}"))),
    }
}

pub fn list_content_receipts(conn: &Connection) -> Result<Vec<ContentReceipt>> {
    let mut st = conn.prepare(&format!(
        "SELECT {RECEIPT_COLS} FROM content_receipts ORDER BY at DESC"
    ))?;
    let rows = st.query_map([], row_to_receipt)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub fn undo_content_receipt(conn: &Connection, id: &str) -> Result<ContentReceipt> {
    conn.execute(
        "UPDATE content_receipts SET undone_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    get_content_receipt(conn, id)
}
