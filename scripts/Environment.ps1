$ErrorActionPreference = 'Stop'
$RootDir = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
Set-Location -LiteralPath $RootDir
$ToolsDir = Join-Path $RootDir '.dev'
$env:RUSTUP_HOME = Join-Path $ToolsDir 'rustup'
$env:CARGO_HOME = Join-Path $ToolsDir 'cargo'
$env:VERTICE_LLVM = Join-Path $ToolsDir 'llvm-mingw\bin'
$env:Path = "$env:CARGO_HOME\bin;$env:Path"
$env:CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER = Join-Path $env:VERTICE_LLVM 'x86_64-w64-mingw32-clang.exe'
$env:CARGO_TARGET_AARCH64_PC_WINDOWS_GNULLVM_LINKER = Join-Path $env:VERTICE_LLVM 'aarch64-w64-mingw32-clang.exe'
$TargetX64 = 'x86_64-pc-windows-gnullvm'
$TargetArm = 'aarch64-pc-windows-gnullvm'
$Compiler = Join-Path $ToolsDir 'nsis-3.13\makensis.exe'
$DistDir = Join-Path $RootDir 'dist'

function Invoke-VerticeCargo {
    & cargo @args
    if ($LASTEXITCODE -ne 0) { throw "Cargo ($LASTEXITCODE) $args" }
}
