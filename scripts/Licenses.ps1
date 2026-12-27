. "$PSScriptRoot\Environment.ps1"
New-Item -ItemType Directory -Force -Path $DistDir | Out-Null
$Report = [Text.StringBuilder]::new()
function Add-VerticeNotice([string]$Title,[string]$Path){
    [void]$Report.AppendLine("`n--- $Title ---")
    [void]$Report.AppendLine([IO.File]::ReadAllText($Path))
}
$Packages = @{}
foreach($Platform in @($TargetX64,$TargetArm)){
    $Metadata = Invoke-VerticeCargo metadata --locked --format-version 1 --filter-platform $Platform | ConvertFrom-Json
    foreach ($Package in $Metadata.packages) {
        if ($Package.name -ne 'vertice') { $Packages[$Package.id] = $Package }
    }
}
[void]$Report.AppendLine('Vértice 1.0.0 · Avisos y licencias de terceros')
[void]$Report.AppendLine('Miras, marca e icono originales del proyecto. Escenas Alpino y Neón generadas con ImageGen para Vértice.')
[void]$Report.AppendLine('Segoe UI y Segoe MDL2 Assets se leen del sistema Windows. Las fuentes de respaldo de egui incluyen sus licencias.')
[void]$Report.AppendLine('Paquetes de Cargo para x64 y ARM64, incluidas dependencias de compilación')
$Notices = [ordered]@{}
foreach ($key in ($Packages.Keys | Sort-Object)) {
    $Package = $Packages[$key]
    $Dir = Split-Path -LiteralPath $Package.manifest_path
    $Name = "$($Package.name) $($Package.version)"
    [void]$Report.AppendLine("$Name | $($Package.license) | https://crates.io/crates/$($Package.name)/$($Package.version)")
    $Files = @(Get-ChildItem -LiteralPath $Dir -File | Where-Object Name -Match '^(LICENSE|LICENCE|NOTICE|COPYING|UNLICENSE)')
    if ($Files.Count -eq 0) {
        $Project = switch ($Package.name) {
            'profiling' {'profiling'}
            'accesskit' {'accesskit'}
            {$_ -in 'ecolor','egui','emath','epaint','epaint_default_fonts'} {'egui'}
            default {throw "Falta licencia de $Name"}
        }
        $Files = @(Get-ChildItem "$RootDir\licenses\$Project-*.txt")
    }
    if ($Package.name -eq 'epaint_default_fonts') {
        $Files += @(Get-ChildItem "$Dir\fonts\*.txt")
    }
    if ($Files.Count -eq 0) {throw "Falta el texto para $Name"}
    foreach ($File in $Files) {
        $Hash = (Get-FileHash -LiteralPath $File.FullName).Hash
        if (!$Notices.Contains($Hash)) {
            $Notices[$Hash] = @{File=$File.FullName; Names=@()}
        }
        $Notices[$Hash].Names += "$Name ($($File.Name))"
    }
}
foreach ($Entry in $Notices.Values) {
    Add-VerticeNotice ($Entry.Names -join ', ') $Entry.File
}
$Sysroot = & rustc --print sysroot
Add-VerticeNotice 'Rust · Apache-2.0' "$Sysroot\share\doc\rust\licenses\Apache-2.0.txt"
Add-VerticeNotice 'LLVM-MinGW' "$ToolsDir\llvm-mingw\LICENSE.TXT"
Add-VerticeNotice 'MinGW-w64' "$RootDir\licenses\mingw-w64-COPYING.txt"
Add-VerticeNotice 'Instalador NSIS 3.13' "$ToolsDir\nsis-3.13\COPYING"
[IO.File]::WriteAllText("$DistDir\LICENCIAS.txt",$Report.ToString(),[Text.UTF8Encoding]::new($true))
Write-Output "$($Packages.Count) paquetes y $($Notices.Count) textos distintos de licencia."
