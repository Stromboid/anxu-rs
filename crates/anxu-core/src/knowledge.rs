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

// -------- M2.1: 知识库文档树 --------

/// M2.1：改文档的父节点（`parent_id=None` 表示移到根）。
/// 会拒绝把文档挂到自己或自己的后代下面（避免成环）。
pub fn set_parent(conn: &Connection, id: &str, parent_id: Option<&str>) -> Result<KnowledgeDoc> {
    let _ = get(conn, id)?;
    if let Some(pid) = parent_id {
        if pid == id {
            return Err(AnxuError::Invalid("parent_id 不能是自己".into()));
        }
        // 沿 parent 链上溯，若遇到 id 说明 pid 是 id 的后代
        let mut cur = Some(pid.to_string());
        let mut guard = 0;
        while let Some(c) = cur {
            guard += 1;
            if guard > 10_000 {
                return Err(AnxuError::Invalid("parent 链过深（疑似成环）".into()));
            }
            if c == id {
                return Err(AnxuError::Invalid("parent_id 不能是自己的后代".into()));
            }
            let next: Option<String> = conn
                .query_row(
                    "SELECT parent_id FROM knowledge_docs WHERE id=?1 AND deleted_at IS NULL",
                    [&c],
                    |r| r.get(0),
                )
                .map_err(|_| AnxuError::NotFound(format!("knowledge doc {c}")))?;
            cur = next;
        }
    }
    conn.execute(
        "UPDATE knowledge_docs SET parent_id=?2, updated_at=?3 WHERE id=?1",
        params![id, parent_id, now()],
    )?;
    get(conn, id)
}

/// M2.1：设置文档排序值。
pub fn set_sort_order(conn: &Connection, id: &str, sort_order: f64) -> Result<KnowledgeDoc> {
    conn.execute(
        "UPDATE knowledge_docs SET sort_order=?2, updated_at=?3 WHERE id=?1",
        params![id, sort_order, now()],
    )?;
    get(conn, id)
}

/// M2.1：改标题。
pub fn set_title(conn: &Connection, id: &str, title: &str) -> Result<KnowledgeDoc> {
    conn.execute(
        "UPDATE knowledge_docs SET title=?2, updated_at=?3 WHERE id=?1",
        params![id, title, now()],
    )?;
    get(conn, id)
}

/// M2.1：某文档的直接子文档（按 sort_order）。
pub fn children(conn: &Connection, parent_id: Option<&str>) -> Result<Vec<KnowledgeDoc>> {
    let mut out = Vec::new();
    match parent_id {
        Some(pid) => {
            let mut st = conn.prepare(&format!(
                "SELECT {COLS} FROM knowledge_docs WHERE deleted_at IS NULL AND parent_id=?1 ORDER BY sort_order, created_at"
            ))?;
            let rows = st.query_map([pid], row_to_doc)?;
            for r in rows {
                out.push(r?);
            }
        }
        None => {
            let mut st = conn.prepare(&format!(
                "SELECT {COLS} FROM knowledge_docs WHERE deleted_at IS NULL AND parent_id IS NULL ORDER BY sort_order, created_at"
            ))?;
            let rows = st.query_map([], row_to_doc)?;
            for r in rows {
                out.push(r?);
            }
        }
    }
    Ok(out)
}

/// M2.1：软删除一篇文档。
pub fn soft_delete(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE knowledge_docs SET deleted_at=?2, updated_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    Ok(())
}
