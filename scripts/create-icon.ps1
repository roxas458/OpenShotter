$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing
$dir = Join-Path $PSScriptRoot "..\assets"
New-Item -ItemType Directory -Force -Path $dir | Out-Null
$sizes = @(16,32,48,64,128,256)
$frames = @()
foreach ($size in $sizes) {
  $bmp = [System.Drawing.Bitmap]::new($size,$size,[System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
  $g.Clear([System.Drawing.Color]::Transparent)
  $scale = $size / 256.0
  $blue = [System.Drawing.SolidBrush]::new([System.Drawing.Color]::FromArgb(255,45,115,210))
  $white = [System.Drawing.Pen]::new([System.Drawing.Color]::White,[Math]::Max(2,12*$scale))
  $white.LineJoin = [System.Drawing.Drawing2D.LineJoin]::Round
  $path = [System.Drawing.Drawing2D.GraphicsPath]::new()
  $path.AddArc((20*$scale),(20*$scale),(216*$scale),(216*$scale),0,360)
  $g.FillPath($blue,$path)
  $p = [System.Drawing.Pen]::new([System.Drawing.Color]::White,[Math]::Max(2,13*$scale))
  $p.LineJoin = [System.Drawing.Drawing2D.LineJoin]::Round
  $g.DrawRectangle($p,(72*$scale),(72*$scale),(112*$scale),(112*$scale))
  $g.DrawLine($p,(96*$scale),(48*$scale),(160*$scale),(48*$scale))
  $g.DrawLine($p,(48*$scale),(96*$scale),(48*$scale),(160*$scale))
  $g.DrawLine($p,(208*$scale),(96*$scale),(208*$scale),(160*$scale))
  $g.DrawLine($p,(96*$scale),(208*$scale),(160*$scale),(208*$scale))
  $ms = [System.IO.MemoryStream]::new()
  $bmp.Save($ms,[System.Drawing.Imaging.ImageFormat]::Png)
  $frames += ,@{Size=$size;Bytes=$ms.ToArray()}
  $ms.Dispose(); $p.Dispose(); $white.Dispose(); $blue.Dispose(); $path.Dispose(); $g.Dispose(); $bmp.Dispose()
}
$out = Join-Path $dir "openshotter.ico"
$fs = [System.IO.File]::Create($out)
$bw = [System.IO.BinaryWriter]::new($fs)
$bw.Write([UInt16]0); $bw.Write([UInt16]1); $bw.Write([UInt16]$frames.Count)
$offset = 6 + 16*$frames.Count
foreach ($frame in $frames) {
  $n = if ($frame.Size -eq 256) { [byte]0 } else { [byte]$frame.Size }
  $bw.Write($n); $bw.Write($n); $bw.Write([byte]0); $bw.Write([byte]0)
  $bw.Write([UInt16]1); $bw.Write([UInt16]32)
  $bw.Write([UInt32]$frame.Bytes.Length); $bw.Write([UInt32]$offset)
  $offset += $frame.Bytes.Length
}
foreach ($frame in $frames) { $bw.Write($frame.Bytes) }
$bw.Dispose(); $fs.Dispose()
Write-Host "Created $out"
