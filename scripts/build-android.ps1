[CmdletBinding()]
param(
  [Parameter(ValueFromRemainingArguments = $true)]
  [string[]]$CargoTauriArgs
)

$ErrorActionPreference = 'Stop'
$projectRoot = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$gradleHome = Join-Path $projectRoot '.gradle-home'
$cargoCommand = Get-Command cargo.exe -ErrorAction SilentlyContinue

if ($cargoCommand) {
  $cargoPath = $cargoCommand.Source
} else {
  $cargoPath = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
  if (-not (Test-Path -LiteralPath $cargoPath -PathType Leaf)) {
    throw 'cargo.exe was not found in PATH or %USERPROFILE%\.cargo\bin.'
  }
}

New-Item -ItemType Directory -Path $gradleHome -Force | Out-Null
$env:GRADLE_USER_HOME = $gradleHome

$exitCode = 1
Push-Location $projectRoot
try {
  & $cargoPath tauri android build @CargoTauriArgs
  $exitCode = $LASTEXITCODE
} finally {
  Pop-Location
}

exit $exitCode
