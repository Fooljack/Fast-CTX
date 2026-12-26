# Include failing Rust test names in the Actions summary. Keep captured output
# in the job log and preserve Cargo's exit status for all three profiles.
param(
    [string]$Target,
    [Parameter(Mandatory)][ValidateSet("full", "no-pdf", "release")][string]$Profile
)
$ErrorActionPreference = "Stop"
$feature = switch ($Profile) {
    "full" { "--all-features" }
    "no-pdf" { "--no-default-features" }
    "release" { "--release" }
}
$testArgs = @("test", "--locked", $feature)
if ($Target) { $testArgs += @("--target", $Target) }

function Invoke-ContractTest([string]$Program, [string[]]$Arguments) {
    & $Program @Arguments | ForEach-Object {
        Write-Output $_
        if ($env:GITHUB_ACTIONS -eq "true" -and $_ -cmatch '^test ([a-zA-Z0-9_:]+) \.\.\. FAILED$') {
            Write-Output "::error title=Rust test ($Profile)::$($Matches[1])"
        }
    }
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

if ($IsWindows -and $Profile -ne "release") {
    # Cargo's Windows job can prevent detached shared hosts. Build with Cargo,
    # then run this suite directly, including its own restrictive-job test.
    # Cargo emits UTF-8 JSON even on machines with a legacy console code page.
    $savedEncoding = [Console]::OutputEncoding
    try {
        [Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)
        $artifacts = @(& cargo @testArgs --no-run --message-format=json-render-diagnostics |
            ForEach-Object { ConvertFrom-Json -InputObject $_ } |
            Where-Object { $_.reason -eq "compiler-artifact" -and $_.target.kind -contains "test" -and $_.executable })
    } finally {
        [Console]::OutputEncoding = $savedEncoding
    }
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    $runtime = @($artifacts | Where-Object { $_.target.name -eq "runtime_control_center" })
    if ($runtime.Count -ne 1) { throw "Expected exactly one runtime_control_center test binary" }
    Invoke-ContractTest $runtime[0].executable @()

    $otherTests = @("--lib", "--bins")
    foreach ($artifact in $artifacts) {
        if ($artifact.target.name -ne "runtime_control_center") {
            $otherTests += @("--test", $artifact.target.name)
        }
    }
    Invoke-ContractTest cargo ($testArgs + $otherTests)
    Invoke-ContractTest cargo ($testArgs + "--doc")
} else {
    Invoke-ContractTest cargo $testArgs
}
exit 0
