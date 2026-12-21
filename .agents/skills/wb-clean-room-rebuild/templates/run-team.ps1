# Drives the clean-room loop on Windows: analyst -> spec -> leak check -> rebuilder (container) -> verifier.
# Exit codes: 0 parity reached, 2 no parity after $MaxRounds rounds, 1 a step failed.
param(
  [Parameter(Mandatory)] [string]$Target,
  [Parameter(Mandatory)] [string]$Feature,
  [int]$MaxRounds = 3,
  [string]$Container = 'rea-clean'
)
$ErrorActionPreference = 'Stop'

function Invoke-Checked {
  # Runs a native command and throws when it exits with a non-zero code.
  param(
    [Parameter(Mandatory)] [string]$Description,
    [Parameter(Mandatory)] [scriptblock]$Command
  )
  $global:LASTEXITCODE = 0
  & $Command
  if ($LASTEXITCODE -ne 0) { throw "$Description failed with exit code $LASTEXITCODE" }
}

$exitCode = 1
$staging = $null
Push-Location (Join-Path $PSScriptRoot 'lab')
try {
  $exitCode = 2
  Invoke-Checked 'analyst' { claude -p "Use the analyst agent on $Target. Feature: $Feature" }
  Invoke-Checked 'spec-writer' { claude -p "Use the spec-writer agent to write handoff/SPEC.md from analysis/evidence.md" }

  for ($round = 1; $round -le $MaxRounds; $round++) {
    $global:LASTEXITCODE = 0
    forge-workbench spec check handoff/SPEC.md
    if ($LASTEXITCODE -ne 0) { throw 'spec leaks analysis details, stopping' }
    Invoke-Checked 'docker cp SPEC.md' { docker cp handoff/SPEC.md "${Container}:/work/SPEC.md" }
    Invoke-Checked 'rebuilder' { docker exec $Container claude -p "Use the rebuilder agent on /work/SPEC.md" }

    # Copy into a staging folder first and swap only on success, so a failed copy keeps the previous rebuild.
    $staging = Join-Path (Get-Location) ('rebuild.staging-' + [guid]::NewGuid().ToString('N'))
    Invoke-Checked 'docker cp rebuild' { docker cp "${Container}:/work/src" $staging }
    if (-not (Test-Path -LiteralPath $staging -PathType Container)) { throw 'docker cp produced no rebuild output' }
    $previous = $null
    if (Test-Path -LiteralPath rebuild) {
      $previous = Join-Path (Get-Location) ('rebuild.previous-' + [guid]::NewGuid().ToString('N'))
      Move-Item -LiteralPath rebuild -Destination $previous
    }
    try { Move-Item -LiteralPath $staging -Destination rebuild }
    catch {
      if ($previous) { Move-Item -LiteralPath $previous -Destination rebuild }
      throw
    }
    $staging = $null
    if ($previous) { Remove-Item -LiteralPath $previous -Recurse -Force }

    Invoke-Checked 'verifier' { claude -p "Use the verifier agent." }
    if (-not (Test-Path -LiteralPath report.md)) { throw 'verifier did not write report.md' }
    $last = Get-Content -LiteralPath report.md -Tail 1
    Write-Output $last
    if ($last -match 'RESULT wrong=0 crash=0') {
      Write-Output "parity reached in round $round"
      $exitCode = 0
      break
    }

    Invoke-Checked 'spec-writer (divergences)' { claude -p "Use the spec-writer agent to add every wrong or crash divergence in report.md as a case under Test cases in handoff/SPEC.md" }
  }
  if ($exitCode -eq 2) { Write-Output "no parity after $MaxRounds rounds, read report.md" }
}
catch {
  [Console]::Error.WriteLine("run-team: $($_.Exception.Message)")
  $exitCode = 1
}
finally {
  if ($staging -and (Test-Path -LiteralPath $staging)) { Remove-Item -LiteralPath $staging -Recurse -Force }
  Pop-Location
}
exit $exitCode
