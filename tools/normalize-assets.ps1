[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$InputDir,

    [Parameter(Mandatory = $true)]
    [string]$OutputDir,

    [int]$CanvasSize = 512,

    [int]$Padding = 16,

    [ValidateSet("BottomCenter", "Center")]
    [string]$Anchor = "BottomCenter",

    [int]$AlphaThreshold = 8,

    [switch]$Overwrite
)

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing

$requiredFrames = @(
    "idle.png",
    "press_left.png",
    "press_right.png",
    "nod_off_1.png",
    "nod_off_2.png",
    "sleep_1.png",
    "sleep_2.png"
)

function Get-VisibleBounds {
    param(
        [Parameter(Mandatory = $true)]
        [System.Drawing.Bitmap]$Bitmap,

        [int]$Threshold = 8
    )

    $minX = $Bitmap.Width
    $minY = $Bitmap.Height
    $maxX = -1
    $maxY = -1

    for ($y = 0; $y -lt $Bitmap.Height; $y++) {
        for ($x = 0; $x -lt $Bitmap.Width; $x++) {
            if ($Bitmap.GetPixel($x, $y).A -gt $Threshold) {
                if ($x -lt $minX) { $minX = $x }
                if ($y -lt $minY) { $minY = $y }
                if ($x -gt $maxX) { $maxX = $x }
                if ($y -gt $maxY) { $maxY = $y }
            }
        }
    }

    if ($maxX -lt 0 -or $maxY -lt 0) {
        throw "No visible pixels were found."
    }

    [System.Drawing.Rectangle]::new($minX, $minY, $maxX - $minX + 1, $maxY - $minY + 1)
}

function Save-ContainedPng {
    param(
        [Parameter(Mandatory = $true)]
        [string]$InputPath,

        [Parameter(Mandatory = $true)]
        [string]$OutputPath
    )

    if ((Test-Path -LiteralPath $OutputPath) -and -not $Overwrite) {
        throw "Output already exists: $OutputPath. Pass -Overwrite to replace it."
    }

    $source = $null
    $cropped = $null
    $canvas = $null
    $graphics = $null

    try {
        $source = [System.Drawing.Bitmap]::new($InputPath)
        $bounds = Get-VisibleBounds -Bitmap $source -Threshold $AlphaThreshold
        $cropped = $source.Clone($bounds, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)

        $maxVisualSize = $CanvasSize - ($Padding * 2)
        if ($maxVisualSize -le 0) {
            throw "Padding is too large for the selected canvas size."
        }

        $scale = [Math]::Min($maxVisualSize / $cropped.Width, $maxVisualSize / $cropped.Height)
        $targetWidth = [Math]::Max(1, [int][Math]::Round($cropped.Width * $scale))
        $targetHeight = [Math]::Max(1, [int][Math]::Round($cropped.Height * $scale))

        $x = [int][Math]::Round(($CanvasSize - $targetWidth) / 2)
        if ($Anchor -eq "Center") {
            $y = [int][Math]::Round(($CanvasSize - $targetHeight) / 2)
        }
        else {
            $y = $CanvasSize - $Padding - $targetHeight
        }

        $canvas = [System.Drawing.Bitmap]::new(
            $CanvasSize,
            $CanvasSize,
            [System.Drawing.Imaging.PixelFormat]::Format32bppArgb
        )
        $canvas.SetResolution(96, 96)

        $graphics = [System.Drawing.Graphics]::FromImage($canvas)
        $graphics.Clear([System.Drawing.Color]::Transparent)
        $graphics.CompositingMode = [System.Drawing.Drawing2D.CompositingMode]::SourceOver
        $graphics.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighSpeed
        $graphics.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::NearestNeighbor
        $graphics.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::Half
        $graphics.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::None

        $dest = [System.Drawing.Rectangle]::new($x, $y, $targetWidth, $targetHeight)
        $graphics.DrawImage(
            $cropped,
            $dest,
            0,
            0,
            $cropped.Width,
            $cropped.Height,
            [System.Drawing.GraphicsUnit]::Pixel
        )

        $graphics.Dispose()
        $graphics = $null

        $canvas.Save($OutputPath, [System.Drawing.Imaging.ImageFormat]::Png)

        [pscustomobject]@{
            File = [System.IO.Path]::GetFileName($OutputPath)
            SourceSize = "$($source.Width)x$($source.Height)"
            VisibleBounds = "$($bounds.Width)x$($bounds.Height)+$($bounds.X)+$($bounds.Y)"
            OutputSize = "$CanvasSize`x$CanvasSize"
            DrawnSize = "$targetWidth`x$targetHeight"
            Offset = "$x,$y"
        }
    }
    finally {
        if ($graphics) { $graphics.Dispose() }
        if ($canvas) { $canvas.Dispose() }
        if ($cropped) { $cropped.Dispose() }
        if ($source) { $source.Dispose() }
    }
}

$resolvedInput = (Resolve-Path -LiteralPath $InputDir).Path
New-Item -ItemType Directory -Force -Path $OutputDir | Out-Null
$resolvedOutput = (Resolve-Path -LiteralPath $OutputDir).Path

foreach ($frame in $requiredFrames) {
    $inputPath = Join-Path $resolvedInput $frame
    if (-not (Test-Path -LiteralPath $inputPath)) {
        throw "Missing required frame: $inputPath"
    }

    $outputPath = Join-Path $resolvedOutput $frame
    Save-ContainedPng -InputPath $inputPath -OutputPath $outputPath
}
