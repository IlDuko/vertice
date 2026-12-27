param([switch]$FromExe)
# Todas las modificaciones, incluidos el cierre inesperado y los archivos
# dañados, afectan sólo a una copia nueva dentro de .qa.
. "$PSScriptRoot\Environment.ps1"
$Native = if ([Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString() -eq 'Arm64') {'ARM64'} else {'x64'}
$Base = Join-Path $RootDir ('.qa\portable-' + [Guid]::NewGuid().ToString('N'))
$Exe = Join-Path $Base 'vertice.exe'
$Data = Join-Path $Base 'Datos'
$Settings = Join-Path $Data 'settings.json'
$Backup = Join-Path $Data 'settings.prev.json'
$Log = Join-Path $Data 'vertice.log'
$Release = Join-Path $DistDir "Vertice-$Native.exe"
$Central = Join-Path $env:LOCALAPPDATA 'Vertice\settings.json'
$OriginalHash = if (Test-Path $Central) { (Get-FileHash -LiteralPath $Central).Hash }
function Assert-VerticePortable([bool]$Ok,[string]$What) {
    if (!$Ok) { throw "Fallo de la versión portátil. $What" }
    Write-Output "OK  $What"
}
function Wait-VerticeState([scriptblock]$Check,[string]$What) {
    $End = [datetime]::UtcNow.AddSeconds(35)
    while (!(& $Check)) {
        if ($App.HasExited -or [datetime]::UtcNow -ge $End) { throw "Tiempo agotado. $What" }
        Start-Sleep -Milliseconds 150
    }
    Write-Output "OK  $What"
}
function Invoke-VerticePortable([string]$Mode) {
    if ($App.HasExited -or $App.Path -ne $Exe) { throw 'Se perdió el proceso de prueba' }
    $Other = Start-Process -FilePath $Exe -ArgumentList $Mode -WindowStyle Hidden -PassThru
    if (!$Other.WaitForExit(12000) -or $Other.ExitCode -ne 0) { throw "Falló la segunda instancia con $Mode" }
}
function Close-VerticePortable {
    Invoke-VerticePortable '--quit'
    if (!$App.WaitForExit(15000) -or $App.ExitCode -ne 0) { throw 'La instancia original no terminó correctamente' }
}
if (Get-Process -Name 'vertice','vertice-x64','vertice-ARM64' -ErrorAction SilentlyContinue) {
    throw 'Cierra Vértice antes de probar la edición portátil.'
}
New-Item -Path $Base -ItemType Directory | Out-Null
if ($FromExe) {
    Copy-Item -LiteralPath $Release -Destination $Exe
    [IO.File]::WriteAllText("$Base\portable.flag",'Vertice')
} else {
    Expand-Archive -LiteralPath "$DistDir\Vertice-Portable-$Native.zip" -DestinationPath $Base
}
Assert-VerticePortable ((Test-Path "$Base\portable.flag") -and (Get-FileHash $Exe).Hash -eq (Get-FileHash $Release).Hash) "Binario y modo portátil $Native"
$App = $null
try {
    $App = Start-Process -FilePath $Exe -ArgumentList '--tray','--metrics' -WindowStyle Hidden -PassThru
    Wait-VerticeState {Test-Path -LiteralPath $Settings} 'Primer inicio y carpeta Datos'
    $Content = Get-Content $Settings -Raw | ConvertFrom-Json
    Assert-VerticePortable ($Content.library.Count -eq 36 -and !$Content.prefs.active -and !$Content.prefs.auto) 'Valores iniciales'
    Close-VerticePortable
    $Content.profiles[0].name = 'Órbita de prueba'
    $Content.profiles[0].x = -640
    $Content.profiles[0].y = -300
    $Content.profiles[0].scale = 1.25
    $Content.profiles[0].design = 2
    $Content.prefs.active = $true
    [IO.File]::WriteAllText($Settings,($Content | ConvertTo-Json -Depth 40 -Compress))
    Copy-Item -LiteralPath $Settings -Destination $Backup -Force
    $Hash = (Get-FileHash -LiteralPath $Settings).Hash
    $App = Start-Process -FilePath $Exe -ArgumentList '--metrics','--tray' -WindowStyle Hidden -PassThru
    Wait-VerticeState { (Test-Path $Log) -and (Select-String -Path $Log -Quiet -Pattern 'first_overlay_ms=\d+ shown=true') } 'Mira visible con el editor minimizado'
    Invoke-VerticePortable '--no-focus'
    Wait-VerticeState {Select-String -Path $Log -Quiet -Pattern 'first_present_ms='} 'La segunda ejecución abre la ventana de la instancia única'
    Invoke-VerticePortable '--tray'
    Assert-VerticePortable (!$App.HasExited -and @(Get-Process -Name 'vertice' | Where-Object Path -EQ $Exe).Count -eq 1) 'Una sola instancia'
    if ($App.Path -ne (Resolve-Path -LiteralPath $Exe).Path -or $App.Id -eq $PID) {throw 'Ruta inesperada para la simulación de cierre'}
    Stop-Process -Id $App.Id
    if (!$App.WaitForExit(12000)) { throw 'No se completó la simulación de cierre' }
    $App = Start-Process -FilePath $Exe -ArgumentList '--no-focus','--metrics','--software' -PassThru
    Wait-VerticeState { (Select-String -Path $Log -Quiet -Pattern 'renderer=WARP') -and @(Select-String -Path $Log -Pattern 'first_overlay_ms=\d+ shown=true').Count -eq 2 } 'Recuperación tras terminación abrupta y arranque con WARP'
    Close-VerticePortable
    Assert-VerticePortable ((Get-FileHash $Settings).Hash -eq $Hash) 'Preferencias sin alteraciones después de reiniciar'
    [IO.File]::WriteAllText($Settings,'{"version":1,"library":[')
    $App = Start-Process -FilePath $Exe -ArgumentList '--tray','--metrics' -WindowStyle Hidden -PassThru
    Wait-VerticeState { @(Get-ChildItem -LiteralPath $Data -Filter 'damaged-*.json').Count -gt 0 -and (Get-Item $Settings).Length -gt 1024 } 'Apartado del archivo dañado y reparación del JSON principal'
    Close-VerticePortable
    $Recovered = Get-Content $Settings -Raw | ConvertFrom-Json
    Assert-VerticePortable (!$Recovered.prefs.active -and $Recovered.profiles[0].name -eq 'Órbita de prueba' -and $Recovered.profiles[0].scale -eq 1.25 -and $Recovered.profiles[0].design -eq 2 -and $Recovered.profiles[0].x -eq -640 -and (Get-FileHash $Backup).Hash -eq $Hash) 'Recuperación del perfil original con la mira oculta y la copia intacta'
    $FinalHash = if (Test-Path $Central) { (Get-FileHash -LiteralPath $Central).Hash }
    Assert-VerticePortable ($OriginalHash -eq $FinalHash) 'Datos de la edición instalada sin cambios'
} finally {
    if ($App -and !$App.HasExited -and $App.Path -eq $Exe) { Close-VerticePortable }
}
Get-Content -LiteralPath $Log
Write-Output "Diagnóstico local en $Base"
