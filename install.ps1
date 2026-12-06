param(
    [switch]$CompilerOnly,
    [switch]$Local,
    [string]$Bundle
)
$ErrorActionPreference = 'Stop'
if (-not $env:LOCALAPPDATA) { throw 'LOCALAPPDATA est indisponible : Windows est requis.' }
$root = Join-Path $env:LOCALAPPDATA 'Vex'
$tccDir = Join-Path $root 'tcc'
$binDir = Join-Path $root 'bin'
$tccExe = Join-Path $tccDir 'tcc.exe'

function Install-TinyCC {
    if (Test-Path -LiteralPath $tccExe -PathType Leaf) { return }
    $url = 'https://github.com/DosX-dev/TinyCC-builder/releases/download/2026-12-04/tinycc-windows-2026-12-04.zip'
    $sha256 = '9312a9cfcd28b57267f0d57febe33f0906e626980e55f13f3e5fd977746e8dfb'
    $work = Join-Path ([IO.Path]::GetTempPath()) ('vex-install-' + [guid]::NewGuid().ToString('N'))
    $archive = Join-Path $work 'tcc.zip'
    $unpacked = Join-Path $work 'unpacked'
    try {
        New-Item -ItemType Directory -Force -Path $work, $unpacked, $root | Out-Null
        Write-Host 'Telechargement de TinyCC portable...'
        Invoke-WebRequest -Uri $url -OutFile $archive -UseBasicParsing
        if ((Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash -ne $sha256) { throw 'Empreinte SHA-256 de TinyCC incorrecte.' }
        Expand-Archive -LiteralPath $archive -DestinationPath $unpacked
        $executables = @(Get-ChildItem -LiteralPath $unpacked -Filter 'tcc.exe' -File -Recurse)
        if ($executables.Count -ne 1) { throw 'Archive TinyCC inattendue : un unique tcc.exe est requis.' }
        if (Test-Path -LiteralPath $tccDir) { throw "Le dossier $tccDir existe sans tcc.exe ; corrigez-le avant de recommencer." }
        Copy-Item -LiteralPath $executables[0].Directory.FullName -Destination $tccDir -Recurse
        if (-not (Test-Path -LiteralPath $tccExe -PathType Leaf)) { throw 'Installation de TinyCC incomplete.' }
    } finally {
        if (Test-Path -LiteralPath $work) { Remove-Item -LiteralPath $work -Recurse -Force }
    }
}

if (($CompilerOnly -and $Local) -or ($Bundle -and ($CompilerOnly -or $Local))) { throw 'Choisissez une seule option : CompilerOnly, Local ou Bundle.' }
if ($CompilerOnly) { Install-TinyCC; return }
if ($Bundle) {
    $Bundle = (Resolve-Path -LiteralPath $Bundle).ProviderPath
    foreach ($relative in @('bin\vex.exe', 'bin\vex_studio.exe', 'bin\vex_studio.ico', 'tcc\tcc.exe', 'examples')) {
        if (-not (Test-Path -LiteralPath (Join-Path $Bundle $relative))) { throw "Archive Vex incomplete : $relative" }
    }
    if (-not (Test-Path -LiteralPath $tccExe -PathType Leaf)) {
        if (Test-Path -LiteralPath $tccDir) { throw "Le dossier $tccDir existe sans tcc.exe ; corrigez-le avant de recommencer." }
        New-Item -ItemType Directory -Force -Path $root | Out-Null
        Copy-Item -LiteralPath (Join-Path $Bundle 'tcc') -Destination $tccDir -Recurse
    }
}
$availableC = Test-Path -LiteralPath $tccExe -PathType Leaf
foreach ($name in @('tcc', 'zig', 'gcc', 'cl')) {
    if (Get-Command $name -CommandType Application -ErrorAction SilentlyContinue) { $availableC = $true; break }
}
if (-not $availableC) { Install-TinyCC }
New-Item -ItemType Directory -Force -Path $binDir | Out-Null
$names = @('vex.exe', 'vex_studio.exe', 'vex_studio.ico')
if ($Bundle) {
    foreach ($name in $names) { Copy-Item -LiteralPath (Join-Path $Bundle ("bin\" + $name)) -Destination (Join-Path $binDir $name) -Force }
    $examplesDir = Join-Path $root 'examples'
    New-Item -ItemType Directory -Force -Path $examplesDir | Out-Null
    Get-ChildItem -LiteralPath (Join-Path $Bundle 'examples') -File -Filter '*.vx' | ForEach-Object {
        $destination = Join-Path $examplesDir $_.Name
        if (-not (Test-Path -LiteralPath $destination)) { Copy-Item -LiteralPath $_.FullName -Destination $destination }
    }
} elseif ($Local) {
    if (-not (Get-Command cargo -CommandType Application -ErrorAction SilentlyContinue)) { throw 'Cargo est requis pour compiler depuis un clone local.' }
    if (-not $PSScriptRoot -or -not (Test-Path (Join-Path $PSScriptRoot 'Cargo.toml'))) { throw 'Utilisez -Local depuis le fichier install.ps1 du depot clone.' }
    Push-Location $PSScriptRoot
    try {
        & cargo build --release --locked --bins
        if ($LASTEXITCODE -ne 0) { throw 'La compilation locale a echoue.' }
        foreach ($name in $names) {
            if ($name -eq 'vex_studio.ico') { $source = Join-Path $PSScriptRoot 'assets\vex_studio.ico' }
            else { $source = Join-Path $PSScriptRoot ("target\release\" + $name) }
            if (-not (Test-Path -LiteralPath $source -PathType Leaf)) { throw "Binaire absent : $source" }
            Copy-Item -LiteralPath $source -Destination (Join-Path $binDir $name) -Force
        }
    } finally { Pop-Location }
} else {
    $release = Invoke-RestMethod -Uri 'https://api.github.com/repos/chill910/Vex/releases/latest' -Headers @{ 'User-Agent' = 'Vex-Installer' }
    foreach ($name in $names) {
        $assets = @($release.assets | Where-Object { $_.name -eq $name })
        if ($assets.Count -ne 1) { throw "La derniere release ne contient pas exactement un $name." }
        $asset = $assets[0]
        if ($asset.digest -notmatch '^sha256:([a-fA-F0-9]{64})$') { throw "Empreinte SHA-256 absente pour $name ; installation interrompue." }
        $expected = $Matches[1]
        $tempExe = Join-Path $binDir ('vex-' + [guid]::NewGuid().ToString('N') + '.tmp')
        try {
            Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $tempExe -UseBasicParsing
            if ((Get-FileHash -LiteralPath $tempExe -Algorithm SHA256).Hash -ne $expected) { throw "Empreinte SHA-256 de $name incorrecte." }
            Move-Item -LiteralPath $tempExe -Destination (Join-Path $binDir $name) -Force
        } finally {
            if (Test-Path -LiteralPath $tempExe) { Remove-Item -LiteralPath $tempExe -Force }
        }
    }
}
$studio = Join-Path $binDir 'vex_studio.exe'
$icon = Join-Path $binDir 'vex_studio.ico'
$classes = 'HKCU:\Software\Classes'
$association = [ordered]@{
    '.vx' = 'Vex.SourceFile'
    'Vex.SourceFile' = 'Source Vex'
    'Vex.SourceFile\DefaultIcon' = '"{0}",0' -f $studio
    'Vex.SourceFile\shell\open\command' = '"{0}" "%1"' -f $studio
}
foreach ($key in $association.Keys) {
    $path = Join-Path $classes $key
    if (-not (Test-Path -LiteralPath $path)) { New-Item -Path $path -Force | Out-Null }
    Set-Item -LiteralPath $path -Value $association[$key]
}
if (-not ('VexAssociationNotification' -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class VexAssociationNotification {
    [DllImport("shell32.dll")]
    public static extern void SHChangeNotify(int eventId, uint flags, IntPtr item1, IntPtr item2);
}
'@
}
[VexAssociationNotification]::SHChangeNotify(0x08000000, 0, [IntPtr]::Zero, [IntPtr]::Zero)
$shell = New-Object -ComObject WScript.Shell
$desktop = [Environment]::GetFolderPath('DesktopDirectory')
$programs = [Environment]::GetFolderPath('Programs')
foreach ($folder in @($desktop, $programs)) {
    if ($folder -and (Test-Path -LiteralPath $folder -PathType Container)) {
        $shortcut = $shell.CreateShortcut((Join-Path $folder 'Vex Studio.lnk'))
        $shortcut.TargetPath = $studio
        $shortcut.IconLocation = "$icon,0"
        $shortcut.WorkingDirectory = $binDir
        $shortcut.Description = 'Editeur de code Vex'
        $shortcut.Save()
    }
}
$userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
$entries = @($userPath -split ';' | Where-Object { $_ })
if (-not ($entries | Where-Object { $_.TrimEnd('\') -ieq $binDir.TrimEnd('\') })) {
    $newPath = (@($entries) + $binDir) -join ';'
    [Environment]::SetEnvironmentVariable('Path', $newPath, 'User')
}
if (-not (($env:Path -split ';') | Where-Object { $_.TrimEnd('\') -ieq $binDir.TrimEnd('\') })) { $env:Path = "$binDir;$env:Path" }
& (Join-Path $binDir 'vex.exe') version
if ($LASTEXITCODE -ne 0) { throw 'La verification de vex.exe a echoue.' }
Write-Host "Vex et Vex Studio sont installes dans $binDir."
