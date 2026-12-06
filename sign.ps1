param(
    [Parameter(Mandatory = $true)]
    [string]$Executable
)
$ErrorActionPreference = 'Stop'
$path = (Resolve-Path -LiteralPath $Executable).ProviderPath
if ([IO.Path]::GetExtension($path) -ine '.exe') { throw 'Seuls les fichiers .exe peuvent etre signes.' }
$now = Get-Date
$certificates = @(Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert | Where-Object {
    $_.HasPrivateKey -and $_.NotBefore -le $now -and $_.NotAfter -gt $now
})
if ($certificates.Count -ne 1) { throw 'Un certificat de signature valide avec cle privee doit etre disponible dans CurrentUser\My ; exactement un est requis.' }
$result = Set-AuthenticodeSignature -LiteralPath $path -Certificate $certificates[0] -HashAlgorithm SHA256 -TimestampServer 'http://timestamp.digicert.com'
if ($result.Status -ne 'Valid') { throw "La signature ne peut pas etre validee : $($result.StatusMessage)" }
Write-Host "Signature verifiee : $path"
