param(
    [Parameter(Mandatory = $true, Position = 0)]
    [string]$Fichier,
    [switch]$Sign
)
$ErrorActionPreference = 'Stop'
if (-not $env:LOCALAPPDATA) { throw 'LOCALAPPDATA est indisponible : Windows est requis.' }
$tcc = Join-Path $env:LOCALAPPDATA 'Vex\tcc\tcc.exe'
$found = (Test-Path -LiteralPath $tcc -PathType Leaf)
foreach ($name in @('tcc', 'zig', 'gcc', 'cl')) {
    if (Get-Command $name -CommandType Application -ErrorAction SilentlyContinue) { $found = $true; break }
}
if (-not $found) {
    $installer = Join-Path $PSScriptRoot 'install.ps1'
    if (-not (Test-Path -LiteralPath $installer -PathType Leaf)) { throw "Copiez install.ps1 a cote de build.ps1 pour installer TinyCC." }
    & $installer -CompilerOnly
}
$vex = Get-Command vex -CommandType Application -ErrorAction SilentlyContinue
if ($vex) { $vexPath = $vex.Source }
else {
    $vexPath = Join-Path $PSScriptRoot 'target\release\vex.exe'
    if (-not (Test-Path -LiteralPath $vexPath -PathType Leaf)) { throw 'Compilez Vex avec cargo build --release ou installez vex.exe dans le PATH.' }
}
& $vexPath build $Fichier
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

if ($Sign) {
    $output = [IO.Path]::ChangeExtension($Fichier, '.exe')
    & $vexPath sign $output
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}
