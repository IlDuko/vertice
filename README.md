> **Descargas y código completo**
>
> [Instalador de Windows y versiones portátiles](https://github.com/IlDuko/vertice/releases/tag/v1.0.0) · [Descargar proyecto fuente completo](https://github.com/IlDuko/vertice/releases/download/v1.0.0/Vertice-Source.zip)
>
> El árbol de archivos de este repositorio está incompleto. Para compilar y consultar los documentos vinculados, descarga y extrae `Vertice-Source.zip`.

# Vértice 1.0.0

Editor de miras y superposición visual para Windows. Funciona sin conexión, con una biblioteca inicial de 36 diseños y guardado automático. Elige una mira, actívala y minimiza el editor. La mira aparece sobre las ventanas compatibles y deja pasar el ratón.

## Primer uso

1. En un PC con Windows de 64 bits, abre `Vertice-Setup.exe`. El instalador selecciona automáticamente la arquitectura del equipo. Puedes conservar la ruta predeterminada, `%LOCALAPPDATA%\Programs\Vertice`. La instalación es para tu cuenta. Después busca **Vértice** en Inicio. La opción **Ver guía de uso** abre `Guia.html`, que también está en la carpeta de instalación o en el ZIP portátil.
2. Elige una tarjeta de **Inicio** o **Biblioteca**. Si quieres conservar intacto el diseño de partida, usa **Duplicar** antes de editar.
3. En **Diseñador**, selecciona una capa. Arrástrala en la vista previa o ajusta sus propiedades en el panel derecho. Usa la rueda sobre el panel para acceder a los controles inferiores.
4. En **Overlay**, elige la pantalla o marca **Centrar en la ventana activa**. Pulsa **Calibrar en pantalla** para comprobar la posición con un anillo extra. Termina con Esc.
5. Pulsa **Activar mira** o **Ctrl + Mayús + F6**. Minimiza el editor. Para volver, pulsa el icono de Vértice en la bandeja, que puede estar dentro de los iconos ocultos de Windows. Un clic derecho ofrece los perfiles, la activación, la parada de emergencia y la salida.

**Ctrl + Mayús + F11** apaga la mira, termina la calibración y desactiva el cambio automático de perfil. La X de la ventana y Alt + F4 cierran la aplicación. El inicio con Windows y la selección automática están desactivados inicialmente.

## Requisitos y alternativas de distribución

- El objetivo es Windows 10 y 11 de 64 bits con las bibliotecas del sistema y Direct3D 11. Se ha ejecutado en Windows 11 x64. La compilación nativa ARM64 está pendiente de ejecución en un dispositivo ARM64. No hay edición para Windows de 32 bits.
- El ejecutable independiente `Vertice-x64.exe` o `Vertice-ARM64.exe` funciona directamente. Guarda los datos en `%LOCALAPPDATA%\Vertice`, igual que la instalación.
- Para usar la versión portátil, extrae **todo** `Vertice-Portable-x64.zip` o `Vertice-Portable-ARM64.zip` en una carpeta donde puedas escribir. Conserva `portable.flag` al lado de `vertice.exe`. Así se guarda todo en la subcarpeta `Datos`. Cierra la aplicación antes de moverla. Para actualizar, conserva `Datos` y sustituye únicamente los archivos de distribución.
- Las ediciones comparten una sola instancia por sesión. Cierra la anterior antes de cambiar de edición. Al ejecutar la aplicación de nuevo se recupera la ventana que ya está abierta.
- El instalador y los binarios de esta entrega carecen de firma Authenticode. Verifica el origen y la suma SHA-256 antes de ejecutar una copia recibida de terceros. Si Windows la bloquea, comprueba su procedencia con el responsable del equipo.
- Para desinstalar, cierra Vértice y usa **Configuración de Windows → Aplicaciones → Vértice → Desinstalar** o el acceso directo del menú Inicio. Los diseños del usuario se conservan. Al actualizar, usa la carpeta de instalación actual. Para cambiarla, desinstala antes la versión anterior.

## Controles predeterminados

| Combinación | Acción |
| --- | --- |
| Ctrl + Mayús + F6 | Activar u ocultar la mira |
| Ctrl + Mayús + F7 | Ocultar |
| Ctrl + Mayús + F8 | Siguiente perfil |
| Ctrl + Mayús + F9 | Volver a X = 0 e Y = 0 en el perfil actual |
| Ctrl + Mayús + F10 | Asignar la mira siguiente al perfil actual |
| Ctrl + Mayús + F11 | Emergencia |
| Ctrl + 1 a Ctrl + 6 | Inicio, Diseñador, Biblioteca, Perfiles, Overlay y Ajustes |
| Ctrl + Z / Ctrl + Y | Deshacer o rehacer en Diseñador |
| F1 / Esc | Guía rápida / salir de la vista ampliada o de la calibración |
| Tab / Mayús + Tab | Avanzar o retroceder entre controles |

Los seis primeros son globales mientras Vértice está abierto. En **Ajustes → Atajos**, cambia la tecla y los modificadores y pulsa **Aplicar atajos**. Las letras y los números requieren Ctrl o Alt. Revisa las combinaciones que Windows indique como ocupadas. Si un juego ya usa una combinación, cambia la de Vértice.

## Diseñar y compartir

- **Inicio** permite mover la vista previa para comparar el contraste sobre diferentes partes del fondo. Un doble clic la centra. El zoom sólo afecta a la previsualización. Pulsa el número del zoom para volver a 1×.
- **Diseñador → Capa** controla los brazos de la cruz, color HEX o RGB, opacidad, tamaño, posición y giro. Desmarca **Brazos simétricos** para editar cada brazo. En ventanas muy estrechas, los interruptores de cuadrícula y guías están al final del panel **Capa**. Para importar o exportar en ese tamaño de ventana, abre la pestaña **Diseño**. El botón del ojo cambia la visibilidad. Las flechas alteran el orden y el botón con dos hojas duplica la capa. El límite por diseño es de 32 capas. En la vista del diseñador, el doble clic centra la capa seleccionada.
- **Efectos** ajusta escala, rotación, opacidad, suavizado, alineación, contorno, sombra, resplandor y animación. Las imágenes importadas conservan su alfa y admiten tinte. Los trazos, sombra y resplandor se aplican a las formas vectoriales. **Reducir movimiento** pausa las animaciones.
- **Diseño** permite cambiar nombre, categoría, etiquetas y favorito. Los cambios en una mira se reflejan en todos los perfiles que la comparten. El historial de 64 pasos corresponde al diseño actual y se reinicia al cambiar de diseño. El botón de restablecimiento recupera las capas iniciales de una mira de fábrica o una cruz básica en un diseño propio.
- **Biblioteca** filtra por nombre, etiquetas, categoría y favoritos. Un clic asigna la mira al perfil y un doble clic la abre en el editor. Hay seis estilos iniciales, además de la categoría personalizada.
- **Importar** admite diseños JSON v1, códigos de portapapeles `VTX1-` e imágenes PNG, WebP y SVG de formas simples. Las imágenes se convierten a PNG integrado, con un máximo de 512 px en el lado mayor. El original puede moverse después. Se rechazan archivos dañados, recursos externos, SVG con scripts o referencias, imágenes vacías y tamaños excesivos.
- **Exportar** crea un diseño JSON, un PNG transparente, un SVG si todas las capas visibles son vectoriales, o un código para copiar. La imagen se exporta en reposo y con la escala del diseño. El perfil y el zoom de la vista previa se mantienen separados. Usa JSON si el código supera 4 MiB de datos de diseño.
- **Perfiles** guarda mira, pantalla, desplazamiento X/Y y escala. Las flechas mueven un píxel y los números aceptan escritura directa. El nombre del ejecutable, por ejemplo `juego.exe`, es opcional. Al activar el cambio automático se toma el primer perfil coincidente con el ejecutable de la ventana activa. Si no hay coincidencia, sigue seleccionado el perfil anterior. Los botones de importación y exportación de esta sección transfieren un perfil **con su diseño y sus recursos**.

## Compatibilidad y rendimiento

Usa la aplicación sólo donde las reglas del juego permitan superposiciones visuales. Prueba primero en el escritorio, después en modo ventana o pantalla completa sin bordes. Si no aparece en el juego, comprueba la pantalla elegida, la posición, la visibilidad condicional y las reglas aplicables. Si el juego bloquea superposiciones, desactiva Vértice y usa las opciones autorizadas del propio juego. No hay integración con Xbox Game Bar ni compatibilidad garantizada con pantalla completa exclusiva.

**Overlay** muestra las coordenadas, monitores, DPI, frecuencia y renderer. La condición de visibilidad puede consultar el botón derecho del ratón o el gatillo izquierdo del primer mando XInput. El modo de ahorro reduce la frecuencia de animaciones y comprobaciones opcionales. Para el consumo más bajo, elige una mira fija, visibilidad permanente y minimiza el editor. Una mira vacía requiere activar una capa visible y aumentar su opacidad.

## Datos, recuperación y actualizaciones

**Ajustes → Datos y versión** abre la carpeta de datos. Allí se encuentran `settings.json`, la última copia `settings.prev.json` y, si hay errores o se activan las métricas, `vertice.log`. El guardado ocurre tras unos 350 ms sin cambios y se completa al salir de forma normal. Una interrupción puede perder la última modificación todavía pendiente. Si el archivo principal es inválido se intenta recuperar la copia, se aparta el archivo dañado y se inicia con la mira oculta.

**Guardar copia** exporta la biblioteca, perfiles, recursos y preferencias. **Restaurar copia** solicita confirmación y guarda un archivo `before-restore-*.json` antes del cambio. **Valores de fábrica** guarda `before-reset-*.json` y desactiva el inicio con Windows si estaba habilitado. Conviene guardar una copia adicional fuera de la carpeta de la aplicación.

Para comprobar una actualización local, introduce en **Datos y versión** el SHA-256 de 64 caracteres obtenido por un canal de confianza y elige un instalador con **Verificar instalador**. La coincidencia acredita integridad respecto a ese valor. La autenticidad depende del origen de la suma. Cierra Vértice y ejecuta manualmente el instalador verificado. La aplicación no llama a servidores de actualizaciones.

## Diagnóstico desde PowerShell

Ejecuta los ejemplos desde la carpeta del programa y adapta el nombre si usas el binario independiente.

```powershell
.\vertice.exe --metrics
.\vertice.exe --tray
.\vertice.exe --quit
.\vertice.exe --software --metrics
```

`--metrics` registra los tiempos hasta el primer dibujo del editor y de la mira, y el número de rasterizaciones de la superposición al salir. `--tray` inicia en la bandeja o minimiza la instancia abierta. `--quit` pide un cierre normal. `--software` fuerza WARP al arrancar. `--no-focus` muestra el editor detrás de las demás ventanas. Para cambiar el renderer o las métricas, sal primero de la aplicación.

## Compilar, probar y empaquetar

Para desarrollo, abre **PowerShell 7 en Windows x64** en la raíz del código fuente. La preparación inicial descarga las herramientas y dependencias en `.dev`. Los ejecutables distribuidos ya contienen lo necesario para el uso normal.

```powershell
.\scripts\Prepare.ps1
.\scripts\Build.ps1 -Jobs 2
.\scripts\Test.ps1 -Desktop -Views
.\scripts\Package.ps1
```

`Build.ps1` compila Debug y Release x64 y Release ARM64. Admite `-Architecture x64` o `-Architecture ARM64` para recompilar una plataforma. Para crear el instalador se necesitan los dos binarios. `Test.ps1` sin opciones ejecuta formato, Clippy con advertencias tratadas como errores y las pruebas ordinarias. `-Desktop` necesita una sesión gráfica desbloqueada y muestra brevemente una ventana de prueba. `-Views` genera capturas del búfer propio en `.qa\views`. `-Click` añade una prueba interactiva que espera un clic en el punto rojo de la ventana de prueba durante un máximo de 60 segundos.

El directorio `dist` contiene binarios, instalador, archivos portátiles, código fuente comprimido, guía ilustrada sin conexión, licencias y `SHA256SUMS.txt`. Para comprobar su contenido desde el código fuente, usa los scripts siguientes.

```powershell
.\scripts\Test-Packages.ps1
.\scripts\Test-Installer.ps1
.\scripts\Test-Portable.ps1
.\scripts\Test-Performance.ps1 -Seconds 30
```

`Test-Packages.ps1` lee las cabeceras PE, coteja los ZIP y verifica el manifiesto SHA-256. Las pruebas de ejecución se realizan por separado con Vértice cerrado. La del instalador necesita una cuenta sin instalación previa porque crea y después retira una instalación temporal por usuario. La portátil simula un cierre abrupto y daños en una copia de prueba dentro de `.qa`. Para repetir la medición mediante WARP, usa `Test-Performance.ps1 -Software`.

En el caso de un proceso ya abierto, `scripts\Measure.ps1 -ProcessId 1234 -Seconds 30` mide el proceso indicado. `scripts\Brand.ps1` regenera los recursos de la marca si se modifica `scripts\icon.rs`.

El código fuente incluye [la guía ilustrada](docs/Guia.html), [arquitectura y formatos](docs/ARQUITECTURA.md), [pruebas y limitaciones](docs/PRUEBAS.md) y [procedencia de los recursos](docs/RECURSOS.md). Los avisos de dependencias se distribuyen en `LICENCIAS.txt`.
