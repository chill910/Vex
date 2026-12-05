param([switch]$CompilerOnly)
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

Install-TinyCC
if ($CompilerOnly) { return }

$release = Invoke-RestMethod -Uri 'https://api.github.com/repos/chill910/Vex/releases/latest' -Headers @{ 'User-Agent' = 'Vex-Installer' }
$assets = @($release.assets | Where-Object { $_.name -eq 'vex.exe' })
if ($assets.Count -ne 1) { throw 'La derniere release ne contient pas exactement un vex.exe.' }
$asset = $assets[0]
if ($asset.digest -notmatch '^sha256:([a-fA-F0-9]{64})$') { throw 'Empreinte SHA-256 absente pour vex.exe ; installation interrompue.' }
$expected = $Matches[1]
New-Item -ItemType Directory -Force -Path $binDir | Out-Null
$tempExe = Join-Path $binDir ('vex-' + [guid]::NewGuid().ToString('N') + '.tmp')
try {
    Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $tempExe -UseBasicParsing
    if ((Get-FileHash -LiteralPath $tempExe -Algorithm SHA256).Hash -ne $expected) { throw 'Empreinte SHA-256 de vex.exe incorrecte.' }
    Move-Item -LiteralPath $tempExe -Destination (Join-Path $binDir 'vex.exe') -Force
} finally {
    if (Test-Path -LiteralPath $tempExe) { Remove-Item -LiteralPath $tempExe -Force }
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
Write-Host "Vex est installe dans $binDir."
