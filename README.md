# 案序 (Anxu) — Rust 重写

> 基于前三轮对 **案序 2.4.1**（`projecthub.exe`，Tauri + Rust + React + SQLite）的逆向分析，用 Rust 重新实现的本地优先项目管理工具。
> 本仓库是**净室重写**（clean-room rewrite）：不含原版的任何代码或二进制，只沿用它的数据模型和业务概念。

[![CI](https://github.com/735876214/anxu-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/735876214/anxu-rs/actions/workflows/ci.yml)

## 特性

- **项目**：项目列表 / 进度 / 成交状态（negotiating · won · lost · paused）
- **待办**：按项目筛选、完成 / 取消完成
- **知识库**：文档（含 `parent_id` 层级字段）、正文写入、全文搜索（`knowledge add` 暂不接受 `--parent`，文档树见 M2）
- **通讯录**：单位（organizations）+ 联系人（contacts）
- **资料库**：标准/规范条目（编号、类别、状态）
- **评审**：项目评审记录（局审 / 部审 …）
- **SQLite 数据文件**：沿用案序 `projecthub.db` 的字段名与约束（`anxu.db`）

## 安装

```sh
cargo install --path crates/anxu-cli
```

或直接运行：

```sh
cargo run -q --bin anxu -- --help
```

## 用法

```sh
anxu --db anxu.db init

# 项目
anxu --db anxu.db project add "人民路改造" --client "住建局"
anxu --db anxu.db project list
anxu --db anxu.db project progress <ID> 42
anxu --db anxu.db project status <ID> won

# 待办
anxu --db anxu.db todo add "写方案" --project <ID>
anxu --db anxu.db todo list
anxu --db anxu.db todo done <ID>

# 知识库
anxu --db anxu.db knowledge add "会议纪要"
anxu --db anxu.db knowledge write <ID> "今天讨论了进度"
anxu --db anxu.db knowledge search 进度

# 通讯录 / 资料库 / 评审
anxu --db anxu.db contact org "住建局"
anxu --db anxu.db contact add "张三" --phone 13800000000
anxu --db anxu.db library add "城市用地分类与规划建设用地标准" --code "GB 50137" --category 国家标准
anxu --db anxu.db review add <PROJECT_ID> 局审

# 改字段（M0）
anxu --db anxu.db project set <ID> --owner <PERSON_ID> --lng 121.5 --lat 31.2 --due-date 2026-07-01
anxu --db anxu.db todo set <ID> --priority 3 --important true --due-date 2026-07-02anxu --db anxu.db contact set <ID> --title 经理 --email a@b.c
anxu --db anxu.db library set <ID> --status abolished --issuer 住建部
anxu --db anxu.db review set <ID> --status passed --review-date 2026-07-03 --opinion 同意
```

## 目录

```
crates/anxu-core   领域模型 + SQLite 持久层（库）
crates/anxu-cli    `anxu` 命令行（binary）
docs/              ARCHITECTURE.md · DECISIONS.md · SCHEMA.md · REVERSE-NOTES.md
```

## 开发

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

## 与原版的关系

| 原版 案序 2.4.1 | 本重写 |
|---|---|
| Tauri 2 + React 前端 | 暂无 GUI（纯 Rust CLI） |
| 40 张表 / 63 个迁移 | 10 张表（本重写已实现的领域） |
| 111 个 Tauri 命令 | `anxu` 子命令（见 `anxu --help`） |
| 云同步 / MCP / 局域网 / 评审画布 | 未实现（见 `docs/DECISIONS.md`） |

详见 [`docs/DECISIONS.md`](docs/DECISIONS.md)、[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) 与 [`docs/REVERSE-NOTES.md`](docs/REVERSE-NOTES.md)。

## License

MIT