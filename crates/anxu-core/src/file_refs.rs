//! M3.2: 文件引用 file_refs —— 项目里引用到的文件/文件夹（带「身份」字段，文件被挪走可找回）。
use crate::db::{new_id, now};
use crate::error::{AnxuError, Result};
use crate::models::FileRef;
use rusqlite::{params, Connection};

const COLS: &str = "id, project_id, topic_id, path, name, is_dir, size, modified, file_id, fingerprint, note, sort_order, anchor, created_at, updated_at";

fn row_to(r: &rusqlite::Row) -> rusqlite::Result<FileRef> {
    Ok(FileRef {
        id: r.get(0)?,
        project_id: r.get(1)?,
        topic_id: r.get(2)?,
        path: r.get(3)?,
        name: r.get(4)?,
        is_dir: r.get::<_, i64>(5)? != 0,
        size: r.get(6)?,
        modified: r.get(7)?,
        file_id: r.get(8)?,
        fingerprint: r.get(9)?,
        note: r.get(10)?,
        sort_order: r.get(11)?,
        anchor: r.get(12)?,
        created_at: r.get(13)?,
        updated_at: r.get(14)?,
    })
}

/// 新建文件引用。anchor 可为 NULL（= 未分类 / 收集箱）。
pub fn add_file_ref(
    conn: &Connection,
    project_id: &str,
    path: &str,
    name: &str,
    is_dir: bool,
    topic_id: Option<&str>,
    anchor: Option<&str>,
) -> Result<FileRef> {
    let id = new_id();
    let t = now();
    conn.execute(
        "INSERT INTO file_refs (id, project_id, topic_id, path, name, is_dir, created_at, updated_at, anchor) VALUES (?1,?2,?3,?4,?5,?6,?7,?7,?8)",
        params![id, project_id, topic_id, path, name, if is_dir { 1i64 } else { 0i64 }, t, anchor],
    )?;
    get_file_ref(conn, &id)
}

pub fn get_file_ref(conn: &Connection, id: &str) -> Result<FileRef> {
    let mut st = conn.prepare(&format!(
        "SELECT {COLS} FROM file_refs WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("file_ref {id}"))),
    }
}

/// 按项目列文件引用（可按 topic_id 过滤；topic_id=None 时返回全部）。
pub fn list_file_refs(conn: &Connection, project_id: &str) -> Result<Vec<FileRef>> {
    let mut st = conn.prepare(&format!(
        "SELECT {COLS} FROM file_refs WHERE project_id=?1 AND deleted_at IS NULL ORDER BY sort_order, created_at"
    ))?;
    let rows = st.query_map([project_id], row_to)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub fn list_file_refs_in_topic(conn: &Connection, topic_id: &str) -> Result<Vec<FileRef>> {
    let mut st = conn.prepare(&format!(
        "SELECT {COLS} FROM file_refs WHERE topic_id=?1 AND deleted_at IS NULL ORDER BY sort_order, created_at"
    ))?;
    let rows = st.query_map([topic_id], row_to)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

#[derive(Debug, Default, Clone)]
pub struct FileRefPatch {
    pub topic_id: Option<String>,
    pub path: Option<String>,
    pub name: Option<String>,
    pub note: Option<String>,
    pub anchor: Option<String>,
    pub sort_order: Option<f64>,
    pub size: Option<i64>,
    pub modified: Option<i64>,
    pub file_id: Option<String>,
    pub fingerprint: Option<String>,
}

pub fn set_file_ref_fields(conn: &Connection, id: &str, p: &FileRefPatch) -> Result<FileRef> {
    let cur = get_file_ref(conn, id)?;
    let t = now();
    conn.execute(
        "UPDATE file_refs SET topic_id=?1, path=?2, name=?3, note=?4, anchor=?5, sort_order=?6, size=?7, modified=?8, file_id=?9, fingerprint=?10, updated_at=?11 WHERE id=?12",
        params![
            p.topic_id.clone().or(cur.topic_id.clone()),
            p.path.clone().unwrap_or(cur.path.clone()),
            p.name.clone().unwrap_or(cur.name.clone()),
            p.note.clone().or(cur.note.clone()),
            p.anchor.clone().or(cur.anchor.clone()),
            p.sort_order.unwrap_or(cur.sort_order),
            p.size.unwrap_or(cur.size),
            p.modified.or(cur.modified),
            p.file_id.clone().or(cur.file_id.clone()),
            p.fingerprint.clone().or(cur.fingerprint.clone()),
            t,
            id
        ],
    )?;
    get_file_ref(conn, id)
}

pub fn delete_file_ref(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE file_refs SET deleted_at=?2, updated_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    Ok(())
}
