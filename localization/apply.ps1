# Apply the Simplified Chinese localization overlay onto an upstream negs checkout.
# Usage:  .\apply.ps1 -NegsDir ..\negs
param([Parameter(Mandatory=$true)][string]$NegsDir)
$ErrorActionPreference = 'Stop'
$overlay = Join-Path $PSScriptRoot 'overlay'
if (-not (Test-Path (Join-Path $NegsDir 'windows\src\ui\mod.rs'))) { throw "Not a negs checkout: $NegsDir" }
robocopy $overlay $NegsDir /E /NFL /NDL /NJH /NJS /NP | Out-Null
if ($LASTEXITCODE -ge 8) { throw "robocopy failed: $LASTEXITCODE" }
Write-Host "Localization overlay applied to $NegsDir"
