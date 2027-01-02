# Підписує файл твоїм власним сертифікатом з видавцем "LM".
# Довіра діє лише для твого користувача на цьому ПК. Запуск:
#   powershell -ExecutionPolicy Bypass -File .\scripts\sign.ps1 -Path .\RLight-Setup.exe
param([Parameter(Mandatory = $true)][string]$Path)
$ErrorActionPreference = 'Stop'
$exe = (Resolve-Path $Path).Path

$cert = Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert |
    Where-Object { $_.Subject -eq 'CN=LM' -and $_.NotAfter -gt (Get-Date) } |
    Select-Object -First 1
if (-not $cert) {
    $cert = New-SelfSignedCertificate -Type CodeSigningCert -Subject 'CN=LM' `
        -CertStoreLocation Cert:\CurrentUser\My -KeyExportPolicy NonExportable `
        -NotAfter (Get-Date).AddYears(3)
}

# Windows покаже запит на довіру до сертифіката: натисни "Так".
$public = Join-Path $env:TEMP 'LM.cer'
Export-Certificate -Cert $cert -FilePath $public | Out-Null
Import-Certificate -FilePath $public -CertStoreLocation Cert:\CurrentUser\Root | Out-Null
Import-Certificate -FilePath $public -CertStoreLocation Cert:\CurrentUser\TrustedPublisher | Out-Null
Remove-Item $public

$result = Set-AuthenticodeSignature -FilePath $exe -Certificate $cert -HashAlgorithm SHA256
Unblock-File $exe   # прибирає позначку "завантажено з інтернету"
Write-Host "Підпис: $($result.Status)"
