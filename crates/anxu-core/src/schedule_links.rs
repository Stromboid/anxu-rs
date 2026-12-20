//! M1: 日程关联 schedule_links。
use crate::db::{new_id, now};
use crate::error::{AnxuError, Result};
use crate::models::ScheduleLink;
use rusqlite::{params, Connection};

fn row_to_sl(r: &rusqlite::Row) -> rusqlite::Result<ScheduleLink> {
    Ok(ScheduleLink {
        id: r.get(0)?,
        from_id: r.get(1)?,
        to_id: r.get(2)?,
        kind: r.get(3)?,
        lag: r.get(4)?,
        created_at: r.get(5)?,
        updated_at: r.get(6)?,
    })
}
const COLS: &str = "id, from_id, to_id, kind, lag, created_at, updated_at";

pub fn add(
    conn: &Connection,
    from_id: &str,
    to_id: &str,
    kind: Option<&str>,
) -> Result<ScheduleLink> {
    let id = new_id();
    let t = now();
    conn.execute("INSERT INTO schedule_links (id,from_id,to_id,kind,created_at,updated_at) VALUES (?1,?2,?3,COALESCE(?4,'fs'),?5,?5)",
        params![id, from_id, to_id, kind, t])?;
    get(conn, &id)
}

pub fn get(conn: &Connection, id: &str) -> Result<ScheduleLink> {
    let mut st = conn.prepare(&format!(
        "SELECT {COLS} FROM schedule_links WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_sl)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("schedule_link {id}"))),
    }
}

pub fn list(conn: &Connection) -> Result<Vec<ScheduleLink>> {
    let mut st = conn.prepare(&format!(
        "SELECT {COLS} FROM schedule_links WHERE deleted_at IS NULL ORDER BY created_at"
    ))?;
    let rows = st.query_map([], row_to_sl)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub fn delete(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE schedule_links SET deleted_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    Ok(())
}
