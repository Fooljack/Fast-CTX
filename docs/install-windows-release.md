# Install FastCtx on Windows

## Windows x64 快速安装（Codex / CC Switch）

本页对应 `windows-0.3.4-r2`。R2 与首版都显示 `fastctx 0.3.4`，请使用本次 Release 的 SHA256SUMS 核对下载包。

Windows x64 0.3.4 沿用 `serve --enable-shell` 和原有九个工具名。已有 CC Switch 条目若使用下方的固定路径和相同配置，更新 EXE 即可。请勿重复注册。
使用 `fastctx diagnostics` 可以查看当前启动环境下每项工具的有效预算。要复现客户端配置，请使用同一组环境变量。运行时诊断可临时设置 `FASTCTX_RUNTIME_DIAGNOSTICS=1`，结果只写入标准错误流。
多客户端可以在单独的终端运行 `fastctx shared-host`，保留该窗口，客户端仍用原来的启动参数。默认无需常驻服务。详见[使用说明](https://github.com/Fooljack/Fast-CTX/blob/windows-0.3.4-r2/docs/architecture-0.3.4.zh-CN.md)。
从旧版升级时请下载新版 ZIP，按下方步骤重新安装。安装后在 PowerShell 运行
`& "$env:USERPROFILE\.fastctx\bin\fastctx.exe" --version`，应显示 `fastctx 0.3.4`。
安装前请装好 Git for Windows，退出正在使用旧版 FastCtx 的客户端。
将 ZIP 完整解压到一个空文件夹，在该文件夹打开 PowerShell，选择一条命令运行。

```powershell
# 只配置 Codex。已安装 CC Switch 时确认导入到 Codex。
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\install-fastctx-windows.ps1 -SkipClaudeCode

# 同时配置 Codex 与 Claude Code。需要已安装 Claude Code CLI。
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\install-fastctx-windows.ps1
```

1. 安装器会检查校验和、自动寻找 Git Bash、写入用户级配置和 FastCtx 规则，并调用九个工具自检。
   如果找不到 Git Bash，在命令末尾加 `-GitBash "C:\Program Files\Git\bin\bash.exe"`，换成实际路径。
2. 使用 CC Switch 时，核对导入窗口再点 **Import**。已有同名条目可能沿用旧配置。
   此时在所选命令末尾加 `-NoLaunchCcSwitch` 重跑，复制终端打印的服务器 JSON，
   在 CC Switch 的 MCP 页面编辑原有的 `fastctx`，保留所需应用开关。未弹出窗口也可这样手动添加。
   如果启用了 CC Switch 的 Codex 提示词同步，请同时将包内 `fastctx-agent-guidance.md` 的完整区块合并进当前提示词，避免重复。
3. 如果提示已有不同的 `fastctx`，先核对旧定义、备份自定义设置。确认替换后才在安装命令末尾加
   `-ForceMcpRegistration`。安装器不会直接写 CC Switch 数据库。
4. 完全重启 Codex，开新会话测试读取文件。切换供应商后再检查一次。只装 Codex 时可在解压目录运行
   `powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\install-fastctx-windows.ps1 -SkipClaudeCode -VerifyOnly`。
   它检查本机配置及工具，不检查 CC Switch 数据库。

正常配置为 `%USERPROFILE%\.fastctx\bin\fastctx.exe`，参数 `serve --enable-shell`，启动超时 120 秒，
工具超时 300 秒。环境中的 HOME、USERPROFILE、CODEX_HOME 和 FASTCTX_BASH 都应指向本机目录。
如果显示 `falling back to a full standalone MCP server` 且工具正常，这是受限 Windows 环境下的预期行为。
断连后先确认上次写入或命令的结果，避免重复执行。

### 可选的 Codex 工具优先级说明

安装器自动写入与程序内置内容一致的 `fastctx-agent-guidance.md`。如果还需要本机使用的额外优先级说明，
可把下面一段放在受管区块之前。使用 CC Switch 管理提示词时在当前 Codex 提示词中添加一次即可。

```markdown
# FastCtx tool priority

- Use FastCtx first for local file operations, shell commands and background jobs.
  Keep using it while the matching tool succeeds. Follow the retry rules in the managed block.
- Use the host's apply_patch for manual or semantic edits. Use a native tool for Windows-only APIs.
- Do not run fastctx apply or fastctx unapply unless explicitly requested.
- If a write or command loses its connection, check its effects before retrying.
```

## English

The Windows x64 archive includes a prebuilt `fastctx.exe`. For Codex only, install Git for Windows, exit clients using FastCtx, and run `powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\install-fastctx-windows.ps1 -SkipClaudeCode` from a fresh extraction. Restart Codex after installation. For an existing CC Switch entry, add `-NoLaunchCcSwitch` to print the server JSON and update the existing MCP entry in the editor. If CC Switch manages your Codex prompt, merge the packaged guidance block into that prompt once.

## Give an AI agent only the repository link

Repository:

```text
https://github.com/Fooljack/Fast-CTX
```

This repository is public, so the raw bootstrap and Release URLs can be fetched with only this
link. If you use a private fork, the target computer must already have permission to read it (for
example, an authenticated GitHub credential or organization access); the installer never collects
credentials.

An agent can install the latest verified Windows Release without cloning or compiling the repository. It should download the bootstrap script as a file, inspect it if required by local policy, and then execute it. Do not pipe remote PowerShell directly into `Invoke-Expression`.

```powershell
$bootstrap = Join-Path $env:TEMP 'install-fastctx-from-github.ps1'
Invoke-WebRequest `
  'https://raw.githubusercontent.com/Fooljack/Fast-CTX/main/scripts/install-fastctx-from-github.ps1' `
  -OutFile $bootstrap
powershell.exe -NoProfile -ExecutionPolicy Bypass -File $bootstrap
```

The bootstrap follows GitHub's latest stable Release download redirect (or an explicitly pinned tag), downloads exactly `fastctx-x86_64-pc-windows-msvc.zip` and the Release-level `SHA256SUMS` from constructed HTTPS GitHub URLs, verifies SHA-256, extracts into a unique temporary directory, and runs the packaged installer without calling the rate-limited GitHub API. Pin a published version when reproducibility is more important than following `latest`:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass `
  -File $bootstrap -Tag windows-0.3.4-r2
```

## Prerequisites

- Windows 10 or newer, x64.
- Git for Windows, including Git Bash.
- Claude Code if you want automatic Claude Code MCP registration. Codex can be configured before or after its CLI is installed.
- Optional: CC Switch. Update it to v3.19.0 or newer before accepting MCP deep links so its confirmation dialog displays the complete command, arguments, URL, and environment with credential-shaped values masked.

## Verify a manual download

Download the archive and the Release-level `SHA256SUMS` file from the same GitHub Release, then compare:

```powershell
certutil -hashfile .\fastctx-x86_64-pc-windows-msvc.zip SHA256
Select-String 'fastctx-x86_64-pc-windows-msvc.zip' .\SHA256SUMS
```

After extraction, the archive's own `SHA256SUMS` lists every flat payload file. The installer authenticates
that complete set—including its helpers and guidance—before executing any packaged script, then
independently verifies the bundled executable before publishing it to the stable user path.

## Install from an extracted ZIP

Open PowerShell in the extracted directory and run:

```powershell
Set-ExecutionPolicy -Scope Process Bypass -Force
.\install-fastctx-windows.ps1
```

The default installation:

- copies the executable to `~\.fastctx\bin\fastctx.exe`;
- registers the exact nine-tool stdio server for Claude Code at user scope;
- writes only the FastCtx tables in `~\.codex\config.toml`, preserving unrelated TOML;
- applies the verified standard token budgets (`54000`, `10800`, `5400`, `10800`, `5400`);
- inserts or updates only the `<!-- fastctx:begin -->` … `<!-- fastctx:end -->` block in effective global instruction files;
- uses `CLAUDE_CONFIG_DIR` when set and a non-empty `AGENTS.override.md` before `AGENTS.md` for Codex;
- runs an MCP initialize handshake and requires exactly `read`, `grep`, `glob`, `replace`, `run`, `run_background`, `job_list`, `job_output`, and `job_kill`;
- when the `ccswitch://` protocol is registered, opens CC Switch's official import confirmation for Claude Code and Codex, carrying the same `startup_timeout_sec` and `tool_timeout_sec` values written into `~/.codex/config.toml`.

CC Switch keeps MCP servers in one application-level database and deliberately excludes them from individual provider snapshots. Importing once is therefore the correct way to keep FastCtx available while switching providers; copying MCP text into every provider would create stale duplicates. Because CC Switch rebuilds each application's MCP block from that one shared specification, the Codex-only timeout keys must travel in the import payload — applications that do not read them ignore them. The default application set is `claude,codex`, matching what this installer configures and verifies directly; CC Switch merges the set as a union, so widening it later is one more import while narrowing it is not. The installer never edits `~/.cc-switch/cc-switch.db` directly and never bypasses the CC Switch confirmation. Review the displayed `fastctx.exe serve --enable-shell` command and environment, then click **Import**. If an entry named `fastctx` already exists, CC Switch preserves that existing server definition while merging additional application flags; inspect or replace a stale entry in CC Switch before relying on it.

CC Switch controls:

```powershell
# Configure Claude Code and Codex but do not involve CC Switch
.\install-fastctx-windows.ps1 -SkipCcSwitch

# Import into more of the MCP-capable applications
.\install-fastctx-windows.ps1 -CcSwitchApps 'claude,codex,gemini'

# Validate/generate the CC Switch payload without opening another application
.\install-fastctx-windows.ps1 -NoLaunchCcSwitch

# Fail installation unless ccswitch:// is registered
.\install-fastctx-windows.ps1 -RequireCcSwitch
```

If CC Switch is installed later, rerun the normal installer to open the import confirmation. A different existing Claude Code or Codex MCP definition named `fastctx` is never overwritten silently. Review it first, then use `-ForceMcpRegistration` only when replacement is intentional. Use `-ForceBinary` only when you intentionally want to republish the stable executable even if the normal hash comparison would keep it.

If Claude Code is intentionally not installed, keep Codex and optional CC Switch integration while skipping only Claude registration and guidance:

```powershell
.\install-fastctx-windows.ps1 -SkipClaudeCode
```

## Verify later

From the extracted directory or through the repository-link bootstrap:

```powershell
.\install-fastctx-windows.ps1 -VerifyOnly
powershell.exe -NoProfile -ExecutionPolicy Bypass -File $bootstrap -VerifyOnly
```

Verification is read-only and checks the installed binary, Claude/Codex configuration, global guidance, initialize response, and exact tool manifest. It confirms whether `ccswitch://` is registered but intentionally does not inspect or modify CC Switch's SQLite database. Restart installed MCP clients after installation so new sessions load FastCtx and its global guidance.

## Optional source build

A source build is never selected implicitly. In a repository checkout with Rust 1.88 or newer, request it explicitly:

```powershell
.\scripts\install-fastctx-windows.ps1 -BuildFromSource
```

The Release ZIP does not contain the Rust source tree; use its prebuilt executable instead.
