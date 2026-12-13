# 生成 CJX desktop 品牌资产：应用图标、内置壁纸、安装向导图片
Add-Type -AssemblyName System.Drawing
$root = Split-Path -Parent $PSScriptRoot
$assets = Join-Path $root "assets"
$wallpapers = Join-Path $assets "wallpapers"
$installerImages = Join-Path $root "installer\images"
New-Item -ItemType Directory -Force -Path $wallpapers, $installerImages | Out-Null

function New-RoundRectPath([float]$x, [float]$y, [float]$w, [float]$h, [float]$r) {
  $p = New-Object System.Drawing.Drawing2D.GraphicsPath
  $d = $r * 2
  $p.AddArc($x, $y, $d, $d, 180, 90)
  $p.AddArc($x + $w - $d, $y, $d, $d, 270, 90)
  $p.AddArc($x + $w - $d, $y + $h - $d, $d, $d, 0, 90)
  $p.AddArc($x, $y + $h - $d, $d, $d, 90, 90)
  $p.CloseFigure()
  return $p
}

function New-Blob($g, [float]$cx, [float]$cy, [float]$rx, [float]$ry, [System.Drawing.Color]$color, [int]$alpha) {
  $rect = New-Object System.Drawing.RectangleF ($cx - $rx), ($cy - $ry), ($rx * 2), ($ry * 2)
  $path = New-Object System.Drawing.Drawing2D.GraphicsPath
  $path.AddEllipse($rect)
  $brush = New-Object System.Drawing.Drawing2D.PathGradientBrush($path)
  $brush.CenterPoint = New-Object System.Drawing.PointF $cx, $cy
  $brush.CenterColor = [System.Drawing.Color]::FromArgb($alpha, $color.R, $color.G, $color.B)
  $brush.SurroundColors = @([System.Drawing.Color]::FromArgb(0, $color.R, $color.G, $color.B))
  $g.FillPath($brush, $path)
  $brush.Dispose(); $path.Dispose()
}

function Add-Grain($g, [int]$w, [int]$h, [int]$count, [int]$alphaMax) {
  $rand = New-Object System.Random 20261212
  for ($i = 0; $i -lt $count; $i++) {
    $a = $rand.Next(6, $alphaMax)
    $penColor = [System.Drawing.Color]::FromArgb($a, 255, 255, 255)
    $brush = New-Object System.Drawing.SolidBrush $penColor
    $sz = $rand.Next(1, 3)
    $g.FillEllipse($brush, $rand.Next(0, $w), $rand.Next(0, $h), $sz, $sz)
    $brush.Dispose()
  }
}

