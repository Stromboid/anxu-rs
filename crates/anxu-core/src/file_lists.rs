//! M1: 文件清单 file_lists 与 文件清单条目 file_list_items。
use crate::db::{new_id, now};
use crate::error::{AnxuError, Result};
use crate::models::{FileList, FileListItem};
use rusqlite::{params, Connection};

fn row_to_fl(r: &rusqlite::Row) -> rusqlite::Result<FileList> {
    Ok(FileList {
        id: r.get(0)?,
        project_id: r.get(1)?,
        anchor: r.get(2)?,
        name: r.get(3)?,
        created_at: r.get(4)?,
        updated_at: r.get(5)?,
    })
}
const FL_COLS: &str = "id, project_id, anchor, name, created_at, updated_at";

pub fn add_file_list(
    conn: &Connection,
    project_id: &str,
    anchor: &str,
    name: &str,
) -> Result<FileList> {
    let id = new_id();
    let t = now();
    conn.execute("INSERT INTO file_lists (id,project_id,anchor,name,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?5)",
        params![id, project_id, anchor, name, t])?;
    get_file_list(conn, &id)
}

pub fn get_file_list(conn: &Connection, id: &str) -> Result<FileList> {
    let mut st = conn.prepare(&format!(
        "SELECT {FL_COLS} FROM file_lists WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_fl)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("file_list {id}"))),
    }
}

pub fn list_file_lists(conn: &Connection, project_id: &str) -> Result<Vec<FileList>> {
    let mut st = conn.prepare(&format!("SELECT {FL_COLS} FROM file_lists WHERE project_id=?1 AND deleted_at IS NULL ORDER BY created_at"))?;
    let rows = st.query_map([project_id], row_to_fl)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub fn delete_file_list(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE file_lists SET deleted_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    Ok(())
}

// ---- file_list_items ----

fn row_to_fli(r: &rusqlite::Row) -> rusqlite::Result<FileListItem> {
    Ok(FileListItem {
        id: r.get(0)?,
        project_id: r.get(1)?,
        list_id: r.get(2)?,
        path: r.get(3)?,
        name: r.get(4)?,
        created_at: r.get(5)?,
        updated_at: r.get(6)?,
    })
}
const FLI_COLS: &str = "id, project_id, list_id, path, name, created_at, updated_at";

pub fn add_file_list_item(
    conn: &Connection,
    project_id: &str,
    list_id: &str,
    path: &str,
    name: &str,
) -> Result<FileListItem> {
    let id = new_id();
    let t = now();
    conn.execute("INSERT INTO file_list_items (id,project_id,list_id,path,name,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?6,?6)",
        params![id, project_id, list_id, path, name, t])?;
    get_file_list_item(conn, &id)
}

pub fn get_file_list_item(conn: &Connection, id: &str) -> Result<FileListItem> {
    let mut st = conn.prepare(&format!(
        "SELECT {FLI_COLS} FROM file_list_items WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_fli)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("file_list_item {id}"))),
    }
}

pub fn list_file_list_items(conn: &Connection, list_id: &str) -> Result<Vec<FileListItem>> {
    let mut st = conn.prepare(&format!("SELECT {FLI_COLS} FROM file_list_items WHERE list_id=?1 AND deleted_at IS NULL ORDER BY name"))?;
    let rows = st.query_map([list_id], row_to_fli)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub fn delete_file_list_item(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE file_list_items SET deleted_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    Ok(())
}
