# 功能差距审查：原版 案序 2.4.1 ↔ anxu-rs

> 审查日期 2026-12-20 · 对照物：逆向报告 `report.md`（14 路由 / 111 个 Tauri 命令 / 40 张表 / 63 个迁移）
> 与 `extracted/projecthub-copy.db` 的 `PRAGMA table_info` 实测。
> 结论：**anxu-rs 是「核心领域层 + CLI」的子集实现，不是功能等价的重写。**

## 一句话结论

| 维度 | 原版 2.4.1 | anxu-rs | 覆盖率 |
|---|---|---|---|
| 界面 | Tauri 2 + React，14 个路由 | CLI + 终端 TUI（anxu-tui，9 页：工作台/项目/待办/知识库/资料库/通讯录/评审/画布/设置） | ~40% |
| 命令 | 111 个 Tauri 命令 | 23 个 CLI 子命令（6 个领域 + init） | ~5% |
| 表 | 40 张 | 10 张（文档写 9 张，见 §5） | 25% |
| 可写字段 | 40 表全部列 | 只建了各表的一个子集列（见 §3） | ~45% |
| 云同步 / 账号 E2E / MCP / 局域网 / 画布 / 案头 / 文件 | 有 | 无 | 0% |

## 1. 能做到的（已实现）

6 个领域、23 个命令（含 `init`）：

- `project add|list|show|progress|status|delete` — name/client 可填；progress 0–100 校验；deal_status ∈ negotiating/won/lost/paused；软删除 `deleted_at`
- `todo add|list|done|undone` — 可挂 project_id；done 时写 `done_at`
- `knowledge add|list|write|search` — content + content_text 双向写入；title LIKE / content_text LIKE 搜索
- `contact org|add|list` — organizations + contacts 两个实体
- `library add|list|search` — code / category / status 字段
- `review add|list` — level（局审/部审…）、status 默认 pending
- `init` — 建库（WAL + foreign_keys ON）

## 2. 整块缺失的功能（原版有、重写没有）

> 本节是 M0 之前（基线 `7d34a4f`）的快照。**M1 已补齐其中 17 张表**（people / project_members / project_contacts / project_library / version_members / knowledge_versions / library_types / topics / web_links / quick_notes / schedule_links / content_marks / content_receipts / deliveries / delivery_items / file_lists / file_list_items，含基础 CRUD 与 CLI）；**M2 已补 review_participants 表 + 文档树 / 版本 / 评审流转 / 资料库筛选 / 待办提醒（28/40 张表）**；**M3 已补画布 5 表 + file_refs / storage_locations / desk_items + 附件缩略图 + file_lists 补全（36/40 张表）**；其余仍待后续阶段。

| 原版能力 | 证据 | 状态 |
|---|---|---|
| 14 个前端路由页面：`/` 工作台、`/map` 地图、`/desk` 案头、`/nearby` 附近同事、`/agent` 智能体、`/notes` 笔记、`/settings` 设置 等 | report §4.1 | M4 已实现终端 TUI 9 页（工作台/项目/待办/知识库/资料库/通讯录/评审/画布/设置）；**M5 已补 笔记 / 案头 / 地图 / 智能体 → 共 13 页**；仅 附近同事 未做 |
| 画布：canvas_colors / canvas_notes / canvas_cards / canvas_lines / canvas_times（含节点、连线、节点批注、time line） | 40 表中 5 张画布表 | M3 已实现（canvas.rs + CLI canvas） |
| 版本组：version_groups / version_members / knowledge_versions | 只建了 version_groups 空表，**没有任何 CLI 命令** | 未实现 |
| 表格类：people（人员）、project_members、project_contacts、project_library | 只有 organizations/contacts，人员关系表均无 | 未实现 |
| 文件/附件：file_refs、file_lists、file_list_items、storage_locations、attachments、缩略图（image/pdf/docx/dwg）、fs_* 20 个命令 | report §4.2 文件系统组 | M3 已实现表与图片缩略图（file_refs/storage_locations/attachments 模块 + CLI）；PDF/Office/DWG 缩略图与 fs_* 未实现 |
| 案头：desk_items + desk_* 14 个命令 | report §4.2 案头组 | M3 已实现 desk_items 表 + add/list/summary/place/archive/status/note/delete；M5 加 TUI 案头页；watch/move/recognize 等未完 |
| 附近同事/局域网：nearby_* 15 个命令（身份密钥 32 字节、握手验证、数据校验） | report §4.2、§J | 未实现 |
| 云同步：/v1/sync/push|pull、sync_outbox / sync_incoming（141 个触发器）、local_state | report §4.5、第二轮 D | 未实现 |
| 账号 + E2E：PBKDF2-SHA256 600000 次 + AES-GCM、recovery、keyVersion | 第二轮 C | 未实现 |
| 内置 MCP 服务（端口 37300，mcp_* 7 命令）、智能体页面 | report §4.5、第二轮 E | M5 已实现（anxu-core::mcp + anxu-tui 智能体页 + anxu mcp CLI） |
| 评审参与人 review_participants、评审日期/地点/意见 | project_reviews 只写 level/status | M2 已实现（review status + participant，28 张表） |
| 免费版限额（projects 5…）/付费/试用/兑换码 | 第二轮 F | 未实现 |
| 自动更新（updater / minisign）/托盘 / 快捷键 / 自启 / 窗口状态 | report §4.2 | 未实现 |
| topics、web_links、deliveries、delivery_items、quick_notes、schedule_links、content_marks、content_receipts、file_lists、canvas_* 等 30 张表 | projecthub-copy.db 实测 40 表 | M1–M3 已全部建表（36/40）；余 local_state / sync_incoming / sync_outbox 属 M5 |
| 备份/恢复（backups、data_backups 等）、db_repair、导入导出 | report §4.2 数据/备份组 | 未实现 |
| 知识库打印（kb_print_*）、图片/Office 缩略图 | report §4.2 | 未实现 |

