//! M1: 话题 topics 与 网页链接 web_links。
use crate::db::{new_id, now};
use crate::error::{AnxuError, Result};
use crate::models::{Topic, WebLink};
use rusqlite::{params, Connection};

fn row_to_topic(r: &rusqlite::Row) -> rusqlite::Result<Topic> {
    Ok(Topic {
        id: r.get(0)?,
        project_id: r.get(1)?,
        parent_id: r.get(2)?,
        name: r.get(3)?,
        sort_order: r.get(4)?,
        shared: r.get::<_, i64>(5)? != 0,
        anchor: r.get(6)?,
        numbered: r.get::<_, i64>(7)? != 0,
        created_at: r.get(8)?,
        updated_at: r.get(9)?,
    })
}
const TOPIC_COLS: &str =
    "id, project_id, parent_id, name, sort_order, shared, anchor, numbered, created_at, updated_at";

pub fn add_topic(
    conn: &Connection,
    project_id: &str,
    name: &str,
    parent_id: Option<&str>,
) -> Result<Topic> {
    let id = new_id();
    let t = now();
    conn.execute("INSERT INTO topics (id,project_id,parent_id,name,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?5)",
        params![id, project_id, parent_id, name, t])?;
    get_topic(conn, &id)
}

pub fn get_topic(conn: &Connection, id: &str) -> Result<Topic> {
    let mut st = conn.prepare(&format!(
        "SELECT {TOPIC_COLS} FROM topics WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_topic)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("topic {id}"))),
    }
}

pub fn list_topics(conn: &Connection, project_id: &str) -> Result<Vec<Topic>> {
    let mut st = conn.prepare(&format!("SELECT {TOPIC_COLS} FROM topics WHERE project_id=?1 AND deleted_at IS NULL ORDER BY sort_order, name"))?;
    let rows = st.query_map([project_id], row_to_topic)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub fn delete_topic(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE topics SET deleted_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    Ok(())
}

// ---- web_links ----

fn row_to_wl(r: &rusqlite::Row) -> rusqlite::Result<WebLink> {
    Ok(WebLink {
        id: r.get(0)?,
        project_id: r.get(1)?,
        topic_id: r.get(2)?,
        url: r.get(3)?,
        title: r.get(4)?,
        sort_order: r.get(5)?,
        anchor: r.get(6)?,
        created_at: r.get(7)?,
        updated_at: r.get(8)?,
    })
}
const WL_COLS: &str =
    "id, project_id, topic_id, url, title, sort_order, anchor, created_at, updated_at";

pub fn add_web_link(
    conn: &Connection,
    project_id: &str,
    url: &str,
    title: Option<&str>,
    topic_id: Option<&str>,
) -> Result<WebLink> {
    let id = new_id();
    let t = now();
    conn.execute("INSERT INTO web_links (id,project_id,topic_id,url,title,created_at,updated_at) VALUES (?1,?2,?3,?4,COALESCE(?5,''),?6,?6)",
        params![id, project_id, topic_id, url, title, t])?;
    get_web_link(conn, &id)
}

pub fn get_web_link(conn: &Connection, id: &str) -> Result<WebLink> {
    let mut st = conn.prepare(&format!(
        "SELECT {WL_COLS} FROM web_links WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_wl)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("web_link {id}"))),
    }
}

pub fn list_web_links(conn: &Connection, project_id: &str) -> Result<Vec<WebLink>> {
    let mut st = conn.prepare(&format!("SELECT {WL_COLS} FROM web_links WHERE project_id=?1 AND deleted_at IS NULL ORDER BY sort_order, created_at"))?;
    let rows = st.query_map([project_id], row_to_wl)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub fn delete_web_link(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE web_links SET deleted_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    Ok(())
}
