//! M3.1: 画布五表 —— canvas_colors / canvas_notes / canvas_cards / canvas_lines / canvas_times。
//!
//! 原版画布是「项目导图」：节点（project / topic / file / doc / card…）之间的连线，
//! 每个节点可以改颜色（canvas_colors）、写备注（canvas_notes）、定日期 / 置顶 / 手排
//! 顺序（canvas_times），还可以拉出自由卡片（canvas_cards）和连线（canvas_lines）。
//! 这里做的是这五张表的存储层，字段与 projecthub.db 原版一一对应。
use crate::db::{new_id, now};
use crate::error::{AnxuError, Result};
use crate::models::{CanvasCard, CanvasColor, CanvasLine, CanvasNote, CanvasTime};
use rusqlite::{params, Connection};

// ---------- canvas_colors ----------

const CC_COLS: &str = "id, project_id, node_key, color, created_at, updated_at";

fn row_to_cc(r: &rusqlite::Row) -> rusqlite::Result<CanvasColor> {
    Ok(CanvasColor {
        id: r.get(0)?,
        project_id: r.get(1)?,
        node_key: r.get(2)?,
        color: r.get(3)?,
        created_at: r.get(4)?,
        updated_at: r.get(5)?,
    })
}

/// 给节点设颜色（同项目同 node_key 已有记录则更新，即 upsert）。
pub fn set_color(
    conn: &Connection,
    project_id: &str,
    node_key: &str,
    color: &str,
) -> Result<CanvasColor> {
    if color.trim().is_empty() {
        return Err(AnxuError::Invalid("color 不能为空".into()));
    }
    let t = now();
    let existing: Option<String> = conn
        .query_row(
            "SELECT id FROM canvas_colors WHERE project_id=?1 AND node_key=?2 AND deleted_at IS NULL",
            params![project_id, node_key],
            |r| r.get(0),
        )
        .ok();
    let id = match existing {
        Some(id) => {
            conn.execute(
                "UPDATE canvas_colors SET color=?1, updated_at=?2 WHERE id=?3",
                params![color, t, id],
            )?;
            id
        }
        None => {
            let id = new_id();
            conn.execute(
                "INSERT INTO canvas_colors (id,project_id,node_key,color,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?5)",
                params![id, project_id, node_key, color, t],
            )?;
            id
        }
    };
    get_color(conn, &id)
}

