param(
  [Parameter(Mandatory = $true, ValueFromRemainingArguments = $true)]
  [string[]]$Files,
  [string]$Pfx = "$PSScriptRoot\..\installer\certs\cjx-codesign.pfx",
  [string]$Password = "CJX-2026-Sign",
  [string]$Timestamp = "http://timestamp.digicert.com"
)

$ErrorActionPreference = "Stop"

$cert = Get-ChildItem Cert:\CurrentUser\My | Where-Object { $_.Subject -like "*CN=CJX Studio*" -and $_.HasPrivateKey } | Select-Object -First 1
if (-not $cert -and (Test-Path $Pfx)) {
  $sec = ConvertTo-SecureString -String $Password -Force -AsPlainText
  $cert = Get-PfxCertificate -FilePath $Pfx -Password $sec
}
if (-not $cert) { throw "未找到代码签名证书，请先运行 tools\new-cert.ps1 生成。" }

foreach ($f in $Files) {
  $path = (Resolve-Path $f).Path
  try {
    $sig = Set-AuthenticodeSignature -FilePath $path -Certificate $cert -HashAlgorithm SHA256 -TimestampServer $Timestamp
  } catch {
    $sig = Set-AuthenticodeSignature -FilePath $path -Certificate $cert -HashAlgorithm SHA256
  }
  $status = (Get-AuthenticodeSignature $path).Status
  Write-Host ("已签名: {0}  状态: {1}" -f (Split-Path $path -Leaf), $status)
}
