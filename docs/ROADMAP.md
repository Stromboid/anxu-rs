# anxu-rs 功能补齐排期（Roadmap）

> 依据：`docs/FUNCTIONAL-GAP.md`（2026-12-20 功能差距审查）。基线：anxu-rs `7d34a4f`。
> 估算单位：**人日**（1 人全职）。假设熟悉本仓库，无外部依赖。

## 总览

| 阶段 | 目标 | 工期 | 累计 |
|---|---|---|---|
| M0 · 基线修正 | 文档纠错 + 现有域字段/命令补齐 | 3 d | 3 d |
| M1 · 数据模型补齐 | 缺列 + 关系表 + 名称类表 | 5 d | 8 d |
| M2 · 内容与协作 | 知识库树/版本、评审流转、资料库类型与引用 | 6 d | 14 d |
| M3 · 画布与文件 | 画布五表、file_refs、附件、文件列表 | 7 d | 21 d |
| M4 · 界面 | TUI 或 Tauri GUI（14 个页面里的核心页） | 10 d | 31 d |
| M5 · 协作与云 | 内置 MCP（自用取舍后只做它）+ 补 4 个页面：地图/笔记/案头/智能体 | 20 d → 实做 1 项 | 51 d |

总计约 **51 人日**（≈ 2.5 个月，1 人）。M0–M2 是「把已覆盖的领域做对」，M3–M5 是实现原版剩下的能力。

---

## M0 · 基线修正（3 d，立刻做）

> 状态：**已完成**（M0.1–M0.6 全部落地，`cargo test` 13 passed）。

| # | 事项 | 交付 | 估时 |
|---|---|---|---|
| 0.1 | 修文档矛盾：三处「9 张表」→ 10 张；README「知识库文档树」改写 | README/ARCHITECTURE/DECISIONS | 0.2 d |
| 0.2 | `project_reviews` 缺列：review_date, location, opinion, sort_order；去掉原版没有的 `note`（迁移 `note`→`opinion`） | db.rs + 迁移 | 0.5 d |
| 0.3 | `app_settings` 加 created_at/updated_at/deleted_at；`projects` 加 owner_id/lng/lat；`knowledge_docs` 加 cover；`contacts` 加 extra | db.rs | 0.5 d |
| 0.4 | `todos` 补 assignee_id, start_date, progress, stage_id, assignees, remind*, tags, parent_id, start_time, end_time | db.rs | 0.5 d |
| 0.5 | 既有域补 update 命令：project set（stage/owner/dates/address）、todo set（due_date/priority/important）、contact set、library set（status/replaced_by/issuer） | cli | 1.2 d |
| 0.6 | 回归测试：每个新字段一条 roundtrip 测试 | tests | 0.6 d |

**退出标准**：`cargo test` 全绿；`docs/FUNCTIONAL-GAP.md` §3 表里的「缺列」全部清零。

## M1 · 数据模型补齐（5 d）

> 状态：**已完成**（M1.1–M1.6 全部落地，17 张新表 + 基础 CRUD + CLI 子命令；`cargo test` 20 passed）。

| # | 事项 | 表 | 估时 |
|---|---|---|---|
| 1.1 | `people` 人员 + `project_members` 项目成员（role） | 2 张 | 1 d |
| 1.2 | `project_contacts`（项目↔联系人）、`project_library`（项目↔资料） | 2 张 | 1 d |
| 1.3 | `version_members`、`knowledge_versions` | 2 张 | 1 d |
| 1.4 | `library_types`（资料类型）+ `library_items.type_id` 接线 | 1 张 | 0.5 d |
| 1.5 | `topics`、`web_links`、`quick_notes`、`schedule_links` | 4 张 | 1 d |
| 1.6 | `content_marks`、`content_receipts`、`deliveries`、`delivery_items`、`file_lists`、`file_list_items` | 6 张 | 0.5 d |

**退出标准**：40 张表里可独立于文件系统的部分全部建表 + 基础 CRUD；覆盖率 10 → 27 张（本阶段新增 17 张）。余下 13 张：`review_participants`（M2.3 已补，见 M2）、画布 5 张 + file_refs/storage_locations/desk_items（M3）、3 张同步表 + `_sqlx_migrations`（M5）。

## M2 · 内容与协作（6 d）

> 状态：**已完成**（M2.1–M2.5 全部落地，新增 review_participants 表 + 树/版本/流转/筛选/提醒；`cargo test` 25 passed）。

