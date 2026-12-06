param([Parameter(Mandatory=$true)][string]$Vex)
$ErrorActionPreference = 'Stop'
$exe=(Resolve-Path -LiteralPath $Vex).ProviderPath
$work=Join-Path ([IO.Path]::GetTempPath()) ('vex-sortie-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $work | Out-Null
try {
    & $exe build .\examples\bonjour.vx --out $work
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath (Join-Path $work 'bonjour.exe'))) { throw 'Compilation dans le dossier choisi impossible.' }
    & $exe build --out $work .\examples\compteur.vx
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath (Join-Path $work 'compteur.exe'))) { throw 'Compilation avec option en premier impossible.' }
} finally { Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue }
