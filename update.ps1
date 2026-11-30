param([switch]$NoPull)
$ErrorActionPreference = 'Stop'
$Root = $PSScriptRoot
Set-Location -LiteralPath $Root
function Invoke-Checked {
    param([string]$Exe, [string[]]$Arguments)
    & $Exe @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Exe failed (exit $LASTEXITCODE)" }
}
$branch = & git branch --show-current
if ($LASTEXITCODE -ne 0 -or -not $branch) { throw 'Run on a checked-out branch.' }
if (-not $NoPull) {
    $generated = & git status --porcelain -- pi/src/generated/contracts.ts pi/src/generated/shortcuts.json
    if ($LASTEXITCODE -ne 0) { throw 'git status failed' }
    if ($generated) {
        Invoke-Checked -Exe git -Arguments @('stash','push','-m','vMix updater: generated files','--','pi/src/generated/contracts.ts','pi/src/generated/shortcuts.json')
        Write-Host 'Generated changes preserved in git stash; regenerated below.'
    }
    Invoke-Checked -Exe git -Arguments @('pull','--ff-only','origin',$branch)
}
Invoke-Checked -Exe cargo -Arguments @('test','--workspace')
Invoke-Checked -Exe cargo -Arguments @('run','-p','vmix-plugin','--bin','typegen')
Push-Location (Join-Path $Root 'pi')
try {
    Invoke-Checked -Exe npm.cmd -Arguments @('ci')
    Invoke-Checked -Exe npm.cmd -Arguments @('run','build')
} finally { Pop-Location }
Invoke-Checked -Exe cargo -Arguments @('build','-p','vmix-plugin','--release','--bin','plugin')
$Plugin = 'com.m4rshal.vmix.sdPlugin'
$Src = Join-Path $Root "plugin\$Plugin"
$Dst = Join-Path $env:APPDATA "Elgato\StreamDeck\Plugins\$Plugin"
$Exe = Join-Path $env:ProgramFiles 'Elgato\StreamDeck\StreamDeck.exe'
$Binary = Join-Path $Root 'target\release\plugin.exe'
if (!(Test-Path $Exe) -or !(Test-Path $Binary) -or !(Test-Path (Join-Path $Src 'propertyinspector\index.html'))) { throw 'Missing Stream Deck executable or build output.' }
New-Item -ItemType Directory -Force (Join-Path $Src 'bin') | Out-Null
Copy-Item $Binary (Join-Path $Src 'bin\plugin.exe') -Force
foreach ($LicenseFile in @('LICENSE-MIT','LICENSE-APACHE','NOTICE','THIRD-PARTY-LICENSES.md')) {
    Copy-Item -LiteralPath (Join-Path $Root $LicenseFile) -Destination $Src -Force
}
$Backup = "$Dst.backup-$(Get-Date -Format yyyyMMdd-HHmmss-fff)"
Stop-Process -Name StreamDeck -Force -ErrorAction SilentlyContinue
Start-Sleep -Seconds 2
try {
    if (Test-Path $Dst) { Move-Item -LiteralPath $Dst -Destination $Backup }
    Copy-Item -LiteralPath $Src -Destination $Dst -Recurse
} catch {
    if (Test-Path $Backup) {
        if (Test-Path $Dst) { Remove-Item -LiteralPath $Dst -Recurse -Force }
        Move-Item -LiteralPath $Backup -Destination $Dst
    }
    throw
} finally { Start-Process -FilePath $Exe }
Write-Host "Installed $branch. Backup (if previously installed): $Backup"