| # | 事项 | 说明 | 估时 |
|---|---|---|---|
| 2.1 | 知识库文档树 | `knowledge add --parent`、move、排序、icon/cover | 1 d |
| 2.2 | 知识库版本 | knowledge_versions 快照 + 回滚命令 | 1 d |
| 2.3 | 评审全流程 | review status 流转 pending→passed/conditional/failed；review_date/location/opinion；review_participants | 1.5 d |
| 2.4 | 资料库补全 | tags、issuer、effective_date、region、replaced_by 可写；按类型筛选 | 1 d |
| 2.5 | 待办增强 | 提醒 remind/remind_ack/remind_snooze、子待办 parent_id、tags、assignees | 1.5 d |

**退出标准**：FUNCTIONAL-GAP §4 表里的「行为差异」逐条消除（不含文件/画布）。

**完成情况**：2.1 文档树（add --parent / move / sort / rename / icon / children / delete）；2.2 快照 + 回滚（knowledge version add 自动快照 / restore / rename）；2.3 评审（review status 校验、review participant CRUD、review_participants 表）；2.4 资料库（list --type-id/--status/--category、tags 校验）；2.5 待办（remind_ack / remind_snooze、todo sub/children/ack/snooze）。

## M3 · 画布与文件（7 d）

> 状态：**已完成**（M3.1–M3.5 全部落地，新增 8 张表 + attachments；`cargo test` 30 passed）。

| # | 事项 | 表/命令 | 估时 |
|---|---|---|---|
| 3.1 | 画布五表：canvas_colors / canvas_notes / canvas_cards / canvas_lines / canvas_times | 5 张 | 2 d |
| 3.2 | `file_refs`、`storage_locations`、`desk_items` | 3 张 | 1.5 d |
| 3.3 | 附件与缩略图 | 本地路径读写、image 缩略图 | 1.5 d |
| 3.4 | 文件列表 file_lists / file_list_items | CRUD | 1 d |
| 3.5 | 案头 desk_* 基础（desk_items 的 list/place/archive） | CLI | 1 d |

**退出标准**：40 张表里与文件无关的全部建表；`anxu` 能列出/放置案头条目。

**完成情况**：3.1 `canvas.rs`（color/note upsert、card add/set/delete、line add/set/delete、time set/list）；3.2 `file_refs.rs` / `storage_locations.rs` / `desk.rs`；3.3 `attachments.rs`（save_bytes/import_file/prune_attachments/image_thumbnail，image crate，长边 200px PNG）；3.4 `file_lists` 补全（rename/by-anchor/cascade delete/item set/count）；3.5 `desk add|list|summary|place|archive|status|note|delete`。表覆盖 28 → 36/40（余 local_state / sync_incoming / sync_outbox 属 M5）。

## M4 · 界面（10 d）

> 状态：**已完成**（M4.1–M4.5 全部落地，新增 `crates/anxu-tui`；`cargo test --workspace` 44 passed，其中 TUI 11 + settings 3）。

| # | 事项 | 估时 |
|---|---|---|
| 4.1 | 选型：终端 TUI（ratatui 0.30 + crossterm 0.29）→ 新建 `crates/anxu-tui` | 0.5 d |
| 4.2 | 项目 / 待办 / 知识库 / 资料库 / 通讯录 / 评审 六页 | 4 d |
| 4.3 | 画布页 + 工作台 | 3 d |
| 4.4 | 设置页（限额、主题、备份入口） | 1.5 d |
| 4.5 | 打包（Windows exe）| 1 d |

**完成情况**：4.1 `anxu-tui`（`--db`、9 页导航、Tab/←→/↑↓/Enter/f/n/p/r/t/b/q 按键）；4.2 六页列表 + Enter 详情面板 + 待办筛选（全部/未完成/已完成）；4.3 工作台 7 项统计 + 画布页（卡片/连线/备注/时间线，n/p 切项目，Enter 详情）；4.4 `settings.rs`（app_settings 读写、theme、FREE_LIMITS 8 项 + 用量、backup_to VACUUM INTO）+ 设置页；4.5 release 构建三只 exe（`anxu` / `anxu-tui`）。`cargo fmt --check` + `clippy -D warnings` 全绿。

## M5 · 协作与云（20 d，最难，可最后做）