# ---------------- 应用图标 ----------------
function New-AppIconPng([int]$size) {
  $bmp = New-Object System.Drawing.Bitmap $size, $size
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
  $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
  $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
  $g.Clear([System.Drawing.Color]::Transparent)

  $pad = [math]::Max(1, $size * 0.02)
  $r = [math]::Max(2, $size * 0.235)
  $side = $size - 2 * $pad
  $path = New-RoundRectPath $pad $pad $side $side $r
  $rect = New-Object System.Drawing.RectangleF $pad, $pad, $side, $side

  # 三段式对角渐变：品红 -> 紫罗兰 -> 深紫
  $brush = New-Object System.Drawing.Drawing2D.LinearGradientBrush($rect, [System.Drawing.Color]::FromArgb(255, 255, 77, 109), [System.Drawing.Color]::FromArgb(255, 91, 33, 182), 48.0)
  $blend = New-Object System.Drawing.Drawing2D.ColorBlend
  $blend.Colors = @(
    [System.Drawing.Color]::FromArgb(255, 255, 77, 109),
    [System.Drawing.Color]::FromArgb(255, 168, 85, 247),
    [System.Drawing.Color]::FromArgb(255, 91, 33, 182)
  )
  $blend.Positions = @(0.0, 0.52, 1.0)
  $brush.InterpolationColors = $blend
  $g.FillPath($brush, $path)
  $brush.Dispose()

  # 顶部柔和高光，制造通透感
  $highlight = New-Object System.Drawing.Drawing2D.LinearGradientBrush($rect, [System.Drawing.Color]::FromArgb(72, 255, 255, 255), [System.Drawing.Color]::FromArgb(0, 255, 255, 255), 90.0)
  $g.FillPath($highlight, $path)
  $highlight.Dispose()

  # 细内描边
  $pen = New-Object System.Drawing.Pen ([System.Drawing.Color]::FromArgb(74, 255, 255, 255)), ([math]::Max(1, $size * 0.009))
  $g.DrawPath($pen, $path)
  $pen.Dispose()

  # 中心开口圆环（抽象的 C），粗线 + 圆头，任何尺寸都清晰
  $cx = $size * 0.5
  $cy = $size * 0.52
  $radius = $size * 0.235
  $arcRect = New-Object System.Drawing.RectangleF ($cx - $radius), ($cy - $radius), ($radius * 2), ($radius * 2)
  $arc = New-Object System.Drawing.Drawing2D.GraphicsPath
  $arc.AddArc($arcRect, 42, 276)
  $ringWidth = [math]::Max(1.6, $size * $(if ($size -lt 40) { 0.15 } else { 0.115 }))
  $ringPen = New-Object System.Drawing.Pen ([System.Drawing.Color]::White, $ringWidth)
  $ringPen.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
  $ringPen.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
  # 柔和投影，让圆环从底色里浮出来
  $shadowPen = New-Object System.Drawing.Pen ([System.Drawing.Color]::FromArgb(56, 30, 0, 60), $ringWidth)
  $shadowPen.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
  $shadowPen.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
  $g.TranslateTransform(0, [math]::Max(1, $size * 0.012))
  $g.DrawPath($shadowPen, $arc)
  $g.ResetTransform()
  $g.DrawPath($ringPen, $arc)
  $shadowPen.Dispose(); $ringPen.Dispose()

  # 右上角四角星，呼应"美化 / 闪耀"
  if ($size -ge 32) {
    $sx = $size * 0.725
    $sy = $size * 0.275
    $outer = $size * 0.098
    $inner = $outer * 0.30
    $star = New-Object System.Drawing.Drawing2D.GraphicsPath
    $pts = @(
      (New-Object System.Drawing.PointF $sx, ($sy - $outer)),
      (New-Object System.Drawing.PointF ($sx + $inner), ($sy - $inner)),
      (New-Object System.Drawing.PointF ($sx + $outer), $sy),
      (New-Object System.Drawing.PointF ($sx + $inner), ($sy + $inner)),
      (New-Object System.Drawing.PointF $sx, ($sy + $outer)),
      (New-Object System.Drawing.PointF ($sx - $inner), ($sy + $inner)),
      (New-Object System.Drawing.PointF ($sx - $outer), $sy),
      (New-Object System.Drawing.PointF ($sx - $inner), ($sy - $inner))
    )
    $star.AddPolygon($pts)
    $starBrush = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(246, 255, 255, 255))
    $g.FillPath($starBrush, $star)
    $starBrush.Dispose(); $star.Dispose()
  }

  $arc.Dispose(); $path.Dispose()
  $stream = New-Object System.IO.MemoryStream
  $bmp.Save($stream, [System.Drawing.Imaging.ImageFormat]::Png)
  $bytes = $stream.ToArray()
  $stream.Dispose(); $g.Dispose(); $bmp.Dispose()
  return ,$bytes
}

$iconSizes = @(16, 24, 32, 48, 64, 128, 256)
$iconPngs = @()
foreach ($s in $iconSizes) { $iconPngs += ,(New-AppIconPng $s) }
$icoPath = Join-Path $assets "app.ico"
$fs = [System.IO.File]::Create($icoPath)
$bw = New-Object System.IO.BinaryWriter $fs
$bw.Write([UInt16]0); $bw.Write([UInt16]1); $bw.Write([UInt16]$iconSizes.Count)
$offset = 6 + 16 * $iconSizes.Count
for ($i = 0; $i -lt $iconSizes.Count; $i++) {
  $s = $iconSizes[$i]
  $bw.Write([Byte]$(if ($s -ge 256) { 0 } else { $s }))
  $bw.Write([Byte]$(if ($s -ge 256) { 0 } else { $s }))
  $bw.Write([Byte]0); $bw.Write([Byte]0)
  $bw.Write([UInt16]1); $bw.Write([UInt16]32)
  $bw.Write([UInt32]$iconPngs[$i].Length)
  $bw.Write([UInt32]$offset)
  $offset += $iconPngs[$i].Length
}
foreach ($png in $iconPngs) { $bw.Write($png) }
$bw.Close(); $fs.Close()
# 保存 512 的 log png 备用
[System.IO.File]::WriteAllBytes((Join-Path $assets "logo.png"), (New-AppIconPng 512))

