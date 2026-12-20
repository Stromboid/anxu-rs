use crate::db::{new_id, now};
use crate::error::{AnxuError, Result};
use crate::models::{Person, ProjectMember};
use rusqlite::{params, Connection};

fn row_to_person(r: &rusqlite::Row) -> rusqlite::Result<Person> {
    Ok(Person {
        id: r.get(0)?,
        name: r.get(1)?,
        phone: r.get(2)?,
        email: r.get(3)?,
        note: r.get(4)?,
        extra: r.get(5)?,
        created_at: r.get(6)?,
        updated_at: r.get(7)?,
    })
}
const COLS: &str = "id, name, phone, email, note, extra, created_at, updated_at";

pub fn add(
    conn: &Connection,
    name: &str,
    phone: Option<&str>,
    email: Option<&str>,
) -> Result<Person> {
    let id = new_id();
    let t = now();
    conn.execute(
        "INSERT INTO people (id,name,phone,email,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?5)",
        params![id, name, phone, email, t],
    )?;
    get(conn, &id)
}

pub fn get(conn: &Connection, id: &str) -> Result<Person> {
    let mut st = conn.prepare(&format!(
        "SELECT {COLS} FROM people WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_person)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("person {id}"))),
    }
}

pub fn list(conn: &Connection) -> Result<Vec<Person>> {
    let mut st = conn.prepare(&format!(
        "SELECT {COLS} FROM people WHERE deleted_at IS NULL ORDER BY name"
    ))?;
    let rows = st.query_map([], row_to_person)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub fn set_fields(
    conn: &Connection,
    id: &str,
    name: Option<&str>,
    phone: Option<&str>,
    email: Option<&str>,
    note: Option<&str>,
    extra: Option<&str>,
) -> Result<Person> {
    let _ = get(conn, id)?;
    conn.execute(
        "UPDATE people SET name=COALESCE(?2,name), phone=COALESCE(?3,phone), email=COALESCE(?4,email), note=COALESCE(?5,note), extra=COALESCE(?6,extra), updated_at=?7 WHERE id=?1",
        params![id, name, phone, email, note, extra, now()],
    )?;
    get(conn, id)
}

pub fn soft_delete(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE people SET deleted_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    Ok(())
}

// ---- project_members ----

fn row_to_member(r: &rusqlite::Row) -> rusqlite::Result<ProjectMember> {
    Ok(ProjectMember {
        project_id: r.get(0)?,
        person_id: r.get(1)?,
        role: r.get(2)?,
        created_at: r.get(3)?,
    })
}

/// 加项目成员（同一 (project, person) 重复时更新 role）。
pub fn add_member(
    conn: &Connection,
    project_id: &str,
    person_id: &str,
    role: Option<&str>,
) -> Result<ProjectMember> {
    let t = now();
    conn.execute("INSERT INTO project_members (project_id,person_id,role,created_at) VALUES (?1,?2,?3,?4) ON CONFLICT(project_id,person_id) DO UPDATE SET role=excluded.role",
        params![project_id, person_id, role, t])?;
    get_member(conn, project_id, person_id)
}

pub fn get_member(conn: &Connection, project_id: &str, person_id: &str) -> Result<ProjectMember> {
    let mut st = conn.prepare("SELECT project_id, person_id, role, created_at FROM project_members WHERE project_id=?1 AND person_id=?2")?;
    let mut rows = st.query_map(params![project_id, person_id], row_to_member)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!(
            "project_member {project_id}/{person_id}"
        ))),
    }
}

pub fn list_members(conn: &Connection, project_id: &str) -> Result<Vec<ProjectMember>> {
    let mut st = conn.prepare("SELECT project_id, person_id, role, created_at FROM project_members WHERE project_id=?1 ORDER BY created_at")?;
    let rows = st.query_map([project_id], row_to_member)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub fn remove_member(conn: &Connection, project_id: &str, person_id: &str) -> Result<()> {
    conn.execute(
        "DELETE FROM project_members WHERE project_id=?1 AND person_id=?2",
        params![project_id, person_id],
    )?;
    Ok(())
}
