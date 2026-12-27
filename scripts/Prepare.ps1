# Herramientas aisladas. Ejecutar en PowerShell 7 de Windows x64.
. "$PSScriptRoot\Environment.ps1"
New-Item -ItemType Directory -Force -Path $ToolsDir | Out-Null
function Get-CheckedFile([string]$Url, [string]$Destination, [string]$Digest) {
    if (!(Test-Path -LiteralPath $Destination) -or (Get-FileHash -LiteralPath $Destination).Hash -ne $Digest) {
        & curl.exe -fsSL --retry 3 -o $Destination $Url
        if ($LASTEXITCODE -ne 0) { throw "Descarga fallida de $Url" }
    }
    if ((Get-FileHash -LiteralPath $Destination).Hash -ne $Digest) { throw "SHA-256 incorrecto en $Destination" }
}
$Rustup = Join-Path $ToolsDir 'rustup-init.exe'
if (!(Test-Path -LiteralPath "$env:CARGO_HOME\bin\rustup.exe")) {
    Get-CheckedFile 'https://static.rust-lang.org/rustup/archive/1.29.4/x86_64-pc-windows-gnu/rustup-init.exe' $Rustup '3363F8D4543CB7FC4FCCD01ACFD3CAB48D17D6C2243E4FD8E8CC82DB71AD5DEF'
    & $Rustup -y --no-modify-path --default-host x86_64-pc-windows-gnu --default-toolchain 1.100.1 --profile minimal --component rustfmt,clippy
    if ($LASTEXITCODE -ne 0) { throw 'Error de rustup' }
}
if ((& rustc --version) -notmatch '^rustc 1\.100\.1 ') {
    & rustup toolchain install 1.100.1 --profile minimal --component rustfmt,clippy
    if ($LASTEXITCODE -ne 0) { throw 'Error instalando Rust' }
    & rustup default 1.100.1
    if ($LASTEXITCODE -ne 0) { throw 'Error configurando Rust' }
}
& rustup target add $TargetX64 $TargetArm
if ($LASTEXITCODE -ne 0) { throw 'Error instalando plataformas' }
if (!(Test-Path -LiteralPath $env:CARGO_TARGET_AARCH64_PC_WINDOWS_GNULLVM_LINKER)) {
    $Archive = Join-Path $ToolsDir 'llvm.zip'
    Get-CheckedFile 'https://github.com/mstorsjo/llvm-mingw/releases/download/20261215/llvm-mingw-20261215-ucrt-x86_64.zip' $Archive '3A8A99A53BA23F48E8F9C41214E3170A97AEB1B0B7D9DD2EB4E2C514669A2797'
    New-Item -ItemType Directory -Force -Path "$ToolsDir\llvm-mingw" | Out-Null
    & tar.exe -xf $Archive -C "$ToolsDir\llvm-mingw" --strip-components=1
    if ($LASTEXITCODE -ne 0) { throw 'Error extrayendo LLVM-MinGW' }
}
if (!(Test-Path -LiteralPath $Compiler)) {
    $Archive = Join-Path $ToolsDir 'nsis.zip'
    Get-CheckedFile 'https://github.com/tauri-apps/binary-releases/releases/download/nsis-3.13/nsis-3.13.zip' $Archive 'BA63DFFC4410EE89193E1CB5A41989991BD77C61068DA17E3156D136B7B0B3D8'
    & tar.exe -xf $Archive -C $ToolsDir
    if ($LASTEXITCODE -ne 0) { throw 'Error extrayendo NSIS' }
}
Invoke-VerticeCargo fetch --locked --target $TargetX64 --target $TargetArm
& rustc --version
& $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER --version
& $Compiler /VERSION
