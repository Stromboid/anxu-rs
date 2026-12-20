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
        assignee_id: r.get(7)?,
        important: r.get::<_, i64>(8)? != 0,
        sort_order: r.get(9)?,
        created_at: r.get(10)?,
        updated_at: r.get(11)?,
        start_date: r.get(12)?,
        progress: r.get(13)?,
        stage_id: r.get(14)?,
        assignees: r.get(15)?,
        priority: r.get(16)?,
        remind: r.get(17)?,
        remind_ack: r.get(18)?,
        remind_snooze: r.get(19)?,
        note_doc: r.get(20)?,
        tags: r.get(21)?,
        parent_id: r.get(22)?,
        start_time: r.get(23)?,
        end_time: r.get(24)?,
    })
}

const COLS: &str = "id, project_id, title, note, done, done_at, due_date, assignee_id, important, sort_order, created_at, updated_at, start_date, progress, stage_id, assignees, priority, remind, remind_ack, remind_snooze, note_doc, tags, parent_id, start_time, end_time";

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

/// 待办字段的可选更新（M0）。`None` = 不改；字符串传 `Some("")` 可清空。
#[derive(Debug, Default, Clone)]
pub struct TodoPatch {
    pub title: Option<String>,
    pub note: Option<String>,
    pub due_date: Option<String>,
    pub priority: Option<i64>,
    pub important: Option<bool>,
    pub start_date: Option<String>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub progress: Option<i64>,
    pub stage_id: Option<String>,
    pub assignee_id: Option<String>,
    pub assignees: Option<String>,
    pub tags: Option<String>,
    pub parent_id: Option<String>,
    pub remind: Option<String>,
}

pub fn set_fields(conn: &Connection, id: &str, patch: &TodoPatch) -> Result<Todo> {
    let _ = get(conn, id)?;
    let mut sets: Vec<&str> = Vec::new();
    if patch.title.is_some() {
        sets.push("title=?");
    }
    if patch.note.is_some() {
        sets.push("note=?");
    }
    if patch.due_date.is_some() {
        sets.push("due_date=?");
    }
    if patch.priority.is_some() {
        sets.push("priority=?");
    }
    if patch.important.is_some() {
        sets.push("important=?");
    }
    if patch.start_date.is_some() {
        sets.push("start_date=?");
    }
    if patch.start_time.is_some() {
        sets.push("start_time=?");
    }
    if patch.end_time.is_some() {
        sets.push("end_time=?");
    }
    if patch.progress.is_some() {
        sets.push("progress=?");
    }
    if patch.stage_id.is_some() {
        sets.push("stage_id=?");
    }
    if patch.assignee_id.is_some() {
        sets.push("assignee_id=?");
    }
    if patch.assignees.is_some() {
        sets.push("assignees=?");
    }
    if patch.tags.is_some() {
        sets.push("tags=?");
    }
    if patch.parent_id.is_some() {
        sets.push("parent_id=?");
    }
    if patch.remind.is_some() {
        sets.push("remind=?");
    }
    if sets.is_empty() {
        return get(conn, id);
    }
    let sql = format!(
        "UPDATE todos SET {}, updated_at=? WHERE id=?",
        sets.join(", ")
    );
    let mut vals: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();
    if let Some(v) = &patch.title {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.note {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.due_date {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = patch.priority {
        vals.push(Box::new(v));
    }
    if let Some(v) = patch.important {
        vals.push(Box::new(v));
    }
    if let Some(v) = &patch.start_date {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.start_time {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.end_time {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = patch.progress {
        vals.push(Box::new(v));
    }
    if let Some(v) = &patch.stage_id {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.assignee_id {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.assignees {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.tags {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.parent_id {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.remind {
        vals.push(Box::new(v.clone()));
    }
    vals.push(Box::new(now()));
    vals.push(Box::new(id.to_string()));
    let refs: Vec<&dyn rusqlite::types::ToSql> = vals.iter().map(|b| b.as_ref()).collect();
    conn.execute(&sql, refs.as_slice())?;
    get(conn, id)
}
