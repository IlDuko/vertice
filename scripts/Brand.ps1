# Sólo hace falta si se cambia la geometría de la marca.
. "$PSScriptRoot\Environment.ps1"
$Generator = Join-Path $ToolsDir 'icon-maker.exe'
& rustc --edition 2024 --target $TargetX64 -C "linker=$env:CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER" -O scripts\icon.rs -o $Generator
if ($LASTEXITCODE -ne 0) { throw 'No se pudo compilar el generador de recursos' }
& $Generator
if ($LASTEXITCODE -ne 0) { throw 'No se pudieron generar los mapas de bits y el icono' }
