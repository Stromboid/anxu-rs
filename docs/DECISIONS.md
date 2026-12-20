# 设计决策 (ADR)

## ADR-001: 目标与范围 — 只做 CLI + 核心领域层
Status: accepted (2026-12-20)
Context: 原版 案序 2.4.1 是 Tauri 桌面应用（Rust 后端 + React 前端 + SQLite）。完整重写含 UI、云同步、MCP、局域网传输等，工作量远超一次会话。
Decision: 本轮交付纯 Rust 的「核心 + CLI」：anxu-core 库 + anxu-cli 二进制，覆盖 6 个领域（项目/待办/知识库/通讯录/资料库/评审）。
Consequences: 无 GUI、无同步/网络功能；后续可以在此之上加 Http 服务或 Tauri GUI。

## ADR-002: 数据层用 SQLite（rusqlite bundled）
Status: accepted (2026-12-20)
Context: 原版数据文件是 SQLite（sqlx），40 张表、63 个迁移；字段名是事实标准。
Decision: rusqlite 0.37 + bundled SQLite；schema 用 `execute_batch` 建表（IF NOT EXISTS）。只建已实现的 27 张表（M0 10 张 + M1 17 张）。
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