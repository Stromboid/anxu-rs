//! M1: 版本成员 (version_members) 与 知识库版本 (knowledge_versions)。
use crate::db::{new_id, now};
use crate::error::{AnxuError, Result};
use crate::models::{KnowledgeVersion, VersionMember};
use rusqlite::{params, Connection};

fn row_to_vm(r: &rusqlite::Row) -> rusqlite::Result<VersionMember> {
    Ok(VersionMember {
        id: r.get(0)?,
        group_id: r.get(1)?,
        project_id: r.get(2)?,
        path: r.get(3)?,
        name: r.get(4)?,
        size: r.get(5)?,
        modified: r.get(6)?,
        file_id: r.get(7)?,
        fingerprint: r.get(8)?,
        status: r.get(9)?,
        note: r.get(10)?,
        seq: r.get(11)?,
        created_at: r.get(12)?,
        updated_at: r.get(13)?,
    })
}
const VM_COLS: &str = "id, group_id, project_id, path, name, size, modified, file_id, fingerprint, status, note, seq, created_at, updated_at";

pub fn add_version_member(
    conn: &Connection,
    group_id: &str,
    project_id: &str,
    path: &str,
    name: &str,
) -> Result<VersionMember> {
    let id = new_id();
    let t = now();
    conn.execute("INSERT INTO version_members (id,group_id,project_id,path,name,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?6,?6)",
        params![id, group_id, project_id, path, name, t])?;
    get_version_member(conn, &id)
}

pub fn get_version_member(conn: &Connection, id: &str) -> Result<VersionMember> {
    let mut st = conn.prepare(&format!(
        "SELECT {VM_COLS} FROM version_members WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_vm)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("version_member {id}"))),
    }
}

pub fn list_version_members(conn: &Connection, group_id: &str) -> Result<Vec<VersionMember>> {
    let mut st = conn.prepare(&format!("SELECT {VM_COLS} FROM version_members WHERE group_id=?1 AND deleted_at IS NULL ORDER BY seq, modified"))?;
    let rows = st.query_map([group_id], row_to_vm)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub fn set_version_member_status(
    conn: &Connection,
    id: &str,
    status: &str,
) -> Result<VersionMember> {
    if !["draft", "review", "final"].contains(&status) {
        return Err(AnxuError::Invalid(format!("status: {status}")));
    }
    conn.execute(
        "UPDATE version_members SET status=?2, updated_at=?3 WHERE id=?1",
        params![id, status, now()],
    )?;
    get_version_member(conn, id)
}

pub fn delete_version_member(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE version_members SET deleted_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    Ok(())
}

// ---- knowledge_versions ----

fn row_to_kv(r: &rusqlite::Row) -> rusqlite::Result<KnowledgeVersion> {
    Ok(KnowledgeVersion {
        id: r.get(0)?,
        doc_id: r.get(1)?,
        content: r.get(2)?,
        content_text: r.get(3)?,
        name: r.get(4)?,
        created_at: r.get(5)?,
        updated_at: r.get(6)?,
    })
}
const KV_COLS: &str = "id, doc_id, content, content_text, name, created_at, updated_at";

/// 给知识库文档存一个版本快照（name 为空 = 自动快照）。
pub fn add_knowledge_version(
    conn: &Connection,
    doc_id: &str,
    content: Option<&str>,
    content_text: &str,
    name: Option<&str>,
) -> Result<KnowledgeVersion> {
    let id = new_id();
    let t = now();
    conn.execute("INSERT INTO knowledge_versions (id,doc_id,content,content_text,name,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?6,?6)",
        params![id, doc_id, content, content_text, name, t])?;
    get_knowledge_version(conn, &id)
}

pub fn get_knowledge_version(conn: &Connection, id: &str) -> Result<KnowledgeVersion> {
    let mut st = conn.prepare(&format!(
        "SELECT {KV_COLS} FROM knowledge_versions WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_kv)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("knowledge_version {id}"))),
    }
}

pub fn list_knowledge_versions(conn: &Connection, doc_id: &str) -> Result<Vec<KnowledgeVersion>> {
    let mut st = conn.prepare(&format!("SELECT {KV_COLS} FROM knowledge_versions WHERE doc_id=?1 AND deleted_at IS NULL ORDER BY created_at DESC"))?;
    let rows = st.query_map([doc_id], row_to_kv)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub fn delete_knowledge_version(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE knowledge_versions SET deleted_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    Ok(())
}

// -------- M2.2: 知识库版本快照 + 回滚 --------

/// M2.2：给当前文档正文打一个快照（不传 content 时自动取 knowledge_docs 当前 content / content_text）。
pub fn snapshot_knowledge_doc(
    conn: &Connection,
    doc_id: &str,
    name: Option<&str>,
) -> Result<KnowledgeVersion> {
    let (content, content_text): (Option<String>, String) = conn.query_row(
        "SELECT content, content_text FROM knowledge_docs WHERE id=?1 AND deleted_at IS NULL",
        [doc_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    add_knowledge_version(conn, doc_id, content.as_deref(), &content_text, name)
}

/// M2.2：把文档回滚到某个快照（写回 content / content_text，并返回文档）。
pub fn restore_knowledge_version(
    conn: &Connection,
    version_id: &str,
) -> Result<crate::models::KnowledgeDoc> {
    let kv = get_knowledge_version(conn, version_id)?;
    conn.execute(
        "UPDATE knowledge_docs SET content=?2, content_text=?3, updated_at=?4 WHERE id=?1",
        params![kv.doc_id, kv.content, kv.content_text, now()],
    )?;
    crate::knowledge::get(conn, &kv.doc_id)
}

/// M2.2：改名（name）。
pub fn rename_knowledge_version(
    conn: &Connection,
    id: &str,
    name: &str,
) -> Result<KnowledgeVersion> {
    conn.execute(
        "UPDATE knowledge_versions SET name=?2, updated_at=?3 WHERE id=?1",
        params![id, name, now()],
    )?;
    get_knowledge_version(conn, id)
}
