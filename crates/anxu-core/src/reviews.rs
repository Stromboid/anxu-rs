use crate::db::{new_id, now};
use crate::error::{AnxuError, Result};
use crate::models::Review;
use rusqlite::{params, Connection};

fn row_to_review(r: &rusqlite::Row) -> rusqlite::Result<Review> {
    Ok(Review {
        id: r.get(0)?,
        project_id: r.get(1)?,
        stage_id: r.get(2)?,
        level: r.get(3)?,
        status: r.get(4)?,
        note: r.get(5)?,
        created_at: r.get(6)?,
        updated_at: r.get(7)?,
    })
}
const COLS: &str = "id, project_id, stage_id, level, status, note, created_at, updated_at";

pub fn add(conn: &Connection, project_id: &str, level: &str) -> Result<Review> {
    let id = new_id();
    let t = now();
    conn.execute("INSERT INTO project_reviews (id,project_id,level,created_at,updated_at) VALUES (?1,?2,?3,?4,?4)",
        params![id, project_id, level, t])?;
    let mut st = conn.prepare(&format!("SELECT {COLS} FROM project_reviews WHERE id=?1"))?;
    let mut rows = st.query_map([&id], row_to_review)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("review {id}"))),
    }
}

pub fn list_for_project(conn: &Connection, project_id: &str) -> Result<Vec<Review>> {
    let mut st = conn.prepare(&format!("SELECT {COLS} FROM project_reviews WHERE deleted_at IS NULL AND project_id=?1 ORDER BY created_at"))?;
    let rows = st.query_map([project_id], row_to_review)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}
