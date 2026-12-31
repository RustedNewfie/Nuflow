param(
  [string]$Target = "x86_64-pc-windows-msvc",
  [switch]$SkipTests
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
Set-Location $RepoRoot

if (-not (Test-Path "Cargo.toml")) {
  throw "Cargo.toml not found in $RepoRoot"
}

$versionLine = Select-String -Path "Cargo.toml" -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1
if (-not $versionLine) {
  throw "Failed to read version from Cargo.toml"
}
$Version = $versionLine.Matches[0].Groups[1].Value
Write-Host "Building Nuflow v$Version for $Target..."

if (-not (Test-Path "assets\icon.ico")) {
  throw "Missing assets\icon.ico"
}

if (-not $SkipTests) {
  cargo test --locked --target $Target
  if ($LASTEXITCODE -ne 0) {
    throw "cargo test failed with exit code $LASTEXITCODE"
  }
}

$env:NUFLOW_REQUIRE_WIN_RESOURCES = "1"
cargo build --release --locked --target $Target
if ($LASTEXITCODE -ne 0) {
  throw "cargo build failed with exit code $LASTEXITCODE"
}

$ExePath = Join-Path $RepoRoot "target\$Target\release\nuflow-epub-optimizer.exe"
if (-not (Test-Path $ExePath)) {
  throw "Expected executable not found at $ExePath"
}

$DistDir = Join-Path $RepoRoot "dist"
New-Item -ItemType Directory -Force -Path $DistDir | Out-Null

# 1. Build portable ZIP
$StageDir = Join-Path ([System.IO.Path]::GetTempPath()) ("nuflow-win-" + [System.Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $StageDir | Out-Null
try {
  Copy-Item $ExePath -Destination (Join-Path $StageDir "nuflow-epub-optimizer.exe")
  Copy-Item (Join-Path $RepoRoot "LICENSE") -Destination $StageDir
  Copy-Item (Join-Path $RepoRoot "README.md") -Destination $StageDir
  Copy-Item (Join-Path $RepoRoot "USER_GUIDE.md") -Destination $StageDir

  $PortableZip = Join-Path $DistDir "Nuflow-$Version-windows-x64-portable.zip"
  if (Test-Path $PortableZip) { Remove-Item $PortableZip -Force }
  Compress-Archive -Path (Join-Path $StageDir "*") -DestinationPath $PortableZip -Force
  Write-Host "Created portable archive: $PortableZip"
}
finally {
  if (Test-Path $StageDir) {
    Remove-Item $StageDir -Recurse -Force
  }
}

# 2. Build standard Inno Setup .exe installer
$Iscc = $null
$IsccCmd = Get-Command "ISCC.exe" -ErrorAction SilentlyContinue
if ($IsccCmd) {
  $Iscc = $IsccCmd.Source
}
else {
  foreach ($candidate in @(
      "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
      "${env:ProgramFiles}\Inno Setup 6\ISCC.exe"
    )) {
    if ($candidate -and (Test-Path $candidate)) {
      $Iscc = $candidate
      break
    }
  }
}

if (-not $Iscc) {
  throw "Inno Setup 6 (ISCC.exe) not found. Install it via: choco install innosetup"
}

$IssPath = Join-Path $RepoRoot "installer\windows\nuflow.iss"
& $Iscc "/DAppVersion=$Version" "/DExePath=$ExePath" $IssPath
if ($LASTEXITCODE -ne 0) {
  throw "ISCC failed with exit code $LASTEXITCODE"
}

$SetupExe = Join-Path $DistDir "Nuflow-$Version-windows-x64-setup.exe"
if (-not (Test-Path $SetupExe)) {
  throw "Expected installer not found at $SetupExe"
}
Write-Host "Created Windows installer: $SetupExe"

# 3. Generate SHA-256 checksums matching shasum -a 256 format
$Artifacts = @(
  "Nuflow-$Version-windows-x64-setup.exe",
  "Nuflow-$Version-windows-x64-portable.zip"
)
$SumsPath = Join-Path $DistDir "SHA256SUMS-windows.txt"
$SumLines = @()
foreach ($name in $Artifacts) {
  $fullPath = Join-Path $DistDir $name
  $hash = (Get-FileHash -Path $fullPath -Algorithm SHA256).Hash.ToLowerInvariant()
  $line = "$hash  $name"
  Set-Content -Path "$fullPath.sha256" -Value "$line`n" -NoNewline -Encoding ascii
  $SumLines += $line
}
Set-Content -Path $SumsPath -Value (($SumLines -join "`n") + "`n") -NoNewline -Encoding ascii
Write-Host "SHA-256 checksums:"
$SumLines | ForEach-Object { Write-Host $_ }
