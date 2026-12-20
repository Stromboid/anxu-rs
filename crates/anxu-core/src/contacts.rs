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
        extra: r.get(9)?,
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
        "SELECT id,name,org_id,title,phone,tel,email,wechat,note,extra FROM contacts WHERE id=?1",
        [&id],
        row_to_contact,
    )
    .map_err(|e| match e {
        rusqlite::Error::QueryReturnedNoRows => AnxuError::NotFound(format!("contact {id}")),
        e => e.into(),
    })
}

pub fn list_contacts(conn: &Connection) -> Result<Vec<Contact>> {
    let mut st = conn.prepare("SELECT id,name,org_id,title,phone,tel,email,wechat,note,extra FROM contacts WHERE deleted_at IS NULL ORDER BY name")?;
    let rows = st.query_map([], row_to_contact)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

/// 联系人字段的可选更新（M0）。`None` = 不改。
#[derive(Debug, Default, Clone)]
pub struct ContactPatch {
    pub name: Option<String>,
    pub org_id: Option<String>,
    pub title: Option<String>,
    pub phone: Option<String>,
    pub tel: Option<String>,
    pub email: Option<String>,
    pub wechat: Option<String>,
    pub note: Option<String>,
    pub extra: Option<String>,
}

pub fn get_contact(conn: &Connection, id: &str) -> Result<Contact> {
    let mut st = conn.prepare(
        "SELECT id,name,org_id,title,phone,tel,email,wechat,note,extra FROM contacts WHERE id=?1 AND deleted_at IS NULL",
    )?;
    let mut rows = st.query_map([id], row_to_contact)?;
    match rows.next() {
        Some(r) => Ok(r?),
        None => Err(AnxuError::NotFound(format!("contact {id}"))),
    }
}

pub fn set_fields(conn: &Connection, id: &str, patch: &ContactPatch) -> Result<Contact> {
    let _ = get_contact(conn, id)?;
    let mut sets: Vec<&str> = Vec::new();
    if patch.name.is_some() {
        sets.push("name=?");
    }
    if patch.org_id.is_some() {
        sets.push("org_id=?");
    }
    if patch.title.is_some() {
        sets.push("title=?");
    }
    if patch.phone.is_some() {
        sets.push("phone=?");
    }
    if patch.tel.is_some() {
        sets.push("tel=?");
    }
    if patch.email.is_some() {
        sets.push("email=?");
    }
    if patch.wechat.is_some() {
        sets.push("wechat=?");
    }
    if patch.note.is_some() {
        sets.push("note=?");
    }
    if patch.extra.is_some() {
        sets.push("extra=?");
    }
    if sets.is_empty() {
        return get_contact(conn, id);
    }
    let sql = format!(
        "UPDATE contacts SET {}, updated_at=? WHERE id=?",
        sets.join(", ")
    );
    let mut vals: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();
    if let Some(v) = &patch.name {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.org_id {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.title {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.phone {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.tel {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.email {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.wechat {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.note {
        vals.push(Box::new(v.clone()));
    }
    if let Some(v) = &patch.extra {
        vals.push(Box::new(v.clone()));
    }
    vals.push(Box::new(now()));
    vals.push(Box::new(id.to_string()));
    let refs: Vec<&dyn rusqlite::types::ToSql> = vals.iter().map(|b| b.as_ref()).collect();
    conn.execute(&sql, refs.as_slice())?;
    get_contact(conn, id)
}
