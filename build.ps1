# Builds Ozil.exe, Ozil_v<version>.exe, and Ozil-Portable.zip into dist\ and copies them into release\.  Usage: .\build.ps1 [-Test]
param([switch]$Test)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "$PSScriptRoot\target" }
function Invoke-Cargo { cargo @args; if ($LASTEXITCODE) { throw "cargo $args failed" } }

# The version in Cargo.toml names the installer, so a new release needs no change in this script.
function Get-Version($path) {
    $package = $false
    foreach ($line in Get-Content -LiteralPath $path) {
        if ($line -match '^\s*\[') { $package = $line -match '^\s*\[package\]\s*$'; continue }
        if ($package -and $line -match '^\s*version\s*=\s*"([^"]+)"') { return $Matches[1] }
    }
    throw "no [package] version in $path"
}
$version = Get-Version "$PSScriptRoot\Cargo.toml"
$setupVersion = Get-Version "$PSScriptRoot\setup\Cargo.toml"
if ($version -ne $setupVersion) { throw "setup is version $setupVersion but the browser is $version" }
$setup = "Ozil_v$version.exe"

# Keep local folder names out of the released programs.
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$HOME\.cargo" }
# vcruntime140.dll is linked in because a clean Windows does not have it. The rest (ucrt) comes with Windows 10.
$env:RUSTFLAGS = "-C target-feature=+crt-static -C link-arg=/NODEFAULTLIB:libucrt.lib -C link-arg=/DEFAULTLIB:ucrt.lib --remap-path-prefix=$cargoHome=cargo --remap-path-prefix=$PSScriptRoot=ozil"
New-Item -ItemType Directory -Force dist | Out-Null
if ($Test) { Invoke-Cargo test -p ozil-browser }
Invoke-Cargo build --release -p ozil-browser
Copy-Item "$target\release\Ozil.exe" dist\Ozil.exe -Force
# The installer embeds dist\Ozil.exe, so it is built second.
Invoke-Cargo build --release -p ozil-setup
Copy-Item "$target\release\ozil-setup.exe" "dist\$setup" -Force
# Portable: Özil keeps everything in a "data" folder when one sits next to Ozil.exe.
$portable = "$target\portable\Ozil"
if (Test-Path "$target\portable") { Remove-Item "$target\portable" -Recurse -Force }
New-Item -ItemType Directory -Force "$portable\data" | Out-Null
Copy-Item dist\Ozil.exe $portable
Copy-Item assets\portable.txt "$portable\data\README.txt"
Copy-Item LICENSE "$portable\LICENSE.txt"
# The source code goes along: only files that Git tracks, so nothing private such as google.json can slip in.
# In a copy without Git (an unpacked source folder) every file came from such a list, except what is built here.
if (Test-Path .git) {
    $files = git -c core.quotepath=off ls-files
    if ($LASTEXITCODE) { throw 'git ls-files failed' }
} else {
    $files = Get-ChildItem -Recurse -File -Force | ForEach-Object { $_.FullName.Substring($PSScriptRoot.Length + 1).Replace('\', '/') } |
        Where-Object { $_ -notmatch '^(target|dist|release|data)/|^(Ozil\.exe|Madify\.exe|Madify-lama\.exe|google\.json)$' }
}
foreach ($f in $files) {
    $to = "$portable\source\$f"
    New-Item -ItemType Directory -Force (Split-Path $to) | Out-Null
    Copy-Item -LiteralPath $f $to
}
Compress-Archive -Path $portable -DestinationPath dist\Ozil-Portable.zip -Force
# The deliverables of a release sit in release\; dist\ stays as the folder the installer build reads from.
$out = @('Ozil.exe', $setup, 'Ozil-Portable.zip')
foreach ($n in $out) {
    if (-not (Test-Path "dist\$n") -or (Get-Item "dist\$n").Length -eq 0) { throw "dist\$n is missing or empty" }
}
New-Item -ItemType Directory -Force release | Out-Null
Copy-Item ($out | ForEach-Object { "dist\$_" }) release -Force
foreach ($n in $out) {
    $f = Get-Item "release\$n"
    '{0,-24} {1,8:N0} KB  {2}' -f $f.Name, ($f.Length / 1KB), (Get-FileHash $f -Algorithm SHA256).Hash
}
