# Builds dist\Leapy-<version>-x64.msi from the bundle in dist\windows.
# Needs the WiX Toolset 3.14 binaries: unzip them anywhere and pass the folder.
#
#   powershell -File packaging\windows\build-msi.ps1 -Wix C:\tools\wix314
param([Parameter(Mandatory = $true)][string]$Wix)
$ErrorActionPreference = 'Stop'

$root = (Resolve-Path "$PSScriptRoot\..\..").Path
$bundle = Join-Path $root 'dist\windows'
$work = Join-Path $root 'target\msi'
if (-not (Test-Path "$bundle\leapy.exe")) { throw "There is no bundle in $bundle." }
if (-not (Test-Path "$Wix\candle.exe")) { throw "WiX 3.14 was not found in $Wix." }
New-Item -ItemType Directory -Force $work | Out-Null

$version = (Select-String -Path "$root\Cargo.toml" -Pattern '^version = "([\d.]+)"').Matches[0].Groups[1].Value

# The setup window shows the licence, and wants it as RTF.
$text = (Get-Content -Raw "$bundle\licences\Lapin-GPL-3.0.txt") -replace '([\\{}])', '\$1' -replace "`r?`n", "\par`r`n"
$licence = "$work\licence.rtf"
Set-Content -Path $licence -Encoding Ascii -Value "{\rtf1\ansi{\fonttbl{\f0 Consolas;}}\f0\fs16 $text}"

function Invoke-Wix($tool) {
    & "$Wix\$tool.exe" @args
    if ($LASTEXITCODE -ne 0) { throw "$tool failed ($LASTEXITCODE)." }
}

Invoke-Wix heat dir $bundle -nologo -cg Bundle -dr INSTALLDIR -srd -sreg -ag -sfrag -var var.Bundle -out "$work\bundle.wxs"
Invoke-Wix candle -nologo -arch x64 "-dRoot=$root" "-dBundle=$bundle" "-dVersion=$version" "-dLicenceRtf=$licence" `
    -out "$work\\" "$PSScriptRoot\leapy.wxs" "$work\bundle.wxs"
$msi = Join-Path $root "dist\Leapy-$version-x64.msi"
Invoke-Wix light -nologo -ext WixUIExtension -spdb -out $msi "$work\leapy.wixobj" "$work\bundle.wixobj"
"Built $msi"
