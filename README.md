# 案序 (Anxu) — Rust 重写

> 基于前三轮对 **案序 2.4.1**（`projecthub.exe`，Tauri + Rust + React + SQLite）的逆向分析，用 Rust 重新实现的本地优先项目管理工具。
> 本仓库是**净室重写**（clean-room rewrite）：不含原版的任何代码或二进制，只沿用它的数据模型和业务概念。

[![CI](https://github.com/735876214/anxu-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/735876214/anxu-rs/actions/workflows/ci.yml)

## 特性

- **项目**：项目列表 / 进度 / 成交状态（negotiating · won · lost · paused）
- **待办**：按项目筛选、完成 / 取消完成
- **知识库**：文档树（`knowledge add --parent` / `move` / `sort` / `icon` / `children`）、正文写入、全文搜索、版本快照与回滚
- **通讯录**：单位（organizations）+ 联系人（contacts）
- **资料库**：标准/规范条目（编号、类别、状态）
- **评审**：项目评审记录（局审 / 部审 …）、状态流转（pending→passed/conditional/failed）、评审参与人
- **画布**：节点颜色 / 备注、卡片、连线、节点时间线与置顶（canvas_colors · canvas_notes · canvas_cards · canvas_lines · canvas_times）
- **文件**：file_refs 文件引用、storage_locations 存储位置、附件与缩略图（attachments/、200px PNG）、file_lists 文件清单
- **案头**：desk_items 收件 → 放好（place）→ 归档（archive）
- **终端界面（M4/M5）**：`anxu-tui` 13 页 TUI（工作台 / 项目 / 待办 / 知识库 / 资料库 / 通讯录 / 评审 / 画布 / 笔记 / 案头 / 地图 / 智能体 / 设置），Enter 详情、待办筛选、画布切项目、主题切换、备份
- **笔记（M5）**：quick_notes 随手记——颜色（7 色）、置顶、转待办、删除（TUI 笔记页 / `anxu note`）
- **案头页（M5）**：desk_items 全部 / 待放 / 已放好 筛选 + 详情 + 放好 + 归档
- **地图页（M5）**：按项目经纬度（lng/lat）排序的定位项目 + 未定位项目列表（无网络依赖）
- **智能体 + 内置 MCP 服务（M5）**：本地 HTTP `POST /mcp`（`127.0.0.1:37300`，`Authorization: Bearer <mcpToken>`，JSON-RPC）——`initialize` / `tools/list` / `tools/call`；`mcpMode` off/read/write（默认 off）；`anxu mcp status|mode|port|token|rotate|config|serve`
- **设置**：app_settings 读写、主题（system / light / dark）、免费版限额（8 项用量）、`VACUUM INTO` 备份
- **SQLite 数据文件**：沿用案序 `projecthub.db` 的字段名与约束（`anxu.db`）

## 安装

```sh
cargo install --path crates/anxu-cli
```

Windows 安装包（NSIS，每用户安装，无需管理员）：

- 从 [Releases](https://github.com/735876214/anxu-rs/releases) 下载 `anxu-<版本>-win-x64-setup.exe` 运行即可
- 或由 GitHub Actions 自动构建：`.github/workflows/build-installer.yml`（打 `v*` tag 或手动 `workflow_dispatch`；可填 `release_tag` 把安装包上传到对应 Release）
- 本地构建：`makensis /INPUTCHARSET UTF8 installer.nsi`（在 `installer/` 下，产物在 `dist/`），详见 `installer/README.md`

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

# M1 新增的表（基础 CRUD）
anxu --db anxu.db person add 张三 --phone 13800000000
anxu --db anxu.db project member add <PROJECT_ID> <PERSON_ID> --role 项目经理
anxu --db anxu.db project contact add <PROJECT_ID> <CONTACT_ID> --roles '["业主经办人"]'
anxu --db anxu.db project lib add <PROJECT_ID> <LIBRARY_ID>
anxu --db anxu.db libtype add 地方标准
anxu --db anxu.db library set <ID> --type-id <TYPE_ID>
anxu --db anxu.db topic add <PROJECT_ID> 总论
anxu --db anxu.db topic link add <PROJECT_ID> https://example.com --title 示例 --topic <TOPIC_ID>
anxu --db anxu.db note add 随手记
anxu --db anxu.db schedulelink add <FROM_ID> <TO_ID>
anxu --db anxu.db delivery add <PROJECT_ID> 报审
anxu --db anxu.db delivery item add <DELIVERY_ID> <PROJECT_ID> /a.dwg a.dwg 施工图/a.dwg
anxu --db anxu.db filelist add <PROJECT_ID> <ANCHOR> --name 清单1
anxu --db anxu.db filelist item add <PROJECT_ID> <LIST_ID> /b.dwg --name b.dwg
anxu --db anxu.db version group add <PROJECT_ID> v1
anxu --db anxu.db version member add <GROUP_ID> <PROJECT_ID> /a.dwg a.dwg
anxu --db anxu.db knowledge version add <DOC_ID> --name v1
anxu --db anxu.db content mark add <PEER> projects <THEIR_ID> <MINE> <HASH> <VERSION> <AT>
anxu --db anxu.db content receipt add <PEER> 标题 '{}'

# M2 内容与协作
anxu --db anxu.db knowledge add "子文档" --parent <DOC_ID>
anxu --db anxu.db knowledge move <DOC_ID> --parent <NEW_PARENT>   # --to-root 移到根
anxu --db anxu.db knowledge sort <DOC_ID> 1.5
anxu --db anxu.db knowledge icon <DOC_ID> --icon 📄 --cover cover.png
anxu --db anxu.db knowledge children --parent <DOC_ID>
anxu --db anxu.db knowledge version add <DOC_ID> --name v1      # 自动快照当前正文
anxu --db anxu.db knowledge version restore <VERSION_ID>
anxu --db anxu.db review status <REVIEW_ID> passed
anxu --db anxu.db review participant add <REVIEW_ID> --person <PERSON_ID> --roles '["汇报人"]'
anxu --db anxu.db review participant add <REVIEW_ID> --contact <CONTACT_ID> --roles '["评审专家"]'
anxu --db anxu.db library list --type-id <TYPE_ID> --status current --category 国家标准
anxu --db anxu.db todo sub <PARENT_TODO_ID> "子待办"
anxu --db anxu.db todo children <PARENT_TODO_ID>
anxu --db anxu.db todo ack <TODO_ID>
anxu --db anxu.db todo snooze <TODO_ID> 2026-08-01T09:00:00Z

# M3 画布与文件
anxu --db anxu.db canvas color <PROJECT_ID> project:1 '#ff0000'      # 节点颜色（upsert）
anxu --db anxu.db canvas note <PROJECT_ID> project:1 --text '节点备注'
anxu --db anxu.db canvas card add <PROJECT_ID> '文字卡片'
anxu --db anxu.db canvas card set <CARD_ID> --kind text --collapsed true --anchor project:1 --dx 10
anxu --db anxu.db canvas line add <PROJECT_ID> project:1 topic:2 --label 依赖 --arrow end
anxu --db anxu.db canvas time <PROJECT_ID> project:1 --day 2026-07-01 --timeline true --pin 1
anxu --db anxu.db fileref add <PROJECT_ID> D:/proj/a.dwg --topic <TOPIC_ID>
anxu --db anxu.db storage add <PROJECT_ID> --kind local 本地 file:///D:/proj
anxu --db anxu.db attach import ./x.png --dir attachments
anxu --db anxu.db attach thumb ./x.png --dir attachments/thumbs
anxu --db anxu.db attach prune --dir attachments --keep <FILE_NAME>
anxu --db anxu.db filelist rename <LIST_ID> 新名字
anxu --db anxu.db filelist by-anchor <ANCHOR>
anxu --db anxu.db filelist item count <LIST_ID>
anxu --db anxu.db desk add D:/desk/x.pdf --size 1024 --source drop
anxu --db anxu.db desk list --status new
anxu --db anxu.db desk place <DESK_ID> --to '滨江新区控规 › 02 基础资料' --project <PROJECT_ID>
anxu --db anxu.db desk archive <DESK_ID>
anxu --db anxu.db desk summary

# M4 界面（终端 TUI） + 设置
anxu-tui --db anxu.db                       # 打开 13 页 TUI
#  Tab/→ 下一页 · ← 上一页 · ↑↓ 选择 · Enter 详情 · f 待办筛选 · 画布页 n/p 切项目
#  笔记页 a 新建 · p 置顶 · c 换色 · d 删除 · o 转待办
#  案头页 f 筛选 · g 放好 · a 归档
#  智能体页 s 启停 MCP · m 切权限(off→read→write) · k 换令牌 · c 看配置
#  r 刷新 · t 切主题(system→light→dark) · b 备份 · q 退出
anxu --db anxu.db settings theme            # 当前主题
anxu --db anxu.db settings set-theme dark    # system / light / dark
anxu --db anxu.db settings limits           # 免费版限额与用量（8 项）
anxu --db anxu.db settings backup ./bk.db    # VACUUM INTO 备份
anxu --db anxu.db settings list | get KEY | set KEY VALUE

# M5 笔记 / 智能体（MCP）
anxu --db anxu.db note color <ID> yellow | orange | pink | purple | blue | green | gray
anxu --db anxu.db note pin <ID> [--off]
anxu --db anxu.db note totodo <ID>
anxu --db anxu.db mcp status                # mode / port / token / url
anxu --db anxu.db mcp mode read             # off / read / write
anxu --db anxu.db mcp port 37300
anxu --db anxu.db mcp token | rotate | config
anxu --db anxu.db mcp serve                 # 前台跑本地 HTTP（POST /mcp）
```

## 目录

```
crates/anxu-core   领域模型 + SQLite 持久层（库）
crates/anxu-cli    `anxu` 命令行（binary）
crates/anxu-tui    `anxu-tui` 终端界面（ratatui 0.30 + crossterm 0.29，13 页）+ MCP HTTP 传输
docs/              ARCHITECTURE.md · DECISIONS.md · SCHEMA.md · REVERSE-NOTES.md
```

## 开发

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

### 打包（Windows exe）

```sh
cargo build --release --workspace
```

产出 `target/release/anxu.exe`（CLI）与 `target/release/anxu-tui.exe`（TUI）两个静态单文件 exe（SQLite 已 bundled，无需额外 DLL）。

## 与原版的关系

| 原版 案序 2.4.1 | 本重写 |
|---|---|
| Tauri 2 + React 前端（14 路由） | CLI + 终端 TUI（anxu-tui，13 页：+ 笔记 / 案头 / 地图 / 智能体） |
| 40 张表 / 63 个迁移 | 36 张表（M0 10 张 + M1 17 张 + M2 1 张 + M3 8 张） |
| 111 个 Tauri 命令 | `anxu` 子命令（见 `anxu --help`） |
| 云同步 / 局域网 / 账号 E2E / 自动更新 | 不做（自用取舍，见 `docs/ROADMAP.md` M5） |
| 内置 MCP 服务（端口 37300） | M5 已做：本地 HTTP JSON-RPC + read/write |

详见 [`docs/DECISIONS.md`](docs/DECISIONS.md)、[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) 与 [`docs/REVERSE-NOTES.md`](docs/REVERSE-NOTES.md)。

## License

MIT