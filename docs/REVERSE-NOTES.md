# 逆向背景笔记（案序 2.4.1）

这些是重写所依据的观察，来自对 `projecthub.exe` 的静态逆向（Ghidra + REA）。不含任何原版代码。

- 目标：`C:\Users\qingr\AppData\Local\案序\projecthub.exe`，29,517,312 B，x86_64 PE，SHA-256 71df6e30…2136e。
- 技术栈：Tauri 2.12.5 + wry + WebView2 + Rust（crate `projecthub_lib`）+ React/Vite 前端（473 个内嵌资产）。
- 数据：`%APPDATA%\com.projecthub.desktop\projecthub.db`（SQLite，63 个迁移，40 张表）。
- 路由 14 个：/ /projects /todos /map /knowledge /library /contacts /desk /nearby /agent /notes /reviews /settings。
- Tauri 命令 111 个；`anxu-rs` 只对其中的 projects/todos/knowledge/contacts/library/reviews 数据操作做了 CLI 对应。
- 云同步：`/v1/sync/push` `{changes,keyVersion,schema:6}`，`/v1/sync/pull?since=…&limit=200`；`sync_outbox` 由 141 个 SQLite 触发器登记。
- 账号：PBKDF2-SHA256（600000 轮）→ 32B auth + 32B AEK；AES-GCM 包裹 dataKey。
- 本地 MCP：`POST /mcp`，端口 37300，`Authorization: Bearer <mcpToken>`，mcpMode off/read/write。
- 免费版限额默认：projects 5, subprojects 5, docs 20, libraryItems 30, reviews 10, versionGroups 10, shapes 3, projectTypes 2。
- 本地推理 / 附近传输：身份密钥 32 字节（BCryptGenRandom），错误文案「密钥交换失败」「对方的身份验证没有通过，已断开」「数据校验没有通过（可能被篡改），已断开」等。
- 更新：`https://dl.anxuapp.com/update/latest.json`（minisign 公钥内嵌）。

以上仅为摘要，完整报告见工作目录 `anxu/report.md`。
