# Ejecutar únicamente con el instalador recién generado en este workspace.
# Prueba en una carpeta única, con datos aislados y sin tocar instalaciones previas.
. "$PSScriptRoot\Environment.ps1"
$Setup = Join-Path $DistDir 'Vertice-Setup.exe'
$Id = [Guid]::NewGuid().ToString('N')
$Base = Join-Path $RootDir ".qa\installer-$Id"
$Folder = Join-Path $Base 'Prueba con espacios'
$UserFiles = Join-Path $Base 'Usuario'
$Exe = Join-Path $Folder 'vertice.exe'
$Uninstaller = Join-Path $Folder 'Uninstall.exe'
$Registry = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Vertice'
$Location = 'HKCU:\Software\Vertice'
$Menu = Join-Path ([Environment]::GetFolderPath('Programs')) 'Vértice'
$AppData = Join-Path $UserFiles 'Vertice\settings.json'
$Native = if ([Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString() -eq 'Arm64') {'ARM64'} else {'x64'}
function Assert-VerticeInstaller([bool]$Ok,[string]$What) {
    if (!$Ok) { throw "Error en la prueba del instalador. $What" }
    Write-Output "OK  $What"
}
function Invoke-VerticeSetup([string]$Path,[string]$Argument) {
    $program = Start-Process -FilePath $Path -ArgumentList $Argument -WindowStyle Hidden -PassThru
    if (!$program.WaitForExit(60000)) { throw 'El programa no terminó en 60 segundos' }
    return $program.ExitCode
}
if (!(Test-Path -LiteralPath $Setup -PathType Leaf)) { throw 'Falta el instalador. Ejecuta Package.ps1' }
foreach ($Entry in @($Registry,$Location,$Menu)) {
    if (Test-Path -LiteralPath $Entry) { throw "Ya hay una instalación o acceso directo en $Entry. Prueba en otra cuenta limpia." }
}
if (Get-Process -Name 'vertice','vertice-x64','vertice-ARM64' -ErrorAction SilentlyContinue) {
    throw 'Cierra Vértice antes de probar la instalación.'
}
New-Item -Path $Base,$UserFiles -ItemType Directory | Out-Null
$Foreign = (New-Item -Path (Join-Path $Base 'Otra carpeta') -ItemType Directory).FullName
[IO.File]::WriteAllText("$Foreign\README.md",'sin cambios')
$ExitCodeSetup = Invoke-VerticeSetup $Setup "/S /D=$Foreign"
Assert-VerticeInstaller ($ExitCodeSetup -ne 0 -and [IO.File]::ReadAllText("$Foreign\README.md") -eq 'sin cambios') 'Conserva directorios ajenos'
$Briefcase = (New-Item -Path (Join-Path $Base 'Portátil') -ItemType Directory).FullName
[IO.File]::WriteAllText("$Briefcase\portable.flag",'Vertice')
$ExitCodeSetup = Invoke-VerticeSetup $Setup "/S /D=$Briefcase"
Assert-VerticeInstaller ($ExitCodeSetup -ne 0 -and !(Test-Path "$Briefcase\vertice.exe")) 'Rechaza carpeta portátil'
New-Item -Path $Folder -ItemType Directory | Out-Null
$Installed = $false
$App = $null
try {
    $ExitCodeSetup = Invoke-VerticeSetup $Setup "/S /D=$Folder"
    $Installed = (Test-Path -LiteralPath $Uninstaller) -and ((Get-ItemPropertyValue -LiteralPath $Location -Name InstallLocation) -eq $Folder)
    Assert-VerticeInstaller ($ExitCodeSetup -eq 0 -and $Installed) 'Instalación por usuario en la carpeta de prueba'
    Assert-VerticeInstaller ((Get-FileHash -LiteralPath $Exe).Hash -eq (Get-FileHash -LiteralPath "$DistDir\Vertice-$Native.exe").Hash) "Selección de binario $Native y SHA-256"
    $Reg = Get-ItemProperty -LiteralPath $Registry
    Assert-VerticeInstaller ($Reg.DisplayName -eq 'Vértice' -and $Reg.InstallLocation -eq $Folder -and $Reg.UninstallString -eq ('"'+$Uninstaller+'"')) 'Registro de Aplicaciones de Windows'
    foreach ($File in @("$Menu\Vértice.lnk","$Menu\Desinstalar Vértice.lnk","$Folder\README.md","$Folder\LICENCIAS.txt","$Folder\Guia.html")) {
        Assert-VerticeInstaller (Test-Path -LiteralPath $File -PathType Leaf) (Split-Path $File -Leaf)
    }
    $ExitCodeSetup = Invoke-VerticeSetup $Setup "/S /D=$Folder"
    Assert-VerticeInstaller ($ExitCodeSetup -eq 0) 'Reinstalación sobre la misma versión'
    $OtherFolder = Join-Path $Base 'Segunda'
    $OtherExit = Invoke-VerticeSetup $Setup "/S /D=$OtherFolder"
    Assert-VerticeInstaller ($OtherExit -ne 0 -and !(Test-Path "$OtherFolder\vertice.exe") -and (Get-ItemPropertyValue -LiteralPath $Location -Name InstallLocation) -eq $Folder) 'Mantiene una sola instalación registrada'
    Assert-VerticeInstaller ((Get-FileHash "$Folder\Guia.html").Hash -eq (Get-FileHash "$DistDir\Guia.html").Hash) 'Guía autónoma sin cambios'
    $OriginalLocal = $env:LOCALAPPDATA
    try {
        $env:LOCALAPPDATA = $UserFiles
        $App = Start-Process -FilePath $Exe -ArgumentList '--tray','--metrics' -WindowStyle Hidden -PassThru
    } finally {
        $env:LOCALAPPDATA = $OriginalLocal
    }
    $End = [datetime]::UtcNow.AddSeconds(30)
    while (!(Test-Path -LiteralPath $AppData) -and !$App.HasExited -and [datetime]::UtcNow -lt $End) { Start-Sleep -Milliseconds 180 }
    Assert-VerticeInstaller (!$App.HasExited -and (Test-Path -LiteralPath $AppData) -and (Get-Content $AppData -Raw | ConvertFrom-Json).library.Count -eq 36) 'Arranque y generación de datos aislados'
    $ExitCodeSetup = Invoke-VerticeSetup $Setup "/S /D=$Folder"
    Assert-VerticeInstaller ($ExitCodeSetup -ne 0 -and !$App.HasExited) 'Rechaza reemplazar el ejecutable en uso'
} finally {
    if ($App -and !$App.HasExited -and $App.Path -eq $Exe) {
        $Result = Invoke-VerticeSetup $Exe '--quit'
        Assert-VerticeInstaller ($Result -eq 0 -and $App.WaitForExit(12000) -and $App.ExitCode -eq 0) 'Cierre limpio de la aplicación instalada'
    }
    if ($Installed -and (Test-Path -LiteralPath $Uninstaller) -and (Get-ItemPropertyValue -LiteralPath $Location -Name InstallLocation) -eq $Folder) {
        $Result = Invoke-VerticeSetup $Uninstaller '/S'
        $End = [datetime]::UtcNow.AddSeconds(35)
        while (((Test-Path -LiteralPath $Folder) -or (Test-Path -LiteralPath $Registry)) -and [datetime]::UtcNow -lt $End) { Start-Sleep -Milliseconds 200 }
        Assert-VerticeInstaller ($Result -eq 0 -and !(Test-Path -LiteralPath $Folder)) 'Desinstalación del programa'
        Assert-VerticeInstaller (!(Test-Path -LiteralPath $Menu) -and !(Test-Path -LiteralPath $Registry) -and !(Test-Path -LiteralPath $Location)) 'Eliminación de entradas y accesos directos de la prueba'
        Assert-VerticeInstaller (Test-Path -LiteralPath $AppData) 'Conservación de la biblioteca de prueba'
    }
}
Write-Output "Diagnóstico local en $Base"
