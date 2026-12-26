# FastCtx

[English](./README.md) | **简体中文**

> 这是 [yc-duan/fastctx](https://github.com/yc-duan/fastctx) 的 Fooljack Windows
> 稳定性增强分支，已同步到上游 `v0.2.4`
> (`86dac0c99efae7859ed2be468f68c16e58f5e16a`)。仓库包含完整上游源码；上游来源、
> 本地修改和验证边界见 [UPSTREAM.md](./UPSTREAM.md)。

## Claude Code、Codex 与 CC Switch 的 Windows 一键安装

### Windows x64 0.3.4 R2 · 断线恢复、长命令与 Office 读取

R2 更新了 Office 解析库和 PDF 接口库。首版 0.3.4 用户可直接更新，程序版本号保持 0.3.4，请按 [EXE 校验值](./checksums/SHA256SUMS) 区分版本。

**[下载 Windows ZIP](https://github.com/Fooljack/Fast-CTX/releases/download/windows-0.3.4-r2/fastctx-x86_64-pc-windows-msvc.zip)** · [安装与升级说明](./docs/install-windows-release.md) · [校验值](https://github.com/Fooljack/Fast-CTX/releases/download/windows-0.3.4-r2/SHA256SUMS)

安装 Git for Windows，退出使用旧版 FastCtx 的客户端，将 ZIP 完整解压到空文件夹。
只用 Codex 和可选的 CC Switch 时，在解压文件夹打开 PowerShell，运行一条命令即可。

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\install-fastctx-windows.ps1 -SkipClaudeCode
```

如需同时注册已安装的 Claude Code，去掉 `-SkipClaudeCode`。导入后重启客户端并开新会话。
在解压目录运行 `.\fastctx.exe --version` 应显示 `fastctx 0.3.4`，可核对 [EXE 校验值](./checksums/SHA256SUMS)。
共享主机退出后，代理可重连或转入独立模式。新版还支持长命令、字符续读、Office 文本、文件排除与详情。
详见[新版使用说明和限制](./docs/architecture-0.3.4.zh-CN.md)及[早期版本性能记录](./docs/architecture-0.3.2.zh-CN.md)。Linux 和 macOS 下载包沿用 v0.3.1。

```powershell
Get-FileHash "$env:USERPROFILE\.fastctx\bin\fastctx.exe" -Algorithm SHA256
```

### 只把这个仓库链接交给智能体

```text
https://github.com/Fooljack/Fast-CTX
```

当前仓库已经公开，智能体只需这个链接即可获取 raw bootstrap 和 Release 地址。如果使用私有
fork，目标电脑必须已经拥有读取权限（例如已配置 GitHub 登录凭据或组织访问）；安装器不会
收集凭据。

Windows x64 上，智能体应先把引导脚本下载成文件，再执行；不要把远程
PowerShell 直接通过管道传给 `Invoke-Expression`：

```powershell
$bootstrap = Join-Path $env:TEMP 'install-fastctx-from-github.ps1'
Invoke-WebRequest `
  'https://raw.githubusercontent.com/Fooljack/Fast-CTX/main/scripts/install-fastctx-from-github.ps1' `
  -OutFile $bootstrap
powershell.exe -NoProfile -ExecutionPolicy Bypass -File $bootstrap
```

引导脚本会跟随 GitHub 的最新稳定 Release 下载重定向，只从构造出的 GitHub HTTPS
地址下载 Windows ZIP 与 Release 级 `SHA256SUMS`，校验归档后调用包内安装器；它不调用
受限流影响的 GitHub API。需要固定复现时传 `-Tag windows-0.3.4-r2`，而不是跟随 `latest`。

手动安装时，从同一个 GitHub Release 下载
`fastctx-x86_64-pc-windows-msvc.zip` 与 Release 级 `SHA256SUMS`。校验归档、解压，
然后在解压目录运行：

```powershell
certutil -hashfile .\fastctx-x86_64-pc-windows-msvc.zip SHA256
Set-ExecutionPolicy -Scope Process Bypass -Force
.\install-fastctx-windows.ps1
```

ZIP 已包含预编译 `fastctx.exe`、安装/配置脚本、精确 Agent 说明模板、安装说明、许可
文件与包内 `SHA256SUMS`，不需要 Rust、Cargo 或 Node.js；必须安装 Git for Windows。
默认通过 Claude Code 官方 CLI 写入用户级 MCP 定义；如果明确只需要 Codex 和可选的
CC Switch 集成，可传 `-SkipClaudeCode`。

安装器把二进制发布到 `~/.fastctx/bin/fastctx.exe`，保留 Codex TOML 与 Markdown 中
非 FastCtx 内容，向 Claude Code 和 Codex 写入已验证的标准预算（`54000`、`10800`、
`5400`、`10800`、`5400`）。它只更新全局说明文件中由
`<!-- fastctx:begin -->` 与 `<!-- fastctx:end -->` 包围的区段，尊重
`CLAUDE_CONFIG_DIR`，并优先选择非空 `AGENTS.override.md`。若已有不同的同名
`fastctx` Claude/Codex MCP 定义，安装会停止；审查冲突后才可显式传
`-ForceMcpRegistration`。安装和 `-VerifyOnly` 都要求精确九工具 manifest，正常安装
还会真实调用全部九个工具。

CC Switch 默认导入 Claude Code 和 Codex，加 `-SkipClaudeCode` 时默认只导入 Codex。
可用 `-CcSwitchApps 'claude,codex,gemini'` 指定范围，或用 `-SkipCcSwitch` 跳过。
核对命令、参数、环境与超时（启动 120 秒、工具 300 秒）后点击 **Import**。
已有同名条目可能只合并应用开关。若条目陈旧或没有弹窗，在安装命令末尾加
`-NoLaunchCcSwitch` 重新运行，把打印出的服务器 JSON 粘贴到 CC Switch 的 MCP 编辑器中，
更新 `fastctx`。切换供应商后再检查一次。使用 CC Switch 同步 Codex 提示词时，
把包内 `fastctx-agent-guidance.md` 里的规则区块合并到正在使用的提示词，保留原有其他内容。

受管 Agent 规则要求：支持的本地操作优先使用 FastCtx；同一目标必须连续三次合理且
每次根据上次错误修正命令、路径、参数或策略后仍失败，才可降级到原生 PowerShell 或
Bash。原样重复失败调用不计数，`apply_patch` 等宿主专用工具明确豁免。

仍可从仓库 checkout 安装，但不会隐式编译源码；只有在 Rust 1.88 或更高版本的
checkout 中显式传 `-BuildFromSource` 才会编译。仓库链接安装合同、校验、路径、冲突、
CC Switch 行为和降级边界见 [Release 安装说明](./docs/install-windows-release.md)与
[Windows 集成说明](./docs/fastctx-windows-integration.md)。

### 上游用法参考

以下 npm 命令对应上游发行渠道。要使用本仓库的 Windows 修复和自动配置，请使用页面顶部的 ZIP。

FastCtx 是一个纯本地的 Rust 工具运行时，通过 MCP 提供文件读取、内容搜索、文件查找、批量替换和 Bash 命令执行能力。

仓库操作由常驻进程完成，输入参数和返回结果都有稳定结构。模型可以用更少的步骤取得所需上下文，并把精力留给代码理解、修改决策和结果验证。

```console
npm install --global fastctx
fastctx
```

`fastctx` 命令会打开控制终端。检查变更后选择 **Apply**，再启动新的 ChatGPT / Codex 会话即可使用。

当前优先支持 ChatGPT App 与 Codex CLI；Windows Release 安装器还会在用户级注册 Claude Code。任何 MCP client 也可以直接注册 `fastctx serve`。

## FastCtx 解决什么

编码智能体访问仓库时，经常要临时拼接 shell 命令，处理引号、转义、路径和平台差异，再从终端文本中提取真正需要的信息。一次简单的文件读取或符号搜索，也可能让模型花掉多轮工具调用来确认命令是否正确、结果是否完整。

这些步骤会占用上下文和推理过程。模型需要同时关注代码问题与工具问题：PowerShell 语法有没有写对，路径是否被错误转义，编码是否产生乱码，长输出是否被宿主截断。工具链越绕，留给仓库本身的信息空间越少。

FastCtx 将常见仓库操作整理成结构化输入输出。模型提供路径、pattern、范围和模式等参数，工具返回格式稳定、边界清楚的结果。命令拼接、目录遍历、编码处理、分页和输出收口由 Rust 运行时负责。

这组工具覆盖编码任务的主要环节：

- `read` 读取文本、图片、PDF 和原始字节；
- `grep` 搜索文件内容；
- `glob` 查找文件；
- `replace` 执行机械批量替换；
- `run`、`run_background`、`job_output`、`job_kill`、`job_list` 执行 Bash 命令并管理可跨会话的持久后台任务。

这能极大减轻模型对工具本身的注意力负担（比如关注在处理 PowerShell 命令正确性上），提高上下文有效性，提高任务完成速度和质量。

## 安装

### 使用 npm 安装

需要 Node.js 18 或更高版本：

```console
npm install --global fastctx
fastctx
```

首次启动会进入全屏控制终端。界面支持 17 种语言，主要操作包括：

1. 调整输出档位；
2. 让 grep/glob 保持自动并行，或显式设置 CPU 核数上限；
3. 按需启用 **Bash terminal**；
4. 设置当前用户的后台任务存储、并发上限与 AI 列表分页条数；
5. 在 **Jobs** 页面汇总查看所有 FastCtx 会话中正在运行的任务、跟随输出，并按需终止；
6. 经过确认后把全部用户偏好恢复到出厂默认；
7. 在 Apply 页面检查宿主配置变更，确认应用并重启 ChatGPT / Codex 会话。

Apply 会把当前二进制复制到 `~/.fastctx/bin/`，并让宿主配置指向这个稳定路径。清理或升级 npm 缓存后，已经应用的配置仍然有效。

启动时，FastCtx 会先按本次启动来源检查更新，然后才进入主菜单。检查期间显示一个简短的检查画面，等待时间有严格上限：若检查无法完成——离线、超时、限流——FastCtx 会静默进入，独立的 **更新** 界面随时提供手动检查。检测到可安装的新版本时，会直接打开更新界面询问：**更新并重启**，或 **继续使用** 当前版本。成功结果会在 `~/.fastctx` 之外的机器级私有存储中缓存 24 小时，因此多数启动完全不触网。npm 启动会针对实际 launcher 包，使用全新的独立缓存和 `--prefer-online` 查询；直接下载的 GitHub Release 程序会从 GitHub 的 `releases/latest` 网页重定向读取稳定 tag。

如果 GitHub 已发布新版本、但 npm 暂时还没有显示对应版本，FastCtx 会明确进入“等待 npm 同步”界面，而不是相信陈旧结果。每次 **重试** 都会再建一个独立缓存，不清理、也不修改用户原有 npm 缓存。网络、限流等瞬态失败保持安静，并记录在 **状态** 页面；发布元数据结构异常只警告一次。状态页面也提供绕过 24 小时缓存的手动检查。确认 npm 更新后只安装精确版本，并禁用生命周期脚本。GitHub Release 更新会下载本仓库对应平台的归档与汇总 `SHA256SUMS`，先校验归档，再安全解出二进制、执行版本探测并原子替换；重启健康检查失败会回滚。npm 更新失败会精确恢复先前包版本；任何更新事务失败都会重新打开旧版 TUI 并显示警告。更新成功后，由 FastCtx 拥有的 `~/.fastctx/bin/` Apply 副本会同步更新，外部改写过的副本保持不动。

`cargo install` 构建和内部 `~/.fastctx/bin/` runtime 不会自行更新。可设置 `FASTCTX_DISABLE_UPDATE_CHECK=1` 关闭 TUI 启动检查。

**Unapply** 会终止从受管 bin 目录运行的 FastCtx 进程镜像，撤销 FastCtx 管理的配置并删除受管数据。用户在 Apply 之后修改的共享设置会保留。

### 安装遇到 404

镜像源同步官方源的新版本有延迟。新版本刚发布时，走镜像安装可能返回 `404 Not Found`——最常见的是平台二进制包：npm 把它作为可选依赖安装，失败时会静默跳过，于是 `fastctx` 装上了却起不来。

只让这一次安装走官方源：

```console
npm install --global fastctx --registry=https://registry.npmjs.org/
```

`--registry` 只作用于当前这条命令，不改动 npm 配置。如果希望长期使用官方源：

```console
npm config set registry https://registry.npmjs.org/ --location=user
```

装好之后，**更新** 界面会分别探测本机 npm 配置的源、官方源与 registry.npmmirror.com，并从第一个同时具备 launcher 和对应平台包的源安装。版本号始终以官方源与 GitHub 为准，镜像不会让 FastCtx 认为存在官方尚未发布的版本。

### 一次性运行

```console
npx fastctx
```

`npx` 无需全局安装即可打开同一个控制终端。Apply 仍会把二进制复制到 `~/.fastctx/bin/`，npx 缓存被清理后已应用的配置依旧有效；只有 `fastctx` 命令本身需要全局安装。

### 非交互使用

```console
fastctx apply --tier standard --yes
fastctx status
fastctx jobs
fastctx jobs kill j-a1b2c3
fastctx unapply --yes
```

- `apply`：安装并写入配置；
- `status`：检查配置、二进制和 MCP 握手；
- `jobs`：列出运行中的后台任务；
- `jobs kill <job_id>`：终止指定后台任务及其完整进程树；
- `unapply`：撤销 FastCtx 管理的内容；
- `lang <code>`：设置控制终端语言。

`status` 使用 `[PASS]`、`[INFO]`、`[FAIL]` 三种状态，也会显示探测到的搜索 CPU 上界以及配置值/实际生效并行度。出现 `[FAIL]` 时退出码为非零。

### 工具上限与设置重置

grep/glob 默认使用自动并行度：操作系统报告的可用并行度，最高 16。在 **配置 → 搜索** 中，可用 ←/→ 选择预设，也可按 Enter 输入 `auto` 或界面显示的 `1..=最大值` 范围内任意整数。该设置在共享控制中心启动时读取；控制中心重启后生效，不需要 Apply。

也可以在 `~/.fastctx/config.toml` 中手工写入同一设置：

```toml
[search]
max_cpu_cores = 4
```

省略该键时完全保留原有自动行为。类型错误、空值、零、负数和超过引擎显示上界的值都会阻止 `serve` 启动，并给出诊断；FastCtx 不会改写源文件。这个数字约束的是单个搜索请求的有效并行度：该请求的 base lane 与共享额外 worker 合计不超过 N。并发请求仍各自保留 base lane，因此它不是 CPU affinity，也不是严格的进程级或整机级 governor。

replace 默认允许最大 256 MiB 的输入文件和替换结果。在 **配置 → 编辑** 中，可用 ←/→ 选择 64 MiB 至 4 GiB 的粗档位。保存后，下一个 replace 请求就会使用新值，已经打开的 Codex 会话也一样；不需要 Apply。上限越高，replace 可使用的内存越多；设置过高可能导致内存不足。

也可以手工设置；最小值为 64 MiB，最大值为 4096 MiB：

```toml
[replace]
max_file_size_mib = 512
```

**配置 → 重置 → 重置全部设置** 的确认页默认选中 **No**。确认后，语言、输出预算、Bash/job 限制、搜索 CPU 上限、replace 文件上限和更新设置等全部用户偏好都会恢复默认；Apply 所有权回执、已安装二进制、宿主配置与运行中的 job 保留不动。恢复默认 1024 MiB 历史留存配额时，超出配额的最旧 finished 记录可能立即被正常回收。

### 其他分发方式

```console
cargo install fastctx --locked
```

GitHub Releases 为 Windows x64 提供 zip，为 Linux x64、macOS x64 和 macOS arm64 提供保留执行位的 tar.gz。每个归档都有包内 `SHA256SUMS`，Release 级 `SHA256SUMS` 则校验归档本身。Windows ZIP 还包含扁平安装器、配置器、九工具 smoke、Agent 说明模板和 `INSTALL-WINDOWS.md`，无需源码 checkout 即可安装。

## 工具

FastCtx 提供九个同级 MCP 工具：

| 工具 | 用途 |
|---|---|
| `read` | 读取任意受支持的单文件，或批量读取 1–32 个文本文件 |
| `grep` | 搜索单个文件或项目树中的内容 |
| `glob` | 按路径模式查找文件 |
| `replace` | 对文件或项目树执行机械批量替换 |
| `run` | 前台执行 Bash 命令 |
| `run_background` | 启动后台 Bash 任务 |
| `job_output` | 查询后台任务并显示最新的未见输出 |
| `job_kill` | 终止后台任务的整个进程树 |
| `job_list` | 找回运行中及已留存的终态任务 |

`read`、`grep`、`glob`、`replace` 默认发布。其余五个工具通过控制终端中的 **Bash terminal** 开关启用；启用后，它们与文件工具位于同一个 `mcp__fastctx__*` 命名空间。

### `read`

`read` 读取文本时返回 1 基行号，并支持分页：

```json
{
  "file_path": "V:/repo/src/main.rs",
  "offset": 120,
  "limit": 40
}
```

```text
120	fn main() {
121	    ...
159	}

(Complete: requested range; lines 120-159 of 512 shown.)
```

上例请求的 40 行已经读完。遇到 `Partial` 时按末行参数续读，包括超长行的 `character`。该位置从 1 开始，按 Unicode 标量计数。批量请求可用顶层 `limit` 设置每个文件的默认行数，单项可覆盖它。默认构建也能读取 DOCX、XLSX 和 PPTX 正文。

已经知道多个相关文本文件时，应一次批量传入，避免为每个文件额外消耗一轮智能体往返：

```json
{
  "files": [
    {"path": "V:/repo/src/main.rs", "offset": 120, "limit": 40},
    {"path": "V:/repo/src/config.rs"},
    {"path": "V:/repo/docs/legacy.txt", "encoding": "gbk"}
  ]
}
```

`files` 形态接受 1–32 个文本文件，严格保持请求顺序，并在同一份 read 预算内装箱。某个成员不存在、为空、属于二进制或编码无法判定时，问题会留在该文件自己的段内，其余文件继续处理。预算装满后，末行 `Partial` 会给出下一次调用可原样使用的紧凑 `files=[...]` 数组，包含逐文件 offset、剩余 limit 与 encoding。图片、PDF 和 hex 视图仍使用单文件调用。

`read` 还支持：

- PNG、JPG、GIF、WebP、BMP 图片；
- PDF 文本层和页面渲染图；
- 任意文件的分页 hex 视图；
- UTF-8、BOM 以及常见本地编码。

自动编码判定采用证据充分的结果。编码存在歧义时，错误信息会列出候选和重试方式，可以使用 `encoding` 明确指定：

```json
{
  "file_path": "V:/repo/docs/legacy.txt",
  "encoding": "gbk"
}
```

读取二进制文件时，可以使用：

```json
{
  "file_path": "V:/repo/data/cache.bin",
  "view": "hex"
}
```

`read` 响应使用与宿主一致的精确 `o200k_base` 计算收口，动态续读或完成说明也计入 token 预算。文本读取采用流式收集；正文达到有界预算后停止继续保存，同时保留 1 基行号、行截断、编码说明和精确的下一次 offset。批量读取最多接受 32 个成员，保持请求顺序，并返回可原样重放的逐文件续读数组。hex 通道默认使用 2,000 行窗口，先建立一次 prefix checkpoint 图，再只探测每个候选的短终态说明，最后独立完整校验一次 token 数。这样不会为每个被拒绝的 prefix 重新拼接并完整分词整个 hex 响应，同时不改变 hex 字节、列格式、offset、limit 或 `Partial`/`Complete` 语法。

响应预算是安全边界，不保证任意输入都能一次返回。响应过大时，应提高对应预算，或按返回的续读参数继续调用。文本和 shell 展示行最多 2,000 个字符；grep 搜索缓冲和捕获匹配内容各有 64 MiB 安全上限；replace 输入文件和结果默认限制为 256 MiB，可配置为 64 MiB 至 4 GiB；遍历、候选文件、PDF 与协议上限仍然有效。这些限制与精确 token 收口相互独立。

优化后的 replace 路径会识别不含 capture 引用的字面量替换，增量扫描匹配，并在每个文件内复用一次编码后的替换字节。含 capture 的替换仍保留 `$0`、`$1`、`${name}`、零宽匹配、`max_replacements`、编码和结果大小限制语义。所有写入仍使用同目录原子提升和 revision/CAS 检查，保留编码/BOM/EOL、尾随换行及未修改字节，保持符号链接目标语义，并拒绝硬链接目标。

本轮测量使用真实 MCP `serve` 协议和 release 二进制。在一台 Windows 机器上，64,000,000 字节二进制（4,000,000 行 hex）在 checkpoint 路径前的预算 100 和 1,000 中位数约为 344 ms 和 35.5 s，之后约为 5.4 ms 和 46.8 ms；预算 8,500 的样本约为 398 ms。另一组 70 MiB 文本 fixture 在预算 100–8,500 间约为 55–59 ms，预算 8,500 下完整 32 文件批次约为 21 ms。这些数字只表示可复现的测量范围，不是普遍 Bash 持平声明、与机器无关的阈值，也不保证所有文件系统、编码或负载都相同。除非调用方另行启用并验证确定性条件，否则并发运行不承诺逐位一致。

### `grep`

`grep` 使用 ripgrep 同源的 Rust regex 引擎：

```json
{
  "pattern": "fn \\w+_lock",
  "path": "V:/repo/src",
  "output_mode": "content",
  "context": 1
}
```

```text
V:/repo/src/edit/locks.rs
62-/// Cross-process lock keyed by file identity.
63:pub fn acquire_path_lock(identity: &PathIdentity) -> LockGuard {
64-    ...

(Complete: all 1 result shown.)
```

`output_mode` 有四种取值：

- `files_with_matches`：返回命中文件；
- `content`：按文件分组展示匹配内容；
- `count`：返回每个文件的 occurrence 数；
- `summary`：完成全量扫描后返回总数。

搜索默认尊重 `.gitignore` 和 `.ignore`，包含隐藏文件，排除 `.git` 与二进制文件。常用筛选参数包括 `glob`、`type`、`case_insensitive`、`multiline` 和 `context`。结果通过 `head_limit` 与 `offset` 分页。

编码判定存疑的文件会进入跳过报告，报告中包含路径、原因和解决参数。单文件可以传 `encoding`，目录搜索可以传 `fallback_encoding`。

### `glob`

`glob` 接受字符串或相对搜索根的模式数组。示例 `["**/*.rs","!tests/**"]` 会排除测试目录。排除规则优先。传入 `output_mode="details"` 可逐行获取包含路径、字节数、UTC 修改时间的 JSON。

```json
{
  "pattern": "**/*.toml",
  "path": "V:/repo",
  "sort": "modified"
}
```

```text
V:/repo/crates/core/Cargo.toml
V:/repo/Cargo.toml

(Complete: all 2 files shown.)
```

主要参数：

- `filter_mode: "project"`：应用忽略规则，排除 `.git`，保留隐藏文件；
- `filter_mode: "all"`：列出全部文件；
- `sort: "path"`：按稳定路径顺序排列；
- `sort: "modified"`：按修改时间从新到旧排列；
- `offset` / `limit`：分页读取结果。

### `replace`

`replace` 适合处理机械、确定性的批量修改，例如符号重命名、import 改写、配置键迁移和固定模式删除。生成式代码修改与逐处语义编辑由宿主的 `apply_patch` 处理。

```json
{
  "pattern": "old_name\\(",
  "replacement": "new_name(",
  "path": "V:/repo/src",
  "glob": "**/*.rs",
  "dry_run": true
}
```

```text
...

(Complete: dry run — 12 matches in 3 files; nothing written.)
```

`replace` 会在写入前冻结候选集并统计完整命中数。`dry_run` 用于预览，`max_replacements` 用于限制影响范围。

每个文件在提交前都会重新校验。写入采用同目录原子替换，并保留原编码、BOM、换行风格、尾随换行、Unix mode 和未修改字节。并发改动会让对应文件进入失败报告，其他文件继续处理。

### `run`

`run` 前台执行 Bash 命令，返回合并后的 stdout、stderr 和退出码。Windows 使用 Git Bash，macOS 和 Linux 使用系统 Bash。

```json
{
  "command": "cargo test --quiet 2>&1 | tail -n 40",
  "timeout_ms": 180000
}
```

命令运行在非交互环境中。安装、确认和编辑类命令需要带 `-y`、`--no-edit` 等参数。非零退出码会作为执行结果返回。

在 Windows 上，FastCtx 自己创建的所有非交互子进程都默认以无控制台窗口方式启动，包括 Bash 探测、前后台 Bash、分离监督进程和 doctor 探针；用户无需记住任何隐藏窗口参数。若命令本身显式启动 GUI 或新的终端窗口，该可见效果仍会按命令意图发生。

输出使用有界内存缓冲。响应容量不足时，终态会说明截断范围，并给出完整输出的处理方式：将命令输出重定向到文件，再用 `read` 分页查看。

### `run_background`

`run_background` 启动后台 Bash 任务并立即返回 job id，适合构建、测试、开发服务器和其他长时间运行的命令。

每个任务由独立监督进程管理，不归 MCP server 所有。server 退出、ChatGPT / Codex 重启或切换会话时，任务仍会继续运行，直到命令自然结束或被 `job_kill` 终止。后台任务不提供超时参数。

输出与退出状态保存在 `~/.fastctx/jobs/`，因此新的 FastCtx server 可以凭同一 job id 继续读取。对于按当前格式启动的任务，打印的一切都会追加进那里的一个纯文本日志文件——不做轮转、不丢弃——任务启动时会返回它的路径，`read` 与 `grep` 可以直接作用于它。

只要一个 FastCtx server 仍在追踪它启动或查询过的任务，该 server 的每个成功文本结果都会附带一行后台读数，列出各任务当前状态与已运行时间。读数只会在下一次工具调用时刷新；它不是通知，调用方停下来时不会收到任何推送。终态条目会一直保留，直到该 server 用 `job_output` 或 `job_kill` 处理对应任务。

### `job_output`

`job_output` 查询一个后台任务（也能查询此前会话启动的任务），返回 `running`、`exited` 或 `interrupted` 状态，以及调用方尚未看到的最新输出。`wait_ms`（0–240000，默认 30000）是这次查询最多可以花多久：任务结束即返回，否则等满这个窗口，中间新行不会让调用提前返回。需要立刻拍快照就传 `wait_ms=0`；只有手上没有其他事可做时才应调大它，因为这次调用会一直阻塞。当前格式的输出过长时按窗口交付——装得下的最新若干行，加上首次调用时日志开头的一段——并由一条注给出被跳过的确切行号区间和可供读取的日志路径。该日志的行号与 `after_seq` 使用的 `seq` 是同一套编号，因此在两个工具之间移动无需换算。上一版分段格式写出的记录仍可读取，也兼容旧监督进程继续追加；但它不会假装拥有直接日志坐标，旧环形窗口已经淘汰的字节也无法恢复。

只有任务结束后才会出现 `Complete`；开发服务器或 watcher 可能永远不会到达该状态。当前格式后台任务的日志会保留每一行，所以响应里没展示的内容，一次 `read` 或 `grep` 就能取回；只有上一版格式创建的存量记录受前述兼容边界限制。

### `job_kill`

`job_kill` 终止指定后台任务及其整个进程树。任务已经自然退出时，调用会返回现有退出状态。

### `job_list`

`job_list` 默认使用 `status="running"`，只返回运行中的任务。显式传 `status="finished"` 可查看保留的已退出或已中断记录；确实需要两种生命周期时才用 `status="all"`。每种生命周期内按时间从新到旧排序；`offset` 用于续页，`limit` 只覆盖本次调用的已保存页大小。

终态记录没有 TTL。只有当前用户的 `fastshell.job_storage_limit_mib` 超限时，FastCtx 才会从最旧终态记录开始回收；默认上限为 1024 MiB。运行中的任务及其记录永不被回收。`fastshell.max_running_jobs` 限制该用户全部 FastCtx 会话合计的并发后台任务数，默认 128。`fastshell.job_list_limit` 是默认每页数量，默认 20、有效范围 1–100，TUI 预设为 10 / 20 / 50 / 100。三项设置保存后都立即生效，无需 Apply。

TUI 的 **Jobs** dashboard 直接扫描同一份当前用户 registry，但只显示当前仍在运行的任务，并汇总所有 FastCtx server 与 TUI 实例。任务结束后会从列表消失，同时短暂提示其保留输出仍可由智能体通过 `job_output` 读取。界面按真实来源会话标签分组，并显示 workspace、server PID 与父进程信息；列表用固定列对齐相对时间和 job id，过长的 ASCII/CJK 命令会在同一右边界显示省略号。右侧详情显示精确到秒的 UTC 开始时间和实时 `HH:MM:SS` 已运行时长。输出仍支持水平和纵向移动；页脚固定为一行，优先保留关键按键，并在宽度允许时补充 `←/→ 输出`、`PgUp/PgDn 滚动` 与 `F 跟随`。ChatGPT / Codex 没有向 MCP server 暴露对话标题或 id，因此 FastCtx 不会伪造一个对话名。

## 安全与隐私

FastCtx MCP server 继承宿主进程的本地权限。

| 能力 | 默认状态 | 访问范围 |
|---|---|---|
| `read` / `grep` / `glob` | 开启 | 宿主进程有权读取的本地文件 |
| `replace` | 开启 | 本地文件写入，带 dry-run、CAS 和原子替换保护 |
| Bash 工具 | 关闭 | 用户启用后可执行 Bash 命令 |
| TUI 更新检查 | npm 与 GitHub Release 启动时开启 | 从 `registry.npmjs.org` 与 GitHub 的 `releases/latest` 网页重定向获取版本元数据；下载必须由用户确认 |
| MCP runtime 网络请求 | 无 | `serve` 与工具调用不产生遥测或更新流量 |

启动检查只会发送 FastCtx 版本、常规 HTTPS 请求元数据，以及 npm 的标准仓库请求；不会发送仓库路径、任务数据或文件内容。后台任务的命令、工作目录、输出与退出状态只保存在当前用户的私有目录 `~/.fastctx/jobs/` 中；当前格式任务使用完整纯文本日志。FastCtx 不会上传这些数据。Bash 命令仍可按照命令本身访问网络。预构建版本已经内嵌 PDF 引擎。

MCP server 位于宿主文件沙箱之外。需要逐次确认写入和命令执行时，可以配置：

```toml
[mcp_servers.fastctx]
default_tools_approval_mode = "writes"
```

- `writes`：确认 `replace` 和 shell 执行工具；
- `prompt`：确认全部工具调用。

`replace` 默认随文件工具发布。宿主的 read-only 模式只覆盖宿主自身工具，MCP 写入仍按 server 权限执行。依赖只读边界时，请同时设置 `writes` 或 `prompt`。

## FastCtx 会修改什么

FastCtx 使用或管理以下内容：

- `~/.fastctx/bin/fastctx(.exe)`：稳定的自安装二进制；
- `~/.fastctx/config.toml`：控制终端配置与 Apply 回执；
- `~/.fastctx/jobs/`：由 `run_background` 按需创建的持久后台任务记录与当前格式完整输出日志；
- `~/.codex/config.toml` 中的 `[mcp_servers.fastctx]`，其中包括 `tool_timeout_sec = 300`；
- `direct_only_tool_namespaces` 中的 `mcp__fastctx` 元素；
- Codex 生效的全局 `AGENTS.override.md` 或 `AGENTS.md` 中带边界标记的 FastCtx 段；
- 使用 Windows 安装器时，Claude Code 用户级 MCP 定义和生效全局 `CLAUDE.md` 中带边界标记的 FastCtx 段（尊重 `CLAUDE_CONFIG_DIR`）；
- 用户确认后的 `tool_output_token_limit` 档位值。

FastCtx 使用 `toml_edit` 修改已有 TOML，保留注释、格式和其他配置。Unapply 按写入所有权逐项撤销，用户后续改动会保留；删除 `~/.fastctx/` 前会先终止所有运行中的后台任务。

## License

FastCtx 采用 Apache License 2.0。

再分发 FastCtx、将其内置进其他产品，或在其之上构建时，第 4(d) 条要求你在第三方声明通常出现的位置复现 [`NOTICE`](./NOTICE) 中的归属声明——对源码仓库而言，即你的 README。该声明标明来源 https://github.com/yc-duan/fastctx ，并写明你所做的改动是你自己的工作与你独自的责任，不代表本项目作者的认可，作者亦不承担由此产生的任何责任。第 4(b) 条另行要求你修改过的文件带有显著的修改声明。

内嵌 Pdfium 的第三方许可见 [`THIRD_PARTY_LICENSES.md`](./THIRD_PARTY_LICENSES.md)。

## 联系方式

FastCtx 由 [yc-duan](https://github.com/yc-duan) 创建和维护。集成、再分发、合作或任何其他事宜，欢迎联系：dy2958830371@gmail.com。

## 致谢

感谢 [linuxdo](https://linux.do/) 社区的讨论、分享与反馈。
