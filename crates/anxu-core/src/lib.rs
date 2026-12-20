//! # anxu-core
//!
//! 案序 (Anxu) 2.4.1 的 Rust 重写：本地优先的项目管理 / 知识库 / 资料库 / 通讯录 / 评审。
//!
//! 领域模型与表结构对齐原版的 `projecthub.db`（见 `docs/SCHEMA.md`）。

pub mod contacts;
pub mod db;
pub mod error;
pub mod knowledge;
pub mod library;
pub mod models;
pub mod projects;
pub mod reviews;
pub mod todos;

pub use error::{AnxuError, Result};

/// 打开（或新建）一个案序数据文件：`anxu.db`
pub fn open(path: &std::path::Path) -> Result<rusqlite::Connection> {
    Ok(db::open(path)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_lifecycle() {
        let c = db::open_in_memory().unwrap();
        let p = projects::add(&c, "示例项目", Some("甲方"), None).unwrap();
        assert_eq!(p.deal_status, "negotiating");
        let p2 = projects::set_progress(&c, &p.id, 42).unwrap();
        assert_eq!(p2.progress, 42);
        assert!(projects::set_progress(&c, &p.id, 101).is_err());
        let l = projects::list(&c).unwrap();
        assert_eq!(l.len(), 1);
        projects::soft_delete(&c, &p.id).unwrap();
        assert!(projects::list(&c).unwrap().is_empty());
    }

    #[test]
    fn todo_done_roundtrip() {
        let c = db::open_in_memory().unwrap();
        let t = todos::add(&c, "写周报", None).unwrap();
        assert!(!t.done);
        let t2 = todos::set_done(&c, &t.id, true).unwrap();
        assert!(t2.done && t2.done_at.is_some());
        assert_eq!(todos::pending_count(&c).unwrap(), 0);
    }

    #[test]
    fn knowledge_search_works() {
        let c = db::open_in_memory().unwrap();
        let d = knowledge::add(&c, "会议纪要", None).unwrap();
        knowledge::set_content(&c, &d.id, "{\"type\":\"doc\"}", "今天讨论了进度").unwrap();
        let hits = knowledge::search(&c, "进度").unwrap();
        assert_eq!(hits.len(), 1);
    }

    #[test]
    fn contacts_and_library() {
        let c = db::open_in_memory().unwrap();
        let o = contacts::add_org(&c, "住建局").unwrap();
        let ct = contacts::add_contact(&c, "张三", Some("13800000000"), Some(&o.id)).unwrap();
        assert_eq!(ct.org_id.as_deref(), Some(o.id.as_str()));
        let _it = library::add(
            &c,
            "城市用地分类与规划建设用地标准",
            Some("GB 50137"),
            "国家标准",
        )
        .unwrap();
        assert_eq!(library::search(&c, "50137").unwrap().len(), 1);
    }

    #[test]
    fn review_flow() {
        let c = db::open_in_memory().unwrap();
        let p = projects::add(&c, "项目A", None, None).unwrap();
        let rv = reviews::add(&c, &p.id, "局审").unwrap();
        assert_eq!(rv.level, "局审");
        assert_eq!(reviews::list_for_project(&c, &p.id).unwrap().len(), 1);
    }

    // -------- M0 回归测试：缺列补齐 + update 命令 --------

    fn table_cols(c: &rusqlite::Connection, table: &str) -> Vec<String> {
        let mut st = c.prepare(&format!("PRAGMA table_info({table})")).unwrap();
        let rows = st.query_map([], |r| r.get::<_, String>(1)).unwrap();
        rows.map(|r| r.unwrap()).collect()
    }

    #[test]
    fn m0_gap_columns_all_present() {
        let c = db::open_in_memory().unwrap();
        let expect: &[(&str, &[&str])] = &[
            (
                "projects",
                &[
                    "owner_id",
                    "lng",
                    "lat",
                    "geometry",
                    "pinned_at",
                    "color",
                    "extra",
                    "member_roles",
                    "type_id",
                ],
            ),
            (
                "todos",
                &[
                    "assignee_id",
                    "start_date",
                    "progress",
                    "stage_id",
                    "assignees",
                    "remind",
                    "remind_ack",
                    "remind_snooze",
                    "note_doc",
                    "tags",
                    "parent_id",
                    "start_time",
                    "end_time",
                ],
            ),
            ("knowledge_docs", &["cover"]),
            ("contacts", &["extra"]),
            (
                "library_items",
                &[
                    "file_path",
                    "file_name",
                    "file_size",
                    "fingerprint",
                    "type_id",
                    "extra",
                    "source_path",
                    "extent",
                ],
            ),
            (
                "project_reviews",
                &["review_date", "location", "opinion", "sort_order"],
            ),
            ("app_settings", &["created_at", "updated_at", "deleted_at"]),
        ];
        for (table, cols) in expect {
            let have = table_cols(&c, table);
            for col in *cols {
                assert!(have.contains(&col.to_string()), "{table} 缺列 {col}");
            }
        }
    }

    #[test]
    fn m0_review_note_column_removed() {
        let c = db::open_in_memory().unwrap();
        let cols = table_cols(&c, "project_reviews");
        assert!(!cols.contains(&"note".to_string()), "原版没有 note 列");
        assert!(cols.contains(&"opinion".to_string()));
    }

    #[test]
    fn m0_project_set_fields_roundtrip() {
        let c = db::open_in_memory().unwrap();
        let p = projects::add(&c, "改字段", None, None).unwrap();
        assert_eq!(p.extra, "{}");
        assert!(p.member_roles == "{}" || p.member_roles.is_empty());
        let p2 = projects::set_fields(
            &c,
            &p.id,
            &projects::ProjectPatch {
                owner_id: Some("u-1".into()),
                lng: Some(121.5),
                lat: Some(31.2),
                color: Some("#ff0000".into()),
                type_id: Some("t-1".into()),
                start_date: Some("2026-01-01".into()),
                due_date: Some("2026-12-31".into()),
                address: Some("上海".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(p2.owner_id.as_deref(), Some("u-1"));
        assert_eq!(p2.lng, Some(121.5));
        assert_eq!(p2.lat, Some(31.2));
        assert_eq!(p2.color.as_deref(), Some("#ff0000"));
        assert_eq!(p2.type_id.as_deref(), Some("t-1"));
        assert_eq!(p2.start_date.as_deref(), Some("2026-01-01"));
        assert_eq!(p2.address.as_deref(), Some("上海"));
        // 只改传了的字段：name 不变
        assert_eq!(p2.name, "改字段");
        // 空 patch 不改
        let p3 = projects::set_fields(&c, &p.id, &projects::ProjectPatch::default()).unwrap();
        assert_eq!(p3.owner_id.as_deref(), Some("u-1"));
    }

    #[test]
    fn m0_todo_set_fields_roundtrip() {
        let c = db::open_in_memory().unwrap();
        let t = todos::add(&c, "原待办", None).unwrap();
        let t2 = todos::set_fields(
            &c,
            &t.id,
            &todos::TodoPatch {
                due_date: Some("2026-07-01".into()),
                priority: Some(3),
                important: Some(true),
                start_date: Some("2026-06-01".into()),
                start_time: Some("09:00".into()),
                end_time: Some("10:00".into()),
                progress: Some(50),
                tags: Some(r#"["a","b"]"#.into()),
                assignees: Some(r#"["p1"]"#.into()),
                parent_id: Some("parent-1".into()),
                remind: Some("2026-07-01T08:00:00Z".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(t2.due_date.as_deref(), Some("2026-07-01"));
        assert_eq!(t2.priority, 3);
        assert!(t2.important);
        assert_eq!(t2.progress, Some(50));
        assert_eq!(t2.start_date.as_deref(), Some("2026-06-01"));
        assert_eq!(t2.start_time.as_deref(), Some("09:00"));
        assert_eq!(t2.end_time.as_deref(), Some("10:00"));
        assert_eq!(t2.tags.as_deref(), Some(r#"["a","b"]"#));
        assert_eq!(t2.assignees.as_deref(), Some(r#"["p1"]"#));
        assert_eq!(t2.parent_id.as_deref(), Some("parent-1"));
        assert_eq!(t2.remind.as_deref(), Some("2026-07-01T08:00:00Z"));
        assert_eq!(t2.title, "原待办");
    }

    #[test]
    fn m0_review_set_fields_roundtrip() {
        let c = db::open_in_memory().unwrap();
        let p = projects::add(&c, "项目B", None, None).unwrap();
        let rv = reviews::add(&c, &p.id, "局审").unwrap();
        let rv2 = reviews::set_fields(
            &c,
            &rv.id,
            &reviews::ReviewPatch {
                status: Some("passed".into()),
                review_date: Some("2026-07-03".into()),
                location: Some("北京".into()),
                opinion: Some("同意".into()),
                sort_order: Some(2.0),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(rv2.status, "passed");
        assert_eq!(rv2.review_date.as_deref(), Some("2026-07-03"));
        assert_eq!(rv2.location.as_deref(), Some("北京"));
        assert_eq!(rv2.opinion.as_deref(), Some("同意"));
        assert_eq!(rv2.sort_order, 2.0);
    }

    #[test]
    fn m0_contact_and_library_set_fields_roundtrip() {
        let c = db::open_in_memory().unwrap();
        let ct = contacts::add_contact(&c, "李四", None, None).unwrap();
        let ct2 = contacts::set_fields(
            &c,
            &ct.id,
            &contacts::ContactPatch {
                title: Some("经理".into()),
                email: Some("a@b.c".into()),
                extra: Some(r#"{"k":1}"#.into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(ct2.title.as_deref(), Some("经理"));
        assert_eq!(ct2.email.as_deref(), Some("a@b.c"));
        assert_eq!(ct2.extra.as_deref(), Some(r#"{"k":1}"#));

        let it = library::add(&c, "标准A", None, "国家标准").unwrap();
        let it2 = library::set_fields(
            &c,
            &it.id,
            &library::LibraryPatch {
                status: Some("abolished".into()),
                issuer: Some("住建部".into()),
                region: Some("上海".into()),
                tags: Some(r#"["x"]"#.into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(it2.status, "abolished");
        assert_eq!(it2.issuer.as_deref(), Some("住建部"));
        assert_eq!(it2.region.as_deref(), Some("上海"));
        assert_eq!(it2.tags, r#"["x"]"#);
        // 非法 status 拒
        assert!(library::set_fields(
            &c,
            &it.id,
            &library::LibraryPatch {
                status: Some("bogus".into()),
                ..Default::default()
            }
        )
        .is_err());
    }

    #[test]
    fn m0_knowledge_cover_and_icon() {
        let c = db::open_in_memory().unwrap();
        let d = knowledge::add(&c, "封面", None).unwrap();
        assert!(d.cover.is_none());
        let d2 = knowledge::set_icon_cover(&c, &d.id, Some("📄"), Some("cover.png")).unwrap();
        assert_eq!(d2.icon.as_deref(), Some("📄"));
        assert_eq!(d2.cover.as_deref(), Some("cover.png"));
    }

    #[test]
    fn m0_migrate_old_db_adds_columns_and_moves_note_to_opinion() {
        // 模拟 M0 之前的老库：旧 DDL（project_reviews 有 note、没有 opinion 等）。
        let c = rusqlite::Connection::open_in_memory().unwrap();
        c.pragma_update(None, "foreign_keys", "ON").unwrap();
        c.execute_batch(
            "CREATE TABLE projects (id TEXT PRIMARY KEY, code TEXT, name TEXT NOT NULL, client TEXT, stage_id TEXT, deal_status TEXT NOT NULL DEFAULT 'negotiating', progress INTEGER NOT NULL DEFAULT 0, start_date TEXT, due_date TEXT, address TEXT, description TEXT, parent_id TEXT, created_at TEXT NOT NULL, updated_at TEXT NOT NULL, deleted_at TEXT);
             CREATE TABLE todos (id TEXT PRIMARY KEY, project_id TEXT, title TEXT NOT NULL, note TEXT, done INTEGER NOT NULL DEFAULT 0, done_at TEXT, due_date TEXT, important INTEGER NOT NULL DEFAULT 0, priority INTEGER NOT NULL DEFAULT 0, sort_order REAL NOT NULL DEFAULT 0, created_at TEXT NOT NULL, updated_at TEXT NOT NULL, deleted_at TEXT);
             CREATE TABLE knowledge_docs (id TEXT PRIMARY KEY, parent_id TEXT, title TEXT NOT NULL DEFAULT '', icon TEXT, content TEXT, content_text TEXT NOT NULL DEFAULT '', sort_order REAL NOT NULL DEFAULT 0, created_at TEXT NOT NULL, updated_at TEXT NOT NULL, deleted_at TEXT);
             CREATE TABLE contacts (id TEXT PRIMARY KEY, name TEXT NOT NULL, org_id TEXT, title TEXT, phone TEXT, tel TEXT, email TEXT, wechat TEXT, note TEXT, created_at TEXT NOT NULL, updated_at TEXT NOT NULL, deleted_at TEXT);
             CREATE TABLE library_items (id TEXT PRIMARY KEY, code TEXT, title TEXT NOT NULL, category TEXT NOT NULL DEFAULT '其他', status TEXT NOT NULL DEFAULT 'current', replaced_by TEXT, issuer TEXT, effective_date TEXT, region TEXT, tags TEXT NOT NULL DEFAULT '[]', note TEXT, created_at TEXT NOT NULL, updated_at TEXT NOT NULL, deleted_at TEXT);
             CREATE TABLE project_reviews (id TEXT PRIMARY KEY, project_id TEXT NOT NULL, stage_id TEXT, level TEXT NOT NULL, status TEXT NOT NULL DEFAULT 'pending', note TEXT, created_at TEXT NOT NULL, updated_at TEXT NOT NULL, deleted_at TEXT);
             CREATE TABLE app_settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
             INSERT INTO project_reviews (id, project_id, level, note, created_at, updated_at) VALUES ('r1', 'p1', '局审', '老意见', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z');",
        )
        .unwrap();
        db::migrate(&c).unwrap();
        let cols = table_cols(&c, "project_reviews");
        assert!(cols.contains(&"opinion".to_string()) && cols.contains(&"review_date".to_string()));
        assert!(!cols.contains(&"note".to_string()));
        let opinion: String = c
            .query_row(
                "SELECT opinion FROM project_reviews WHERE id='r1'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(opinion, "老意见");
        assert!(table_cols(&c, "todos").contains(&"tags".to_string()));
        assert!(table_cols(&c, "app_settings").contains(&"created_at".to_string()));
        // 幂等：再跑一次不报错
        db::migrate(&c).unwrap();
    }
}
