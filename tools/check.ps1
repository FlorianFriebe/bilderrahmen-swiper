# Alle Checks wie in der CI, in der gleichen Reihenfolge. Aufruf:
#   powershell -ExecutionPolicy Bypass -File tools/check.ps1
Set-Location (Split-Path $PSScriptRoot)
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { $env:Path += ";$env:USERPROFILE\.cargo\bin" }
$steps = @(
    @('fmt', '--check'),
    @('clippy', '--release', '--all-targets', '--', '-D', 'warnings'),
    @('test', '--release'),
    @('build', '--release')
)
foreach ($s in $steps) {
    Write-Output "== cargo $s"
    & cargo @s
    if ($LASTEXITCODE -ne 0) { Write-Output "FEHLER bei: cargo $s"; exit 1 }
}
Write-Output 'Alles in Ordnung.'
