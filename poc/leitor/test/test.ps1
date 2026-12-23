# SPDX-License-Identifier: MPL-2.0
# Builds the client with the compiler of the .NET Framework and runs it over leitor.exe; see client.cs.
#   powershell -NoProfile -ExecutionPolicy Bypass -File test.ps1 -Leitor PATH\leitor.exe [-Mode uia|msaa|tree|shot] [-Examples a,b]
param([Parameter(Mandatory)][string]$Leitor, [string]$Mode = 'all', [string]$Examples = '')
$ErrorActionPreference = 'Stop'
$out = Join-Path (Split-Path $Leitor) 'client'
New-Item -ItemType Directory -Force $out | Out-Null
$interop = Join-Path $out 'UIA.dll'
if (-not (Test-Path $interop)) {
    # the interfaces of the client come from the type library of the system
    Add-Type @'
using System; using System.Reflection; using System.Reflection.Emit; using System.Runtime.InteropServices; using System.Runtime.InteropServices.ComTypes;
public class Import : ITypeLibImporterNotifySink {
    [DllImport("oleaut32.dll", CharSet = CharSet.Unicode, PreserveSig = false)] static extern void LoadTypeLibEx(string file, int kind, out ITypeLib lib);
    public void ReportEvent(ImporterEventKind k, int c, string m) { }
    public Assembly ResolveRef(object lib) { return null; }
    public static void Run(string from, string dir) {
        ITypeLib lib; LoadTypeLibEx(from, 2, out lib);
        Environment.CurrentDirectory = dir;
        new TypeLibConverter().ConvertTypeLibToAssembly(lib, "UIA.dll", 0, new Import(), null, null, "UIA", null).Save("UIA.dll");
    }
}
'@
    [Import]::Run("$env:WINDIR\System32\UIAutomationCore.dll", $out)
}
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$framework = "$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319"
$client = Join-Path $out 'client.exe'
& "$framework\csc.exe" /nologo /codepage:65001 /platform:x64 "/out:$client" /r:System.Drawing.dll "/r:$interop" "/r:$framework\Accessibility.dll" (Join-Path $PSScriptRoot 'client.cs')
if ($LASTEXITCODE) { exit $LASTEXITCODE }
$list = @($Examples -split '[, ]' | Where-Object { $_ })
& $client $Leitor $Mode @list
exit $LASTEXITCODE
