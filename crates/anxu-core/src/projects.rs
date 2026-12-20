use crate::db::{new_id, now};
use crate::error::{AnxuError, Result};
use crate::models::Project;
use rusqlite::{params, Connection};

fn row_to_project(r: &rusqlite::Row) -> rusqlite::Result<Project> {
    Ok(Project {
        id: r.get(0)?,
        code: r.get(1)?,
        name: r.get(2)?,
        client: r.get(3)?,
        stage_id: r.get(4)?,
        deal_status: r.get(5)?,
        progress: r.get(6)?,
        start_date: r.get(7)?,
        due_date: r.get(8)?,
        address: r.get(9)?,
        description: r.get(10)?,
        parent_id: r.get(11)?,
        created_at: r.get(12)?,
        updated_at: r.get(13)?,
    })
}

const COLS: &str = "id, code, name, client, stage_id, deal_status, progress, start_date, due_date, address, description, parent_id, created_at, updated_at";

pub fn add(
    conn: &Connection,
    name: &str,
    client: Option<&str>,
    stage_id: Option<&str>,
) -> Result<Project> {
    let id = new_id();
    let t = now();
    conn.execute(
        "INSERT INTO projects (id, name, client, stage_id, created_at, updated_at) VALUES (?1,?2,?3,?4,?5,?5)",
        params![id, name, client, stage_id, t],
    )?;
    get(conn, &id)
}

pub fn get(conn: &Connection, id: &str) -> Result<Project> {
    let mut st = conn.prepare(&format!(
        "SELECT {COLS} FROM projects WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_project)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("project {id}"))),
    }
}

pub fn list(conn: &Connection) -> Result<Vec<Project>> {
    let mut st = conn.prepare(&format!(
        "SELECT {COLS} FROM projects WHERE deleted_at IS NULL ORDER BY created_at"
    ))?;
    let rows = st.query_map([], row_to_project)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub fn set_progress(conn: &Connection, id: &str, progress: i64) -> Result<Project> {
    if !(0..=100).contains(&progress) {
        return Err(AnxuError::Invalid("progress must be 0..=100".into()));
    }
    conn.execute(
        "UPDATE projects SET progress=?2, updated_at=?3 WHERE id=?1",
        params![id, progress, now()],
    )?;
    get(conn, id)
}

pub fn set_status(conn: &Connection, id: &str, status: &str) -> Result<Project> {
    let ok = ["negotiating", "won", "lost", "paused"].contains(&status);
    if !ok {
        return Err(AnxuError::Invalid(format!("deal_status: {status}")));
    }
    conn.execute(
        "UPDATE projects SET deal_status=?2, updated_at=?3 WHERE id=?1",
        params![id, status, now()],
    )?;
    get(conn, id)
}

pub fn soft_delete(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE projects SET deleted_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    Ok(())
}
