# 原版 案序 projecthub.db schema 摘要（40 张表）

来自对 `projecthub.db` 的逆向（`extracted/schema.txt`）。本重写只实现其中的一部分。

| 表 | 说明 |
|---|---|
| _sqlx_migrations |  |
| stages | 阶段 |
| people | 人员 |
| projects | 项目 |
| project_members | 项目成员 |
| storage_locations | 存储位置 |
| app_settings | 设置 key/value |
| topics | 话题 |
| file_refs | 文件引用 |
| version_groups | 版本组 |
| version_members | 版本成员 |
| todos | 待办 |
| knowledge_docs | 知识库文档 |
| organizations | 单位 |
| contacts | 联系人 |
| project_contacts | 项目联系人 |
| library_items | 资料库条目 |
| project_library | 项目资料 |
| canvas_colors | 画布颜色 |
| canvas_notes | 画布批注 |
| project_reviews | 评审 |
| review_participants | 评审参与人 |
| local_state | 本机状态 |
| sync_outbox | 同步待发 |
| sync_incoming | 同步回执 |
| library_types | 资料类型 |
| quick_notes | 快速笔记 |
| knowledge_versions | 知识库版本 |
| schedule_links | 日程关联 |
| deliveries | 提交记录 |
| delivery_items | 提交条目 |
| web_links | 网页链接 |
| canvas_cards | 画布卡片 |
| canvas_lines | 画布连线 |
| content_marks | 内容标记 |
| content_receipts | 内容回执 |
| canvas_times | 画布时间线 |
| file_lists | 文件清单 |
| file_list_items | 文件清单条目 |
| desk_items | 案头条目 |

完整 DDL 见原报告工作目录的 `extracted/schema.txt`（不随本仓库分发）。
