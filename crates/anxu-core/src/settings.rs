//! M4.4: 应用设置 app_settings —— 主题 / 免费版限额 / 备份入口 / 通用键值。
use crate::db::now;
use crate::error::{AnxuError, Result};
use rusqlite::{params, Connection};
use serde_json::{json, Value};

/// 原版免费版限额（report §4.4）：projects 5、subprojects 5、docs 20、
/// libraryItems 30、reviews 10、versionGroups 10、shapes 3、projectTypes 2。
pub const FREE_LIMITS: &[(&str, i64)] = &[
    ("projects", 5),
    ("subprojects", 5),
    ("docs", 20),
    ("libraryItems", 30),
    ("reviews", 10),
    ("versionGroups", 10),
    ("shapes", 3),
    ("projectTypes", 2),
];

/// 主题：system（跟随终端）/ light / dark。TUI 只做 dark/light。
pub const THEMES: &[&str] = &["system", "light", "dark"];

/// 读一个 app_settings 键的原始值；不存在返回 None。
pub fn get_setting(conn: &Connection, key: &str) -> Result<Option<String>> {
    let mut st =
        conn.prepare("SELECT value FROM app_settings WHERE key = ?1 AND deleted_at IS NULL")?;
    let mut rows = st.query(params![key])?;
    if let Some(r) = rows.next()? {
        Ok(Some(r.get(0)?))
    } else {
        Ok(None)
    }
}

/// 写一个 app_settings 键（upsert）。
pub fn set_setting(conn: &Connection, key: &str, value: &str) -> Result<()> {
    if key.trim().is_empty() {
        return Err(AnxuError::Invalid("设置键不能为空".into()));
    }
    let t = now();
    conn.execute(
        "INSERT INTO app_settings (key, value, created_at, updated_at) VALUES (?1, ?2, ?3, ?3)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at, deleted_at = NULL",
        params![key, value, t],
    )?;
    Ok(())
}

/// 删除一个 app_settings 键。
pub fn delete_setting(conn: &Connection, key: &str) -> Result<bool> {
    let n = conn.execute("DELETE FROM app_settings WHERE key = ?1", params![key])?;
    Ok(n > 0)
}

/// 列出所有 app_settings 键值对（按键排序）。
pub fn list_settings(conn: &Connection) -> Result<Vec<(String, String)>> {
    let mut st =
        conn.prepare("SELECT key, value FROM app_settings WHERE deleted_at IS NULL ORDER BY key")?;
    let rows = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

/// 当前主题（"system" / "light" / "dark"），缺省 system。
pub fn theme(conn: &Connection) -> Result<String> {
    let v = get_setting(conn, "theme")?.unwrap_or_else(|| "\"system\"".into());
    // 值可能是 JSON 字符串（带引号）也可能是裸字符串。
    let parsed: String = serde_json::from_str(&v).unwrap_or_else(|_| v.trim().to_string());
    Ok(if THEMES.contains(&parsed.as_str()) {
        parsed
    } else {
        "system".into()
    })
}

/// 设置主题；非法值报错。
pub fn set_theme(conn: &Connection, theme: &str) -> Result<String> {
    if !THEMES.contains(&theme) {
        return Err(AnxuError::Invalid(format!(
            "主题只能是 {THEMES:?}，收到 {theme}"
        )));
    }
    set_setting(conn, "theme", &json!(theme).to_string())?;
    Ok(theme.to_string())
}

/// 免费版限额表：返回 [(名称, 上限)] 的 JSON 数组。
pub fn limits() -> Value {
    Value::Array(
        FREE_LIMITS
            .iter()
            .map(|(k, v)| json!({"name": k, "limit": v}))
            .collect(),
    )
}

/// 当前各限额的使用量（对象，与 FREE_LIMITS 同名）。
pub fn limit_usage(conn: &Connection) -> Result<Vec<(String, i64, i64)>> {
    let q = |sql: &str| -> Result<i64> {
        let n: i64 = conn.query_row(sql, [], |r| r.get(0))?;
        Ok(n)
    };
    let mut out = Vec::new();
    for (name, limit) in FREE_LIMITS {
        let used = match *name {
            "projects" => {
                q("SELECT COUNT(*) FROM projects WHERE deleted_at IS NULL AND parent_id IS NULL")?
            }
            "subprojects" => q(
                "SELECT COUNT(*) FROM projects WHERE deleted_at IS NULL AND parent_id IS NOT NULL",
            )?,
            "docs" => q("SELECT COUNT(*) FROM knowledge_docs WHERE deleted_at IS NULL")?,
            "libraryItems" => q("SELECT COUNT(*) FROM library_items WHERE deleted_at IS NULL")?,
            "reviews" => q("SELECT COUNT(*) FROM project_reviews WHERE deleted_at IS NULL")?,
            "versionGroups" => q("SELECT COUNT(*) FROM version_groups WHERE deleted_at IS NULL")?,
            "shapes" => q("SELECT COUNT(*) FROM canvas_cards WHERE deleted_at IS NULL")?,
            "projectTypes" => q("SELECT COUNT(*) FROM library_types WHERE deleted_at IS NULL")?,
            _ => 0,
        };
        out.push((name.to_string(), used, *limit));
    }
    Ok(out)
}

/// 备份入口：把当前数据库 VACUUM INTO 到一个目标路径。
pub fn backup_to(conn: &Connection, path: &std::path::Path) -> Result<()> {
    if path.exists() {
        return Err(AnxuError::Invalid(format!(
            "备份目标已存在：{}",
            path.display()
        )));
    }
    let s = path.to_string_lossy().replace('\'', "''");
    conn.execute_batch(&format!("VACUUM INTO '{}'", s))?;
    let t = now();
    set_setting(conn, "lastBackup", &json!(t).to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    #[test]
    fn settings_get_set_and_theme() {
        let c = db::open_in_memory().unwrap();
        assert!(get_setting(&c, "theme").unwrap().is_none());
        assert_eq!(theme(&c).unwrap(), "system");
        set_theme(&c, "dark").unwrap();
        assert_eq!(theme(&c).unwrap(), "dark");
        assert!(set_theme(&c, "neon").is_err());
        assert_eq!(get_setting(&c, "theme").unwrap().unwrap(), "\"dark\"");
        set_setting(&c, "customKey", "v").unwrap();
        let all = list_settings(&c).unwrap();
        assert!(all.iter().any(|(k, _)| k == "customKey"));
        assert!(delete_setting(&c, "customKey").unwrap());
    }

    #[test]
    fn limits_usage_counts_projects() {
        let c = db::open_in_memory().unwrap();
        crate::projects::add(&c, "甲", None, None).unwrap();
        let u = limit_usage(&c).unwrap();
        let (_, used, limit) = u.iter().find(|(n, _, _)| n == "projects").unwrap();
        assert_eq!((*used, *limit), (1, 5));
        assert_eq!(limits().as_array().unwrap().len(), FREE_LIMITS.len());
    }

    #[test]
    fn backup_creates_file() {
        let c = db::open_in_memory().unwrap();
        crate::projects::add(&c, "备份测试", None, None).unwrap();
        let dir = std::env::temp_dir().join(format!("anxu_backup_test_{}", crate::db::new_id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("anxu-backup.db");
        backup_to(&c, &p).unwrap();
        assert!(p.exists() && p.metadata().unwrap().len() > 0);
        assert!(backup_to(&c, &p).is_err());
        assert!(get_setting(&c, "lastBackup").unwrap().is_some());
    }
}
