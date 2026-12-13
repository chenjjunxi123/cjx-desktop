param(
  [string]$Subject = "CN=CJX Studio, O=CJX Studio, C=CN",
  [string]$Password = "CJX-2026-Sign",
  [string]$OutDir = "$PSScriptRoot\..\installer\certs"
)

$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

$cert = New-SelfSignedCertificate `
  -Type CodeSigningCert `
  -Subject $Subject `
  -KeyUsage DigitalSignature `
  -FriendlyName "CJX Studio Code Signing" `
  -CertStoreLocation Cert:\CurrentUser\My `
  -NotAfter (Get-Date).AddYears(10) `
  -KeyExportPolicy Exportable

$sec = ConvertTo-SecureString -String $Password -Force -AsPlainText
Export-PfxCertificate -Cert $cert -FilePath (Join-Path $OutDir "cjx-codesign.pfx") -Password $sec | Out-Null
Export-Certificate -Cert $cert -FilePath (Join-Path $OutDir "cjx-codesign.cer") | Out-Null

Write-Host ("已生成自签名代码签名证书：{0}" -f $cert.Thumbprint)
Write-Host "PFX 密码：$Password"
