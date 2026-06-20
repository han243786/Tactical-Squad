[CmdletBinding()]
param(
    [string]$ProjectRoot = ""
)

$ErrorActionPreference = "Stop"

if ([string]::IsNullOrWhiteSpace($ProjectRoot)) {
    $ScriptDir = if ([string]::IsNullOrWhiteSpace($PSScriptRoot)) {
        Split-Path -Parent $PSCommandPath
    }
    else {
        $PSScriptRoot
    }
    $ProjectRoot = Join-Path -Path $ScriptDir -ChildPath ".."
}

$ResolvedRoot = Resolve-Path -LiteralPath $ProjectRoot
Push-Location -LiteralPath $ResolvedRoot
try {
    & cargo run --quiet --bin l5_smoke
    if ($LASTEXITCODE -ne 0) {
        exit $LASTEXITCODE
    }

    & cargo run --quiet --bin l6_expedition
    if ($LASTEXITCODE -ne 0) {
        exit $LASTEXITCODE
    }
}
finally {
    Pop-Location
}
