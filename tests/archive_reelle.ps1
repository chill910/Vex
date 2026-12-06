$ErrorActionPreference = 'Stop'
$work = Join-Path ([IO.Path]::GetTempPath()) ('vex-archive-test-' + [guid]::NewGuid().ToString('N'))
$oldLocal = $env:LOCALAPPDATA
$oldPath = $env:Path
try {
    New-Item -ItemType Directory -Path $work | Out-Null
    $zip = Join-Path $work 'Vex-Windows.zip'
    & .\package_release.ps1 -Destination $zip
    Expand-Archive -LiteralPath $zip -DestinationPath (Join-Path $work 'extrait')
    $bundle = Join-Path $work 'extrait\Vex'
    foreach ($path in @('Installer Vex.cmd', 'install.ps1', 'bin\vex.exe', 'bin\vex_studio.exe', 'bin\vex_studio.ico', 'tcc\tcc.exe', 'examples\carte_stylisee.vx')) {
        if (-not (Test-Path -LiteralPath (Join-Path $bundle $path) -PathType Leaf)) { throw "Archive incomplete : $path" }
    }
    $env:LOCALAPPDATA = Join-Path $work 'profil'
    New-Item -ItemType Directory -Force -Path $env:LOCALAPPDATA | Out-Null
    & (Join-Path $bundle 'install.ps1') -Bundle $bundle
    $vex = Join-Path $env:LOCALAPPDATA 'Vex\bin\vex.exe'
    $source = Join-Path $env:LOCALAPPDATA 'Vex\examples\carte_stylisee.vx'
    & $vex build $source
    if ($LASTEXITCODE -ne 0) { throw 'La compilation avec le TCC embarque a echoue.' }
    $exe = [IO.Path]::ChangeExtension($source, '.exe')
    if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) { throw 'Application compilee absente.' }
} finally {
    $env:LOCALAPPDATA = $oldLocal
    $env:Path = $oldPath
    if (Test-Path -LiteralPath $work) { Remove-Item -LiteralPath $work -Recurse -Force }
}