pub fn get_color(conn: &Connection, id: &str) -> Result<CanvasColor> {
    let mut st = conn.prepare(&format!(
        "SELECT {CC_COLS} FROM canvas_colors WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_cc)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("canvas_color {id}"))),
    }
}

/// 按项目列颜色（返回 node_key → color 的列表）。
pub fn list_colors(conn: &Connection, project_id: &str) -> Result<Vec<CanvasColor>> {
    let mut st = conn.prepare(&format!(
        "SELECT {CC_COLS} FROM canvas_colors WHERE project_id=?1 AND deleted_at IS NULL ORDER BY node_key"
    ))?;
    let rows = st.query_map([project_id], row_to_cc)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

/// 按 node_key 取颜色（无则 None）。
pub fn color_of(
    conn: &Connection,
    project_id: &str,
    node_key: &str,
) -> Result<Option<CanvasColor>> {
    let mut st = conn.prepare(&format!(
        "SELECT {CC_COLS} FROM canvas_colors WHERE project_id=?1 AND node_key=?2 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map(params![project_id, node_key], row_to_cc)?;
    match rows.next() {
        Some(r) => Ok(Some(r?)),
        None => Ok(None),
    }
}

pub fn delete_color(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE canvas_colors SET deleted_at=?2, updated_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    Ok(())
}

// ---------- canvas_notes ----------

const CN_COLS: &str = "id, project_id, node_key, note, mentions, created_at, updated_at";

fn row_to_cn(r: &rusqlite::Row) -> rusqlite::Result<CanvasNote> {
    Ok(CanvasNote {
        id: r.get(0)?,
        project_id: r.get(1)?,
        node_key: r.get(2)?,
        note: r.get(3)?,
        mentions: r.get(4)?,
        created_at: r.get(5)?,
        updated_at: r.get(6)?,
    })
}

/// 写节点备注（同项目同 node_key 已有则更新）。
pub fn set_note(
    conn: &Connection,
    project_id: &str,
    node_key: &str,
    note: &str,
    mentions: Option<&str>,
) -> Result<CanvasNote> {
    let t = now();
    let existing: Option<String> = conn
        .query_row(
            "SELECT id FROM canvas_notes WHERE project_id=?1 AND node_key=?2 AND deleted_at IS NULL",
            params![project_id, node_key],
            |r| r.get(0),
        )
        .ok();
    let id = match existing {
        Some(id) => {
            conn.execute(
                "UPDATE canvas_notes SET note=?1, mentions=?2, updated_at=?3 WHERE id=?4",
                params![note, mentions, t, id],
            )?;
            id
        }
        None => {
            let id = new_id();
            conn.execute(
                "INSERT INTO canvas_notes (id,project_id,node_key,note,mentions,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?6,?6)",
                params![id, project_id, node_key, note, mentions, t],
            )?;
            id
        }
    };
    get_note(conn, &id)
}

pub fn get_note(conn: &Connection, id: &str) -> Result<CanvasNote> {
    let mut st = conn.prepare(&format!(
        "SELECT {CN_COLS} FROM canvas_notes WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_cn)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("canvas_note {id}"))),
    }
}

pub fn list_notes(conn: &Connection, project_id: &str) -> Result<Vec<CanvasNote>> {
    let mut st = conn.prepare(&format!(
        "SELECT {CN_COLS} FROM canvas_notes WHERE project_id=?1 AND deleted_at IS NULL ORDER BY node_key"
    ))?;
    let rows = st.query_map([project_id], row_to_cn)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub fn delete_note(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE canvas_notes SET deleted_at=?2, updated_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    Ok(())
}

// ---------- canvas_cards ----------

const CD_COLS: &str = "id, project_id, content, color, anchor, dx, dy, width, ref_id, collapsed, kind, doc, source, snippet, start, doc_id, geo, mentions, todo_id, created_at, updated_at";

fn row_to_cd(r: &rusqlite::Row) -> rusqlite::Result<CanvasCard> {
    Ok(CanvasCard {
        id: r.get(0)?,
        project_id: r.get(1)?,
        content: r.get(2)?,
        color: r.get(3)?,
        anchor: r.get(4)?,
        dx: r.get(5)?,
        dy: r.get(6)?,
        width: r.get(7)?,
        ref_id: r.get(8)?,
        collapsed: r.get::<_, i64>(9)? != 0,
        kind: r.get(10)?,
        doc: r.get(11)?,
        source: r.get(12)?,
        snippet: r.get(13)?,
        start: r.get(14)?,
        doc_id: r.get(15)?,
        geo: r.get(16)?,
        mentions: r.get(17)?,
        todo_id: r.get(18)?,
        created_at: r.get(19)?,
        updated_at: r.get(20)?,
    })
}

/// 新建卡片（content 文本必填可空字符串；其余字段可选）。
pub fn add_card(conn: &Connection, project_id: &str, content: &str) -> Result<CanvasCard> {
    let id = new_id();
    let t = now();
    conn.execute(
        "INSERT INTO canvas_cards (id, project_id, content, created_at, updated_at) VALUES (?1,?2,?3,?4,?4)",
        params![id, project_id, content, t],
    )?;
    get_card(conn, &id)
}

pub fn get_card(conn: &Connection, id: &str) -> Result<CanvasCard> {
    let mut st = conn.prepare(&format!(
        "SELECT {CD_COLS} FROM canvas_cards WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_cd)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("canvas_card {id}"))),
    }
}

pub fn list_cards(conn: &Connection, project_id: &str) -> Result<Vec<CanvasCard>> {
    let mut st = conn.prepare(&format!(
        "SELECT {CD_COLS} FROM canvas_cards WHERE project_id=?1 AND deleted_at IS NULL ORDER BY created_at, id"
    ))?;
    let rows = st.query_map([project_id], row_to_cd)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

/// 改卡片字段：content / color / anchor / dx / dy / width / collapsed / kind / ref_id / doc_id / todo_id / mentions。
pub fn set_card_fields(conn: &Connection, id: &str, patch: &CardPatch) -> Result<CanvasCard> {
    get_card(conn, id)?; // 404 检查
    let t = now();
    let mut sets: Vec<String> = Vec::new();
    let mut vals: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();
    macro_rules! setv {
        ($col:expr, $val:expr) => {{
            vals.push($val);
            sets.push(format!("{}=?{}", $col, vals.len()));
        }};
    }
    if let Some(v) = &patch.content {
        setv!("content", Box::new(v.clone()));
    }
    if let Some(v) = &patch.color {
        setv!("color", Box::new(v.clone()));
    }
    if let Some(v) = &patch.anchor {
        setv!("anchor", Box::new(v.clone()));
    }
    if let Some(v) = patch.dx {
        setv!("dx", Box::new(v));
    }
    if let Some(v) = patch.dy {
        setv!("dy", Box::new(v));
    }
    if let Some(v) = patch.width {
        setv!("width", Box::new(v));
    }
    if let Some(v) = patch.collapsed {
        setv!("collapsed", Box::new(if v { 1i64 } else { 0i64 }));
    }
    if let Some(v) = &patch.kind {
        setv!("kind", Box::new(v.clone()));
    }
    if let Some(v) = &patch.ref_id {
        setv!("ref_id", Box::new(v.clone()));
    }
    if let Some(v) = &patch.doc_id {
        setv!("doc_id", Box::new(v.clone()));
    }
    if let Some(v) = &patch.todo_id {
        setv!("todo_id", Box::new(v.clone()));
    }
    if let Some(v) = &patch.mentions {
        setv!("mentions", Box::new(v.clone()));
    }
    if sets.is_empty() {
        return get_card(conn, id);
    }
    setv!("updated_at", Box::new(t));
    vals.push(Box::new(id.to_string()));
    let n = vals.len();
    let sql = format!("UPDATE canvas_cards SET {} WHERE id=?{n}", sets.join(", "));
    let refs: Vec<&dyn rusqlite::ToSql> = vals.iter().map(|b| b.as_ref()).collect();
    conn.execute(&sql, refs.as_slice())?;
    get_card(conn, id)
}

#[derive(Debug, Default, Clone)]
pub struct CardPatch {
    pub content: Option<String>,
    pub color: Option<String>,
    pub anchor: Option<String>,
    pub dx: Option<f64>,
    pub dy: Option<f64>,
    pub width: Option<f64>,
    pub collapsed: Option<bool>,
    pub kind: Option<String>,
    pub ref_id: Option<String>,
    pub doc_id: Option<String>,
    pub todo_id: Option<String>,
    pub mentions: Option<String>,
}

pub fn delete_card(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE canvas_cards SET deleted_at=?2, updated_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    Ok(())
}

// ---------- canvas_lines ----------

const CL_COLS: &str = "id, project_id, source, target, label, arrow, color, label_at, label_dx, label_dy, created_at, updated_at";

fn row_to_cl(r: &rusqlite::Row) -> rusqlite::Result<CanvasLine> {
    Ok(CanvasLine {
        id: r.get(0)?,
        project_id: r.get(1)?,
        source: r.get(2)?,
        target: r.get(3)?,
        label: r.get(4)?,
        arrow: r.get(5)?,
        color: r.get(6)?,
        label_at: r.get(7)?,
        label_dx: r.get(8)?,
        label_dy: r.get(9)?,
        created_at: r.get(10)?,
        updated_at: r.get(11)?,
    })
}

pub const LINE_ARROWS: &[&str] = &["end", "both", "none"];

/// 新建连线。source/target 为节点 key（如 "project:<id>"、"card:<id>"…）。
pub fn add_line(
    conn: &Connection,
    project_id: &str,
    source: &str,
    target: &str,
    label: Option<&str>,
    arrow: Option<&str>,
) -> Result<CanvasLine> {
    let arrow = arrow.unwrap_or("end");
    if !LINE_ARROWS.contains(&arrow) {
        return Err(AnxuError::Invalid(format!(
            "arrow 只能是 {LINE_ARROWS:?}，收到 {arrow}"
        )));
    }
    if source == target {
        return Err(AnxuError::Invalid(
            "连线 source 与 target 不能是同一个节点".into(),
        ));
    }
    let id = new_id();
    let t = now();
    conn.execute(
        "INSERT INTO canvas_lines (id, project_id, source, target, label, arrow, created_at, updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?7)",
        params![id, project_id, source, target, label.unwrap_or(""), arrow, t],
    )?;
    get_line(conn, &id)
}

pub fn get_line(conn: &Connection, id: &str) -> Result<CanvasLine> {
    let mut st = conn.prepare(&format!(
        "SELECT {CL_COLS} FROM canvas_lines WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_cl)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("canvas_line {id}"))),
    }
}

pub fn list_lines(conn: &Connection, project_id: &str) -> Result<Vec<CanvasLine>> {
    let mut st = conn.prepare(&format!(
        "SELECT {CL_COLS} FROM canvas_lines WHERE project_id=?1 AND deleted_at IS NULL ORDER BY created_at, id"
    ))?;
    let rows = st.query_map([project_id], row_to_cl)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub fn set_line_fields(
    conn: &Connection,
    id: &str,
    label: Option<&str>,
    arrow: Option<&str>,
    color: Option<&str>,
) -> Result<CanvasLine> {
    get_line(conn, id)?;
    if let Some(a) = arrow {
        if !LINE_ARROWS.contains(&a) {
            return Err(AnxuError::Invalid(format!(
                "arrow 只能是 {LINE_ARROWS:?}，收到 {a}"
            )));
        }
    }
    let cur = get_line(conn, id)?;
    conn.execute(
        "UPDATE canvas_lines SET label=?1, arrow=?2, color=?3, updated_at=?4 WHERE id=?5",
        params![
            label.unwrap_or(&cur.label),
            arrow.unwrap_or(&cur.arrow),
            color.or(cur.color.as_deref()),
            now(),
            id
        ],
    )?;
    get_line(conn, id)
}

pub fn delete_line(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE canvas_lines SET deleted_at=?2, updated_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    Ok(())
}

// ---------- canvas_times ----------

const CT_COLS: &str =
    "id, project_id, node_key, day, timeline, reason, ord, pin, created_at, updated_at";

fn row_to_ct(r: &rusqlite::Row) -> rusqlite::Result<CanvasTime> {
    Ok(CanvasTime {
        id: r.get(0)?,
        project_id: r.get(1)?,
        node_key: r.get(2)?,
        day: r.get(3)?,
        timeline: r.get::<_, i64>(4)? != 0,
        reason: r.get(5)?,
        ord: r.get(6)?,
        pin: r.get(7)?,
        created_at: r.get(8)?,
        updated_at: r.get(9)?,
    })
}

/// 设置节点的日期 / 时间线 / 原因 / 手排顺序 / 置顶（同项目同 node_key 已有则更新）。
#[allow(clippy::too_many_arguments)]
pub fn set_time(
    conn: &Connection,
    project_id: &str,
    node_key: &str,
    day: Option<&str>,
    timeline: Option<bool>,
    reason: Option<&str>,
    ord: Option<f64>,
    pin: Option<f64>,
) -> Result<CanvasTime> {
    let t = now();
    let existing: Option<String> = conn
        .query_row(
            "SELECT id FROM canvas_times WHERE project_id=?1 AND node_key=?2 AND deleted_at IS NULL",
            params![project_id, node_key],
            |r| r.get(0),
        )
        .ok();
    let id = match existing {
        Some(id) => {
            let cur = get_time(conn, &id)?;
            conn.execute(
                "UPDATE canvas_times SET day=?1, timeline=?2, reason=?3, ord=?4, pin=?5, updated_at=?6 WHERE id=?7",
                params![
                    day.or(cur.day.as_deref()),
                    timeline.unwrap_or(cur.timeline) as i64,
                    reason.or(cur.reason.as_deref()),
                    ord.or(cur.ord),
                    pin.or(cur.pin),
                    t,
                    id
                ],
            )?;
            id
        }
        None => {
            let id = new_id();
            conn.execute(
                "INSERT INTO canvas_times (id, project_id, node_key, day, timeline, reason, ord, pin, created_at, updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?9)",
                params![id, project_id, node_key, day, timeline.unwrap_or(false) as i64, reason, ord, pin, t],
            )?;
            id
        }
    };
    get_time(conn, &id)
}

pub fn get_time(conn: &Connection, id: &str) -> Result<CanvasTime> {
    let mut st = conn.prepare(&format!(
        "SELECT {CT_COLS} FROM canvas_times WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_ct)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("canvas_time {id}"))),
    }
}

pub fn list_times(conn: &Connection, project_id: &str) -> Result<Vec<CanvasTime>> {
    let mut st = conn.prepare(&format!(
        "SELECT {CT_COLS} FROM canvas_times WHERE project_id=?1 AND deleted_at IS NULL ORDER BY node_key"
    ))?;
    let rows = st.query_map([project_id], row_to_ct)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub fn delete_time(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE canvas_times SET deleted_at=?2, updated_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    Ok(())
}
