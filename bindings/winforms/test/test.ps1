# SPDX-License-Identifier: MPL-2.0
# Runs the tests in the two processors and the two frameworks, each on a desktop of its own that nobody sees (Desk.cs), in
# three parts at the same time. Build first (build.ps1).
#   powershell -NoProfile -ExecutionPolicy Bypass -File test.ps1 [NAME OF A TEST...]
param([Parameter(ValueFromRemainingArguments)][string[]]$Names = @())
$bin = Join-Path $PSScriptRoot 'bin\Release'
$script:failed = 0
function Run($what, $exe, $first) {
    if (-not (Test-Path $exe)) { Write-Host "skipped ${what}: no $exe"; return }
    Write-Host "--- $what"
    $parts = foreach ($i in 1..3) {
        $out = [IO.Path]::GetTempFileName()
        $line = @($first) + "$i/3" + $Names | ForEach-Object { '"' + $_ + '"' }
        $p = Start-Process $exe -ArgumentList $line -NoNewWindow -PassThru -RedirectStandardOutput $out
        # without it the exit code is not kept
        $null = $p.Handle
        @{ Process = $p; Out = $out }
    }
    foreach ($part in $parts) {
        $part.Process.WaitForExit()
        Get-Content $part.Out
        Remove-Item $part.Out
        if ($part.Process.ExitCode) { $script:failed++ }
    }
}
Run 'net48 x64' "$bin\net48\UniversalUI.WinForms.Test.exe" @()
Run 'net48 x86' (Join-Path $PSScriptRoot 'bin\Release32\net48\UniversalUI.WinForms.Test.exe') @()
Run 'net10 x64' "$env:ProgramFiles\dotnet\dotnet.exe" @("$bin\net10.0-windows\UniversalUI.WinForms.Test.dll")
Run 'net10 x86' "${env:ProgramFiles(x86)}\dotnet\dotnet.exe" @("$bin\net10.0-windows\UniversalUI.WinForms.Test.dll")
exit $script:failed
