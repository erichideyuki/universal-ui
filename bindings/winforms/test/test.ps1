# SPDX-License-Identifier: MPL-2.0
# Runs the tests in the two processors and the two frameworks. No window shows. Build first (build.ps1).
#   powershell -NoProfile -ExecutionPolicy Bypass -File test.ps1 [NAME OF A TEST...]
param([Parameter(ValueFromRemainingArguments)][string[]]$Names = @())
$bin = Join-Path $PSScriptRoot 'bin\Release'
$failed = 0
function Run($what, $exe, $first) {
    if (-not (Test-Path $exe)) { Write-Host "skipped ${what}: no $exe"; return }
    Write-Host "--- $what"
    & $exe @($first + $Names)
    if ($LASTEXITCODE) { $script:failed++ }
}
Run 'net48 x64' "$bin\net48\UniversalUI.WinForms.Test.exe" @()
Run 'net48 x86' (Join-Path $PSScriptRoot 'bin\Release32\net48\UniversalUI.WinForms.Test.exe') @()
Run 'net10 x64' "$env:ProgramFiles\dotnet\dotnet.exe" @("$bin\net10.0-windows\UniversalUI.WinForms.Test.dll")
Run 'net10 x86' "${env:ProgramFiles(x86)}\dotnet\dotnet.exe" @("$bin\net10.0-windows\UniversalUI.WinForms.Test.dll")
exit $failed
