use crate::db::{new_id, now};
use crate::error::{AnxuError, Result};
use crate::models::KnowledgeDoc;
use rusqlite::{params, Connection};

fn row_to_doc(r: &rusqlite::Row) -> rusqlite::Result<KnowledgeDoc> {
    Ok(KnowledgeDoc {
        id: r.get(0)?,
        parent_id: r.get(1)?,
        title: r.get(2)?,
        icon: r.get(3)?,
        content: r.get(4)?,
        content_text: r.get(5)?,
        sort_order: r.get(6)?,
        cover: r.get(7)?,
        created_at: r.get(8)?,
        updated_at: r.get(9)?,
    })
}
const COLS: &str =
    "id, parent_id, title, icon, content, content_text, sort_order, cover, created_at, updated_at";

pub fn add(conn: &Connection, title: &str, parent_id: Option<&str>) -> Result<KnowledgeDoc> {
    let id = new_id();
    let t = now();
    conn.execute("INSERT INTO knowledge_docs (id,parent_id,title,created_at,updated_at) VALUES (?1,?2,?3,?4,?4)",
        params![id, parent_id, title, t])?;
    get(conn, &id)
}

pub fn get(conn: &Connection, id: &str) -> Result<KnowledgeDoc> {
    let mut st = conn.prepare(&format!(
        "SELECT {COLS} FROM knowledge_docs WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_doc)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("knowledge doc {id}"))),
    }
}

pub fn list(conn: &Connection) -> Result<Vec<KnowledgeDoc>> {
    let mut st = conn.prepare(&format!("SELECT {COLS} FROM knowledge_docs WHERE deleted_at IS NULL ORDER BY sort_order, created_at"))?;
    let rows = st.query_map([], row_to_doc)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

/// 写入正文（content 为编辑器 JSON，content_text 为纯文本，用于搜索）
pub fn set_content(
    conn: &Connection,
    id: &str,
    content: &str,
    content_text: &str,
) -> Result<KnowledgeDoc> {
    conn.execute(
        "UPDATE knowledge_docs SET content=?2, content_text=?3, updated_at=?4 WHERE id=?1",
        params![id, content, content_text, now()],
    )?;
    get(conn, id)
}

pub fn search(conn: &Connection, q: &str) -> Result<Vec<KnowledgeDoc>> {
    let pat = format!("%{q}%");
    let mut st = conn.prepare(&format!("SELECT {COLS} FROM knowledge_docs WHERE deleted_at IS NULL AND (title LIKE ?1 OR content_text LIKE ?1) ORDER BY updated_at DESC"))?;
    let rows = st.query_map([pat], row_to_doc)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}
/// M0：知识库文档的图标 / 封面。
pub fn set_icon_cover(
    conn: &Connection,
    id: &str,
    icon: Option<&str>,
    cover: Option<&str>,
) -> Result<KnowledgeDoc> {
    conn.execute(
        "UPDATE knowledge_docs SET icon=COALESCE(?2, icon), cover=COALESCE(?3, cover), updated_at=?4 WHERE id=?1",
        params![id, icon, cover, now()],
    )?;
    get(conn, id)
}
