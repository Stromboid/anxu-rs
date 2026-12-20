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
}
