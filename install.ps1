$ErrorActionPreference = "Stop"

$Repo = "irshadlab/siar"
$DefaultTag = "v0.1.0-alpha.2"
$InstallDir = if ($env:SIAR_INSTALL_DIR) { $env:SIAR_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "Programs\siar\bin" }

if ($env:PROCESSOR_ARCHITECTURE -ne "AMD64") {
    Write-Error "Prebuilt Windows binaries are currently published for x86_64 (AMD64). See https://github.com/$Repo/releases"
    exit 1
}

$Tag = $DefaultTag
try {
    $Releases = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases?per_page=1" -Headers @{ "User-Agent" = "siar-installer" }
    if ($Releases -and $Releases.Count -gt 0 -and $Releases[0].tag_name) {
        $Tag = $Releases[0].tag_name
    }
} catch {
    # Fall back to DefaultTag if GitHub API rate-limits
}

$Asset = "siar-$Tag-windows-x86_64.zip"
$BaseUrl = "https://github.com/$Repo/releases/download/$Tag"
$TmpDir = Join-Path ([System.IO.Path]::GetTempPath()) ("siar-install-" + [System.Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $TmpDir -Force | Out-Null

try {
    $ZipPath = Join-Path $TmpDir $Asset
    $ShaPath = Join-Path $TmpDir "$Asset.sha256"

    Write-Host "Downloading SIAR $Tag ($Asset)..."
    Invoke-WebRequest -Uri "$BaseUrl/$Asset" -OutFile $ZipPath

    try {
        Invoke-WebRequest -Uri "$BaseUrl/$Asset.sha256" -OutFile $ShaPath
        $Expected = ((Get-Content $ShaPath -Raw).Trim() -split "\s+")[0].ToLowerInvariant()
        $Actual = (Get-FileHash -Path $ZipPath -Algorithm SHA256).Hash.ToLowerInvariant()
        if ($Expected -ne $Actual) {
            throw "Checksum mismatch! Expected $Expected, got $Actual"
        }
        Write-Host "SHA-256 verified."
    } catch [System.Net.WebException] {
        Write-Warning "Could not fetch .sha256 file; skipping checksum verification."
    }

    New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
    $ExtractDir = Join-Path $TmpDir "extracted"
    Expand-Archive -Path $ZipPath -DestinationPath $ExtractDir -Force

    Get-ChildItem -Path $ExtractDir -Recurse -Filter "*.exe" | ForEach-Object {
        $Dest = Join-Path $InstallDir $_.Name
        Copy-Item -Path $_.FullName -Destination $Dest -Force
        Write-Host "Installed $Dest"
    }

    $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
    if (-not $UserPath) { $UserPath = "" }
    if (($UserPath -split ";") -notcontains $InstallDir) {
        [Environment]::SetEnvironmentVariable("Path", "$UserPath;$InstallDir".Trim(";"), "User")
        Write-Host "Added $InstallDir to your User PATH. Restart your terminal to use 'siar'."
    }
} finally {
    Remove-Item -Path $TmpDir -Recurse -Force -ErrorAction SilentlyContinue
}
