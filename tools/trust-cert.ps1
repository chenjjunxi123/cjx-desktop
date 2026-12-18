param(
  [string]$CerPath = "",
  [ValidateSet("CurrentUser", "LocalMachine")]
  [string]$Scope = "CurrentUser",
  [switch]$Remove,
  [switch]$NoVerify
)

$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot -Parent
if ([string]::IsNullOrWhiteSpace($CerPath)) {
  $CerPath = Join-Path $root "installer\certs\cjx-codesign.cer"
}

function Test-Admin {
  $id = [Security.Principal.WindowsIdentity]::GetCurrent()
  (New-Object Security.Principal.WindowsPrincipal($id)).IsInRole(
    [Security.Principal.WindowsBuiltInRole]::Administrator)
}

Write-Host "=== CJX desktop 证书信任工具 ===" -ForegroundColor Cyan

if ($Scope -eq "LocalMachine" -and -not (Test-Admin)) {
  Write-Host "提示：当前不是管理员，无法写入“本机”证书存储，已自动改为仅当前用户生效。" -ForegroundColor Yellow
  $Scope = "CurrentUser"
}

# 证书来源：优先用 cer 文件，找不到则从个人证书存储里导出临时 cer
$cert = $null
$cerFile = $null
if (Test-Path $CerPath) {
  $cerFile = (Resolve-Path $CerPath).Path
  $cert = New-Object System.Security.Cryptography.X509Certificates.X509Certificate2 $cerFile
} else {
  $cert = Get-ChildItem Cert:\CurrentUser\My |
    Where-Object { $_.Subject -like "*CN=CJX Studio*" } |
    Sort-Object NotAfter -Descending | Select-Object -First 1
  if ($cert) {
    $cerFile = Join-Path $env:TEMP "cjx-codesign-export.cer"
    Export-Certificate -Cert $cert -FilePath $cerFile | Out-Null
  }
}
if (-not $cert) {
  throw "找不到证书：请确认 $CerPath 存在，或先运行 tools\new-cert.ps1 生成证书。"
}

$thumb = $cert.Thumbprint
$stores = @("Root", "TrustedPublisher")

if ($Remove) {
  foreach ($s in $stores) {
    $path = "Cert:\$Scope\$s"
    Get-ChildItem $path | Where-Object { $_.Thumbprint -eq $thumb } | ForEach-Object {
      Remove-Item $_.PSPath -Force
      Write-Host ("已从 {0}\{1} 移除证书" -f $Scope, $s) -ForegroundColor Yellow
    }
  }
  Write-Host "撤销完成。之后安装包会重新显示为“未知发布者”。" -ForegroundColor Green
  return
}

foreach ($s in $stores) {
  $existing = Get-ChildItem "Cert:\$Scope\$s" | Where-Object { $_.Thumbprint -eq $thumb }
  if ($existing) {
    Write-Host ("{0}\{1} 中已存在该证书，跳过" -f $Scope, $s)
  } else {
    Import-Certificate -FilePath $cerFile -CertStoreLocation "Cert:\$Scope\$s" | Out-Null
    Write-Host ("已导入 {0}\{1}" -f $Scope, $s) -ForegroundColor Green
  }
}

Write-Host ""
Write-Host ("发布者：{0}" -f $cert.Subject)
Write-Host ("指纹　：{0}" -f $thumb)
Write-Host ("有效期：{0:yyyy-MM-dd} 至 {1:yyyy-MM-dd}" -f $cert.NotBefore, $cert.NotAfter)
Write-Host ""

if ($NoVerify) { return }

$targets = @(
  (Join-Path $root "dist\CJX-desktop-Setup-1.3.0.exe"),
  (Join-Path $root "dist\cjx-desktop.exe")
)
foreach ($f in $targets) {
  if (Test-Path $f) {
    $sig = Get-AuthenticodeSignature $f
    $color = if ($sig.Status -eq "Valid") { "Green" } else { "Yellow" }
    Write-Host ("{0,-32} {1}" -f (Split-Path $f -Leaf), $sig.Status) -ForegroundColor $color
  }
}

Write-Host ""
Write-Host "完成：安装包与主程序的签名应显示为 Valid / CJX Studio。" -ForegroundColor Cyan
Write-Host "撤销方法：powershell -ExecutionPolicy Bypass -File tools\trust-cert.ps1 -Remove"
