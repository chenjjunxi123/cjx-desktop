# 在已模糊的霓虹壁纸上添加清晰网格与光晕
Add-Type -AssemblyName System.Drawing
$root = Split-Path -Parent $PSScriptRoot
$path = Join-Path $root "assets\wallpapers\neon.jpg"
$bmp = [System.Drawing.Bitmap]::FromFile($path)
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
$W = $bmp.Width; $H = $bmp.Height
$horizon = [int]($H * 0.68)
$cx = $W / 2

# 地平线光晕
$glowPath = New-Object System.Drawing.Drawing2D.GraphicsPath
$glowPath.AddEllipse($cx - 900, $horizon - 160, 1800, 420)
$glow = New-Object System.Drawing.Drawing2D.PathGradientBrush($glowPath)
$glow.CenterColor = [System.Drawing.Color]::FromArgb(150, 255, 60, 150)
$glow.SurroundColors = @([System.Drawing.Color]::FromArgb(0, 255, 60, 150))
$g.FillPath($glow, $glowPath)
$glow.Dispose(); $glowPath.Dispose()

function Draw-Grid([int]$alpha, [float]$width) {
  $pen = New-Object System.Drawing.Pen ([System.Drawing.Color]::FromArgb($alpha, 255, 70, 160)), $width
  for ($i = -24; $i -le 24; $i++) {
    $xBottom = $cx + $i * 220
    $xTop = $cx + $i * 24
    $g.DrawLine($pen, $xTop, $horizon, $xBottom, $H + 40)
  }
  for ($i = 0; $i -lt 22; $i++) {
    $t = $i / 21.0
    $y = $horizon + [math]::Pow($t, 2.6) * ($H - $horizon)
    $a = [int]([math]::Max(14, 120 - $i * 5))
    $p2 = New-Object System.Drawing.Pen ([System.Drawing.Color]::FromArgb($a, 255, 70, 160)), $width
    $g.DrawLine($p2, 0, $y, $W, $y)
    $p2.Dispose()
  }
  $pen.Dispose()
}
Draw-Grid 26 7
Draw-Grid 120 2

# 顶部星空
$rand = New-Object System.Random 99
for ($i = 0; $i -lt 180; $i++) {
  $a = $rand.Next(40, 190)
  $b = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb($a, 255, 255, 255))
  $g.FillEllipse($b, $rand.Next(0, $W), $rand.Next(0, $horizon - 60), $rand.Next(1, 3), $rand.Next(1, 3))
  $b.Dispose()
}
$g.Dispose()
$tmp = Join-Path $root "assets\wallpapers\neon_new.jpg"
$bmp.Save($tmp, [System.Drawing.Imaging.ImageFormat]::Jpeg)
$bmp.Dispose()
Remove-Item $path -Force
Move-Item $tmp $path

# 导出安装向导图片预览
$wizBmp = [System.Drawing.Image]::FromFile((Join-Path $root "installer\images\wizard.bmp"))
$wizBmp.Save("C:\Users\admin\AppData\Local\Temp\cjx_frames\wizard_preview.png", [System.Drawing.Imaging.ImageFormat]::Png)
$wizBmp.Dispose()
Write-Output "done"
