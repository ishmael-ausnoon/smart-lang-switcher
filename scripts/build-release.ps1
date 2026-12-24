$ErrorActionPreference = "Stop"

Write-Host "==> Checking format..."
cargo fmt --check

Write-Host "==> Running clippy..."
cargo clippy --all-targets -- -D warnings

Write-Host "==> Running tests (release)..."
cargo test --release

Write-Host "==> Running benchmark..."
cargo run --release -- --bench

Write-Host "==> Building release binary..."
cargo build --release

$exe = "target\release\sls.exe"
$dist = "dist"
New-Item -ItemType Directory -Force -Path $dist | Out-Null
Copy-Item -Force $exe "$dist\sls.exe"
Copy-Item -Force "config.example.toml" "$dist\config.example.toml"
Copy-Item -Force "README.md" "$dist\README.md"
Copy-Item -Force "LICENSE" "$dist\LICENSE"
Copy-Item -Force "THIRD_PARTY.md" "$dist\THIRD_PARTY.md"

$hash = (Get-FileHash -Algorithm SHA256 "$dist\sls.exe").Hash
"$hash  sls.exe" | Out-File -Encoding ascii "$dist\SHA256.txt"
$sizeMB = [math]::Round((Get-Item "$dist\sls.exe").Length / 1MB, 2)

Write-Host ""
Write-Host "Build complete!"
Write-Host "  Binary : $dist\sls.exe"
Write-Host "  Size   : $sizeMB MB"
Write-Host "  SHA256 : $hash"
