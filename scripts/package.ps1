$ErrorActionPreference = 'Stop'
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    $meta = cargo metadata --no-deps --format-version 1 | ConvertFrom-Json
    $version = ($meta.packages | Where-Object name -eq 'puw-player').version
    $release = Join-Path $meta.target_directory 'release'

    cargo test --locked --workspace
    if ($LASTEXITCODE -ne 0) { throw 'Tests failed' }
    cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'App build failed' }
    $env:PUW_PLAYER_PAYLOAD = Join-Path $release 'puw-player.exe'
    try {
        cargo build --release --locked -p puw-player-setup
        if ($LASTEXITCODE -ne 0) { throw 'Installer build failed' }
    } finally { Remove-Item Env:PUW_PLAYER_PAYLOAD }

    New-Item -ItemType Directory -Force dist | Out-Null
    $setup = "dist\puw-player-setup-v$version-x64.exe"
    Copy-Item -Force (Join-Path $release 'puw-player-setup.exe') $setup
    Get-FileHash $setup -Algorithm SHA256
} finally { Pop-Location }
