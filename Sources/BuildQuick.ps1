# Build the Qt Quick Windows front end with MSYS2 UCRT64.
# Date: 01/01/2027
param([switch]$Test)
$ErrorActionPreference = 'Stop'
$env:QMAKE = (Get-Command qmake.exe).Source
$bin = Split-Path $env:QMAKE
$helpers = Join-Path (Split-Path $bin) 'share/qt6/bin'
$env:CC = 'gcc'
$env:CXX = 'g++'
$env:CXXFLAGS = '-O1 -g0 -Wa,-mbig-obj'
$created = @()
Push-Location $PSScriptRoot
try {
    # moc can start with an empty PATH. Link its runtime only for the build.
    foreach ($lib in 'libgcc_s_seh-1.dll','libstdc++-6.dll','libwinpthread-1.dll','libpcre2-16-0.dll','libzstd.dll','zlib1.dll') {
        $path = Join-Path $helpers $lib
        if (!(Test-Path -LiteralPath $path)) {
            New-Item -ItemType HardLink -Path $path -Target (Join-Path $bin $lib) | Out-Null
            $created += $path
        }
    }
    if ($Test) {
        cargo test --release --locked --features quick --bin QuitterQuick -- --test-threads=1
    } else {
        cargo build --release --locked --features quick --bin QuitterQuick
    }
    if ($LASTEXITCODE) { throw 'Cargo failed' }
} finally {
    foreach ($path in $created) { Remove-Item -LiteralPath $path }
    Pop-Location
}