# ---------------- 壁纸 ----------------
$W = 2560; $H = 1440
function New-Canvas([string]$baseColor) {
  $bmp = New-Object System.Drawing.Bitmap $W, $H
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
  $g.Clear([System.Drawing.ColorTranslator]::FromHtml($baseColor))
  return @{ Bitmap = $bmp; Graphics = $g }
}
function Save-Wallpaper($canvas, [string]$name) {
  $canvas.Graphics.Dispose()
  $path = Join-Path $wallpapers $name
  $canvas.Bitmap.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
  $canvas.Bitmap.Dispose()
  return $path
}

# 1 极光
$c = New-Canvas "#04060f"
New-Blob $c.Graphics 640 380 900 700 ([System.Drawing.Color]::FromArgb(0, 224, 168)) 210
New-Blob $c.Graphics 1850 320 1000 760 ([System.Drawing.Color]::FromArgb(76, 110, 255)) 190
New-Blob $c.Graphics 1300 1150 1100 620 ([System.Drawing.Color]::FromArgb(160, 48, 255)) 170
New-Blob $c.Graphics 2100 1200 780 540 ([System.Drawing.Color]::FromArgb(0, 200, 255)) 120
Add-Grain $c.Graphics $W $H 1600 60
Save-Wallpaper $c "aurora.png"

# 2 玫瑰雾
$c = New-Canvas "#170810"
New-Blob $c.Graphics 520 300 1000 760 ([System.Drawing.Color]::FromArgb(255, 45, 85)) 200
New-Blob $c.Graphics 2050 420 1050 800 ([System.Drawing.Color]::FromArgb(150, 30, 120)) 190
New-Blob $c.Graphics 1500 1300 1300 700 ([System.Drawing.Color]::FromArgb(255, 120, 90)) 140
Add-Grain $c.Graphics $W $H 1300 55
Save-Wallpaper $c "rose.png"

# 3 深海
$c = New-Canvas "#020f18"
New-Blob $c.Graphics 560 380 1000 820 ([System.Drawing.Color]::FromArgb(0, 188, 212)) 180
New-Blob $c.Graphics 1900 300 1100 700 ([System.Drawing.Color]::FromArgb(0, 90, 255)) 170
New-Blob $c.Graphics 1350 1250 1200 640 ([System.Drawing.Color]::FromArgb(0, 255, 190)) 130
Add-Grain $c.Graphics $W $H 1500 45
Save-Wallpaper $c "ocean.png"

# 4 暮色山峦
$c = New-Canvas "#1b1035"
$g = $c.Graphics
$skyRect = New-Object System.Drawing.RectangleF 0, 0, $W, $H
$sky = New-Object System.Drawing.Drawing2D.LinearGradientBrush($skyRect, [System.Drawing.Color]::FromArgb(255, 26, 14, 60), [System.Drawing.Color]::FromArgb(255, 255, 122, 89), 90.0)
$g.FillRectangle($sky, $skyRect); $sky.Dispose()
$sunBrush = New-Object System.Drawing.Drawing2D.PathGradientBrush((New-Object System.Drawing.Drawing2D.GraphicsPath))
$sunPath = New-Object System.Drawing.Drawing2D.GraphicsPath
$sunPath.AddEllipse(1500, 690, 420, 420)
$sun = New-Object System.Drawing.Drawing2D.PathGradientBrush($sunPath)
$sun.CenterColor = [System.Drawing.Color]::FromArgb(255, 255, 236, 190)
$sun.SurroundColors = @([System.Drawing.Color]::FromArgb(0, 255, 180, 120))
$g.FillPath($sun, $sunPath)
$sun.Dispose(); $sunPath.Dispose(); $sunBrush.Dispose()
$rand = New-Object System.Random 7
for ($i = 0; $i -lt 220; $i++) {
  $a = $rand.Next(30, 180)
  $b = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb($a, 255, 255, 255))
  $g.FillEllipse($b, $rand.Next(0, $W), $rand.Next(0, 700), $rand.Next(1, 4), $rand.Next(1, 4))
  $b.Dispose()
}
$layers = @(
  @{ y = 920; color = [System.Drawing.Color]::FromArgb(255, 58, 31, 78); pts = @(0, 940, 320, 800, 620, 930, 1000, 760, 1360, 950, 1720, 790, 2100, 940, 2560, 830) },
  @{ y = 1060; color = [System.Drawing.Color]::FromArgb(255, 38, 20, 54); pts = @(0, 1120, 300, 960, 700, 1120, 1100, 930, 1500, 1140, 1900, 980, 2280, 1120, 2560, 1030) },
  @{ y = 1200; color = [System.Drawing.Color]::FromArgb(255, 18, 9, 28); pts = @(0, 1260, 420, 1110, 860, 1270, 1300, 1090, 1760, 1280, 2200, 1120, 2560, 1220) }
)
foreach ($l in $layers) {
  $path = New-Object System.Drawing.Drawing2D.GraphicsPath
  $pts = $l.pts
  $points = New-Object 'System.Drawing.PointF[]' (($pts.Count / 2) + 2)
  $points[0] = New-Object System.Drawing.PointF 0, $H
  for ($i = 0; $i -lt $pts.Count; $i += 2) {
    $points[($i / 2) + 1] = New-Object System.Drawing.PointF $pts[$i], $pts[$i + 1]
  }
  $points[$points.Count - 1] = New-Object System.Drawing.PointF $W, $H
  $path.AddPolygon($points)
  $brush = New-Object System.Drawing.SolidBrush $l.color
  $g.FillPath($brush, $path)
  $brush.Dispose(); $path.Dispose()
}
Save-Wallpaper $c "dusk.png"

