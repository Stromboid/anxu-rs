//! M1: 项目↔联系人 (project_contacts) 与 项目↔资料 (project_library)。
use crate::db::{new_id, now};
use crate::error::{AnxuError, Result};
use crate::models::{ProjectContact, ProjectLibrary};
use rusqlite::{params, Connection};

fn row_to_pc(r: &rusqlite::Row) -> rusqlite::Result<ProjectContact> {
    Ok(ProjectContact {
        id: r.get(0)?,
        project_id: r.get(1)?,
        contact_id: r.get(2)?,
        roles: r.get(3)?,
        note: r.get(4)?,
        sort_order: r.get(5)?,
        created_at: r.get(6)?,
        updated_at: r.get(7)?,
    })
}
const PC_COLS: &str = "id, project_id, contact_id, roles, note, sort_order, created_at, updated_at";

pub fn add_project_contact(
    conn: &Connection,
    project_id: &str,
    contact_id: &str,
    roles: Option<&str>,
    note: Option<&str>,
) -> Result<ProjectContact> {
    let id = new_id();
    let t = now();
    conn.execute("INSERT INTO project_contacts (id,project_id,contact_id,roles,note,created_at,updated_at) VALUES (?1,?2,?3,COALESCE(?4,'[]'),?5,?6,?6)",
        params![id, project_id, contact_id, roles, note, t])?;
    get_project_contact(conn, &id)
}

pub fn get_project_contact(conn: &Connection, id: &str) -> Result<ProjectContact> {
    let mut st = conn.prepare(&format!(
        "SELECT {PC_COLS} FROM project_contacts WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_pc)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("project_contact {id}"))),
    }
}

pub fn list_project_contacts(conn: &Connection, project_id: &str) -> Result<Vec<ProjectContact>> {
    let mut st = conn.prepare(&format!("SELECT {PC_COLS} FROM project_contacts WHERE project_id=?1 AND deleted_at IS NULL ORDER BY sort_order, created_at"))?;
    let rows = st.query_map([project_id], row_to_pc)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub fn delete_project_contact(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE project_contacts SET deleted_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    Ok(())
}

// ---- project_library ----

fn row_to_pl(r: &rusqlite::Row) -> rusqlite::Result<ProjectLibrary> {
    Ok(ProjectLibrary {
        id: r.get(0)?,
        project_id: r.get(1)?,
        item_id: r.get(2)?,
        note: r.get(3)?,
        sort_order: r.get(4)?,
        created_at: r.get(5)?,
        updated_at: r.get(6)?,
    })
}
const PL_COLS: &str = "id, project_id, item_id, note, sort_order, created_at, updated_at";

pub fn add_project_library(
    conn: &Connection,
    project_id: &str,
    item_id: &str,
    note: Option<&str>,
) -> Result<ProjectLibrary> {
    let id = new_id();
    let t = now();
    conn.execute("INSERT INTO project_library (id,project_id,item_id,note,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?5)",
        params![id, project_id, item_id, note, t])?;
    get_project_library(conn, &id)
}

pub fn get_project_library(conn: &Connection, id: &str) -> Result<ProjectLibrary> {
    let mut st = conn.prepare(&format!(
        "SELECT {PL_COLS} FROM project_library WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_pl)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("project_library {id}"))),
    }
}

pub fn list_project_library(conn: &Connection, project_id: &str) -> Result<Vec<ProjectLibrary>> {
    let mut st = conn.prepare(&format!("SELECT {PL_COLS} FROM project_library WHERE project_id=?1 AND deleted_at IS NULL ORDER BY sort_order, created_at"))?;
    let rows = st.query_map([project_id], row_to_pl)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub fn delete_project_library(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE project_library SET deleted_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    Ok(())
}