| # | 事项 | 原版证据 | 估时 |
|---|---|---|---|
| 5.1 | 内置 MCP 服务（端口 37300、mcp_* 7 命令） | report §4.5 | 3 d |
| 5.2 | 局域网 nearby（身份密钥 32 字节、握手、数据校验、nearby_* 15 命令） | 第二轮 §J | 5 d |
| 5.3 | 云同步（/v1/sync/push|pull、sync_outbox / sync_incoming、local_state） | 第二轮 §D | 5 d |
| 5.4 | 账号 + E2E 加密（PBKDF2-SHA256 600000 次、AES-GCM、recovery、keyVersion） | 第二轮 §C | 4 d |
| 5.5 | 免费版限额 / 付费 / 试用 / 兑换码 | 第二轮 §F | 2 d |
| 5.6 | 自动更新（updater / minisign） | report §4.2 | 1 d |

**注**：5.3/5.4/5.5 依赖原版服务端 API（api.anxuapp.com）——重写无法调用原版账号体系，需自建后端或放弃云功能。

**自用取舍（2026-12-20，用户拍板）**：只做 **5.1 内置 MCP 服务**，并补 M4 留下的 **4 个页面**（地图 / 笔记 / 案头 / 智能体）。**暂缓**：5.2 nearby、5.3 云同步、5.6 自动更新；**不做**：5.4 账号 E2E、5.5 免费版限额 / 付费。

**完成情况（M5）**：
- 5.1 内置 MCP 服务：新增 anxu-core/src/mcp.rs（JSON-RPC 2.0：initialize / tools/list / tools/call；8 个工具 = 6 只读 + 2 写 anxu_add_todo / anxu_add_knowledge；mcpMode off/read/write 默认 off、mcpPort 默认 37300、mcpToken 自动生成可换；Bearer token 鉴权 401；serve_blocking 前台 HTTP）。CLI anxu mcp status|mode|port|token|rotate|config|serve。TUI 智能体页（状态/权限/端口/令牌/请求数；s 启停 · m 切权限 · k 换令牌 · c 客户端配置）+ mcp_server.rs（tiny_http 后台线程）。
- 笔记页：quick_notes 加 color（7 色）/ pinned_at / to_todo；CLI note color|pin|totodo；TUI 笔记页 a 新建 · p 置顶 · c 换色 · d 删除 · o 转待办。
- 案头页：TUI 案头页 f 筛选 · g 放好 · a 归档 · Enter 详情。
- 地图页：按项目 lng/lat 排序的定位项目 + 未定位项目（不联网，无瓦片）。
- 测试：cargo test --workspace 59 passed（anxu-core 41 + anxu-tui 18）；fmt / clippy 全绿。
- 40 张表仍 36/40（local_state / sync_incoming / sync_outbox 随云同步暂缓）。

## 暂缓 / 不做（M5 收口）

| # | 事项 | 结论 |
|---|---|---|
| 5.2 | 局域网 nearby | 暂缓（自用单机价值低） |
| 5.3 | 云同步 | 暂缓（依赖原版服务端） |
| 5.4 | 账号 + E2E | 不做 |
| 5.5 | 免费版限额 / 付费 / 试用 / 兑换码 | 不做 |
| 5.6 | 自动更新（updater / minisign） | 暂缓（原版签名公钥/域名用不上） |

---

## 关键路径与依赖

```
M0 ──► M1 ──► M2 ──► M4
        └──► M3 ──┘
M5 可与 M2/M3 并行（独立模块）
```

- M2 依赖 M1 的 `version_members`、`review_participants`、`library_types`。
- M4 依赖 M2/M3 的数据层。
- M5 独立，但 5.3–5.5 需要服务端（原版 api.anxuapp.com 不可复用）。

## 若只给 1 周（建议顺序）

1. M0 全部（3 d）
2. M1 的 1.1–1.4（people / project_members / project_contacts / project_library / version_members / knowledge_versions / library_types，3.5→折半）
3. 时间够再开 M2.1 文档树。

## 不做 / 暂缓

- 原版 63 个迁移的完整历史重放（只需终态 schema）。
- 原版 Tauri 插件（dialog/opener/updater/webview）原样照搬；重写自选。
- 云端账号体系（如需，自建后端，非本轮排期）。

---

参考：`docs/FUNCTIONAL-GAP.md` §2–§6 · `report.md` §4 · 第二轮 §C–G · 第三轮 §J。