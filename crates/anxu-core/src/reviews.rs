use crate::db::{new_id, now};
use crate::error::{AnxuError, Result};
use crate::models::{Review, ReviewParticipant};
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

// -------- M2.3: 评审状态流转 + 评审参与人 --------

/// 评审允许的状态值（原版 project_reviews.status）。
pub const REVIEW_STATUSES: &[&str] = &["pending", "passed", "conditional", "failed"];

/// M2.3：校验并设置评审状态。允许 pending→passed/conditional/failed 以及它们之间互相改（回到 pending）。
pub fn set_status(conn: &Connection, id: &str, status: &str) -> Result<Review> {
    if !REVIEW_STATUSES.contains(&status) {
        return Err(AnxuError::Invalid(format!(
            "status: {status}（可选 {}）",
            REVIEW_STATUSES.join(" / ")
        )));
    }
    let _ = get(conn, id)?;
    conn.execute(
        "UPDATE project_reviews SET status=?2, updated_at=?3 WHERE id=?1",
        params![id, status, now()],
    )?;
    get(conn, id)
}

fn row_to_participant(r: &rusqlite::Row) -> rusqlite::Result<ReviewParticipant> {
    Ok(ReviewParticipant {
        id: r.get(0)?,
        review_id: r.get(1)?,
        contact_id: r.get(2)?,
        person_id: r.get(3)?,
        roles: r.get(4)?,
        note: r.get(5)?,
        sort_order: r.get(6)?,
        created_at: r.get(7)?,
        updated_at: r.get(8)?,
    })
}
const PART_COLS: &str =
    "id, review_id, contact_id, person_id, roles, note, sort_order, created_at, updated_at";

/// M2.3：给评审加一个参与人。`contact_id`（外部）与 `person_id`（内部）二选一。
pub fn add_participant(
    conn: &Connection,
    review_id: &str,
    contact_id: Option<&str>,
    person_id: Option<&str>,
    roles: Option<&str>,
    note: Option<&str>,
) -> Result<ReviewParticipant> {
    let _ = get(conn, review_id)?;
    if contact_id.is_none() && person_id.is_none() {
        return Err(AnxuError::Invalid(
            "contact_id 与 person_id 必须有一个".into(),
        ));
    }
    if contact_id.is_some() && person_id.is_some() {
        return Err(AnxuError::Invalid(
            "contact_id 与 person_id 只能有一个".into(),
        ));
    }
    let id = new_id();
    let t = now();
    conn.execute(
        "INSERT INTO review_participants (id,review_id,contact_id,person_id,roles,note,created_at,updated_at) VALUES (?1,?2,?3,?4,COALESCE(?5,'[]'),?6,?7,?7)",
        params![id, review_id, contact_id, person_id, roles, note, t],
    )?;
    get_participant(conn, &id)
}

pub fn get_participant(conn: &Connection, id: &str) -> Result<ReviewParticipant> {
    let mut st = conn.prepare(&format!(
        "SELECT {PART_COLS} FROM review_participants WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_participant)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("review_participant {id}"))),
    }
}

pub fn list_participants(conn: &Connection, review_id: &str) -> Result<Vec<ReviewParticipant>> {
    let mut st = conn.prepare(&format!(
        "SELECT {PART_COLS} FROM review_participants WHERE review_id=?1 AND deleted_at IS NULL ORDER BY sort_order, created_at"
    ))?;
    let rows = st.query_map([review_id], row_to_participant)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

/// M2.3：改参与人的 roles / note / sort_order（None = 不改）。
pub fn set_participant_fields(
    conn: &Connection,
    id: &str,
    roles: Option<&str>,
    note: Option<&str>,
    sort_order: Option<f64>,
) -> Result<ReviewParticipant> {
    let _ = get_participant(conn, id)?;
    let mut sets: Vec<&str> = Vec::new();
    if roles.is_some() {
        sets.push("roles=?");
    }
    if note.is_some() {
        sets.push("note=?");
    }
    if sort_order.is_some() {
        sets.push("sort_order=?");
    }
    if sets.is_empty() {
        return get_participant(conn, id);
    }
    let sql = format!(
        "UPDATE review_participants SET {}, updated_at=? WHERE id=?",
        sets.join(", ")
    );
    let mut vals: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();
    if let Some(v) = roles {
        vals.push(Box::new(v.to_string()));
    }
    if let Some(v) = note {
        vals.push(Box::new(v.to_string()));
    }
    if let Some(v) = sort_order {
        vals.push(Box::new(v));
    }
    vals.push(Box::new(now()));
    vals.push(Box::new(id.to_string()));
    let refs: Vec<&dyn rusqlite::types::ToSql> = vals.iter().map(|b| b.as_ref()).collect();
    conn.execute(&sql, refs.as_slice())?;
    get_participant(conn, id)
}

pub fn delete_participant(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE review_participants SET deleted_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    Ok(())
}
