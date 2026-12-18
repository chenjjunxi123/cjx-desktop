param(
  [string]$Version = "1.2.2",
  [string]$OutDir = ""
)

$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot -Parent
if ([string]::IsNullOrWhiteSpace($OutDir)) { $OutDir = Join-Path $root "dist" }
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

$name = "CJX-desktop-src-$Version"
$stageRoot = Join-Path $env:TEMP "cjx-srcpkg"
$stage = Join-Path $stageRoot $name
if (Test-Path $stageRoot) { Remove-Item $stageRoot -Recurse -Force }
New-Item -ItemType Directory -Force -Path $stage | Out-Null

# 源码与资源（不含 target / dist 等构建产物）
$items = @("Cargo.toml", "Cargo.lock", "build.rs", "README.md", "src", "assets", "installer", "tools", "vendor")
foreach ($i in $items) {
  $src = Join-Path $root $i
  if (Test-Path $src) { Copy-Item $src -Destination $stage -Recurse -Force }
}

# 签名私钥不入包，只保留公钥证书
$pfx = Join-Path $stage "installer\certs\cjx-codesign.pfx"
if (Test-Path $pfx) { Remove-Item $pfx -Force }

$zip = Join-Path $OutDir "$name.zip"
if (Test-Path $zip) { Remove-Item $zip -Force }
# ZIP 仅支持 1980-2107 年的时间戳，修正依赖缓存带来的异常日期
Get-ChildItem -Path $stage -Recurse -File | ForEach-Object {
  if ($_.LastWriteTime -lt [datetime]'1980-01-02' -or $_.LastWriteTime -gt [datetime]'2107-12-30') { $_.LastWriteTime = Get-Date }
}
Compress-Archive -Path $stage -DestinationPath $zip -CompressionLevel Optimal

$sizeMB = [math]::Round((Get-Item $zip).Length / 1MB, 2)
$count = (Get-ChildItem $stage -Recurse -File).Count
Write-Host ("已打包: {0}（{1} MB，{2} 个文件）" -f $zip, $sizeMB, $count)
Remove-Item $stageRoot -Recurse -Force
