use crate::db::{new_id, now};
use crate::error::{AnxuError, Result};
use crate::models::LibraryItem;
use rusqlite::{params, Connection};

fn row_to_item(r: &rusqlite::Row) -> rusqlite::Result<LibraryItem> {
    Ok(LibraryItem {
        id: r.get(0)?,
        code: r.get(1)?,
        title: r.get(2)?,
        category: r.get(3)?,
        status: r.get(4)?,
        replaced_by: r.get(5)?,
        issuer: r.get(6)?,
        effective_date: r.get(7)?,
        region: r.get(8)?,
        tags: r.get(9)?,
        note: r.get(10)?,
        file_path: r.get(11)?,
        file_name: r.get(12)?,
        file_size: r.get(13)?,
        fingerprint: r.get(14)?,
        extra: r.get(15)?,
        source_path: r.get(16)?,
        extent: r.get(17)?,
        type_id: r.get(18)?,
    })
}
const COLS: &str = "id, code, title, category, status, replaced_by, issuer, effective_date, region, tags, note, file_path, file_name, file_size, fingerprint, extra, source_path, extent, type_id";

pub fn add(
    conn: &Connection,
    title: &str,
    code: Option<&str>,
    category: &str,
) -> Result<LibraryItem> {
    let id = new_id();
    let t = now();
    conn.execute("INSERT INTO library_items (id,code,title,category,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?5)",
        params![id, code, title, category, t])?;
    get(conn, &id)
}

pub fn get(conn: &Connection, id: &str) -> Result<LibraryItem> {
    let mut st = conn.prepare(&format!(
        "SELECT {COLS} FROM library_items WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_item)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("library item {id}"))),
    }
}

pub fn list(conn: &Connection) -> Result<Vec<LibraryItem>> {
    let mut st = conn.prepare(&format!(
        "SELECT {COLS} FROM library_items WHERE deleted_at IS NULL ORDER BY category, code"
    ))?;
    let rows = st.query_map([], row_to_item)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

/// M2.4：按筛选条件列出资料（type / status / category / tags 都能筛）。
/// 全部为 None 时等价于 list()。
pub fn filter(
    conn: &Connection,
    type_id: Option<&str>,
    status: Option<&str>,
    category: Option<&str>,
) -> Result<Vec<LibraryItem>> {
    let mut sql = format!("SELECT {COLS} FROM library_items WHERE deleted_at IS NULL");
    let mut vals: Vec<String> = Vec::new();
    if let Some(t) = type_id {
        vals.push(t.to_string());
        sql.push_str(&format!(" AND type_id=?{}", vals.len()));
    }
    if let Some(s) = status {
        vals.push(s.to_string());
        sql.push_str(&format!(" AND status=?{}", vals.len()));
    }
    if let Some(c) = category {
        vals.push(c.to_string());
        sql.push_str(&format!(" AND category=?{}", vals.len()));
    }
    sql.push_str(" ORDER BY category, code");
    let mut st = conn.prepare(&sql)?;
    let refs: Vec<&dyn rusqlite::types::ToSql> = vals
        .iter()
        .map(|s| s as &dyn rusqlite::types::ToSql)
        .collect();
    let rows = st.query_map(refs.as_slice(), row_to_item)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

/// M2.4：tags 必须是 JSON 数组文本（`[...]`），否则拒绝写入。
pub fn validate_tags(tags: &str) -> Result<()> {
    let t = tags.trim();
    if !(t.starts_with('[') && t.ends_with(']')) {
        return Err(AnxuError::Invalid(format!(
            "tags 需为 JSON 数组文本: {tags}"
        )));
    }
    Ok(())
}

pub fn search(conn: &Connection, q: &str) -> Result<Vec<LibraryItem>> {
    let pat = format!("%{q}%");
    let mut st = conn.prepare(&format!("SELECT {COLS} FROM library_items WHERE deleted_at IS NULL AND (title LIKE ?1 OR code LIKE ?1) ORDER BY code"))?;
    let rows = st.query_map([pat], row_to_item)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

/// 资料条目字段的可选更新（M0）。`None` = 不改。
#[derive(Debug, Default, Clone)]
pub struct LibraryPatch {
    pub title: Option<String>,
    pub code: Option<String>,
    pub category: Option<String>,
    pub status: Option<String>,
    pub replaced_by: Option<String>,
    pub issuer: Option<String>,
    pub effective_date: Option<String>,
    pub region: Option<String>,
    pub tags: Option<String>,
    pub note: Option<String>,
    /// M1.4: 资料类型 library_types(id)
    pub type_id: Option<String>,
}

pub fn set_fields(conn: &Connection, id: &str, patch: &LibraryPatch) -> Result<LibraryItem> {
    let _ = get(conn, id)?;
    // status 的 CHECK 约束由 DB 兜底；这里先给出更友好的错误。
    if let Some(s) = &patch.status {
        if !["current", "abolished", "replaced"].contains(&s.as_str()) {
            return Err(AnxuError::Invalid(format!("status: {s}")));
        }
    }
    if let Some(t) = &patch.tags {
        validate_tags(t)?;
    }
    let mut sets: Vec<&str> = Vec::new();
    if patch.title.is_some() {
        sets.push("title=?");
    }
    if patch.code.is_some() {
        sets.push("code=?");
    }
    if patch.category.is_some() {
        sets.push("category=?");
    }
    if patch.status.is_some() {
        sets.push("status=?");
    }
    if patch.replaced_by.is_some() {
        sets.push("replaced_by=?");
    }
    if patch.issuer.is_some() {
        sets.push("issuer=?");
    }
    if patch.effective_date.is_some() {
        sets.push("effective_date=?");
    }
    if patch.region.is_some() {
        sets.push("region=?");
    }
    if patch.tags.is_some() {
        sets.push("tags=?");
    }
    if patch.note.is_some() {
        sets.push("note=?");
    }
    if patch.type_id.is_some() {
        sets.push("type_id=?");
    }
    if sets.is_empty() {
        return get(conn, id);
    }
    let sql = format!(
        "UPDATE library_items SET {}, updated_at=? WHERE id=?",
        sets.join(", ")
    );
    let mut vals: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();
    if let Some(v) = &patch.title {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.code {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.category {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.status {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.replaced_by {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.issuer {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.effective_date {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.region {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.tags {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.note {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.type_id {
        vals.push(Box::new(v.clone()));
    }
    vals.push(Box::new(now()));
    vals.push(Box::new(id.to_string()));
    let refs: Vec<&dyn rusqlite::types::ToSql> = vals.iter().map(|b| b.as_ref()).collect();
    conn.execute(&sql, refs.as_slice())?;
    get(conn, id)
}
