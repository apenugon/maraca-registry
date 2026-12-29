# maraca + Rattle 0.1.0 installer for Windows (https://maraca.dev)
# Unofficial community project - not by or affiliated with Anthropic.
# Research preview - do not use in production.
#
# Usage (PowerShell 5.1+ or PowerShell 7+):
#   irm https://maraca.dev/install.ps1 | iex
# Optional:
#   $env:MARACA_INSTALL_DIR = "C:\tools\maraca"   # default: %LOCALAPPDATA%\maraca\bin
#   $env:RATTLE_VERSION     = "0.1.0"             # toolchain channel
#   $env:MARACA_VERSION     = "v0.1.20"           # GitHub release tag to install

[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
$ProgressPreference    = 'SilentlyContinue'   # iwr progress bar eats ~10x bandwidth on PS 5.1

$Registry  = 'https://maraca.dev'
$Version   = if ($env:MARACA_VERSION) { $env:MARACA_VERSION } else { 'v0.1.20' }

$MaracaExeName      = 'maraca-x86_64-windows.exe'
$MaracaUrl          = "https://github.com/apenugon/maraca/releases/download/$Version/$MaracaExeName"
$MaracaUrlFallback  = "$Registry/downloads/$MaracaExeName"
$MaracaSha256Url    = "https://github.com/apenugon/maraca/releases/download/$Version/$MaracaExeName.sha256"

# TODO(v0.1.21): once the Windows exe ships, pin its digest here and keep the
# dynamic $MaracaSha256Url download below as a cross-check (mirrors install.sh's
# hard-coded MARACA_LINUX_SHA256 / MARACA_MACOS_SHA256 constants).
$MaracaSha256Pin    = ''

$DefaultLocalAppData = if ($env:LOCALAPPDATA) { $env:LOCALAPPDATA } else { Join-Path $HOME 'AppData\Local' }
$InstallDir  = if ($env:MARACA_INSTALL_DIR) { $env:MARACA_INSTALL_DIR }
               else { Join-Path $DefaultLocalAppData 'maraca\bin' }
$ToolchainVersion = if ($env:RATTLE_VERSION) { $env:RATTLE_VERSION } else { '0.1.0' }

Write-Host "maraca.dev - Installing prebuilt maraca CLI + Rattle $ToolchainVersion (Windows x86-64)"
Write-Host "  Zero external dependencies: no Bazel, no MSVC, no Rust, no zstd."
Write-Host "  (Unofficial community project - not affiliated with Anthropic. Research preview; do not use in production.)"
Write-Host ""

function Invoke-Download {
    param([string[]]$Urls, [string]$Destination)
    foreach ($url in $Urls) {
        if ([string]::IsNullOrWhiteSpace($url)) { continue }
        try {
            Write-Host "      fetching $url"
            Invoke-WebRequest -Uri $url -OutFile $Destination -UseBasicParsing
            if ((Test-Path $Destination) -and ((Get-Item $Destination).Length -gt 0)) { return $url }
        } catch {
            Write-Host "      retrying: $($_.Exception.Message)"
        }
    }
    throw "download failed from: $($Urls -join ', ')"
}

function Get-RemoteSha256 {
    param([string]$Url)
    try {
        $text = (Invoke-WebRequest -Uri $Url -UseBasicParsing).Content
        if ($text -isnot [string]) { $text = [System.Text.Encoding]::UTF8.GetString($text) }
        foreach ($line in ($text -split "`r?`n")) {
            $tok = ($line.Trim() -split '\s+')[0]
            if ($tok -match '^[0-9a-fA-F]{64}$') { return $tok.ToLowerInvariant() }
        }
    } catch {
        Write-Host "  warning: could not download $Url ($($_.Exception.Message))"
    }
    return $null
}

New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
$TmpBin = Join-Path ([System.IO.Path]::GetTempPath()) ("maraca-" + [Guid]::NewGuid().ToString('N') + ".exe")

try {
    Write-Host "[1/3] Downloading prebuilt maraca CLI (Windows x86-64) from GitHub Releases CDN..."
    Invoke-Download -Urls @($MaracaUrl, $MaracaUrlFallback) -Destination $TmpBin | Out-Null

    Write-Host "[2/3] Verifying maraca SHA-256..."
    $ActualSha = (Get-FileHash -Path $TmpBin -Algorithm SHA256).Hash.ToLowerInvariant()
    $ExpectedSha = if ($MaracaSha256Pin) { $MaracaSha256Pin.ToLowerInvariant() } else { Get-RemoteSha256 -Url $MaracaSha256Url }

    if ([string]::IsNullOrWhiteSpace($ExpectedSha)) {
        Write-Host "  warning: no published digest for $MaracaExeName yet; skipping verification."
        Write-Host "           actual SHA-256: $ActualSha"
    } elseif ($ActualSha -ne $ExpectedSha) {
        throw "maraca SHA-256 mismatch!`n  expected: $ExpectedSha`n  actual:   $ActualSha"
    } else {
        Write-Host "      OK ($ActualSha)"
    }

    Move-Item -Force -Path $TmpBin -Destination (Join-Path $InstallDir 'maraca.exe')
    $TmpBin = $null
    Write-Host "      Installed to $InstallDir\maraca.exe"

    Write-Host "[3/3] Installing prebuilt Rattle $ToolchainVersion toolchain (in-process unpack)..."
    & (Join-Path $InstallDir 'maraca.exe') toolchain install $ToolchainVersion --registry $Registry
    if ($LASTEXITCODE -ne 0) { throw "toolchain install failed (exit $LASTEXITCODE)" }

    Write-Host ""
    Write-Host "Done! Make sure $InstallDir is in your PATH, then try:"
    Write-Host "  maraca new hello_rattle && cd hello_rattle"
    Write-Host "  maraca shake   # prove contract + run tests"
    Write-Host "  maraca run     # execute the verified binary"
    Write-Host "  maraca install andrewframes"
} finally {
    if ($TmpBin -and (Test-Path $TmpBin)) { Remove-Item -Force $TmpBin -ErrorAction SilentlyContinue }
    $ProgressPreference = 'Continue'
}
