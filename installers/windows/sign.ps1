param(
    [Parameter(Mandatory)][string]$Path,
    [Parameter(Mandatory)][ValidatePattern('^[A-Fa-f0-9]{40}$')][string]$Thumbprint,
    [switch]$TestOnly
)
$ErrorActionPreference='Stop'
$cert=Get-Item -LiteralPath "Cert:\CurrentUser\My\$Thumbprint"
if(!$cert.HasPrivateKey -or $cert.NotAfter -lt (Get-Date)){throw "Signing identity unavailable or expired"}
$signature=Set-AuthenticodeSignature -LiteralPath $Path -Certificate $cert -HashAlgorithm SHA256
if($signature.SignerCertificate.Thumbprint -ne $Thumbprint){throw "Signature check failed on $Path"}
if($signature.Status -ne 'Valid'){
    if(!$TestOnly -or $cert.Subject -ne $cert.Issuer -or $signature.StatusMessage -notmatch 'root certificate which is not trusted'){
        throw $signature.StatusMessage
    }
    Write-Warning "Test-only signature on $Path. Publisher trust has not been established."
}
