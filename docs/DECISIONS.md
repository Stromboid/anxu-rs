# 设计决策 (ADR)

## ADR-001: 目标与范围 — 只做 CLI + 核心领域层
Status: accepted (2026-12-20)
Context: 原版 案序 2.4.1 是 Tauri 桌面应用（Rust 后端 + React 前端 + SQLite）。完整重写含 UI、云同步、MCP、局域网传输等，工作量远超一次会话。
Decision: 本轮交付纯 Rust 的「核心 + CLI」：anxu-core 库 + anxu-cli 二进制，覆盖 6 个领域（项目/待办/知识库/通讯录/资料库/评审）。
Consequences: 无 GUI、无同步/网络功能；后续可以在此之上加 Http 服务或 Tauri GUI。

## ADR-002: 数据层用 SQLite（rusqlite bundled）
Status: accepted (2026-12-20)
Context: 原版数据文件是 SQLite（sqlx），40 张表、63 个迁移；字段名是事实标准。
Decision: rusqlite 0.37 + bundled SQLite；schema 用 `execute_batch` 建表（IF NOT EXISTS）。只建已实现的 36 张表（M0 10 张 + M1 17 张 + M2 review_participants + M3 8 张）。
Consequences: 不需要 sqlx 的异步与编译期检查；单文件数据库方便分发。

## ADR-003: 沿用原版字段名、约束与软删除
Status: accepted (2026-12-20)
Context: 逆向报告记录了 projects.status CHECK、progress 0–100 等约束与 deleted_at 软删除。
Decision: 字段名/CHECK 约束逐条沿用；软删除列 `deleted_at`；时间用 ISO-8601 UTC 字符串；主键 UUID v4。
Consequences: 读取原版数据文件在 schema 上兼容（未实现表忽略）。

## ADR-004: 不实现云同步 / MCP / 局域网 / 账号加密
Status: accepted (2026-12-20)
Context: 逆向发现 /v1/sync/push|pull、PBKDF2-SHA256+AES-GCM 的 E2E、本地 MCP（端口 37300）、nearby 身份密钥（32 字节 BCryptGenRandom）等，复杂度很高。
Decision: 本轮不做；在 ARCHITECTURE.md 的「未实现」列表说明。
Consequences: 与云账号解耦，纯本地。

## ADR-005: 仓库放 GitHub 公开仓库 735876214/anxu-rs
Status: accepted (2026-12-20)
Context: 用户要求「在 GitHub 上构建一个新仓库，用 Rust 重写本项目」。
Decision: 新建公开仓库 `735876214/anxu-rs`，本地 clone 位于 `C:\Users\qingr\WorkBuddy\codebudy\anxu-rs`。
Consequences: 见 GitHub。

## ADR-006: M2 内容与协作语义
Status: accepted (2026-12-20)
Context: M1 建好了表但行为上仍缺「树 / 版本 / 状态流转 / 筛选 / 提醒」。
Decision:
- 知识库文档树：`knowledge add --parent`、`move`（`--to-root`）、`sort`、`rename`、`icon`、`children`、`delete`；`set_parent` 拒绝成环（挂到自己或后代）。
- 知识库版本：`knowledge version add` 不带 content 时自动快照当前 `content`/`content_text`；`restore` 写回文档并返回；`rename`。
- 评审：`review status` 只接受 pending/passed/conditional/failed；`review participant add|list|set|delete`，contact_id（外部）与 person_id（内部）二选一（都有或都没有拒绝）。
- 资料库：`library list --type-id --status --category` 过滤；tags 要求 JSON 数组文本（``[...]``）。
- 待办：`remind_ack`/`remind_snooze` 可写；`todo sub`/`children` 子待办；`todo ack`/`snooze` 提醒操作。
Consequences: 新增 review_participants 表（40 张中已实现 28 张）；无 UI。