# 5 霓虹网格
$c = New-Canvas "#08030f"
$g = $c.Graphics
New-Blob $g 1280 300 1400 700 ([System.Drawing.Color]::FromArgb(255, 45, 85)) 130
New-Blob $g 300 1200 900 600 ([System.Drawing.Color]::FromArgb(0, 220, 255)) 100
$horizon = 980
$gridPen = New-Object System.Drawing.Pen ([System.Drawing.Color]::FromArgb(90, 255, 60, 140)), 2
for ($i = -18; $i -le 18; $i++) {
  $x = 1280 + $i * 70
  $g.DrawLine($gridPen, 1280 + $i * 8, $horizon, $x * 2.2 - 1540, $H)
}
for ($i = 0; $i -lt 16; $i++) {
  $y = $horizon + [math]::Pow($i / 15.0, 2.2) * ($H - $horizon)
  $alpha = 90 - $i * 4
  $p = New-Object System.Drawing.Pen ([System.Drawing.Color]::FromArgb([math]::Max(20, $alpha), 255, 60, 140)), 2
  $g.DrawLine($p, 0, $y, $W, $y)
  $p.Dispose()
}
$gridPen.Dispose()
Add-Grain $g $W $H 1200 50
Save-Wallpaper $c "neon.png"

# 6 晨雾（浅色）
$c = New-Canvas "#f2f4fb"
New-Blob $c.Graphics 640 380 1000 760 ([System.Drawing.Color]::FromArgb(255, 170, 190, 255)) 190
New-Blob $c.Graphics 1950 360 1050 800 ([System.Drawing.Color]::FromArgb(255, 255, 190, 220)) 190
New-Blob $c.Graphics 1350 1250 1200 700 ([System.Drawing.Color]::FromArgb(190, 255, 230, 210)) 170
Save-Wallpaper $c "dawn.png"

# 用 ffmpeg 高斯模糊 + 噪点，得到细腻的渐变壁纸
$ffmpeg = "C:\Users\admin\AppData\Roaming\Seewo\EasiNote5\Dependencies\FFmpeg\FFmpeg_2\ffmpeg.exe"
foreach ($n in @("aurora", "rose", "ocean", "neon", "dawn")) {
  $src = Join-Path $wallpapers "$n.png"
  $dst = Join-Path $wallpapers "$n.jpg"
  & $ffmpeg -hide_banner -loglevel error -y -i $src -vf "gblur=sigma=46,noise=alls=4:allf=t,vignette=PI/7" -q:v 2 $dst
  if ($LASTEXITCODE -eq 0) { Remove-Item $src -Force }
}
$duskJpg = Join-Path $wallpapers "dusk.jpg"
& $ffmpeg -hide_banner -loglevel error -y -i (Join-Path $wallpapers "dusk.png") -vf "noise=alls=3:allf=t,vignette=PI/8" -q:v 2 $duskJpg
if ($LASTEXITCODE -eq 0) { Remove-Item (Join-Path $wallpapers "dusk.png") -Force }

