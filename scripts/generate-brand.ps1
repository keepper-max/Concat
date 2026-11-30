# Rebuild platform icons from the supplied black logo, without redrawing it.
$ErrorActionPreference = 'Stop'
$env:PYTHONDONTWRITEBYTECODE = '1'
$env:PYTHONIOENCODING = 'utf-8'
python (Join-Path $PSScriptRoot 'brand_assets.py')
if ($LASTEXITCODE -ne 0) { throw 'Logo conversion failed' }
