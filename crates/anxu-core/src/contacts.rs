use crate::db::{new_id, now};
use crate::error::{AnxuError, Result};
use crate::models::{Contact, Organization};
use rusqlite::{params, Connection};

fn row_to_org(r: &rusqlite::Row) -> rusqlite::Result<Organization> {
    Ok(Organization {
        id: r.get(0)?,
        name: r.get(1)?,
        note: r.get(2)?,
    })
}
fn row_to_contact(r: &rusqlite::Row) -> rusqlite::Result<Contact> {
    Ok(Contact {
        id: r.get(0)?,
        name: r.get(1)?,
        org_id: r.get(2)?,
        title: r.get(3)?,
        phone: r.get(4)?,
        tel: r.get(5)?,
        email: r.get(6)?,
        wechat: r.get(7)?,
        note: r.get(8)?,
    })
}

pub fn add_org(conn: &Connection, name: &str) -> Result<Organization> {
    let id = new_id();
    let t = now();
    conn.execute(
        "INSERT INTO organizations (id,name,created_at,updated_at) VALUES (?1,?2,?3,?3)",
        params![id, name, t],
    )?;
    Ok(conn.query_row(
        "SELECT id,name,note FROM organizations WHERE id=?1",
        [&id],
        row_to_org,
    )?)
}

pub fn add_contact(
    conn: &Connection,
    name: &str,
    phone: Option<&str>,
    org_id: Option<&str>,
) -> Result<Contact> {
    let id = new_id();
    let t = now();
    conn.execute("INSERT INTO contacts (id,name,phone,org_id,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?5)",
        params![id, name, phone, org_id, t])?;
    conn.query_row(
        "SELECT id,name,org_id,title,phone,tel,email,wechat,note FROM contacts WHERE id=?1",
        [&id],
        row_to_contact,
    )
    .map_err(|e| match e {
        rusqlite::Error::QueryReturnedNoRows => AnxuError::NotFound(format!("contact {id}")),
        e => e.into(),
    })
}

pub fn list_contacts(conn: &Connection) -> Result<Vec<Contact>> {
    let mut st = conn.prepare("SELECT id,name,org_id,title,phone,tel,email,wechat,note FROM contacts WHERE deleted_at IS NULL ORDER BY name")?;
    let rows = st.query_map([], row_to_contact)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}
