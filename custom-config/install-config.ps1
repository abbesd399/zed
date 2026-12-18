#Requires -Version 5.1
[CmdletBinding()]
param()

$ErrorActionPreference = "Stop"

$ZedConfigDir = Join-Path $env:APPDATA "Zed"
$ZedThemesDir = Join-Path $ZedConfigDir "themes"
$Timestamp = Get-Date -Format "yyyyMMdd-HHmmss"
$BackupDir = Join-Path $ZedConfigDir "backups\$Timestamp"

New-Item -ItemType Directory -Path $ZedConfigDir -Force | Out-Null
New-Item -ItemType Directory -Path $ZedThemesDir -Force | Out-Null

$FilesToInstall = @(
    @{ Source = "settings.json"; Dest = (Join-Path $ZedConfigDir "settings.json") },
    @{ Source = "keymap.json"; Dest = (Join-Path $ZedConfigDir "keymap.json") },
    @{ Source = "tasks.json"; Dest = (Join-Path $ZedConfigDir "tasks.json") },
    @{ Source = "themes\custom-violet-dark.json"; Dest = (Join-Path $ZedThemesDir "custom-violet-dark.json") }
)

$BackedUpAny = $false
foreach ($Entry in $FilesToInstall) {
    if (Test-Path -LiteralPath $Entry.Dest) {
        if (-not $BackedUpAny) {
            New-Item -ItemType Directory -Path $BackupDir -Force | Out-Null
            $BackedUpAny = $true
        }
        $BackupTarget = Join-Path $BackupDir $Entry.Source
        $BackupParent = Split-Path -Path $BackupTarget -Parent
        New-Item -ItemType Directory -Path $BackupParent -Force | Out-Null
        Copy-Item -LiteralPath $Entry.Dest -Destination $BackupTarget -Force
        Write-Host "Backed up existing $($Entry.Dest) -> $BackupTarget"
    }
}

foreach ($Entry in $FilesToInstall) {
    $SourcePath = Join-Path $PSScriptRoot $Entry.Source
    if (-not (Test-Path -LiteralPath $SourcePath)) {
        throw "Missing source config file: $SourcePath"
    }
    Copy-Item -LiteralPath $SourcePath -Destination $Entry.Dest -Force
    Write-Host "Installed $($Entry.Source) -> $($Entry.Dest)"
}

Write-Host ""
if ($BackedUpAny) {
    Write-Host "Backup created at: $BackupDir"
} else {
    Write-Host "No existing Zed config files needed backup."
}
Write-Host "Custom Zed config installation complete."