# ---------------- 安装向导图片 ----------------
function New-DarkPanel([int]$w, [int]$h) {
  $bmp = New-Object System.Drawing.Bitmap $w, $h
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
  $rect = New-Object System.Drawing.RectangleF 0, 0, $w, $h
  # 纯深灰底，与安装程序深色风格一致
  $bg = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(255, 27, 27, 31))
  $g.FillRectangle($bg, $rect); $bg.Dispose()
  # 左侧竖向强调条：粉 -> 紫渐变
  $barW = if ($w -ge 100) { 6 } else { 0 }
  if ($barW -gt 0) {
    $bar = New-Object System.Drawing.RectangleF 0, 0, $barW, $h
    $barBrush = New-Object System.Drawing.Drawing2D.LinearGradientBrush($bar, [System.Drawing.Color]::FromArgb(255, 242, 84, 125), [System.Drawing.Color]::FromArgb(255, 139, 47, 214), 90.0)
    $g.FillRectangle($barBrush, $bar); $barBrush.Dispose()
  }
  # 右下角极淡的光晕，避免整块死板
  New-Blob $g ($w * 0.95) ($h * 0.92) ($w * 0.7) ($h * 0.35) ([System.Drawing.Color]::FromArgb(255, 242, 84, 125)) 26
  return @{ Bitmap = $bmp; Graphics = $g }
}

$wiz = New-DarkPanel 164 314
$g = $wiz.Graphics
$logo = [System.Drawing.Image]::FromFile((Join-Path $assets "logo.png"))
$g.DrawImage($logo, 47, 46, 70, 70)
$logo.Dispose()
$nameFont = New-Object System.Drawing.Font "Segoe UI", 20, ([System.Drawing.FontStyle]::Bold), ([System.Drawing.GraphicsUnit]::Pixel)
$wordFont = New-Object System.Drawing.Font "Segoe UI", 14, ([System.Drawing.FontStyle]::Regular), ([System.Drawing.GraphicsUnit]::Pixel)
$subFont = New-Object System.Drawing.Font "Microsoft YaHei UI", 10, ([System.Drawing.FontStyle]::Regular), ([System.Drawing.GraphicsUnit]::Pixel)
$verFont = New-Object System.Drawing.Font "Segoe UI", 9, ([System.Drawing.FontStyle]::Regular), ([System.Drawing.GraphicsUnit]::Pixel)
$white = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::White)
$gray = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(255, 138, 138, 147))
$dim = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(255, 110, 110, 120))
$left = New-Object System.Drawing.StringFormat
$left.Alignment = [System.Drawing.StringAlignment]::Near
$left.LineAlignment = [System.Drawing.StringAlignment]::Near
$g.DrawString("CJX", $nameFont, $white, (New-Object System.Drawing.RectangleF 22, 148, 130, 30), $left)
$g.DrawString("DESKTOP", $wordFont, $gray, (New-Object System.Drawing.RectangleF 22, 180, 130, 22), $left)
$g.DrawString("桌面美化，简单干净", $subFont, $dim, (New-Object System.Drawing.RectangleF 22, 214, 130, 18), $left)
$g.DrawString("免费 · 无广告 · 纯本地", $subFont, $dim, (New-Object System.Drawing.RectangleF 22, 232, 130, 18), $left)
$g.DrawString("v1.2.0", $verFont, $dim, (New-Object System.Drawing.RectangleF 22, 280, 130, 16), $left)
$g.Dispose()
$wiz.Bitmap.Save((Join-Path $installerImages "wizard.bmp"), [System.Drawing.Imaging.ImageFormat]::Bmp)
$wiz.Bitmap.Dispose()

$small = New-DarkPanel 55 55
$g = $small.Graphics
$logo = [System.Drawing.Image]::FromFile((Join-Path $assets "logo.png"))
$g.DrawImage($logo, 8, 8, 39, 39)
$logo.Dispose()
$g.Dispose()
$small.Bitmap.Save((Join-Path $installerImages "small.bmp"), [System.Drawing.Imaging.ImageFormat]::Bmp)
$small.Bitmap.Dispose()

$titleFont.Dispose(); $subFont.Dispose(); $verFont.Dispose(); $white.Dispose(); $dim.Dispose(); $sf.Dispose()

Write-Output "assets generated"
Get-ChildItem $wallpapers | Select-Object Name, Length
Get-ChildItem $installerImages | Select-Object Name, Length
Get-ChildItem $assets | Select-Object Name, Length
