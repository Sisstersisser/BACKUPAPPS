# BackupApp Windows backup script
# Usage: windows.ps1 -Source <path> -Destination <path> -DryRun <$true|$false> [-Excludes <array>]
# NOTE: Windows backup is not yet fully implemented. This script is a placeholder.
param(
  [Parameter(Mandatory)][string]$Source,
  [Parameter(Mandatory)][string]$Destination,
  [bool]$DryRun = $false,
  [string[]]$Excludes = @()
)

$ExcludeFlags = $Excludes | ForEach-Object { "/XF", $_ }

if ($DryRun) {
  Write-Host "DRY RUN: Windows backup from $Source to $Destination"
  robocopy $Source $Destination /E /L /NP /NS /NC /NJH /NJS @ExcludeFlags
} else {
  Write-Host "Running backup: $Source -> $Destination"
  robocopy $Source $Destination /E /MIR /NP /R:1 /W:1 @ExcludeFlags
  if ($LASTEXITCODE -ge 8) {
    Write-Error "robocopy failed with exit code $LASTEXITCODE"
    exit 1
  }
}
