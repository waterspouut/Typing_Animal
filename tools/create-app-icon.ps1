[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$InputPng,

    [Parameter(Mandatory = $true)]
    [string]$OutputIco,

    [int[]]$Sizes = @(256, 128, 64, 48, 32, 24, 16),

    [switch]$Overwrite
)

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing

if ((Test-Path -LiteralPath $OutputIco) -and -not $Overwrite) {
    throw "Output already exists: $OutputIco. Pass -Overwrite to replace it."
}

function New-IconPngFrame {
    param(
        [Parameter(Mandatory = $true)]
        [System.Drawing.Bitmap]$Source,

        [Parameter(Mandatory = $true)]
        [int]$Size
    )

    $canvas = $null
    $graphics = $null
    $stream = $null

    try {
        $canvas = [System.Drawing.Bitmap]::new(
            $Size,
            $Size,
            [System.Drawing.Imaging.PixelFormat]::Format32bppArgb
        )
        $canvas.SetResolution(96, 96)

        $graphics = [System.Drawing.Graphics]::FromImage($canvas)
        $graphics.Clear([System.Drawing.Color]::Transparent)
        $graphics.CompositingMode = [System.Drawing.Drawing2D.CompositingMode]::SourceOver
        $graphics.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighQuality
        $graphics.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
        $graphics.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
        $graphics.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::None

        $scale = [Math]::Min($Size / $Source.Width, $Size / $Source.Height)
        $width = [Math]::Max(1, [int][Math]::Round($Source.Width * $scale))
        $height = [Math]::Max(1, [int][Math]::Round($Source.Height * $scale))
        $x = [int][Math]::Round(($Size - $width) / 2)
        $y = [int][Math]::Round(($Size - $height) / 2)

        $dest = [System.Drawing.Rectangle]::new($x, $y, $width, $height)
        $graphics.DrawImage(
            $Source,
            $dest,
            0,
            0,
            $Source.Width,
            $Source.Height,
            [System.Drawing.GraphicsUnit]::Pixel
        )

        $graphics.Dispose()
        $graphics = $null

        $stream = [System.IO.MemoryStream]::new()
        $canvas.Save($stream, [System.Drawing.Imaging.ImageFormat]::Png)
        $stream.ToArray()
    }
    finally {
        if ($stream) { $stream.Dispose() }
        if ($graphics) { $graphics.Dispose() }
        if ($canvas) { $canvas.Dispose() }
    }
}

function Add-U16Le {
    param(
        [System.Collections.Generic.List[byte]]$Bytes,
        [int]$Value
    )

    $Bytes.Add([byte]($Value -band 0xff))
    $Bytes.Add([byte](($Value -shr 8) -band 0xff))
}

function Add-U32Le {
    param(
        [System.Collections.Generic.List[byte]]$Bytes,
        [uint32]$Value
    )

    $Bytes.Add([byte]($Value -band 0xff))
    $Bytes.Add([byte](($Value -shr 8) -band 0xff))
    $Bytes.Add([byte](($Value -shr 16) -band 0xff))
    $Bytes.Add([byte](($Value -shr 24) -band 0xff))
}

$source = $null

try {
    $source = [System.Drawing.Bitmap]::new((Resolve-Path -LiteralPath $InputPng).Path)
    $uniqueSizes = $Sizes | Where-Object { $_ -ge 16 -and $_ -le 256 } | Sort-Object -Descending -Unique
    if ($uniqueSizes.Count -eq 0) {
        throw "At least one icon size between 16 and 256 is required."
    }

    $frames = foreach ($size in $uniqueSizes) {
        [pscustomobject]@{
            Size = $size
            Data = New-IconPngFrame -Source $source -Size $size
        }
    }

    $headerSize = 6
    $entrySize = 16
    $imageOffset = $headerSize + ($entrySize * $frames.Count)
    $bytes = [System.Collections.Generic.List[byte]]::new()

    Add-U16Le $bytes 0
    Add-U16Le $bytes 1
    Add-U16Le $bytes $frames.Count

    foreach ($frame in $frames) {
        $sizeByte = if ($frame.Size -eq 256) { 0 } else { $frame.Size }
        $bytes.Add([byte]$sizeByte)
        $bytes.Add([byte]$sizeByte)
        $bytes.Add([byte]0)
        $bytes.Add([byte]0)
        Add-U16Le $bytes 1
        Add-U16Le $bytes 32
        Add-U32Le $bytes ([uint32]$frame.Data.Length)
        Add-U32Le $bytes ([uint32]$imageOffset)
        $imageOffset += $frame.Data.Length
    }

    foreach ($frame in $frames) {
        $bytes.AddRange([byte[]]$frame.Data)
    }

    $outputDir = Split-Path -Parent $OutputIco
    if ($outputDir) {
        New-Item -ItemType Directory -Force -Path $outputDir | Out-Null
    }

    [System.IO.File]::WriteAllBytes($OutputIco, $bytes.ToArray())

    [pscustomobject]@{
        Output = (Resolve-Path -LiteralPath $OutputIco).Path
        SourceSize = "$($source.Width)x$($source.Height)"
        IconSizes = ($frames.Size -join ", ")
        Bytes = $bytes.Count
    }
}
finally {
    if ($source) { $source.Dispose() }
}
