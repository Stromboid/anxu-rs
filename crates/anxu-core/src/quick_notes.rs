//! M1: 快速笔记 quick_notes（M5 补色/置顶/转待办，对应原版 /notes 随手记页）。
use crate::db::{new_id, now};
use crate::error::{AnxuError, Result};
use crate::models::QuickNote;
use rusqlite::{params, Connection};

/// 原版便签的 7 种颜色（NoteCard 的取色板）。None = 默认。
pub const COLORS: &[&str] = &[
    "yellow", "orange", "pink", "purple", "blue", "green", "gray",
];

fn row_to_qn(r: &rusqlite::Row) -> rusqlite::Result<QuickNote> {
    Ok(QuickNote {
        id: r.get(0)?,
        content: r.get(1)?,
        color: r.get(2)?,
        pinned_at: r.get(3)?,
        created_at: r.get(4)?,
        updated_at: r.get(5)?,
    })
}
const COLS: &str = "id, content, color, pinned_at, created_at, updated_at";

pub fn add(conn: &Connection, content: &str) -> Result<QuickNote> {
    let id = new_id();
    let t = now();
    conn.execute(
        "INSERT INTO quick_notes (id,content,created_at,updated_at) VALUES (?1,?2,?3,?3)",
        params![id, content, t],
    )?;
    get(conn, &id)
}

pub fn get(conn: &Connection, id: &str) -> Result<QuickNote> {
    let mut st = conn.prepare(&format!(
        "SELECT {COLS} FROM quick_notes WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_qn)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("quick_note {id}"))),
    }
}

/// 列表：置顶在前（pinned_at 降序），再按创建时间降序。
pub fn list(conn: &Connection) -> Result<Vec<QuickNote>> {
    let mut st = conn.prepare(&format!(
        "SELECT {COLS} FROM quick_notes WHERE deleted_at IS NULL ORDER BY pinned_at IS NULL, pinned_at DESC, created_at DESC"
    ))?;
    let rows = st.query_map([], row_to_qn)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub fn set_content(conn: &Connection, id: &str, content: &str) -> Result<QuickNote> {
    conn.execute(
        "UPDATE quick_notes SET content=?2, updated_at=?3 WHERE id=?1",
        params![id, content, now()],
    )?;
    get(conn, id)
}

/// 设颜色（None 清掉）。颜色只能是 COLORS 里的，空串按 None。
pub fn set_color(conn: &Connection, id: &str, color: Option<&str>) -> Result<QuickNote> {
    let c = match color {
        Some(s) if s.trim().is_empty() => None,
        Some(s) => {
            if !COLORS.contains(&s) {
                return Err(AnxuError::Invalid(format!(
                    "颜色只能是 {COLORS:?}，收到 {s}"
                )));
            }
            Some(s)
        }
        None => None,
    };
    get(conn, id)?;
    conn.execute(
        "UPDATE quick_notes SET color=?2, updated_at=?3 WHERE id=?1",
        params![id, c, now()],
    )?;
    get(conn, id)
}

/// 置顶 / 取消置顶：置顶写 pinned_at=now，取消写 NULL。
pub fn set_pinned(conn: &Connection, id: &str, pinned: bool) -> Result<QuickNote> {
    get(conn, id)?;
    if pinned {
        conn.execute(
            "UPDATE quick_notes SET pinned_at=?2, updated_at=?2 WHERE id=?1",
            params![id, now()],
        )?;
    } else {
        conn.execute(
            "UPDATE quick_notes SET pinned_at=NULL, updated_at=?2 WHERE id=?1",
            params![id, now()],
        )?;
    }
    get(conn, id)
}

/// 转成待办（原版 NotesPage 的「转成待办」）：标题取第一行，其余作 note。
/// 用 todos::add 建待办；若 todos 的 add 不支持 note，则之后用 set_fields 补。
pub fn to_todo(conn: &Connection, id: &str) -> Result<crate::models::Todo> {
    let n = get(conn, id)?;
    let mut lines = n.content.lines();
    let title = lines.next().unwrap_or("").trim();
    let title = if title.is_empty() { "随手记" } else { title };
    let rest = lines.collect::<Vec<_>>().join("\n");
    let t = crate::todos::add(conn, title, None)?;
    if !rest.trim().is_empty() {
        let patch = crate::todos::TodoPatch {
            note: Some(rest),
            ..Default::default()
        };
        return crate::todos::set_fields(conn, &t.id, &patch);
    }
    Ok(t)
}

pub fn delete(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE quick_notes SET deleted_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn conn() -> Connection {
        crate::db::open_in_memory().unwrap()
    }

    #[test]
    fn note_color_and_pin() {
        let c = conn();
        let n = add(&c, "第一条").unwrap();
        assert!(n.color.is_none() && n.pinned_at.is_none());
        let n = set_color(&c, &n.id, Some("yellow")).unwrap();
        assert_eq!(n.color.as_deref(), Some("yellow"));
        assert!(set_color(&c, &n.id, Some("rainbow")).is_err());
        let n = set_pinned(&c, &n.id, true).unwrap();
        assert!(n.pinned_at.is_some());
        let n = set_pinned(&c, &n.id, false).unwrap();
        assert!(n.pinned_at.is_none());
        let n = set_color(&c, &n.id, None).unwrap();
        assert!(n.color.is_none());
    }

    #[test]
    fn note_to_todo() {
        let c = conn();
        let n = add(&c, "打电话给老张\n问一下用地面积").unwrap();
        let t = to_todo(&c, &n.id).unwrap();
        assert_eq!(t.title, "打电话给老张");
        assert_eq!(t.note.as_deref(), Some("问一下用地面积"));
    }

    #[test]
    fn note_pinned_sorts_first() {
        let c = conn();
        let a = add(&c, "A").unwrap();
        let _b = add(&c, "B").unwrap();
        set_pinned(&c, &a.id, true).unwrap();
        let l = list(&c).unwrap();
        assert_eq!(l[0].id, a.id);
    }
}
