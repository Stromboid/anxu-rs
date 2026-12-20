use crate::db::{new_id, now};
use crate::error::{AnxuError, Result};
use crate::models::Todo;
use rusqlite::{params, Connection};

fn row_to_todo(r: &rusqlite::Row) -> rusqlite::Result<Todo> {
    Ok(Todo {
        id: r.get(0)?,
        project_id: r.get(1)?,
        title: r.get(2)?,
        note: r.get(3)?,
        done: r.get::<_, i64>(4)? != 0,
        done_at: r.get(5)?,
        due_date: r.get(6)?,
        important: r.get::<_, i64>(7)? != 0,
        priority: r.get(8)?,
        sort_order: r.get(9)?,
        created_at: r.get(10)?,
        updated_at: r.get(11)?,
    })
}

const COLS: &str = "id, project_id, title, note, done, done_at, due_date, important, priority, sort_order, created_at, updated_at";

pub fn add(conn: &Connection, title: &str, project_id: Option<&str>) -> Result<Todo> {
    let id = new_id();
    let t = now();
    conn.execute(
        "INSERT INTO todos (id, project_id, title, created_at, updated_at) VALUES (?1,?2,?3,?4,?4)",
        params![id, project_id, title, t],
    )?;
    get(conn, &id)
}

pub fn get(conn: &Connection, id: &str) -> Result<Todo> {
    let mut st = conn.prepare(&format!(
        "SELECT {COLS} FROM todos WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_todo)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("todo {id}"))),
    }
}

pub fn list(conn: &Connection, project_id: Option<&str>) -> Result<Vec<Todo>> {
    let mut out = Vec::new();
    match project_id {
        Some(p) => {
            let mut st = conn.prepare(&format!("SELECT {COLS} FROM todos WHERE deleted_at IS NULL AND project_id=?1 ORDER BY sort_order"))?;
            let rows = st.query_map([p], row_to_todo)?;
            for r in rows {
                out.push(r?);
            }
        }
        None => {
            let mut st = conn.prepare(&format!(
                "SELECT {COLS} FROM todos WHERE deleted_at IS NULL ORDER BY sort_order"
            ))?;
            let rows = st.query_map([], row_to_todo)?;
            for r in rows {
                out.push(r?);
            }
        }
    }
    Ok(out)
}

pub fn set_done(conn: &Connection, id: &str, done: bool) -> Result<Todo> {
    let t = now();
    if done {
        conn.execute(
            "UPDATE todos SET done=1, done_at=?2, updated_at=?2 WHERE id=?1",
            params![id, t],
        )?;
    } else {
        conn.execute(
            "UPDATE todos SET done=0, done_at=NULL, updated_at=?2 WHERE id=?1",
            params![id, t],
        )?;
    }
    get(conn, id)
}

pub fn pending_count(conn: &Connection) -> Result<i64> {
    Ok(conn.query_row(
        "SELECT COUNT(*) FROM todos WHERE done=0 AND deleted_at IS NULL",
        [],
        |r| r.get(0),
    )?)
}
