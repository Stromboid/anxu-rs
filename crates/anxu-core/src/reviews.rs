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
        review_date: r.get(5)?,
        location: r.get(6)?,
        opinion: r.get(7)?,
        sort_order: r.get(8)?,
        created_at: r.get(9)?,
        updated_at: r.get(10)?,
    })
}
const COLS: &str = "id, project_id, stage_id, level, status, review_date, location, opinion, sort_order, created_at, updated_at";

pub fn add(conn: &Connection, project_id: &str, level: &str) -> Result<Review> {
    let id = new_id();
    let t = now();
    conn.execute("INSERT INTO project_reviews (id,project_id,level,created_at,updated_at) VALUES (?1,?2,?3,?4,?4)",
        params![id, project_id, level, t])?;
    get(conn, &id)
}

pub fn get(conn: &Connection, id: &str) -> Result<Review> {
    let mut st = conn.prepare(&format!(
        "SELECT {COLS} FROM project_reviews WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_review)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("review {id}"))),
    }
}

pub fn list_for_project(conn: &Connection, project_id: &str) -> Result<Vec<Review>> {
    let mut st = conn.prepare(&format!("SELECT {COLS} FROM project_reviews WHERE deleted_at IS NULL AND project_id=?1 ORDER BY sort_order, created_at"))?;
    let rows = st.query_map([project_id], row_to_review)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

/// 评审字段的可选更新（M0）。`None` = 不改。
#[derive(Debug, Default, Clone)]
pub struct ReviewPatch {
    pub level: Option<String>,
    pub status: Option<String>,
    pub review_date: Option<String>,
    pub location: Option<String>,
    pub opinion: Option<String>,
    pub sort_order: Option<f64>,
}

pub fn set_fields(conn: &Connection, id: &str, patch: &ReviewPatch) -> Result<Review> {
    let _ = get(conn, id)?;
    let mut sets: Vec<&str> = Vec::new();
    if patch.level.is_some() {
        sets.push("level=?");
    }
    if patch.status.is_some() {
        sets.push("status=?");
    }
    if patch.review_date.is_some() {
        sets.push("review_date=?");
    }
    if patch.location.is_some() {
        sets.push("location=?");
    }
    if patch.opinion.is_some() {
        sets.push("opinion=?");
    }
    if patch.sort_order.is_some() {
        sets.push("sort_order=?");
    }
    if sets.is_empty() {
        return get(conn, id);
    }
    let sql = format!(
        "UPDATE project_reviews SET {}, updated_at=? WHERE id=?",
        sets.join(", ")
    );
    let mut vals: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();
    if let Some(v) = &patch.level {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.status {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.review_date {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.location {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.opinion {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = patch.sort_order {
        vals.push(Box::new(v));
    }
    vals.push(Box::new(now()));
    vals.push(Box::new(id.to_string()));
    let refs: Vec<&dyn rusqlite::types::ToSql> = vals.iter().map(|b| b.as_ref()).collect();
    conn.execute(&sql, refs.as_slice())?;
    get(conn, id)
}
