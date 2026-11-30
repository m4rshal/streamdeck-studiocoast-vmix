param(
  [switch]$Install,
  [switch]$Pack,
  [switch]$PackOnly
)
$ErrorActionPreference = "Stop"
$Root = $PSScriptRoot
$PluginId = "com.m4rshal.vmix"
$PluginDir = Join-Path $Root "plugin\$PluginId.sdPlugin"
function Invoke-Checked {
  param([string]$Exe, [string[]]$Arguments)
  & $Exe @Arguments
  if ($LASTEXITCODE -ne 0) { throw "$Exe failed (exit $LASTEXITCODE)" }
}
Set-Location -LiteralPath $Root
if (-not $PackOnly) {
  Invoke-Checked cargo @('run','-p','vmix-plugin','--bin','typegen')
  Push-Location (Join-Path $Root 'pi')
  try {
    Invoke-Checked npm.cmd @('ci')
    Invoke-Checked npm.cmd @('run','build')
  } finally { Pop-Location }
  Invoke-Checked rustup @('target','add','x86_64-pc-windows-msvc')
  Invoke-Checked cargo @('build','-p','vmix-plugin','--release','--bin','plugin','--target','x86_64-pc-windows-msvc')
  $Dest = Join-Path $PluginDir 'bin'
  New-Item -ItemType Directory -Force -Path $Dest | Out-Null
  Copy-Item (Join-Path $Root 'target\x86_64-pc-windows-msvc\release\plugin.exe') (Join-Path $Dest 'plugin.exe') -Force
}
if ($Pack -or $PackOnly) {
  if (-not (Get-Command streamdeck -ErrorAction SilentlyContinue)) { throw 'Stream Deck CLI not found. Install @elgato/cli first.' }
  foreach ($Required in @('bin\plugin.exe','propertyinspector\index.html','manifest.json')) {
    if (-not (Test-Path -LiteralPath (Join-Path $PluginDir $Required) -PathType Leaf)) { throw "Missing build output: $Required" }
  }
  $Out = Join-Path $Root 'artifacts\plugin'
  New-Item -ItemType Directory -Force -Path $Out | Out-Null
  $StageRoot = Join-Path ([System.IO.Path]::GetTempPath()) ("vmix-pack-" + [guid]::NewGuid().ToString('N'))
  $Stage = Join-Path $StageRoot "$PluginId.sdPlugin"
  New-Item -ItemType Directory -Path $StageRoot | Out-Null
  try {
    Copy-Item -LiteralPath $PluginDir -Destination $Stage -Recurse
    foreach ($LicenseFile in @('LICENSE-MIT','LICENSE-APACHE','NOTICE','THIRD-PARTY-LICENSES.md')) {
      Copy-Item -LiteralPath (Join-Path $Root $LicenseFile) -Destination $Stage -Force
    }
    $ManifestPath = Join-Path $Stage 'manifest.json'
    $Manifest = Get-Content -LiteralPath $ManifestPath -Raw -Encoding UTF8 | ConvertFrom-Json
    $Manifest.CodePath = 'bin/plugin.exe'
    $Manifest.PSObject.Properties.Remove('CodePathMac')
    $Manifest.OS = @($Manifest.OS | Where-Object { $_.Platform -eq 'windows' })
    [System.IO.File]::WriteAllText($ManifestPath, ($Manifest | ConvertTo-Json -Depth 100), [System.Text.UTF8Encoding]::new($false))
    $MacBinary = Join-Path $Stage 'bin\plugin'
    if (Test-Path -LiteralPath $MacBinary) { Remove-Item -LiteralPath $MacBinary -Force }
    Invoke-Checked streamdeck @('pack',$Stage,'--output',$Out,'--force')
    $Package = Join-Path $Out "$PluginId.streamDeckPlugin"
    if (-not (Test-Path -LiteralPath $Package -PathType Leaf)) { throw "Package not found: $Package" }
    Write-Host "Windows package: $Package"
  } finally { Remove-Item -LiteralPath $StageRoot -Recurse -Force }
}
