param([switch]$Local)
$ErrorActionPreference = 'Stop'
Push-Location "$PSScriptRoot/.."
$old = $env:WEBSITE_SNIPPETS
$source = $env:WEBSITE_LOCAL_GLORY
try {
    $target = (cargo metadata --no-deps --format-version 1 | ConvertFrom-Json -AsHashtable).target_directory
    if (!$target) { throw "Missing website target" }
    $env:WEBSITE_SNIPPETS = Join-Path $target $(if ($Local) {'examples-local'} else {'examples-main'})
    $env:WEBSITE_LOCAL_GLORY = if ($Local) { (Resolve-Path ../glory/crates/glory).Path.Replace('\','/') } else { $null }
    cargo test --lib export_install_examples -- --ignored
    if ($LASTEXITCODE) { throw "Export failed" }
    Set-Location $env:WEBSITE_SNIPPETS
    $null = cargo metadata --no-deps --format-version 1
    if ($LASTEXITCODE) { throw "Invalid manifest" }
    if (!$Local -and (Test-Path Cargo.lock)) {
        cargo update -p glory
        if ($LASTEXITCODE) {throw "Main update failed"}
    }
    foreach ($example in 'docs','display','i18n','platforms','web') {
        cargo check --manifest-path "$example/Cargo.toml" --target wasm32-unknown-unknown
        if ($LASTEXITCODE) {throw "Failed $example"}
    }
    if ($Local) { git -C $env:WEBSITE_LOCAL_GLORY rev-parse HEAD }
    else { Select-String 'git\+https://github.com/glory-rs/glory' Cargo.lock | Select-Object -First 1 }
} finally {
    $env:WEBSITE_SNIPPETS=$old
    $env:WEBSITE_LOCAL_GLORY=$source
    Pop-Location
}
