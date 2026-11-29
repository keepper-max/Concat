# Regenerate the fork's own vector wordmark and platform icons on Windows.
# Internal asset filenames remain stable so existing build scripts can use them.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$repo = Split-Path $PSScriptRoot -Parent
$assets = Join-Path $repo 'assets'
$font = [System.Drawing.FontFamily]::new('SimHei')
$ink = [System.Drawing.ColorTranslator]::FromHtml('#F4F7FB')
$navy = [System.Drawing.ColorTranslator]::FromHtml('#111D32')
$cyan = [System.Drawing.ColorTranslator]::FromHtml('#68DEC4')
$format = [System.Drawing.StringFormat]::new()
$format.Alignment = [System.Drawing.StringAlignment]::Center
$format.LineAlignment = [System.Drawing.StringAlignment]::Center
$letters = [System.Drawing.Drawing2D.GraphicsPath]::new()
$letters.AddString('守密人', $font, 0, 132, [System.Drawing.RectangleF]::new(20, 132, 472, 230), $format)

function ConvertTo-SvgPath($path) {
    $culture = [System.Globalization.CultureInfo]::InvariantCulture
    $points = $path.PathPoints
    $types = $path.PathTypes
    $parts = [System.Collections.Generic.List[string]]::new()
    function Point($p) { $p.X.ToString('0.###', $culture) + ' ' + $p.Y.ToString('0.###', $culture) }
    for ($i = 0; $i -lt $points.Length; $i++) {
        $type = $types[$i] -band 7
        if ($type -eq 0) { $parts.Add('M' + (Point $points[$i])) }
        elseif ($type -eq 1) { $parts.Add('L' + (Point $points[$i])) }
        elseif ($type -eq 3) {
            $parts.Add('C' + (Point $points[$i]) + ' ' + (Point $points[$i+1]) + ' ' + (Point $points[$i+2]))
            $i += 2
        }
        if ($types[$i] -band 128) { $parts.Add('Z') }
    }
    return $parts -join ' '
}
$glyphs = ConvertTo-SvgPath $letters
$svg = @"
<svg xmlns="http://www.w3.org/2000/svg" width="512" height="512" viewBox="0 0 512 512" role="img" aria-label="守密人">
  <title>守密人</title>
  <rect width="512" height="512" rx="100" fill="#111D32"/>
  <path d="$glyphs" fill="#F4F7FB"/>
  <path d="M230 356 L230 402 L270 379 Z" fill="#68DEC4"/>
  <rect x="180" y="104" width="152" height="8" rx="4" fill="#68DEC4"/>
</svg>
"@
[System.IO.File]::WriteAllText((Join-Path $assets 'brand/shoumiren.svg'), $svg, [System.Text.UTF8Encoding]::new($false))

# The PNG is rasterized from the exact same outlined glyphs as the SVG.
$bitmap = [System.Drawing.Bitmap]::new(512, 512)
$graphics = [System.Drawing.Graphics]::FromImage($bitmap)
$graphics.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
$graphics.Clear([System.Drawing.Color]::Transparent)
$background = [System.Drawing.Drawing2D.GraphicsPath]::new()
foreach ($corner in @(@(0,0,180), @(312,0,270), @(312,312,0), @(0,312,90))) {
    $background.AddArc($corner[0], $corner[1], 200, 200, $corner[2], 90)
}
$background.CloseFigure()
$bgBrush = [System.Drawing.SolidBrush]::new($navy)
$fgBrush = [System.Drawing.SolidBrush]::new($ink)
$accentBrush = [System.Drawing.SolidBrush]::new($cyan)
$graphics.FillPath($bgBrush, $background)
$graphics.FillPath($fgBrush, $letters)
$graphics.FillPolygon($accentBrush, [System.Drawing.PointF[]]@([System.Drawing.PointF]::new(230,356), [System.Drawing.PointF]::new(230,402), [System.Drawing.PointF]::new(270,379)))
$graphics.FillRectangle($accentBrush, 180, 104, 152, 8)
$bitmap.Save((Join-Path $assets 'brand/shoumiren.png'), [System.Drawing.Imaging.ImageFormat]::Png)
$graphics.Dispose()
$bitmap.Dispose()
$background.Dispose()
$letters.Dispose()
$font.Dispose()
$format.Dispose()
$bgBrush.Dispose()
$fgBrush.Dispose()
$accentBrush.Dispose()

# Format conversion only: publish the new artwork at all existing resource slots.
$env:PYTHONDONTWRITEBYTECODE = '1'
$converter = @'
from pathlib import Path
from PIL import Image
import sys

root = Path(sys.argv[1])
assets = root / 'assets'
source = assets / 'brand/shoumiren.png'
svg = (assets / 'brand/shoumiren.svg').read_bytes()
with Image.open(source) as image:
    image = image.convert('RGBA')
    targets = list(assets.rglob('*.png'))
    targets += list((root / 'android-native/app/src/main/res').glob('mipmap-*/ic_launcher.png'))
    for target in targets:
        if target == source or target.name in {'editor.png', 'editor-dark.png', 'proxyon_sponsor_logo.png'}:
            continue
        with Image.open(target) as existing:
            width, height = existing.size
        canvas = Image.new('RGBA', (width, height), '#111D32')
        side = min(width, height)
        mark = image.resize((side, side), Image.Resampling.LANCZOS)
        canvas.alpha_composite(mark, ((width-side)//2, (height-side)//2))
        canvas.save(target)
    image.save(assets / 'icons/concat.ico', format='ICO', sizes=[(16,16),(32,32),(48,48),(64,64),(128,128),(256,256)])
for target in assets.rglob('*.svg'):
    if target.name != 'shoumiren.svg':
        target.write_bytes(svg)
print('Generated 守密人 SVG, PNG, ICO and Android launcher icons')
'@
$converter | python - $repo
if ($LASTEXITCODE -ne 0) { throw 'Icon conversion failed' }
