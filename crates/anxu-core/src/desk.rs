//! M3.2 / M3.5: 案头条目 desk_items —— 临时收到的文件先放这里，再一个个放好（place）。
use crate::db::{new_id, now};
use crate::error::{AnxuError, Result};
use crate::models::DeskItem;
use rusqlite::{params, Connection};

pub const SOURCES: &[&str] = &["drop", "menu", "paste", "nearby", "folder"];
pub const STATUSES: &[&str] = &["new", "placed", "archived", "gone", "dropped"];

const COLS: &str = "id, path, name, size, is_dir, source, source_label, linked, origin, freed, status, placed_to, placed_at, project_id, ref_project, note, group_id, received_at, created_at, updated_at";

fn row_to(r: &rusqlite::Row) -> rusqlite::Result<DeskItem> {
    Ok(DeskItem {
        id: r.get(0)?,
        path: r.get(1)?,
        name: r.get(2)?,
        size: r.get(3)?,
        is_dir: r.get::<_, i64>(4)? != 0,
        source: r.get(5)?,
        source_label: r.get(6)?,
        linked: r.get::<_, i64>(7)? != 0,
        origin: r.get(8)?,
        freed: r.get(9)?,
        status: r.get(10)?,
        placed_to: r.get(11)?,
        placed_at: r.get(12)?,
        project_id: r.get(13)?,
        ref_project: r.get(14)?,
        note: r.get(15)?,
        group_id: r.get(16)?,
        received_at: r.get(17)?,
        created_at: r.get(18)?,
        updated_at: r.get(19)?,
    })
}

/// 收一个条目进案头：status 默认 new。
#[allow(clippy::too_many_arguments)]
pub fn add_desk_item(
    conn: &Connection,
    path: &str,
    name: &str,
    size: Option<i64>,
    is_dir: bool,
    source: &str,
    source_label: Option<&str>,
    linked: bool,
) -> Result<DeskItem> {
    if !SOURCES.contains(&source) {
        return Err(AnxuError::Invalid(format!(
            "source 只能是 {SOURCES:?}，收到 {source}"
        )));
    }
    let id = new_id();
    let t = now();
    conn.execute(
        "INSERT INTO desk_items (id, path, name, size, is_dir, source, source_label, linked, status, received_at, created_at, updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,'new',?9,?9,?9)",
        params![id, path, name, size, if is_dir { 1i64 } else { 0i64 }, source, source_label, if linked { 1i64 } else { 0i64 }, t],
    )?;
    get_desk_item(conn, &id)
}

pub fn get_desk_item(conn: &Connection, id: &str) -> Result<DeskItem> {
    let mut st = conn.prepare(&format!(
        "SELECT {COLS} FROM desk_items WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("desk_item {id}"))),
    }
}

/// 列案头：可按 status 过滤（None = 全部）。
pub fn list_desk_items(conn: &Connection, status: Option<&str>) -> Result<Vec<DeskItem>> {
    if let Some(s) = status {
        let mut st = conn.prepare(&format!(
            "SELECT {COLS} FROM desk_items WHERE status=?1 AND deleted_at IS NULL ORDER BY received_at DESC"
        ))?;
        let rows = st.query_map([s], row_to)?;
        return Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?);
    }
    let mut st = conn.prepare(&format!(
        "SELECT {COLS} FROM desk_items WHERE deleted_at IS NULL ORDER BY received_at DESC"
    ))?;
    let rows = st.query_map([], row_to)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

/// 把案头条目放好：status → placed，记 placed_to（给人看的去处）与 placed_at。
pub fn place_desk_item(
    conn: &Connection,
    id: &str,
    placed_to: &str,
    project_id: Option<&str>,
    ref_project: Option<&str>,
) -> Result<DeskItem> {
    let cur = get_desk_item(conn, id)?;
    if cur.status == "dropped" || cur.status == "gone" {
        return Err(AnxuError::Invalid(format!(
            "案头条目 {} 状态为 {}，不能放（先恢复）",
            id, cur.status
        )));
    }
    let t = now();
    conn.execute(
        "UPDATE desk_items SET placed_to=?1, placed_at=?2, project_id=?3, ref_project=?4, status='placed', updated_at=?2 WHERE id=?5",
        params![placed_to, t, project_id, ref_project, id],
    )?;
    get_desk_item(conn, id)
}

/// 归档：把已放好的条目记成 archived（前端按 placed_to 汇总 archived 的条目）。
pub fn archive_desk_item(conn: &Connection, id: &str) -> Result<DeskItem> {
    get_desk_item(conn, id)?;
    conn.execute(
        "UPDATE desk_items SET status='archived', updated_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    get_desk_item(conn, id)
}

/// 是否在案头外被挪走（gone）。改 status + 可选 note。
pub fn set_desk_status(conn: &Connection, id: &str, status: &str) -> Result<DeskItem> {
    if !STATUSES.contains(&status) {
        return Err(AnxuError::Invalid(format!(
            "status 只能是 {STATUSES:?}，收到 {status}"
        )));
    }
    get_desk_item(conn, id)?;
    conn.execute(
        "UPDATE desk_items SET status=?1, updated_at=?2 WHERE id=?3",
        params![status, now(), id],
    )?;
    get_desk_item(conn, id)
}

pub fn set_desk_note(conn: &Connection, id: &str, note: &str) -> Result<DeskItem> {
    get_desk_item(conn, id)?;
    conn.execute(
        "UPDATE desk_items SET note=?1, updated_at=?2 WHERE id=?3",
        params![note, now(), id],
    )?;
    get_desk_item(conn, id)
}

pub fn delete_desk_item(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE desk_items SET deleted_at=?2, updated_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    Ok(())
}
/// 案头统计：按 placed_to 汇总 archived 条目的数量与字节数（对应前端 desk 的汇总查询）。
pub fn desk_summary(conn: &Connection) -> Result<Vec<(String, i64, i64)>> {
    let mut st = conn.prepare(
        "SELECT COALESCE(placed_to,''), COUNT(*) AS count, COALESCE(SUM(size),0) AS bytes \
         FROM desk_items WHERE deleted_at IS NULL AND status='archived' GROUP BY placed_to ORDER BY count DESC",
    )?;
    let rows = st.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, i64>(1)?,
            r.get::<_, i64>(2)?,
        ))
    })?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

/// 还没放好的（status=new）条数。
pub fn desk_pending_count(conn: &Connection) -> Result<i64> {
    let n: i64 = conn.query_row(
        "SELECT COUNT(*) FROM desk_items WHERE deleted_at IS NULL AND status='new'",
        [],
        |r| r.get(0),
    )?;
    Ok(n)
}
