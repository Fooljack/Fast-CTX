# Include failing Rust test names in the Actions summary. Keep captured output
# in the job log and preserve Cargo's exit status for all three profiles.
param(
    [Parameter(Mandatory)][string]$Target,
    [Parameter(Mandatory)][ValidateSet("full", "no-pdf", "release")][string]$Profile
)
$ErrorActionPreference = "Stop"
$feature = switch ($Profile) {
    "full" { "--all-features" }
    "no-pdf" { "--no-default-features" }
    "release" { "--release" }
}
& cargo test --locked $feature --target $Target | ForEach-Object {
    Write-Output $_
    if ($env:GITHUB_ACTIONS -eq "true" -and $_ -cmatch '^test ([a-zA-Z0-9_:]+) \.\.\. FAILED$') {
        Write-Output "::error title=Rust test ($Profile)::$($Matches[1])"
    }
}
exit $LASTEXITCODE