## 3. 已实现表里的字段缺口（原版列 vs 重写列）

> 本节是 M0 之前（基线 `7d34a4f`）的快照；**M0 已把下表所有「缺失列」补齐**（`docs/ROADMAP.md` M0，提交见 git log）。表内数字保留作对照。

用 `PRAGMA table_info` 实测原版 vs `crates/anxu-core/src/db.rs` 的 SCHEMA：

| 表 | 原版列数 | 重写列数 | 缺失列 |
|---|---|---|---|
| stages | 8 | 8 | — |
| organizations | 6 | 6 | — |
| version_groups | 6 | 6 | — |
| projects | 24 | 15 | owner_id, lng, lat, geometry, pinned_at, color, extra, member_roles, type_id（9） |
| todos | 26 | 13 | assignee_id, start_date, progress, stage_id, assignees, priority→有, remind, remind_ack, remind_snooze, note_doc, tags, parent_id, start_time, end_time（13） |
| knowledge_docs | 11 | 10 | cover（1） |
| contacts | 13 | 12 | extra（1） |
| library_items | 22 | 14 | file_path, file_name, file_size, fingerprint, type_id, extra, source_path, extent（8） |
| project_reviews | 12 | 9 | **review_date, location, opinion, sort_order**；且重写多了一个原版没有的列 `note` |
| app_settings | 5 | 2 | created_at, updated_at, deleted_at（3） |

### 字段语义差异（不是少列，是值不一样）

- `project_reviews.note`：原版没有这一列（原版是 `opinion` 审查意见摘要）；重写把 note 当 opinion 用 → **不能读写原版的 opinion/review_date/location**。
- `todos.priority` 重写有列但没有 CLI 设置；`todos.sort_order` 写入后永远默认 0（无 reorder）。
- `app_settings` 没有时间戳列，`key/value` 与 `created_at` 等原始结构不完全兼容。
- `library_items.tags` 原版是 JSON 数组文本（`[]`），重写保留默认 `[]` 但无任何命令可写 tags。

## 4. 行为层面差异（同类操作，原版语义更丰富）

| 操作 | 原版 | anxu-rs |
|---|---|---|
| 项目 | 阶段 stage_id 外键、owner、子项目 parent_id、坐标 lng/lat、geometry、pinned、color、member_roles、type_id（项目类型）、模板、分节；进度由阶段驱动 | 只能 add(name,client) / progress / status / show / delete；**无法设置 stage_id**（add 时写死 None）、无子项目/阶段/成员/颜色 |
| 待办 | 优先级 priority、提醒 remind/remind_ack/remind_snooze、tags、父待办 parent_id、时间 start_time/end_time、stage、assignees、note_doc、progress | 只有 add/list/done/undone；不能设 due_date、priority、important**（`important` 列有但 CLI 无参数）**、无提醒、无标签、无子待办 |
| 知识库 | 层级树（parent_id 可建子节点？**CLI knowledge add 不接受 parent_id**）、icon、cover、**数据库版本 knowledge_versions**、打印 | add(title) 只能建顶层；icon/cover 不可写；无版本 |
| 资料库 | 类型 library_types、文件关联（file_path 等 8 列）、项目引用 project_library、被替代 replaced_by 可设 | 只能 add(title,code,category)；status/replaced_by/issuer 等**全部不可写** |
| 评审 | 会议日期 review_date、地点 location、意见 opinion、排序 sort_order、参与人、状态流转 pending→passed/conditional/failed | 只能 add(project,level) 建一个 status=pending 的记录；**没有任何命令能改 status 或写 review_date/opinion** |
| 通讯录 | 单位 organizations + 联系人 contacts + project_contacts 项目关联、person/people 通讯录（人名/电话/email/note） | 只有 org / add contact / list；**没有联系人 update**，org 关系只能 add 时写 |

## 5. 文档自相矛盾（review 里顺带发现）

- README、docs/ARCHITECTURE.md、docs/DECISIONS.md 三处都写「9 张表」，实际 `db.rs` SCHEMA 建了 **10 张**（stages/projects/todos/knowledge_docs/organizations/contacts/library_items/project_reviews/version_groups/app_settings）。
- README「特性」第 4 条写「知识库：文档树」但 CLI `knowledge add` 无 parent_id 参数，建不出树；仅 DB 有 parent_id 列。
- README「与原版的关系」只列了「云同步 / MCP / 局域网 / 评审画布」，遗漏了画布之外的 30 张表与 100+ 命令的缺口（见 §2）。

## 6. 建议的补齐优先级

1. **P0** — 补齐已实现表缺失列（project_reviews 的 review_date/location/opinion/sort_order、app_settings 时间戳、projects 的 owner_id/lng/lat）与相应的 setter 命令。
2. **P0** — 给已有 domain 加 update 命令（目前只有 add/get/list/set_progress/set_status/set_done/set_content）；todos 的 due_date/priority/important 无法写入。
3. **P1** — 补 people / project_members / project_contacts / project_library / version_members / knowledge_versions / library_types。
4. **P1** — 画布五表 + 文件引用 + 附件；再谈 GUI（Tauri 或终端 TUI）。
5. **P2** — 云同步 / MCP / 局域网 / 账号加密（原版最难的三块，目前 0 实现）。

审查依据：`report.md` §4.1–4.5、第二轮 E–G、第三轮 I–K；`extracted/projecthub-copy.db` 的 PRAGMA table_info 实测；`crates/anxu-core/src/db.rs` SCHEMA 与 `crates/anxu-cli/src/main.rs` 命令表；`cargo test` 5 passed（基线未变）。