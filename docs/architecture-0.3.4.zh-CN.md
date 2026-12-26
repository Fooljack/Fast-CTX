# FastCtx Windows x64 0.3.4 R2 使用说明

[安装与升级](install-windows-release.md) · [Windows 下载](https://github.com/Fooljack/Fast-CTX/releases/tag/windows-0.3.4-r2) · [EXE 校验值](../checksums/SHA256SUMS) · [代码来源](../UPSTREAM.md)

已有 Codex、Claude Code 或 CC Switch 配置可以继续使用 `serve --enable-shell`。工具名和启动参数保持兼容。升级后请重启使用旧版的客户端，新会话会重新获取工具参数说明。Windows ZIP 包含 PDF 和 Office 支持。Linux、macOS 的发布附件沿用 v0.3.1。

## 共享主机和断线恢复

每个客户端启动一个 stdio 代理。相同用户、相同构建的代理优先连接同一台机器上的共享主机，复用搜索线程和分词器。代理分别传入工作目录、环境和预算。Windows 无法让主机安全脱离父级 Job 时，客户端仍可独立运行。

需要多个会话共享资源时，可以在独立的 PowerShell 窗口先运行下列命令，再启动客户端。

```powershell
$exe = Join-Path $env:USERPROFILE '.fastctx\bin\fastctx.exe'
& $exe shared-host
```

保留该窗口。已有同一构建的主机时，新命令会直接退出。可用 `shared-host --idle-timeout-ms 600000` 设置空闲时间，默认十分钟。主机还会检查连接、正在运行的作业和仍存活的宿主进程。设置此参数不会强制结束活动会话。安装器不注册常驻服务。

共享主机断开时，代理保留原来的 stdio 连接，重新建立 MCP 握手。共享主机不可用时，代理可在本进程启动引擎。代理丢弃尚未传完的响应行。对于已发送、尚未收到结果的调用，客户端会收到错误。**先检查文件、进程或作业状态，再决定是否重试写入和命令。** 代理不会重放完整的工具请求。代理本身被关闭或握手超过缓存上限时，需要重新连接。

## 诊断预算和运行模式

```powershell
& "$env:USERPROFILE\.fastctx\bin\fastctx.exe" diagnostics
```

请在与客户端相同的环境下运行。输出包含 `guard_active`、`pdf`、`office` 和 `budgets`。每个工具的 `effective` 是这次启动的有效额度，`configured_env` 是对应环境变量的数值，`source` 给出额度来源。未设置单独的读取额度时，`read.configured_env` 可以是 `null`。若 `source` 为 `output_guard`，有效额度受保护设置控制。预算按次计算。

临时向客户端传入 `FASTCTX_RUNTIME_DIAGNOSTICS=1`，可在标准错误流查看 `mode=shared` 或 `mode=standalone`、启动耗时和重连记录。标准输出仅用于 MCP 通信。

## 读取文件

下面的批量请求对第一个文件读取三行，第二个文件从第十行起读取两行。一个请求最多包含 32 个文本或 Office 文件，共用响应预算。

```json
{
  "files": [
    {"path": "C:/repo/notes.docx"},
    {"path": "C:/repo/data.txt", "offset": 10, "limit": 2}
  ],
  "limit": 3
}
```

指定范围完成后显示 `Complete`，文件仍可能有后续内容。遇到 `Partial` 时，按末行提供的参数继续。长行单段最多显示 2,000 个 Unicode 标量。行号 `offset` 和行内位置 `character` 均从 1 开始，组合字符可能跨段。续读同一行时直接拼接内容，避免重复添加换行符。

```json
{"file_path": "C:/repo/data.txt", "offset": 10, "character": 2001, "limit": 2}
```

| 文件 | 可读内容 | 使用限制 |
|---|---|---|
| DOCX | 正文段落、换行、表格单元格 | 不还原版式，不提取图片里的文字 |
| XLSX | 按工作簿顺序列出工作表、单元格地址和数值 | 优先显示已有缓存值，缺少缓存时可显示公式文本，不重新计算或套用日期格式 |
| PPTX | 按演示文稿顺序列出幻灯片文字 | 不渲染图形、动画或备注 |

Office 使用包内的 XML。解析器不执行宏、不访问外部关系，也不把文档解压到磁盘。条目上限 16,384，单个 XML 部件最多 32 MiB，累计解析的 XML 最多 64 MiB，提取文本最多 16 MiB。分页应用于提取后的文本。旧版二进制 DOC、XLS、PPT 及加密文档请先另存为未加密的 OOXML。源码构建可用 `cargo build --locked --release --no-default-features --features pdf` 只保留 PDF 支持。

## 查找文件和运行命令

```json
{
  "path": "C:/repo",
  "pattern": ["**/*.rs", "!tests/**"],
  "output_mode": "details",
  "sort": "modified"
}
```

`glob` 仍接受旧的单字符串模式。数组中的排除项优先，仅提供排除项时以全部候选为起点。默认尊重项目忽略规则。`details` 每个匹配返回一行 JSON，包含路径 `path`、大小 `bytes` 和 UTC 修改时间 `modified`。默认仅列路径。MCP 发布的参数定义使用单一类型，客户端应按列表形式生成新请求。

`run` 和 `run_background` 对超过 12,000 个 UTF-8 字节的命令使用临时 Bash 脚本。正常结束或取消后释放临时文件。脚本模式下 `$0` 指向临时文件。前台日志缓冲上限为 8 MiB，超出时保留开头和靠近结尾的内容，并报告丢弃量。必须留存完整输出时，请直接重定向到文件。

## Windows 四客户端实测

在同一台 Windows x64 机器上给两个版本分别使用独立的临时用户目录，通过 stdio 建立 MCP 会话。每个客户端都完成短文本读取、搜索和一次足以加载分词器的长文本读取。下表按客户端数汇总所属进程的私有提交量，包含共享主机。每格为一次采样，适合观察是否重复加载运行时。

| 版本与启动方式 | 1 个客户端 | 4 个客户端 |
|---|---:|---:|
| 0.3.3，受限 Job 内自动启动 | 38.00 MiB | 151.14 MiB |
| 0.3.4 R2，受限 Job 内自动启动 | 38.01 MiB | 151.33 MiB |
| 0.3.3，预先启动内部主机 | 39.39 MiB | 45.98 MiB |
| 0.3.4 R2，预先启动 `shared-host` | 40.05 MiB | 46.77 MiB |

对这台机器，0.3.4 R2 的共享模式比同版独立运行四个客户端少用约 105 MiB。只开一个会话时，启动额外主机略增开销。两版都支持共享，0.3.4 新增公开启动命令和断线恢复能力。测试中终止共享主机后，四个代理均在原连接上完成下一次读取。

## 回归验证入口

Windows x64 上用 Rust 1.88 和 PowerShell 7 在仓库根目录执行。共享测试需要允许子进程独立启动的 Windows 环境。测试脚本让 Cargo 构建运行时测试程序，再从 PowerShell 调用它，并单独验证受限 Job 的退出行为。

```powershell
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo clippy --locked --all-targets --no-default-features -- -D warnings
./scripts/test-ci.ps1 -Profile full
./scripts/drain-test-processes.ps1
./scripts/test-ci.ps1 -Profile no-pdf
./scripts/drain-test-processes.ps1
./scripts/test-ci.ps1 -Profile release
./scripts/verify-fastctx-mcp.ps1 -FastCtxBinary ./packages/fastctx-win32-x64/bin/fastctx.exe
```

`no-pdf` 会关闭全部默认功能，包括 Office。运行时故障注入仅用于调试构建。安装和 CC Switch 的测试使用临时目录，见 [Windows 脚本](../scripts/)。