## ADR-007: M3 画布与文件语义
Status: accepted (2026-12-20)
Context: M3 要把 40 张表里剩下的「画布 5 张 + file_refs + storage_locations + desk_items」建齐，并给附件与缩略图一个最小实现。
Decision:
- 画布五表：`canvas_colors` / `canvas_notes` 按 (project_id, node_key) upsert（node_key 如 `project:1`、`topic:2`）；`canvas_cards` 卡片的 color/anchor/dx/dy/width/collapsed/kind/ref_id/doc_id/todo_id/mentions 可改；`canvas_lines` source != target 且 arrow ∈ {end, both, none}；`canvas_times` 记 day/timeline/reason/ord/pin。
- `file_refs`：带 is_dir/size/modified/file_id/fingerprint/note/sort_order/anchor 的路径引用；`storage_locations` 只接受 kind ∈ {local, s3, webdav}。
- `desk_items`：source ∈ {drop, menu, paste, nearby, folder}，status ∈ {new, placed, archived, gone, dropped}；`place` 写 placed_to/placed_at/project_id，`archive` → archived，`desk summary` 按 placed_to 汇总 archived。
- 附件与缩略图：`attachments::save_bytes` 按内容 sha256 前 16 位命名（幂等）、`import_file` 复制外部文件、`prune_attachments` 删除不在保留集里的文件、`image_thumbnail` 用 image crate 缩到长边 200px 的 PNG 缓存。
- `file_lists` 补全：rename、by-anchor、cascade delete（删清单同时软删条目）、item set、count。
Consequences: 40 张里 36 张已建（剩 local_state / sync_incoming / sync_outbox 属 M5 云同步）；新增 image crate 依赖（只开 png/jpeg 特性）。
## ADR-008: M4 界面——终端 TUI（ratatui）而非 Tauri GUI
Status: accepted (2026-12-20)
Context: 原版是 Tauri 2 + React 的 14 路由桌面应用；重写已用 Rust 做完数据层（M0–M3）。ROADMAP 4.1 建议「先 TUI，快」。
Decision:
- 选 **终端 TUI**：新增 workspace crate `crates/anxu-tui`（bin `anxu-tui`），依赖 ratatui 0.30 + crossterm 0.29；`--db <path>` 同 `anxu` 约定（默认 ./anxu.db）。
- 9 个页面：工作台 / 项目 / 待办 / 知识库 / 资料库 / 通讯录 / 评审 / 画布 / 设置（对应原版 14 路由里的核心页）。
- 按键：Tab/→ 下一页，← 上一页，↑↓/j/k 选择，Enter 详情面板，f 待办筛选（全部/未完成/已完成），画布页 n/p 切项目，r 刷新，t 切主题（system→light→dark），b 备份（VACUUM INTO，写 lastBackup），q 退出。
- 设置页 + `anxu-core::settings` 模块：app_settings 读写、theme、免费版限额 `FREE_LIMITS`（projects 5 / subprojects 5 / docs 20 / libraryItems 30 / reviews 10 / versionGroups 10 / shapes 3 / projectTypes 2，来自 report §4.4）与 `limit_usage` 用量、`backup_to`（VACUUM INTO 一次性备份，不接受已存在的目标）。CLI 新增 `anxu settings list|get|set|theme|set-theme|limits|backup`。
- 状态（state.rs）与渲染（ui.rs）分离：`App::rows()` / `detail_lines()` 为纯数据可单测；渲染用 ratatui `TestBackend` 断言。
Consequences: 不做 Tauri / WebView；14 路由里的 地图 / 案头 / 附近同事 / 智能体 / 笔记 等页面不在本轮（画布与工作台做了）。新增依赖：ratatui、crossterm。TUI 测试 11 条 + settings 3 条，`cargo test --workspace` 44 passed。


## ADR-009: M5 四个剩余页面——笔记 / 案头 / 地图 / 智能体（含内置 MCP 服务）
Status: accepted (2026-12-20)
Context: 用户（自用场景）明确要求把 M4 留下的 4 个页面补齐：地图 / 笔记 / 案头 / 智能体。M4 时这些页面被搁置。自用取舍：M5 原 ROADMAP 的 5.2 局域网 nearby / 5.3 云同步 / 5.4 账号 E2E / 5.5 免费版限额 / 5.6 自动更新 暂缓或不做（依赖原版服务端或多人场景）。
Decision:
- **笔记页（quick_notes，原版 /notes 随手记）**：core 补 set_color（7 色：yellow/orange/pink/purple/blue/green/gray，空串清空）、set_pinned、to_todo（第一行作标题，其余作待办 note）；CLI note color|pin|totodo；TUI 笔记页 a 新建 · p 置顶 · c 换色 · d 删除 · o 转待办。
- **案头页（desk_items，原版 /desk 案头）**：TUI 案头页 f 筛选（全部/待放/已放好）· g 放好（place）· a 归档 · Enter 详情。数据层沿用 M3 的 desk.rs。
- **地图页（原版 /map）**：不接天地图/OSM（无网络依赖）；按项目 lng/lat 排序列出「定位项目」与「未定位」两类行，含坐标与 address。lng/lat 已有 anxu project set --lng --lat 可写。
- **智能体页 + 内置 MCP 服务（原版 /agent，report §4.5）**：anxu-core::mcp 实现 JSON-RPC 2.0（initialize / tools/list / tools/call）与 8 个工具（6 个只读 + 2 个写：anxu_add_todo / anxu_add_knowledge）；mcpMode off/read/write（默认 off）、mcpPort 默认 37300、mcpToken（32 位十六进制，自动生成，rotate_token 换）；Authorization: Bearer <token>、POST /mcp 才放行，否则 401（「连接令牌不对」/「案序没有开启智能体访问」）；read 模式写工具被拒（isError）。HTTP 传输：core serve_blocking（CLI anxu mcp serve）+ TUI mcp_server::McpServer（tiny_http，后台线程，每请求自开一条 db 连接）。TUI 智能体页 s 启停 · m 切权限（off→read→write→off）· k 换令牌 · c 看客户端配置；状态行显示运行中/端口/令牌前 8 位/请求数。
- CLI 新增 anxu mcp status|mode|port|token|rotate|config|serve。
- 依赖：tiny_http 0.12（原版也用这个，report §2）。
Consequences: anxu-tui 13 页（9 + 笔记/案头/地图/智能体）；40 张表仍 36/40（local_state / sync_incoming / sync_outbox 属暂缓的云同步，不做）；cargo test --workspace 59 passed（anxu-core 41 + anxu-tui 18）。**不做**：nearby（5.2）、云同步（5.3）、账号+E2E（5.4）、免费版限额付费（5.5）、自动更新（5.6）。
