. "$PSScriptRoot\Environment.ps1"
New-Item -ItemType Directory -Force -Path $DistDir | Out-Null
& "$PSScriptRoot\Licenses.ps1"
$Guide = [IO.File]::ReadAllText("$RootDir\docs\Guia.html")
foreach ($Picture in @('Inicio.png','Disenador.png')) {
    $Image = [Convert]::ToBase64String([IO.File]::ReadAllBytes("$RootDir\docs\$Picture"))
    $Guide = $Guide.Replace(('src="' + $Picture + '"'), ('src="data:image/png;base64,' + $Image + '"'))
}
[IO.File]::WriteAllText("$DistDir\Guia.html",$Guide)
$Include = @('README.md','dist\LICENCIAS.txt','dist\Guia.html')
$Outputs = [Collections.Generic.List[string]]::new()
$Outputs.Add('Guia.html')
$Outputs.Add('LICENCIAS.txt')
foreach ($Platform in @('x64','ARM64')) {
    $Binary = "Vertice-$Platform.exe"
    if (!(Test-Path -LiteralPath "$DistDir\$Binary")) { throw "Compila previamente $Binary" }
    $Outputs.Add($Binary)
    $Folder = Join-Path $ToolsDir "portable-$Platform"
    New-Item -ItemType Directory -Force -Path $Folder | Out-Null
    Copy-Item -LiteralPath "$DistDir\$Binary" -Destination "$Folder\vertice.exe"
    Copy-Item -LiteralPath $Include -Destination $Folder
    [IO.File]::WriteAllText("$Folder\portable.flag",'Vertice')
    $Zip = "Vertice-Portable-$Platform.zip"
    $Files = @('vertice.exe','portable.flag','README.md','LICENCIAS.txt','Guia.html') | ForEach-Object {Join-Path $Folder $_}
    Compress-Archive -LiteralPath $Files -DestinationPath "$DistDir\$Zip" -Force
    $Outputs.Add($Zip)
}
& $Compiler /INPUTCHARSET UTF8 /V2 "$RootDir\installer\vertice.nsi"
if ($LASTEXITCODE -ne 0) {throw 'Error al generar el instalador'}
$Outputs.Add('Vertice-Setup.exe')
$SourceFiles = @('assets','src','scripts','installer','tests','docs','licenses','.cargo','Cargo.toml','Cargo.lock','build.rs','README.md','.gitignore')
$SourceZip = 'Vertice-Source.zip'
Compress-Archive -LiteralPath $SourceFiles -DestinationPath "$DistDir\$SourceZip" -Force
$Outputs.Add($SourceZip)
$Hashes = foreach ($File in $Outputs) {
    $Hash = (Get-FileHash -LiteralPath "$DistDir\$File" -Algorithm SHA256).Hash
    "$Hash  $File"
}
Set-Content -LiteralPath "$DistDir\SHA256SUMS.txt" -Value $Hashes -Encoding ascii
$Hashes
