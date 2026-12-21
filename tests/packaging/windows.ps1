# Run only on a disposable Windows runner.
$ErrorActionPreference = 'Stop'
$setup = Get-Item dist/acalc-windows-x86_64-setup.exe
$portable = Get-Item dist/acalc-windows-x86_64.exe
$dir = "$env:LOCALAPPDATA\Programs\acalc"
$link = Join-Path ([Environment]::GetFolderPath('Programs')) 'acalc.lnk'
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\acalc'
$version = (cargo metadata --locked --format-version 1 --no-deps | ConvertFrom-Json).packages[0].version
foreach ($file in $setup, $portable) {
    if ($file.VersionInfo.ProductVersion -ne $version -or $file.VersionInfo.FileVersion -ne $version) {
        throw "Wrong version in $file"
    }
}
if ((Test-Path $dir) -or (Test-Path $link) -or (Test-Path $key)) { throw 'Expected a clean runner' }
foreach ($pass in 1, 2) {
    $process = Start-Process $setup.FullName -ArgumentList '/S' -Wait -PassThru
    if ($process.ExitCode -ne 0) { throw "Installation $pass failed" }
    if ((Get-ItemProperty $key).DisplayVersion -ne $version -or !(Test-Path $link)) {
        throw 'Missing registration or shortcut'
    }
    if ((Get-FileHash "$dir\acalc.exe").Hash -ne (Get-FileHash $portable.FullName).Hash) {
        throw 'Installed executable differs from portable build'
    }
}
$env:ACALC_TEST_BINARY = "$dir\acalc.exe"
cargo test --locked --test gui default_renderer_shows_the_window_without_user_input
if ($LASTEXITCODE) { throw 'Installed application failed to start' }
cargo test --locked --test gui release_languages -- --ignored --test-threads=1
if ($LASTEXITCODE) { throw 'Installed application failed to load all languages' }
$process = Start-Process "$dir\Uninstall.exe" -ArgumentList '/S' -Wait -PassThru
if ($process.ExitCode -or (Test-Path $dir) -or (Test-Path $link) -or (Test-Path $key)) {
    throw 'Incomplete uninstall'
}
