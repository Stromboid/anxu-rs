# 架构

## 概览

```
anxu-cli  (bin `anxu`)   clap 4，子命令路由；输出 JSON / TSV
     │
     └─ anxu-core      领域模型 + SQLite 持久层（rusqlite, bundled）
            ├── models.rs     Project / Todo / KnowledgeDoc / Contact / LibraryItem / Review …
            ├── db.rs         SCHEMA（28 张表）· open / open_in_memory · migrate
            ├── projects.rs   add · get · list · set_progress · set_status · soft_delete
            ├── todos.rs      add · get · list · set_done · pending_count
            ├── knowledge.rs  add · get · list · set_content · search
            ├── contacts.rs   add_org · add_contact · list_contacts
            ├── library.rs    add · get · list · search
            ├── reviews.rs    add · list_for_project · set_status · 评审参与人 CRUD
            ├── people.rs · project_links.rs · versions.rs · library_types.rs
            ├── topics.rs · quick_notes.rs · schedule_links.rs
            ├── deliveries.rs · file_lists.rs · content.rs · version_groups.rs  (M1 新 17 张表)
            └── …
```

## 设计要点

- **单一数据文件**：`anxu.db`（SQLite，WAL 模式，外键 ON）。表名/列名来自对案序 2.4.1 `projecthub.db` 的逆向（40 张表）；本重写目前实现了其中 28 张（M0 时 10 张，M1 新增 17 张，M2 新增 review_participants）。
- **软删除**：`deleted_at`（TEXT，NULL = 未删除），与原版一致。
- **ID**：UUID v4 文本。原版也是 TEXT 主键。
- **时间**：ISO-8601 UTC 字符串 `YYYY-MM-DDTHH:MM:SSZ`，字段 `created_at` / `updated_at`。
- **状态约束**：`deal_status ∈ {negotiating, won, lost, paused}`，`progress ∈ [0,100]`，`library status ∈ {current, abolished, replaced}` —— 与案序 CHECK 约束相同。
- **错误**：`AnxuError`（thiserror）；CLI 把错误打到 stderr 并 exit 1。

## 数据模型（已实现部分）

| 表 | 用途 | 原版列（截选） |
|---|---|---|
| stages | 阶段 | name, color, sort_order, progress |
| projects | 项目 | code, name, client, stage_id, deal_status, progress, start_date, due_date, address, description, parent_id |
| todos | 待办 | project_id, title, note, done, done_at, due_date, important, priority, sort_order |
| knowledge_docs | 知识库文档 | parent_id, title, icon, content, content_text, sort_order |
| organizations / contacts | 通讯录 | name, org_id, title, phone, tel, email, wechat, note |
| library_items | 资料库 | code, title, category, status, replaced_by, issuer, effective_date, region, tags |
| project_reviews | 评审 | project_id, stage_id, level, status, review_date, location, opinion, sort_order |
| review_participants | 评审参与人 | review_id, contact_id, person_id, roles, note, sort_order |
| version_groups | 版本组 | project_id, name |
| app_settings | 设置 | key, value |

完整字段见 `docs/SCHEMA.md`（原版 40 张表 DDL 摘要）与 `crates/anxu-core/src/db.rs` 的 `SCHEMA` 常量。

## 未实现（范围外）

原版还有：Tauri UI 与 14 个路由、画布（canvas_*）、附件、局域网「附近同事」传输、云同步（/v1/sync/push|pull）、
内置 MCP 服务（端口 37300）、账号 + E2E 加密、免费版限额、自动更新等。
本仓库只重写了**领域数据层 + 命令行**，其余在 `docs/DECISIONS.md` 标为 out of scope。