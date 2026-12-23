# SPDX-License-Identifier: MPL-2.0
# Builds uui.dll for x64 and x86, the library, the demo and the tests. Works offline.
#   powershell -NoProfile -ExecutionPolicy Bypass -File build.ps1 [-Run] [-Test] [-SkipNative]
param([switch]$Run, [switch]$Test, [switch]$SkipNative, [string]$TargetDir = '')
$ErrorActionPreference = 'Stop'
$here = $PSScriptRoot
$root = (Resolve-Path (Join-Path $here '..\..')).Path
function Must($what) { if ($LASTEXITCODE) { Write-Host "$what failed ($LASTEXITCODE)" -ForegroundColor Red; exit $LASTEXITCODE } }
if (-not $SkipNative) {
    if (-not $TargetDir) { $TargetDir = Join-Path $root 'target\winforms' }
    $flags = $env:CARGO_ENCODED_RUSTFLAGS
    try {
        # without the C runtime as a separate DLL: a machine may not have it
        $all = @('-C', 'target-feature=+crt-static')
        # the DLL goes to other people: without the folders of this machine, which have the name of the user
        $cargo = $env:CARGO_HOME
        if (-not $cargo) { $cargo = Join-Path $env:USERPROFILE '.cargo' }
        $toolchain = (rustc --print sysroot | Out-String).Trim()
        Must 'rustc'
        $all += "--remap-path-prefix=$root=/universal-ui", "--remap-path-prefix=$cargo=/cargo", "--remap-path-prefix=$toolchain=/rust"
        # the encoded form takes folders with spaces
        $env:CARGO_ENCODED_RUSTFLAGS = $all -join [char]0x1F
        foreach ($p in @(@('x64', 'x86_64-pc-windows-msvc'), @('x86', 'i686-pc-windows-msvc'))) {
            cargo build --offline --profile dll -j 6 -p uui-capi --manifest-path (Join-Path $root 'Cargo.toml') --target $p[1] --target-dir $TargetDir
            Must "uui.dll $($p[0])"
            $to = Join-Path $here "native\$($p[0])"
            New-Item -ItemType Directory -Force $to | Out-Null
            Copy-Item (Join-Path $TargetDir "$($p[1])\dll\uui.dll") $to -Force
        }
    } finally { $env:CARGO_ENCODED_RUSTFLAGS = $flags }
}
foreach ($p in 'UniversalUI.WinForms', 'demo', 'test') {
    $project = Get-ChildItem (Join-Path $here $p) -Filter *.csproj | Select-Object -First 1
    dotnet build $project.FullName -c Release -nologo -v q --property:WarningLevel=4
    Must $p
}
# the tests again for a process of 32 bits
dotnet build (Join-Path $here 'test\test.csproj') -c Release -f net48 -nologo -v q -p:Small=true
Must 'test x86'
$demo = Join-Path $here 'demo\bin\Release\net48\UniversalUI.Demo.exe'
Write-Host "demo: $demo"
if ($Test) { & (Join-Path $here 'test\test.ps1'); exit $LASTEXITCODE }
if ($Run) { Start-Process $demo }
