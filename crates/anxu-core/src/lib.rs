//! # anxu-core
//!
//! 案序 (Anxu) 2.4.1 的 Rust 重写：本地优先的项目管理 / 知识库 / 资料库 / 通讯录 / 评审。
//!
//! 领域模型与表结构对齐原版的 `projecthub.db`（见 `docs/SCHEMA.md`）。

pub mod attachments;
pub mod canvas;
pub mod contacts;
pub mod content;
pub mod db;
pub mod deliveries;
pub mod desk;
pub mod error;
pub mod file_lists;
pub mod file_refs;
pub mod knowledge;
pub mod library;
pub mod library_types;
pub mod mcp;
pub mod models;
pub mod people;
pub mod project_links;
pub mod projects;
pub mod quick_notes;
pub mod reviews;
pub mod schedule_links;
pub mod settings;
pub mod storage_locations;
pub mod todos;
pub mod topics;
pub mod version_groups;
pub mod versions;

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
        // M1 起 owner_id 有 FK → people(id)
        let person = people::add(&c, "负责人", None, None).unwrap();
        let p = projects::add(&c, "改字段", None, None).unwrap();
        assert_eq!(p.extra, "{}");
        assert!(p.member_roles == "{}" || p.member_roles.is_empty());
        let p2 = projects::set_fields(
            &c,
            &p.id,
            &projects::ProjectPatch {
                owner_id: Some(person.id.clone()),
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
        assert_eq!(p2.owner_id.as_deref(), Some(person.id.as_str()));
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
        assert_eq!(p3.owner_id.as_deref(), Some(person.id.as_str()));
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

    // -------- M1: 数据模型补齐（17 张表）--------

    #[test]
    fn m1_all_tables_created() {
        let c = db::open_in_memory().unwrap();
        let mut st = c
            .prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")
            .unwrap();
        let names: Vec<String> = st
            .query_map([], |r| r.get(0))
            .unwrap()
            .map(|r| r.unwrap())
            .collect();
        for t in [
            "people",
            "project_members",
            "project_contacts",
            "project_library",
            "version_members",
            "knowledge_versions",
            "library_types",
            "topics",
            "web_links",
            "quick_notes",
            "schedule_links",
            "content_marks",
            "content_receipts",
            "deliveries",
            "delivery_items",
            "file_lists",
            "file_list_items",
        ] {
            assert!(names.contains(&t.to_string()), "缺表 {t}");
        }
        assert_eq!(
            names.len(),
            36,
            "10 原有 + 17 (M1) + 1 (M2 review_participants) + 8 (M3)"
        );
    }

    #[test]
    fn m1_people_and_project_members() {
        let c = db::open_in_memory().unwrap();
        let person = people::add(&c, "张三", Some("13800000000"), Some("zs@example.com")).unwrap();
        assert_eq!(person.name, "张三");
        assert_eq!(people::list(&c).unwrap().len(), 1);
        let pr = projects::add(&c, "项目X", None, None).unwrap();
        let m = people::add_member(&c, &pr.id, &person.id, Some("项目经理")).unwrap();
        assert_eq!(m.role.as_deref(), Some("项目经理"));
        assert_eq!(people::list_members(&c, &pr.id).unwrap().len(), 1);
        // 重复 add → 更新 role（ON CONFLICT）
        let m2 = people::add_member(&c, &pr.id, &person.id, Some("设计")).unwrap();
        assert_eq!(m2.role.as_deref(), Some("设计"));
        assert_eq!(people::list_members(&c, &pr.id).unwrap().len(), 1);
        people::remove_member(&c, &pr.id, &person.id).unwrap();
        assert!(people::list_members(&c, &pr.id).unwrap().is_empty());
    }

    #[test]
    fn m1_project_links() {
        let c = db::open_in_memory().unwrap();
        let pr = projects::add(&c, "项目L", None, None).unwrap();
        let org = contacts::add_org(&c, "单位A").unwrap();
        let ct = contacts::add_contact(&c, "王五", None, Some(&org.id)).unwrap();
        let pc = project_links::add_project_contact(
            &c,
            &pr.id,
            &ct.id,
            Some(r#"["业主经办人"]"#),
            Some("主要负责"),
        )
        .unwrap();
        assert_eq!(pc.roles, r#"["业主经办人"]"#);
        assert_eq!(
            project_links::list_project_contacts(&c, &pr.id)
                .unwrap()
                .len(),
            1
        );

        let item = library::add(&c, "标准B", Some("GB 2"), "国家标准").unwrap();
        let pl = project_links::add_project_library(&c, &pr.id, &item.id, None).unwrap();
        assert_eq!(pl.item_id, item.id);
        assert_eq!(
            project_links::list_project_library(&c, &pr.id)
                .unwrap()
                .len(),
            1
        );
        project_links::delete_project_contact(&c, &pc.id).unwrap();
        assert!(project_links::list_project_contacts(&c, &pr.id)
            .unwrap()
            .is_empty());
    }

    #[test]
    fn m1_version_members_and_knowledge_versions() {
        let c = db::open_in_memory().unwrap();
        let pr = projects::add(&c, "项目V", None, None).unwrap();
        // version_groups 目前没有 API，用 SQL 插入
        c.execute(
            "INSERT INTO version_groups (id,project_id,name,created_at,updated_at) VALUES ('g1',?1,'v1',datetime('now'),datetime('now'))",
            [&pr.id],
        )
        .unwrap();
        let vm = versions::add_version_member(&c, "g1", &pr.id, "/tmp/a.dwg", "a.dwg").unwrap();
        assert_eq!(vm.status, None);
        let vm2 = versions::set_version_member_status(&c, &vm.id, "final").unwrap();
        assert_eq!(vm2.status.as_deref(), Some("final"));
        assert!(versions::set_version_member_status(&c, &vm.id, "bogus").is_err());
        assert_eq!(versions::list_version_members(&c, "g1").unwrap().len(), 1);

        let d = knowledge::add(&c, "文档V", None).unwrap();
        let kv =
            versions::add_knowledge_version(&c, &d.id, Some("{}"), "旧文本", Some("v1")).unwrap();
        assert_eq!(kv.name.as_deref(), Some("v1"));
        assert_eq!(
            versions::list_knowledge_versions(&c, &d.id).unwrap().len(),
            1
        );
    }

    #[test]
    fn m1_library_types_and_type_id_link() {
        let c = db::open_in_memory().unwrap();
        let lt = library_types::add(&c, "地方标准").unwrap();
        assert_eq!(lt.features, "[]");
        let lt2 = library_types::set_json_fields(&c, &lt.id, Some(r#"["a"]"#), None, None).unwrap();
        assert_eq!(lt2.features, r#"["a"]"#);
        assert_eq!(library_types::list(&c).unwrap().len(), 1);
        // library_items.type_id 接线：M0 已有列，可写
        let it = library::add(&c, "标准C", None, "地方标准").unwrap();
        let patched = library::set_fields(
            &c,
            &it.id,
            &library::LibraryPatch {
                type_id: Some(lt.id.clone()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(patched.type_id.as_deref(), Some(lt.id.as_str()));
    }

    #[test]
    fn m1_topics_web_links_quick_notes_schedule_links() {
        let c = db::open_in_memory().unwrap();
        let pr = projects::add(&c, "项目T", None, None).unwrap();
        let t1 = topics::add_topic(&c, &pr.id, "总论", None).unwrap();
        let t2 = topics::add_topic(&c, &pr.id, "子话题", Some(&t1.id)).unwrap();
        assert_eq!(t2.parent_id.as_deref(), Some(t1.id.as_str()));
        assert_eq!(topics::list_topics(&c, &pr.id).unwrap().len(), 2);

        let wl = topics::add_web_link(
            &c,
            &pr.id,
            "https://example.com",
            Some("示例"),
            Some(&t1.id),
        )
        .unwrap();
        assert_eq!(wl.title, "示例");
        assert_eq!(topics::list_web_links(&c, &pr.id).unwrap().len(), 1);

        let qn = quick_notes::add(&c, "随手记").unwrap();
        assert_eq!(qn.content, "随手记");
        assert_eq!(quick_notes::list(&c).unwrap().len(), 1);
        quick_notes::set_content(&c, &qn.id, "改过").unwrap();
        assert_eq!(quick_notes::get(&c, &qn.id).unwrap().content, "改过");

        let sl = schedule_links::add(&c, &t1.id, &t2.id, None).unwrap();
        assert_eq!(sl.kind, "fs");
        assert_eq!(schedule_links::list(&c).unwrap().len(), 1);
    }

    #[test]
    fn m1_deliveries_content_and_file_lists() {
        let c = db::open_in_memory().unwrap();
        let pr = projects::add(&c, "项目D", None, None).unwrap();
        let dl = deliveries::add_delivery(&c, &pr.id, "报审", "zip", "2026-07-01").unwrap();
        assert_eq!(dl.title, "报审");
        let di =
            deliveries::add_delivery_item(&c, &dl.id, &pr.id, "/a.dwg", "a.dwg", "施工图/a.dwg")
                .unwrap();
        assert_eq!(di.sent_name, "施工图/a.dwg");
        assert_eq!(
            deliveries::list_delivery_items(&c, &dl.id).unwrap().len(),
            1
        );
        assert_eq!(deliveries::list_deliveries(&c, &pr.id).unwrap().len(), 1);

        let cm = content::add_content_mark(
            &c,
            "peer1",
            "projects",
            "t1",
            "m1",
            "h1",
            "v1",
            "2026-07-01T00:00:00Z",
        )
        .unwrap();
        assert_eq!(cm.peer, "peer1");
        assert_eq!(content::list_content_marks(&c).unwrap().len(), 1);
        let r = content::add_content_receipt(&c, "peer1", "改了什么", "{}").unwrap();
        assert_eq!(r.title, "改了什么");
        content::undo_content_receipt(&c, &r.id).unwrap();

        let fl = file_lists::add_file_list(&c, &pr.id, "anchor-1", "清单1").unwrap();
        assert_eq!(fl.name, "清单1");
        let fli = file_lists::add_file_list_item(&c, &pr.id, &fl.id, "/b.dwg", "b.dwg").unwrap();
        assert_eq!(fli.name, "b.dwg");
        assert_eq!(
            file_lists::list_file_list_items(&c, &fl.id).unwrap().len(),
            1
        );
    }

    // -------- M2: 内容与协作 --------

    #[test]
    fn m2_knowledge_tree() {
        let c = db::open_in_memory().unwrap();
        let root = knowledge::add(&c, "根文档", None).unwrap();
        let child = knowledge::add(&c, "子文档", Some(&root.id)).unwrap();
        assert_eq!(child.parent_id.as_deref(), Some(root.id.as_str()));
        let grand = knowledge::add(&c, "孙文档", Some(&child.id)).unwrap();
        assert_eq!(knowledge::children(&c, Some(&root.id)).unwrap().len(), 1);
        assert_eq!(knowledge::children(&c, None).unwrap().len(), 1);
        // 不能挂到自己或后代
        assert!(knowledge::set_parent(&c, &root.id, Some(&root.id)).is_err());
        assert!(knowledge::set_parent(&c, &root.id, Some(&grand.id)).is_err());
        // 移到根
        let moved = knowledge::set_parent(&c, &grand.id, None).unwrap();
        assert!(moved.parent_id.is_none());
        // 排序 / 改名 / icon
        let s = knowledge::set_sort_order(&c, &child.id, 5.0).unwrap();
        assert_eq!(s.sort_order, 5.0);
        assert_eq!(
            knowledge::set_title(&c, &child.id, "新标题").unwrap().title,
            "新标题"
        );
        let ic = knowledge::set_icon_cover(&c, &child.id, Some("📄"), Some("c.png")).unwrap();
        assert_eq!(ic.icon.as_deref(), Some("📄"));
        // 删除
        knowledge::soft_delete(&c, &grand.id).unwrap();
        assert!(knowledge::get(&c, &grand.id).is_err());
    }

    #[test]
    fn m2_knowledge_versions_snapshot_and_restore() {
        let c = db::open_in_memory().unwrap();
        let d = knowledge::add(&c, "有版本", None).unwrap();
        knowledge::set_content(&c, &d.id, "v1-json", "第一版").unwrap();
        let snap = versions::snapshot_knowledge_doc(&c, &d.id, Some("第一版快照")).unwrap();
        assert_eq!(snap.content_text, "第一版");
        knowledge::set_content(&c, &d.id, "v2-json", "第二版").unwrap();
        assert_eq!(knowledge::get(&c, &d.id).unwrap().content_text, "第二版");
        let back = versions::restore_knowledge_version(&c, &snap.id).unwrap();
        assert_eq!(back.content_text, "第一版");
        assert_eq!(back.content.as_deref(), Some("v1-json"));
        let ren = versions::rename_knowledge_version(&c, &snap.id, "改名").unwrap();
        assert_eq!(ren.name.as_deref(), Some("改名"));
    }

    #[test]
    fn m2_review_status_and_participants() {
        let c = db::open_in_memory().unwrap();
        let p = projects::add(&c, "评审项目", None, None).unwrap();
        let rv = reviews::add(&c, &p.id, "局审").unwrap();
        assert_eq!(rv.status, "pending");
        assert_eq!(
            reviews::set_status(&c, &rv.id, "passed").unwrap().status,
            "passed"
        );
        assert!(reviews::set_status(&c, &rv.id, "bogus").is_err());
        assert_eq!(
            reviews::set_status(&c, &rv.id, "conditional")
                .unwrap()
                .status,
            "conditional"
        );
        let org = contacts::add_org(&c, "专家单位").unwrap();
        let ct = contacts::add_contact(&c, "专家甲", None, Some(&org.id)).unwrap();
        let pt = people::add(&c, "汇报人乙", None, None).unwrap();
        let a = reviews::add_participant(
            &c,
            &rv.id,
            Some(&ct.id),
            None,
            Some(r#"["评审专家"]"#),
            None,
        )
        .unwrap();
        assert_eq!(a.contact_id.as_deref(), Some(ct.id.as_str()));
        let b =
            reviews::add_participant(&c, &rv.id, None, Some(&pt.id), Some(r#"["汇报人"]"#), None)
                .unwrap();
        assert_eq!(b.person_id.as_deref(), Some(pt.id.as_str()));
        // 二选一校验
        assert!(reviews::add_participant(&c, &rv.id, None, None, None, None).is_err());
        assert!(
            reviews::add_participant(&c, &rv.id, Some(&ct.id), Some(&pt.id), None, None).is_err()
        );
        assert_eq!(reviews::list_participants(&c, &rv.id).unwrap().len(), 2);
        let s = reviews::set_participant_fields(
            &c,
            &a.id,
            Some(r#"["组长"]"#),
            Some("负责"),
            Some(1.0),
        )
        .unwrap();
        assert_eq!(s.roles, r#"["组长"]"#);
        reviews::delete_participant(&c, &b.id).unwrap();
        assert_eq!(reviews::list_participants(&c, &rv.id).unwrap().len(), 1);
    }

    #[test]
    fn m2_library_filters_and_tags_validation() {
        let c = db::open_in_memory().unwrap();
        let lt = library_types::add(&c, "行业标准").unwrap();
        let a = library::add(&c, "标准X", Some("JGJ 1"), "国家标准").unwrap();
        library::set_fields(
            &c,
            &a.id,
            &library::LibraryPatch {
                type_id: Some(lt.id.clone()),
                ..Default::default()
            },
        )
        .unwrap();
        let _b = library::add(&c, "标准Y", Some("JGJ 2"), "地方标准").unwrap();
        assert_eq!(
            library::filter(&c, Some(&lt.id), None, None).unwrap().len(),
            1
        );
        assert_eq!(
            library::filter(&c, None, None, Some("国家标准"))
                .unwrap()
                .len(),
            1
        );
        assert_eq!(library::filter(&c, None, None, None).unwrap().len(), 2);
        // tags 必须是 JSON 数组文本
        assert!(library::validate_tags("not-json").is_err());
        assert!(library::validate_tags(r#"["a"]"#).is_ok());
        assert!(library::set_fields(
            &c,
            &a.id,
            &library::LibraryPatch {
                tags: Some("bad".into()),
                ..Default::default()
            }
        )
        .is_err());
    }

    #[test]
    fn m2_todo_subtasks_reminders() {
        let c = db::open_in_memory().unwrap();
        let p = projects::add(&c, "TODO项目", None, None).unwrap();
        let t = todos::add(&c, "父待办", Some(&p.id)).unwrap();
        let sub = todos::add_subtask(&c, &t.id, "子待办").unwrap();
        assert_eq!(sub.parent_id.as_deref(), Some(t.id.as_str()));
        assert_eq!(sub.project_id.as_deref(), Some(p.id.as_str()));
        assert_eq!(todos::list_children(&c, &t.id).unwrap().len(), 1);
        let acked = todos::ack_remind(&c, &t.id).unwrap();
        assert!(acked.remind_ack.is_some());
        let sn = todos::snooze_remind(&c, &t.id, "2026-08-01T09:00:00Z").unwrap();
        assert_eq!(sn.remind_snooze.as_deref(), Some("2026-08-01T09:00:00Z"));
    }

    // -------- M3: 画布与文件 --------

    #[test]
    fn m3_canvas_colors_notes_cards_lines_times() {
        let c = db::open_in_memory().unwrap();
        let p = projects::add(&c, "画布项目", None, None).unwrap();
        // canvas_colors: upsert 同一个 node_key
        let col = canvas::set_color(&c, &p.id, "project:1", "#ff0000").unwrap();
        assert_eq!(col.color, "#ff0000");
        let col2 = canvas::set_color(&c, &p.id, "project:1", "#00ff00").unwrap();
        assert_eq!(col2.id, col.id);
        assert_eq!(col2.color, "#00ff00");
        assert_eq!(canvas::list_colors(&c, &p.id).unwrap().len(), 1);
        assert_eq!(
            canvas::color_of(&c, &p.id, "project:1")
                .unwrap()
                .unwrap()
                .color,
            "#00ff00"
        );
        assert!(canvas::set_color(&c, &p.id, "project:1", "  ").is_err());
        // canvas_notes
        let n = canvas::set_note(
            &c,
            &p.id,
            "project:1",
            "这个文件夹是怎么来的",
            Some(r#"["p1"]"#),
        )
        .unwrap();
        assert_eq!(n.note, "这个文件夹是怎么来的");
        assert_eq!(canvas::list_notes(&c, &p.id).unwrap().len(), 1);
        // canvas_cards
        let card = canvas::add_card(&c, &p.id, "文字卡片").unwrap();
        assert_eq!(card.content, "文字卡片");
        let patched = canvas::set_card_fields(
            &c,
            &card.id,
            &canvas::CardPatch {
                color: Some("#123456".into()),
                anchor: Some("project:1".into()),
                dx: Some(10.0),
                dy: Some(20.0),
                collapsed: Some(true),
                kind: Some("text".into()),
                todo_id: Some("todo-1".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(patched.color.as_deref(), Some("#123456"));
        assert_eq!(patched.dx, 10.0);
        assert!(patched.collapsed);
        assert_eq!(patched.kind.as_deref(), Some("text"));
        assert_eq!(canvas::list_cards(&c, &p.id).unwrap().len(), 1);
        canvas::delete_card(&c, &card.id).unwrap();
        assert!(canvas::get_card(&c, &card.id).is_err());
        // canvas_lines
        let line = canvas::add_line(&c, &p.id, "project:1", "topic:2", Some("依赖"), None).unwrap();
        assert_eq!(line.arrow, "end");
        assert_eq!(line.label, "依赖");
        assert!(canvas::add_line(&c, &p.id, "x", "x", None, None).is_err());
        assert!(canvas::add_line(&c, &p.id, "a", "b", None, Some("bogus")).is_err());
        let l2 = canvas::set_line_fields(&c, &line.id, Some("改标签"), Some("both"), Some("#00f"))
            .unwrap();
        assert_eq!(l2.arrow, "both");
        assert_eq!(canvas::list_lines(&c, &p.id).unwrap().len(), 1);
        canvas::delete_line(&c, &line.id).unwrap();
        // canvas_times
        let t = canvas::set_time(
            &c,
            &p.id,
            "project:1",
            Some("2026-07-01"),
            Some(true),
            Some("节点日期"),
            Some(1.0),
            Some(2.0),
        )
        .unwrap();
        assert_eq!(t.day.as_deref(), Some("2026-07-01"));
        assert!(t.timeline);
        assert_eq!(t.ord, Some(1.0));
        assert_eq!(t.pin, Some(2.0));
        let t2 =
            canvas::set_time(&c, &p.id, "project:1", None, None, None, None, Some(9.0)).unwrap();
        assert_eq!(t2.id, t.id);
        assert_eq!(t2.day.as_deref(), Some("2026-07-01"));
        assert_eq!(t2.pin, Some(9.0));
        assert_eq!(canvas::list_times(&c, &p.id).unwrap().len(), 1);
    }

    #[test]
    fn m3_file_refs_storage_and_desk_items() {
        let c = db::open_in_memory().unwrap();
        let p = projects::add(&c, "文件项目", None, None).unwrap();
        let topic = topics::add_topic(&c, &p.id, "基础资料", None).unwrap();
        // file_refs
        let f = file_refs::add_file_ref(
            &c,
            &p.id,
            "D:/proj/a.dwg",
            "a.dwg",
            false,
            Some(&topic.id),
            None,
        )
        .unwrap();
        assert_eq!(f.name, "a.dwg");
        assert!(!f.is_dir);
        assert_eq!(file_refs::list_file_refs(&c, &p.id).unwrap().len(), 1);
        assert_eq!(
            file_refs::list_file_refs_in_topic(&c, &topic.id)
                .unwrap()
                .len(),
            1
        );
        let f2 = file_refs::set_file_ref_fields(
            &c,
            &f.id,
            &file_refs::FileRefPatch {
                note: Some("主图".into()),
                sort_order: Some(3.0),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(f2.note.as_deref(), Some("主图"));
        assert_eq!(f2.sort_order, 3.0);
        file_refs::delete_file_ref(&c, &f.id).unwrap();
        assert!(file_refs::list_file_refs(&c, &p.id).unwrap().is_empty());
        // storage_locations
        let s = storage_locations::add_storage_location(
            &c,
            &p.id,
            "local",
            "本地",
            "file:///D:/proj",
            None,
        )
        .unwrap();
        assert_eq!(s.kind, "local");
        assert!(storage_locations::add_storage_location(&c, &p.id, "ftp", "x", "y", None).is_err());
        let s2 =
            storage_locations::set_storage_location_fields(&c, &s.id, Some("改个名"), None, None)
                .unwrap();
        assert_eq!(s2.name, "改个名");
        assert_eq!(
            storage_locations::list_storage_locations(&c, &p.id)
                .unwrap()
                .len(),
            1
        );
        // desk_items
        let d = desk::add_desk_item(
            &c,
            "D:/desk/x.pdf",
            "x.pdf",
            Some(1024),
            false,
            "drop",
            None,
            false,
        )
        .unwrap();
        assert_eq!(d.status, "new");
        assert!(desk::add_desk_item(&c, "p", "p", None, false, "bogus", None, false).is_err());
        assert_eq!(desk::list_desk_items(&c, Some("new")).unwrap().len(), 1);
        let placed =
            desk::place_desk_item(&c, &d.id, "滨江新区控规 › 02 基础资料", Some(&p.id), None)
                .unwrap();
        assert_eq!(placed.status, "placed");
        assert_eq!(
            placed.placed_to.as_deref(),
            Some("滨江新区控规 › 02 基础资料")
        );
        let arch = desk::archive_desk_item(&c, &d.id).unwrap();
        assert_eq!(arch.status, "archived");
        let sum = desk::desk_summary(&c).unwrap();
        assert_eq!(sum.len(), 1);
        assert_eq!(sum[0].1, 1);
        assert_eq!(desk::desk_pending_count(&c).unwrap(), 0);
        assert!(desk::set_desk_status(&c, &d.id, "bogus").is_err());
    }

    #[test]
    fn m3_attachments_and_thumbnails() {
        let tmp = std::env::temp_dir().join(format!("anxu_m3_{}", uuid::Uuid::new_v4()));
        let dir = tmp.join("attachments");
        // save_bytes：同内容同文件名（幂等）
        let a = attachments::save_bytes(&dir, b"hello", Some("txt")).unwrap();
        let b = attachments::save_bytes(&dir, b"hello", Some("txt")).unwrap();
        assert_eq!(a, b);
        assert!(dir.join(&a).exists());
        let a2 = attachments::save_bytes(&dir, b"world", Some("txt")).unwrap();
        assert_ne!(a, a2);
        // prune：只留 a
        let removed = attachments::prune_attachments(&dir, std::slice::from_ref(&a)).unwrap();
        assert_eq!(removed, vec![a2.clone()]);
        assert!(dir.join(&a).exists());
        assert!(!dir.join(&a2).exists());
        // import_file
        let src = tmp.join("note.md");
        std::fs::write(&src, b"# hi").unwrap();
        let imported = attachments::import_file(&dir, &src).unwrap();
        assert!(imported.ends_with(".md"));
        assert!(dir.join(&imported).exists());
        // image thumbnail：生成 1x1 png 再缩略
        let imgp = tmp.join("dot.png");
        let img = image::RgbaImage::from_pixel(400, 300, image::Rgba([255, 0, 0, 255]));
        img.save(&imgp).unwrap();
        let th = attachments::image_thumbnail(&imgp, &tmp.join("thumbs")).unwrap();
        assert!(th.exists());
        let dim = image::image_dimensions(&th).unwrap();
        assert!(dim.0 <= 200 && dim.1 <= 200);
        assert!(attachments::image_thumbnail(&src, &tmp.join("thumbs")).is_err());
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn m3_file_lists_completion() {
        let c = db::open_in_memory().unwrap();
        let p = projects::add(&c, "清单项目", None, None).unwrap();
        let fl = file_lists::add_file_list(&c, &p.id, "anchor-x", "初始").unwrap();
        let fl2 = file_lists::rename_file_list(&c, &fl.id, "改名了").unwrap();
        assert_eq!(fl2.name, "改名了");
        assert_eq!(
            file_lists::list_file_lists_by_anchor(&c, "anchor-x")
                .unwrap()
                .len(),
            1
        );
        let it = file_lists::add_file_list_item(&c, &p.id, &fl.id, "/a.dwg", "a.dwg").unwrap();
        let it2 = file_lists::set_file_list_item_fields(&c, &it.id, Some("/b.dwg"), Some("b.dwg"))
            .unwrap();
        assert_eq!(it2.name, "b.dwg");
        assert_eq!(file_lists::count_file_list_items(&c, &fl.id).unwrap(), 1);
        file_lists::delete_file_list_cascade(&c, &fl.id).unwrap();
        assert!(file_lists::list_file_lists(&c, &p.id).unwrap().is_empty());
        assert!(file_lists::list_file_list_items(&c, &fl.id)
            .unwrap()
            .is_empty());
    }

    #[test]
    fn m3_all_tables_created() {
        let c = db::open_in_memory().unwrap();
        let mut st = c
            .prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")
            .unwrap();
        let names: Vec<String> = st
            .query_map([], |r| r.get(0))
            .unwrap()
            .map(|r| r.unwrap())
            .collect();
        for t in [
            "canvas_colors",
            "canvas_notes",
            "canvas_cards",
            "canvas_lines",
            "canvas_times",
            "file_refs",
            "storage_locations",
            "desk_items",
        ] {
            assert!(names.contains(&t.to_string()), "缺表 {t}");
        }
        assert_eq!(names.len(), 36, "28 + 8 (M3)");
    }
}
