$ErrorActionPreference = 'Stop'
$work = Join-Path ([IO.Path]::GetTempPath()) ('vex-bundle-test-' + [guid]::NewGuid().ToString('N'))
$bundle = Join-Path $work 'archive Vex'
$local = Join-Path $work 'profil'
$oldLocal = $env:LOCALAPPDATA
$oldPath = $env:Path
try {
    foreach ($dir in @('bin', 'tcc', 'examples')) { New-Item -ItemType Directory -Force -Path (Join-Path $bundle $dir) | Out-Null }
    Copy-Item -LiteralPath '.\target\release\vex.exe' -Destination (Join-Path $bundle 'bin\vex.exe')
    Copy-Item -LiteralPath '.\target\release\vex_studio.exe' -Destination (Join-Path $bundle 'bin\vex_studio.exe')
    Copy-Item -LiteralPath '.\assets\vex_studio.ico' -Destination (Join-Path $bundle 'bin\vex_studio.ico')
    Copy-Item -LiteralPath '.\target\release\vex.exe' -Destination (Join-Path $bundle 'tcc\tcc.exe')
    Copy-Item -LiteralPath '.\examples\raccourcis.vx' -Destination (Join-Path $bundle 'examples')
    New-Item -ItemType Directory -Force -Path $local | Out-Null
    $env:LOCALAPPDATA = $local
    & .\install.ps1 -Bundle $bundle
    foreach ($path in @('Vex\bin\vex.exe', 'Vex\bin\vex_studio.exe', 'Vex\tcc\tcc.exe', 'Vex\examples\raccourcis.vx')) {
        if (-not (Test-Path -LiteralPath (Join-Path $local $path) -PathType Leaf)) { throw "Fichier non installe : $path" }
    }
    $expected = '"{0}" "%1"' -f (Join-Path $local 'Vex\bin\vex_studio.exe')
    $actual = (Get-Item -LiteralPath 'HKCU:\Software\Classes\Vex.SourceFile\shell\open\command').GetValue('')
    if ($actual -cne $expected) { throw 'Association du paquet incorrecte.' }
    Set-Content -LiteralPath (Join-Path $local 'Vex\examples\raccourcis.vx') -Value 'exemple personnel'
    & .\install.ps1 -Bundle $bundle
    if ((Get-Content -LiteralPath (Join-Path $local 'Vex\examples\raccourcis.vx') -Raw).Trim() -ne 'exemple personnel') { throw 'Exemple personnel ecrase.' }
} finally {
    $env:LOCALAPPDATA = $oldLocal
    $env:Path = $oldPath
    if (Test-Path -LiteralPath $work) { Remove-Item -LiteralPath $work -Recurse -Force }
}
