param(
    [Parameter(Mandatory = $true)][string]$Destination
)
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
$work = Join-Path ([IO.Path]::GetTempPath()) ('vex-package-' + [guid]::NewGuid().ToString('N'))
$bundle = Join-Path $work 'Vex'
$archive = Join-Path $work 'tinycc.zip'
try {
    New-Item -ItemType Directory -Force -Path (Join-Path $bundle 'bin'), (Join-Path $bundle 'examples'), (Join-Path $work 'tinycc') | Out-Null
    $url = 'https://github.com/DosX-dev/TinyCC-builder/releases/download/2026-12-04/tinycc-windows-2026-12-04.zip'
    $sha256 = '9312a9cfcd28b57267f0d57febe33f0906e626980e55f13f3e5fd977746e8dfb'
    Invoke-WebRequest -Uri $url -OutFile $archive -UseBasicParsing
    if ((Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash -ne $sha256) { throw 'Empreinte SHA-256 de TinyCC incorrecte.' }
    Expand-Archive -LiteralPath $archive -DestinationPath (Join-Path $work 'tinycc')
    $executables = @(Get-ChildItem -LiteralPath (Join-Path $work 'tinycc') -Filter 'tcc.exe' -File -Recurse)
    if ($executables.Count -ne 1) { throw 'Archive TinyCC inattendue : un unique tcc.exe est requis.' }
    Copy-Item -LiteralPath $executables[0].Directory.FullName -Destination (Join-Path $bundle 'tcc') -Recurse
    foreach ($name in @('vex.exe', 'vex_studio.exe')) {
        Copy-Item -LiteralPath (Join-Path $root "target\release\$name") -Destination (Join-Path $bundle 'bin')
    }
    Copy-Item -LiteralPath (Join-Path $root 'assets\vex_studio.ico') -Destination (Join-Path $bundle 'bin')
    Copy-Item -LiteralPath (Join-Path $root 'install.ps1') -Destination $bundle
    Get-ChildItem -LiteralPath (Join-Path $root 'examples') -Filter '*.vx' -File | Copy-Item -Destination (Join-Path $bundle 'examples')
    $launcher = @'
@echo off
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0install.ps1" -Bundle "%~dp0"
if errorlevel 1 (echo Installation echouee. & pause & exit /b 1)
echo Installation terminee.
pause
'@
    [IO.File]::WriteAllText((Join-Path $bundle 'Installer Vex.cmd'), $launcher, [Text.Encoding]::ASCII)
    $destinationPath = [IO.Path]::GetFullPath($Destination)
    Compress-Archive -Path $bundle -DestinationPath $destinationPath -Force
    Write-Host "Archive creee : $destinationPath"
} finally {
    if (Test-Path -LiteralPath $work) { Remove-Item -LiteralPath $work -Recurse -Force }
}
