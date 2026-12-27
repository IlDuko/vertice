param([ValidateSet('All','x64','ARM64')][string]$Architecture='All', [int]$Jobs=3)
. "$PSScriptRoot\Environment.ps1"
New-Item -ItemType Directory -Force -Path $DistDir | Out-Null
if ($Architecture -ne 'ARM64') {
    Invoke-VerticeCargo build --locked --target $TargetX64 -j $Jobs
}

# Las rutas de diagnóstico de las dependencias pueden acabar en los binarios.
# Cada argumento se conserva entero incluso si la ruta incluye espacios.
$Before = $env:CARGO_ENCODED_RUSTFLAGS
try {
    $Flags = @()
    if ($Before) {
        $Flags += $Before
    } elseif ($env:RUSTFLAGS) {
        $Flags += $env:RUSTFLAGS.Split(' ',[StringSplitOptions]::RemoveEmptyEntries)
    }
    $Flags += "--remap-path-prefix=$RootDir=/vertice"
    $Flags += "--remap-path-prefix=$env:CARGO_HOME=/cargo"
    $env:CARGO_ENCODED_RUSTFLAGS = $Flags -join [char]31
    if ($Architecture -ne 'ARM64') {
        Invoke-VerticeCargo build --locked --release --target $TargetX64 -j $Jobs
    }
    if ($Architecture -ne 'x64') {
        Invoke-VerticeCargo build --locked --release --target $TargetArm -j $Jobs
    }
} finally {
    $env:CARGO_ENCODED_RUSTFLAGS = $Before
}
if ($Architecture -ne 'ARM64') {
    Copy-Item -LiteralPath "target\$TargetX64\release\vertice.exe" -Destination "$DistDir\Vertice-x64.exe"
}
if ($Architecture -ne 'x64') {
    Copy-Item -LiteralPath "target\$TargetArm\release\vertice.exe" -Destination "$DistDir\Vertice-ARM64.exe"
}
