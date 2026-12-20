//! M1: 提交记录 deliveries 与 提交条目 delivery_items。
use crate::db::{new_id, now};
use crate::error::{AnxuError, Result};
use crate::models::{Delivery, DeliveryItem};
use rusqlite::{params, Connection};

fn row_to_delivery(r: &rusqlite::Row) -> rusqlite::Result<Delivery> {
    Ok(Delivery {
        id: r.get(0)?,
        project_id: r.get(1)?,
        title: r.get(2)?,
        recipients: r.get(3)?,
        method: r.get(4)?,
        output: r.get(5)?,
        note: r.get(6)?,
        file_count: r.get(7)?,
        total_size: r.get(8)?,
        sent_at: r.get(9)?,
        created_at: r.get(10)?,
        updated_at: r.get(11)?,
    })
}
const DELIVERY_COLS: &str = "id, project_id, title, recipients, method, output, note, file_count, total_size, sent_at, created_at, updated_at";

pub fn add_delivery(
    conn: &Connection,
    project_id: &str,
    title: &str,
    method: &str,
    sent_at: &str,
) -> Result<Delivery> {
    let id = new_id();
    let t = now();
    conn.execute("INSERT INTO deliveries (id,project_id,title,method,sent_at,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?6,?6)",
        params![id, project_id, title, method, sent_at, t])?;
    get_delivery(conn, &id)
}

pub fn get_delivery(conn: &Connection, id: &str) -> Result<Delivery> {
    let mut st = conn.prepare(&format!(
        "SELECT {DELIVERY_COLS} FROM deliveries WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_delivery)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("delivery {id}"))),
    }
}

pub fn list_deliveries(conn: &Connection, project_id: &str) -> Result<Vec<Delivery>> {
    let mut st = conn.prepare(&format!("SELECT {DELIVERY_COLS} FROM deliveries WHERE project_id=?1 AND deleted_at IS NULL ORDER BY sent_at DESC"))?;
    let rows = st.query_map([project_id], row_to_delivery)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub fn delete_delivery(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE deliveries SET deleted_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    Ok(())
}

// ---- delivery_items ----

fn row_to_di(r: &rusqlite::Row) -> rusqlite::Result<DeliveryItem> {
    Ok(DeliveryItem {
        id: r.get(0)?,
        delivery_id: r.get(1)?,
        project_id: r.get(2)?,
        path: r.get(3)?,
        name: r.get(4)?,
        sent_name: r.get(5)?,
        size: r.get(6)?,
        modified: r.get(7)?,
        fingerprint: r.get(8)?,
        version: r.get(9)?,
        sort: r.get(10)?,
        created_at: r.get(11)?,
        updated_at: r.get(12)?,
    })
}
const ITEM_COLS: &str = "id, delivery_id, project_id, path, name, sent_name, size, modified, fingerprint, version, sort, created_at, updated_at";

pub fn add_delivery_item(
    conn: &Connection,
    delivery_id: &str,
    project_id: &str,
    path: &str,
    name: &str,
    sent_name: &str,
) -> Result<DeliveryItem> {
    let id = new_id();
    let t = now();
    conn.execute("INSERT INTO delivery_items (id,delivery_id,project_id,path,name,sent_name,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?7)",
        params![id, delivery_id, project_id, path, name, sent_name, t])?;
    get_delivery_item(conn, &id)
}

pub fn get_delivery_item(conn: &Connection, id: &str) -> Result<DeliveryItem> {
    let mut st = conn.prepare(&format!(
        "SELECT {ITEM_COLS} FROM delivery_items WHERE id=?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = st.query_map([id], row_to_di)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("delivery_item {id}"))),
    }
}

pub fn list_delivery_items(conn: &Connection, delivery_id: &str) -> Result<Vec<DeliveryItem>> {
    let mut st = conn.prepare(&format!("SELECT {ITEM_COLS} FROM delivery_items WHERE delivery_id=?1 AND deleted_at IS NULL ORDER BY sort, name"))?;
    let rows = st.query_map([delivery_id], row_to_di)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub fn delete_delivery_item(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE delivery_items SET deleted_at=?2 WHERE id=?1",
        params![id, now()],
    )?;
    Ok(())
}
