# Verificación de sólo lectura desde la raíz de un árbol que ya se empaquetó.
. "$PSScriptRoot\Environment.ps1"
function Assert-VerticeFile([bool]$Condition,[string]$Label) {
    if (!$Condition) { throw "Fallo de integridad en $Label" }
    Write-Output "OK  $Label"
}
function Test-VerticeImage([string]$Name,[int]$Machine) {
    $Path = Join-Path $DistDir $Name
    $Info = (Get-Item -LiteralPath $Path).VersionInfo
    Assert-VerticeFile ($Info.ProductName -ceq 'Vértice' -and $Info.FileVersion -ceq '1.0.0') "$Name · recursos"
    if ($Machine -ne 0x014c) {
        $Bytes = [IO.File]::ReadAllBytes($Path)
        $LocalPath = $false
        foreach ($Encoded in @([Text.Encoding]::UTF8, [Text.Encoding]::Unicode)) {
            $Strings = $Encoded.GetString($Bytes).Replace('/','\')
            foreach ($Prefix in @($RootDir,$env:USERPROFILE)) {
                if ($Prefix -and $Strings.Contains(($Prefix + '\'),[StringComparison]::OrdinalIgnoreCase)) {
                    $LocalPath = $true
                }
            }
        }
        Assert-VerticeFile (!$LocalPath) "$Name · sin rutas locales de la cuenta de compilación"
    }
    $Reader = [System.IO.BinaryReader]::new([System.IO.File]::OpenRead($Path))
    try {
        if ($Reader.ReadUInt16() -ne 0x5a4d) {throw "$Name sin cabecera DOS"}
        $Reader.BaseStream.Position = 0x3c
        $Offset = $Reader.ReadUInt32()
        $Reader.BaseStream.Position = $Offset
        $Signature = $Reader.ReadUInt32()
        $Cpu = $Reader.ReadUInt16()
        $Reader.BaseStream.Position = $Offset + 24
        $Format = $Reader.ReadUInt16()
        $Reader.BaseStream.Position = $Offset + 24 + 68
        $Subsystem = $Reader.ReadUInt16()
        $Expected = if ($Machine -eq 0x014c) {0x010b} else {0x020b}
        Assert-VerticeFile ($Signature -eq 0x4550 -and $Cpu -eq $Machine -and $Format -eq $Expected -and $Subsystem -eq 2) "$Name · Windows GUI y arquitectura"
    } finally {
        $Reader.Dispose()
    }
}
function Test-VerticeArchive([string]$Name, [hashtable]$Contents) {
    $Zip = [IO.Compression.ZipFile]::OpenRead((Join-Path $DistDir $Name))
    $Found = @{}
    try {
        foreach ($Record in $Zip.Entries) {
            $Relative = $Record.FullName.Replace('\','/')
            if ($Relative.EndsWith('/')) {continue}
            if (!$Contents.ContainsKey($Relative) -or $Found.ContainsKey($Relative)) {
                throw "Contenido inesperado o duplicado en $Name · $Relative"
            }
            $Found[$Relative] = $true
            $Expected = $Contents[$Relative]
            $InputFile = $Record.Open()
            try {
                $Actual = (Get-FileHash -InputStream $InputFile -Algorithm SHA256).Hash
            } finally {
                $InputFile.Dispose()
            }
            if ($Actual -cne $Expected) {throw "$Name no coincide con el original de $Relative"}
        }
    } finally {
        $Zip.Dispose()
    }
    $Missing = @($Contents.Keys | Where-Object {!$Found.ContainsKey($_)})
    if ($Missing.Count) {throw "Faltan archivos en $Name · $($Missing -join ', ')"}
    Assert-VerticeFile ($Contents.Count -eq $Found.Count) "$Name · $($Found.Count) archivos cotejados"
}
$Expected = @('Guia.html','LICENCIAS.txt','Vertice-Setup.exe','Vertice-x64.exe','Vertice-ARM64.exe','Vertice-Portable-x64.zip','Vertice-Portable-ARM64.zip','Vertice-Source.zip')
$Seen = @{}
foreach ($Line in Get-Content -LiteralPath "$DistDir\SHA256SUMS.txt" -Encoding ascii) {
    if ($Line -cnotmatch '^([A-F0-9]{64})  ([A-Za-z0-9_.-]+)$') {throw 'Formato de SHA256SUMS incorrecto'}
    $Name = $Matches[2]
    $Digest = $Matches[1]
    if ($Name -cnotin $Expected -or $Seen.ContainsKey($Name)) {throw "Entrada inesperada $Name"}
    Assert-VerticeFile ((Get-FileHash -LiteralPath "$DistDir\$Name").Hash -ceq $Digest) "SHA-256 de $Name"
    $Seen[$Name] = $Digest
}
Assert-VerticeFile ($Seen.Count -eq $Expected.Count) 'Manifiesto completo'
Test-VerticeImage 'Vertice-x64.exe' 0x8664
Test-VerticeImage 'Vertice-ARM64.exe' 0xaa64
Test-VerticeImage 'Vertice-Setup.exe' 0x014c
$Guide = [IO.File]::ReadAllText("$DistDir\Guia.html")
$Images = [regex]::Matches($Guide,'src="data:image/png;base64,([a-zA-Z0-9+/=]+)"')
Assert-VerticeFile ($Images.Count -eq 2 -and $Guide -notmatch '(<script|src="(?!data:)|href="(?!#))') 'Guía autocontenida'
$Captures = @('Inicio.png','Disenador.png')
for ($i = 0; $i -lt $Captures.Count; $i++) {
    $ExpectedImage = [Convert]::ToBase64String([IO.File]::ReadAllBytes((Join-Path "$RootDir\docs" $Captures[$i])))
    Assert-VerticeFile ($Images[$i].Groups[1].Value -ceq $ExpectedImage) "Imagen $($Captures[$i])"
}
$Flag = [IO.MemoryStream]::new([Text.Encoding]::UTF8.GetBytes('Vertice'))
try { $FlagHash = (Get-FileHash -InputStream $Flag).Hash } finally { $Flag.Dispose() }
foreach ($Platform in @('x64','ARM64')) {
    Test-VerticeArchive "Vertice-Portable-$Platform.zip" @{
        'vertice.exe' = $Seen["Vertice-$Platform.exe"]
        'portable.flag' = $FlagHash
        'README.md' = (Get-FileHash -LiteralPath "$RootDir\README.md").Hash
        'Guia.html' = $Seen['Guia.html']
        'LICENCIAS.txt' = $Seen['LICENCIAS.txt']
    }
}
$Source = @{}
foreach ($Item in @('assets','src','scripts','installer','tests','docs','licenses','.cargo','Cargo.toml','Cargo.lock','build.rs','README.md','.gitignore')) {
    $Path = Join-Path $RootDir $Item
    $Entries = if ([IO.Directory]::Exists($Path)) {
        Get-ChildItem -LiteralPath $Path -File -Force -Recurse
    } else {
        Get-Item -LiteralPath $Path -Force
    }
    foreach ($File in $Entries) {
        $Relative = [IO.Path]::GetRelativePath($RootDir,$File.FullName).Replace('\','/')
        if ($Relative -match '\.(exe|pdb|dll|log|tmp)$') {throw "Archivo inesperado en el código fuente · $Relative"}
        $Source[$Relative] = (Get-FileHash -LiteralPath $File.FullName).Hash
    }
}
Test-VerticeArchive 'Vertice-Source.zip' $Source
