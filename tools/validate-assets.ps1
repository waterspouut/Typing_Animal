param(
    [string]$AssetsRoot = "",
    [switch]$Strict,
    [switch]$IncludeUser,
    [string]$ReportPath = ""
)

$ErrorActionPreference = "Stop"

$scriptRoot = Split-Path -Parent $MyInvocation.MyCommand.Path
$repoRoot = Resolve-Path (Join-Path $scriptRoot "..")
if ([string]::IsNullOrWhiteSpace($AssetsRoot)) {
    $AssetsRoot = Join-Path $repoRoot "assets"
}

$requiredFrames = @(
    "idle.png",
    "press_left.png",
    "press_right.png",
    "nod_off_1.png",
    "nod_off_2.png",
    "sleep_1.png",
    "sleep_2.png"
)

$animals = @("cat", "dog", "hedgehog")
if ($IncludeUser) {
    $animals += "user"
}

function Read-BigEndianUInt32 {
    param([byte[]]$Bytes, [int]$Offset)

    return ([uint32]$Bytes[$Offset] * 16777216) +
        ([uint32]$Bytes[$Offset + 1] * 65536) +
        ([uint32]$Bytes[$Offset + 2] * 256) +
        [uint32]$Bytes[$Offset + 3]
}

function Read-PngInfo {
    param([string]$Path)

    $bytes = [System.IO.File]::ReadAllBytes($Path)
    if ($bytes.Length -lt 33) {
        throw "PNG is too small."
    }

    $signature = [byte[]](137, 80, 78, 71, 13, 10, 26, 10)
    for ($i = 0; $i -lt $signature.Length; $i++) {
        if ($bytes[$i] -ne $signature[$i]) {
            throw "File is not a PNG."
        }
    }

    $chunkName = [System.Text.Encoding]::ASCII.GetString($bytes, 12, 4)
    if ($chunkName -ne "IHDR") {
        throw "PNG IHDR chunk is missing."
    }

    $width = Read-BigEndianUInt32 -Bytes $bytes -Offset 16
    $height = Read-BigEndianUInt32 -Bytes $bytes -Offset 20
    $colorType = $bytes[25]
    $ascii = [System.Text.Encoding]::ASCII.GetString($bytes)
    $hasTransparency = ($colorType -eq 4 -or $colorType -eq 6 -or $ascii.Contains("tRNS"))

    [pscustomobject]@{
        Width = $width
        Height = $height
        ColorType = $colorType
        HasTransparency = $hasTransparency
    }
}

$results = New-Object System.Collections.Generic.List[object]

foreach ($animal in $animals) {
    foreach ($frame in $requiredFrames) {
        $path = Join-Path (Join-Path $AssetsRoot $animal) $frame
        $status = "ok"
        $message = ""

        if (-not (Test-Path -LiteralPath $path -PathType Leaf)) {
            $status = "missing"
            $message = "Required frame is missing."
        } else {
            try {
                $info = Read-PngInfo -Path $path
                if ($info.Width -ne 512 -or $info.Height -ne 512) {
                    $status = "invalid"
                    $message = "PNG must be 512x512."
                } elseif (-not $info.HasTransparency) {
                    $status = "invalid"
                    $message = "PNG should include transparency."
                } else {
                    $message = "512x512 transparent PNG."
                }
            } catch {
                $status = "invalid"
                $message = $_.Exception.Message
            }
        }

        $results.Add([pscustomobject]@{
            Animal = $animal
            Frame = $frame
            Status = $status
            Message = $message
            Path = $path
        })
    }
}

$failures = @($results | Where-Object { $_.Status -ne "ok" })

foreach ($row in $results) {
    $prefix = if ($row.Status -eq "ok") { "OK" } elseif ($Strict) { "ERROR" } else { "WARN" }
    Write-Host ("[{0}] {1}/{2}: {3}" -f $prefix, $row.Animal, $row.Frame, $row.Message)
}

if (-not [string]::IsNullOrWhiteSpace($ReportPath)) {
    $reportDir = Split-Path -Parent $ReportPath
    if (-not [string]::IsNullOrWhiteSpace($reportDir)) {
        New-Item -ItemType Directory -Force -Path $reportDir | Out-Null
    }

    $summary = [pscustomobject]@{
        AssetsRoot = (Resolve-Path -LiteralPath $AssetsRoot -ErrorAction SilentlyContinue).Path
        CheckedAt = (Get-Date).ToString("s")
        Strict = [bool]$Strict
        Animals = $animals
        RequiredFrames = $requiredFrames
        FailureCount = $failures.Count
        Results = $results
    }

    $summary | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath $ReportPath -Encoding UTF8
}

if ($failures.Count -gt 0) {
    Write-Host ("Asset validation found {0} issue(s)." -f $failures.Count)
    if ($Strict) {
        exit 1
    }
}

exit 0
