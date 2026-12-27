param([ValidateRange(5,300)][int]$Seconds=30,[switch]$Software,[int]$OffsetX=0,[int]$OffsetY=0)
. "$PSScriptRoot\Environment.ps1"
$Native = if ([Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString() -eq 'Arm64') {'ARM64'} else {'x64'}
if (Get-Process -Name 'vertice','vertice-x64','vertice-ARM64' -ErrorAction SilentlyContinue) {
    throw 'Cierra la instancia de Vértice antes de medir.'
}
$Base = Join-Path $RootDir ('.qa\performance-' + [Guid]::NewGuid().ToString('N'))
New-Item -Path $Base -ItemType Directory | Out-Null
$Exe = Join-Path $Base 'vertice.exe'
$Settings = Join-Path $Base 'Datos\settings.json'
$Log = Join-Path $Base 'Datos\vertice.log'
Copy-Item -LiteralPath "$DistDir\Vertice-$Native.exe" -Destination $Exe
[IO.File]::WriteAllText("$Base\portable.flag",'Vertice')
function Invoke-VerticeMeasurementCommand([string]$Option) {
    if ($App.HasExited -or $App.Path -ne $Exe) { throw 'Proceso de prueba no disponible' }
    $Second = Start-Process -FilePath $Exe -ArgumentList $Option -WindowStyle Hidden -PassThru
    if (!$Second.WaitForExit(15000) -or $Second.ExitCode -ne 0) { throw "Error al ejecutar $Option" }
    if ($Option -eq '--quit' -and (!$App.WaitForExit(15000) -or $App.ExitCode -ne 0)) { throw 'Error de cierre' }
}
function Wait-VerticeMeasurement([scriptblock]$Ready) {
    $end = [datetime]::UtcNow.AddSeconds(40)
    while (!(& $Ready)) {
        if ($App.HasExited -or [datetime]::UtcNow -ge $end) { throw 'No arrancó el proceso de prueba en 40 s' }
        Start-Sleep -Milliseconds 100
    }
}
Write-Output "Carpeta de resultados $Base"
$App = $null
try {
    $App = Start-Process -FilePath $Exe -ArgumentList '--tray' -WindowStyle Hidden -PassThru
    Wait-VerticeMeasurement { Test-Path -LiteralPath $Settings }
    Invoke-VerticeMeasurementCommand '--quit'
    $Config = Get-Content $Settings -Raw | ConvertFrom-Json
    $Config.prefs.active = $true
    $Config.profiles[0].x = $OffsetX
    $Config.profiles[0].y = $OffsetY
    [IO.File]::WriteAllText($Settings, ($Config | ConvertTo-Json -Depth 40 -Compress))
    $Arguments = @('--no-focus','--metrics')
    if ($Software) { $Arguments += '--software' }
    $App = Start-Process -FilePath $Exe -ArgumentList $Arguments -PassThru
    Wait-VerticeMeasurement { (Test-Path -LiteralPath $Log) -and (Select-String -Path $Log -Pattern 'first_overlay_ms=\d+ shown=true' -Quiet) }
    Start-Sleep -Milliseconds 2200
    Write-Output "Midiendo editor abierto con la mira activa durante $Seconds segundos"
    $Open = & "$PSScriptRoot\Measure.ps1" -ProcessId $App.Id -Seconds $Seconds
    Invoke-VerticeMeasurementCommand '--tray'
    Start-Sleep -Milliseconds 2200
    Write-Output "Midiendo editor minimizado y mira activa durante $Seconds segundos"
    $Tray = & "$PSScriptRoot\Measure.ps1" -ProcessId $App.Id -Seconds $Seconds
    Invoke-VerticeMeasurementCommand '--quit'
    $Result = [PSCustomObject]@{
        ReleaseSHA256=(Get-FileHash -LiteralPath $Exe).Hash
        OS=[Environment]::OSVersion.Version.ToString()
        Architecture=$Native
        OffsetX=$OffsetX
        OffsetY=$OffsetY
        Open=$Open
        Tray=$Tray
        Events=@(Get-Content -LiteralPath $Log | ForEach-Object {$_ -replace '^\d+\s+',''})
    }
    $Result | ConvertTo-Json -Depth 6 | Tee-Object -FilePath "$Base\resultados.json"
} finally {
    if ($App -and !$App.HasExited -and $App.Path -eq $Exe) {Invoke-VerticeMeasurementCommand '--quit'}
}
