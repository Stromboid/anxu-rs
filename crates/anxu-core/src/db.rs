//! SQLite 持久层。表结构与案序 2.4.1 的 projecthub.db 对齐（字段名 / 取值约束），
//! 只收录本重写已实现的部分（见 docs/SCHEMA.md）。
use rusqlite::Connection;

pub const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS stages (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  color TEXT NOT NULL DEFAULT '#64748b',
  sort_order INTEGER NOT NULL DEFAULT 0,
  progress INTEGER,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS projects (
  id TEXT PRIMARY KEY,
  code TEXT,
  name TEXT NOT NULL,
  client TEXT,
  stage_id TEXT REFERENCES stages(id),
  owner_id TEXT REFERENCES people(id),
  deal_status TEXT NOT NULL DEFAULT 'negotiating'
     CHECK (deal_status IN ('negotiating','won','lost','paused')),
  progress INTEGER NOT NULL DEFAULT 0 CHECK (progress BETWEEN 0 AND 100),
  start_date TEXT,
  due_date TEXT,
  address TEXT,
  lng REAL,
  lat REAL,
  description TEXT,
  parent_id TEXT REFERENCES projects(id),
  geometry TEXT,
  pinned_at TEXT,
  color TEXT,
  extra TEXT NOT NULL DEFAULT '{}',
  member_roles TEXT NOT NULL DEFAULT '{}',
  type_id TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS todos (
  id TEXT PRIMARY KEY,
  project_id TEXT REFERENCES projects(id),
  title TEXT NOT NULL,
  note TEXT,
  done INTEGER NOT NULL DEFAULT 0,
  done_at TEXT,
  due_date TEXT,
  assignee_id TEXT REFERENCES people(id),
  important INTEGER NOT NULL DEFAULT 0,
  sort_order REAL NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT,
  start_date TEXT,
  progress INTEGER,
  stage_id TEXT,
  assignees TEXT,
  priority INTEGER NOT NULL DEFAULT 0,
  remind TEXT,
  remind_ack TEXT,
  remind_snooze TEXT,
  note_doc TEXT,
  tags TEXT,
  parent_id TEXT,
  start_time TEXT,
  end_time TEXT
);
CREATE TABLE IF NOT EXISTS knowledge_docs (
  id TEXT PRIMARY KEY,
  parent_id TEXT REFERENCES knowledge_docs(id),
  title TEXT NOT NULL DEFAULT '',
  icon TEXT,
  content TEXT,
  content_text TEXT NOT NULL DEFAULT '',
  sort_order REAL NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT,
  cover TEXT
);
CREATE TABLE IF NOT EXISTS organizations (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  note TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS contacts (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  org_id TEXT REFERENCES organizations(id),
  title TEXT,
  phone TEXT,
  tel TEXT,
  email TEXT,
  wechat TEXT,
  note TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT,
  extra TEXT
);
CREATE TABLE IF NOT EXISTS library_items (
  id TEXT PRIMARY KEY,
  code TEXT,
  title TEXT NOT NULL,
  category TEXT NOT NULL DEFAULT '其他',
  status TEXT NOT NULL DEFAULT 'current'
     CHECK (status IN ('current','abolished','replaced')),
  replaced_by TEXT REFERENCES library_items(id),
  issuer TEXT,
  effective_date TEXT,
  region TEXT,
  tags TEXT NOT NULL DEFAULT '[]',
  note TEXT,
  file_path TEXT,
  file_name TEXT,
  file_size INTEGER,
  fingerprint TEXT,
  extra TEXT NOT NULL DEFAULT '{}',
  source_path TEXT,
  extent TEXT,
  type_id TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS project_reviews (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id),
  stage_id TEXT REFERENCES stages(id),
  level TEXT NOT NULL,
  status TEXT NOT NULL DEFAULT 'pending',
  review_date TEXT,
  location TEXT,
  opinion TEXT,
  sort_order REAL NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS review_participants (
  id TEXT PRIMARY KEY,
  review_id TEXT NOT NULL REFERENCES project_reviews(id),
  contact_id TEXT REFERENCES contacts(id),
  person_id TEXT REFERENCES people(id),
  roles TEXT NOT NULL DEFAULT '[]',
  note TEXT,
  sort_order REAL NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS version_groups (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id),
  name TEXT NOT NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS app_settings (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL,
  created_at TEXT NOT NULL DEFAULT '',
  updated_at TEXT NOT NULL DEFAULT '',
  deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS people (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  phone TEXT,
  email TEXT,
  note TEXT,
  extra TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS project_members (
  project_id TEXT NOT NULL REFERENCES projects(id),
  person_id TEXT NOT NULL REFERENCES people(id),
  role TEXT,
  created_at TEXT NOT NULL,
  PRIMARY KEY (project_id, person_id)
);
CREATE TABLE IF NOT EXISTS project_contacts (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id),
  contact_id TEXT NOT NULL REFERENCES contacts(id),
  roles TEXT NOT NULL DEFAULT '[]',
  note TEXT,
  sort_order REAL NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS project_library (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id),
  item_id TEXT NOT NULL REFERENCES library_items(id),
  note TEXT,
  sort_order REAL NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS version_members (
  id TEXT PRIMARY KEY,
  group_id TEXT NOT NULL REFERENCES version_groups(id),
  project_id TEXT NOT NULL REFERENCES projects(id),
  path TEXT NOT NULL,
  name TEXT NOT NULL,
  size INTEGER NOT NULL DEFAULT 0,
  modified INTEGER,
  file_id TEXT,
  fingerprint TEXT,
  status TEXT CHECK (status IN ('draft','review','final')),
  note TEXT,
  seq REAL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS knowledge_versions (
  id TEXT PRIMARY KEY,
  doc_id TEXT NOT NULL,
  content TEXT,
  content_text TEXT NOT NULL DEFAULT '',
  name TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS library_types (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  features TEXT NOT NULL DEFAULT '[]',
  fields TEXT NOT NULL DEFAULT '[]',
  categories TEXT NOT NULL DEFAULT '[]',
  sort_order REAL NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS topics (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id),
  parent_id TEXT REFERENCES topics(id),
  name TEXT NOT NULL,
  sort_order REAL NOT NULL DEFAULT 0,
  shared INTEGER NOT NULL DEFAULT 0,
  anchor TEXT,
  numbered INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS web_links (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id),
  topic_id TEXT REFERENCES topics(id),
  url TEXT NOT NULL,
  title TEXT NOT NULL DEFAULT '',
  sort_order REAL NOT NULL DEFAULT 0,
  anchor TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS quick_notes (
  id TEXT PRIMARY KEY,
  content TEXT NOT NULL DEFAULT '',
  color TEXT,
  pinned_at TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS schedule_links (
  id TEXT PRIMARY KEY,
  from_id TEXT NOT NULL,
  to_id TEXT NOT NULL,
  kind TEXT NOT NULL DEFAULT 'fs',
  lag INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS content_marks (
  peer TEXT NOT NULL,
  tbl TEXT NOT NULL,
  their_id TEXT NOT NULL,
  mine TEXT NOT NULL,
  their_hash TEXT NOT NULL,
  my_version TEXT NOT NULL,
  at TEXT NOT NULL,
  PRIMARY KEY (peer, tbl, their_id)
);
CREATE TABLE IF NOT EXISTS content_receipts (
  id TEXT PRIMARY KEY,
  at TEXT NOT NULL,
  peer TEXT NOT NULL,
  title TEXT NOT NULL,
  snapshot TEXT NOT NULL,
  undone_at TEXT
);
CREATE TABLE IF NOT EXISTS deliveries (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL,
  title TEXT NOT NULL,
  recipients TEXT NOT NULL DEFAULT '[]',
  method TEXT NOT NULL,
  output TEXT,
  note TEXT,
  file_count INTEGER NOT NULL DEFAULT 0,
  total_size INTEGER NOT NULL DEFAULT 0,
  sent_at TEXT NOT NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS delivery_items (
  id TEXT PRIMARY KEY,
  delivery_id TEXT NOT NULL,
  project_id TEXT NOT NULL,
  path TEXT NOT NULL,
  name TEXT NOT NULL,
  sent_name TEXT NOT NULL,
  size INTEGER,
  modified INTEGER,
  fingerprint TEXT,
  version TEXT,
  sort INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS file_lists (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id),
  anchor TEXT NOT NULL,
  name TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS file_list_items (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id),
  list_id TEXT NOT NULL,
  path TEXT NOT NULL,
  name TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS canvas_colors (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id),
  node_key TEXT NOT NULL,
  color TEXT NOT NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS canvas_notes (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id),
  node_key TEXT NOT NULL,
  note TEXT NOT NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT,
  mentions TEXT
);
CREATE TABLE IF NOT EXISTS canvas_cards (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id),
  content TEXT NOT NULL DEFAULT '',
  color TEXT,
  anchor TEXT,
  dx REAL NOT NULL DEFAULT 0,
  dy REAL NOT NULL DEFAULT 0,
  width REAL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT,
  ref_id TEXT,
  collapsed INTEGER NOT NULL DEFAULT 0,
  kind TEXT,
  doc TEXT,
  source TEXT,
  snippet TEXT,
  start REAL,
  doc_id TEXT,
  geo TEXT,
  mentions TEXT,
  todo_id TEXT
);
CREATE TABLE IF NOT EXISTS canvas_lines (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id),
  source TEXT NOT NULL,
  target TEXT NOT NULL,
  label TEXT NOT NULL DEFAULT '',
  arrow TEXT NOT NULL DEFAULT 'end',
  color TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT,
  label_at REAL,
  label_dx REAL,
  label_dy REAL
);
CREATE TABLE IF NOT EXISTS canvas_times (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id),
  node_key TEXT NOT NULL,
  day TEXT,
  timeline INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT,
  reason TEXT,
  ord REAL,
  pin REAL
);
CREATE TABLE IF NOT EXISTS file_refs (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id),
  topic_id TEXT REFERENCES topics(id),
  path TEXT NOT NULL,
  name TEXT NOT NULL,
  is_dir INTEGER NOT NULL DEFAULT 0,
  size INTEGER NOT NULL DEFAULT 0,
  modified INTEGER,
  file_id TEXT,
  fingerprint TEXT,
  note TEXT,
  sort_order REAL NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT,
  anchor TEXT
);
CREATE TABLE IF NOT EXISTS storage_locations (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id),
  kind TEXT NOT NULL CHECK (kind IN ('local','s3','webdav')),
  name TEXT NOT NULL,
  uri TEXT NOT NULL,
  config TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);
CREATE TABLE IF NOT EXISTS desk_items (
  id TEXT PRIMARY KEY,
  path TEXT NOT NULL,
  name TEXT NOT NULL,
  size INTEGER,
  is_dir INTEGER NOT NULL DEFAULT 0,
  source TEXT NOT NULL,
  source_label TEXT,
  linked INTEGER NOT NULL DEFAULT 0,
  origin TEXT,
  freed INTEGER NOT NULL DEFAULT 0,
  status TEXT NOT NULL DEFAULT 'new',
  placed_to TEXT,
  placed_at TEXT,
  project_id TEXT,
  ref_project TEXT,
  note TEXT,
  group_id TEXT,
  received_at TEXT NOT NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);
"#;

/// M0 迁移：给 M0 之前创建的老库补上缺的列，并把 project_reviews.note 并入 opinion。
/// 新库在 SCHEMA 里已经带齐这些列，此函数是幂等的。
pub fn migrate(conn: &Connection) -> rusqlite::Result<()> {
    fn has_column(conn: &Connection, table: &str, col: &str) -> rusqlite::Result<bool> {
        let mut st = conn.prepare(&format!("PRAGMA table_info({table})"))?;
        let mut rows = st.query([])?;
        while let Some(r) = rows.next()? {
            let name: String = r.get(1)?;
            if name == col {
                return Ok(true);
            }
        }
        Ok(false)
    }
    let add = |table: &str, col: &str, decl: &str| -> rusqlite::Result<()> {
        if !has_column(conn, table, col)? {
            conn.execute_batch(&format!("ALTER TABLE {table} ADD COLUMN {col} {decl}"))?;
        }
        Ok(())
    };

    // projects
    add("projects", "owner_id", "TEXT")?;
    add("projects", "lng", "REAL")?;
    add("projects", "lat", "REAL")?;
    add("projects", "geometry", "TEXT")?;
    add("projects", "pinned_at", "TEXT")?;
    add("projects", "color", "TEXT")?;
    add("projects", "extra", "TEXT NOT NULL DEFAULT '{}'")?;
    add("projects", "member_roles", "TEXT NOT NULL DEFAULT '{}'")?;
    add("projects", "type_id", "TEXT")?;
    // todos
    add("todos", "assignee_id", "TEXT")?;
    add("todos", "start_date", "TEXT")?;
    add("todos", "progress", "INTEGER")?;
    add("todos", "stage_id", "TEXT")?;
    add("todos", "assignees", "TEXT")?;
    add("todos", "remind", "TEXT")?;
    add("todos", "remind_ack", "TEXT")?;
    add("todos", "remind_snooze", "TEXT")?;
    add("todos", "note_doc", "TEXT")?;
    add("todos", "tags", "TEXT")?;
    add("todos", "parent_id", "TEXT")?;
    add("todos", "start_time", "TEXT")?;
    add("todos", "end_time", "TEXT")?;
    // knowledge_docs
    add("knowledge_docs", "cover", "TEXT")?;
    // contacts
    add("contacts", "extra", "TEXT")?;
    // library_items
    add("library_items", "file_path", "TEXT")?;
    add("library_items", "file_name", "TEXT")?;
    add("library_items", "file_size", "INTEGER")?;
    add("library_items", "fingerprint", "TEXT")?;
    add("library_items", "type_id", "TEXT")?;
    add("library_items", "extra", "TEXT NOT NULL DEFAULT '{}'")?;
    add("library_items", "source_path", "TEXT")?;
    add("library_items", "extent", "TEXT")?;
    // project_reviews：note → opinion（原版没有 note）
    if has_column(conn, "project_reviews", "note")? {
        if !has_column(conn, "project_reviews", "opinion")? {
            conn.execute_batch("ALTER TABLE project_reviews ADD COLUMN opinion TEXT")?;
        }
        conn.execute_batch(
            "UPDATE project_reviews SET opinion = COALESCE(opinion, note);\n             ALTER TABLE project_reviews DROP COLUMN note",
        )?;
    } else {
        add("project_reviews", "opinion", "TEXT")?;
    }
    add("project_reviews", "review_date", "TEXT")?;
    add("project_reviews", "location", "TEXT")?;
    add("project_reviews", "sort_order", "REAL NOT NULL DEFAULT 0")?;
    // app_settings 时间戳
    add("app_settings", "created_at", "TEXT NOT NULL DEFAULT ''")?;
    add("app_settings", "updated_at", "TEXT NOT NULL DEFAULT ''")?;
    add("app_settings", "deleted_at", "TEXT")?;
    Ok(())
}

pub fn open(path: &std::path::Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open(path)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.execute_batch(SCHEMA)?;
    migrate(&conn)?;
    Ok(conn)
}

pub fn open_in_memory() -> rusqlite::Result<Connection> {
    let conn = Connection::open_in_memory()?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.execute_batch(SCHEMA)?;
    Ok(conn)
}

pub fn now() -> String {
    chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

pub fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}
