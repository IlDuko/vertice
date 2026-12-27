# Arquitectura de Vértice 1.0.0

Vértice es una aplicación Rust 2024 con una biblioteca, un ejecutable gráfico y pruebas de integración en el mismo workspace de Cargo. Mantiene una sola instancia por sesión de Windows. El editor y la mira son ventanas independientes dentro del mismo proceso. La mira se puede mantener activa aunque el editor haya liberado sus recursos gráficos.

## Decisiones de implementación

| Alternativa | Evaluación para este programa |
| --- | --- |
| Controles Win32 clásicos y dibujo GDI directo | Buena integración con el escritorio. La composición de capas, previsualizaciones, paletas y temas requeriría un conjunto propio de controles y reglas de navegación. |
| egui con eframe y wgpu | Facilita trabajar en varias plataformas. Aquí el producto sólo necesita Windows y ya requiere una bomba de mensajes propia para bandeja, atajos, DPI y superposición. |
| egui con OpenGL | Otra opción para la interfaz. Añade la gestión de un contexto y de las capacidades del controlador OpenGL en equipos Windows. |
| **Win32, egui y Direct3D 11** | Opción elegida. Permite controlar la vida de las ventanas, usar un backend gráfico de Windows, retirar los recursos al minimizar y disponer de WARP como alternativa por software. |
| **Ventana por capas con un mapa de bits pequeño** | Opción elegida para la mira. La ventana conserva el contenido entregado y evita mantener un lienzo del tamaño del monitor o una cadena de presentación activa en segundo plano. |

La comparación es de requisitos de integración. Las medidas de rendimiento corresponden exclusivamente al programa entregado. La interfaz usa [egui](https://github.com/emilk/egui) 0.35, [egui-directx11](https://crates.io/crates/egui-directx11) 0.13 y `windows` 0.62.2. El renderizador de formas usa `tiny-skia` a través de `resvg` 0.47 sin sus funciones predeterminadas. `Cargo.lock` fija las versiones exactas. El usuario final no necesita instalar Rust, un navegador integrado ni un servidor local.

## Componentes

| Módulo | Responsabilidad |
| --- | --- |
| [model.rs](../src/model.rs) | Tipos de brazo, capa, diseño, perfil, preferencias y atajo. Comprueba rangos, referencias e identificadores. |
| [presets.rs](../src/presets.rs) | Crea 36 diseños originales. Reserva sus identificadores incluso después de eliminarlos. |
| [render.rs](../src/render.rs) | Calcula formas, transformaciones, rellenos, efectos y alfa. Comparte geometría entre previsualización, mira, PNG y SVG. |
| [placement.rs](../src/placement.rs) | Calcula el destino, el centro y la intersección con las pantallas en píxeles físicos. Admite coordenadas negativas y huecos entre monitores. |
| [assets.rs](../src/assets.rs) y [storage.rs](../src/storage.rs) | Normalizan imágenes, serializan, validan, escriben, recuperan y preparan diseños para intercambio. |
| [ui/](../src/ui/) | Seis secciones de interfaz, selector de idioma, estilos, vista previa, historial y diálogos. Emite tareas que ejecuta la capa nativa. |
| [native/runtime.rs](../src/native/runtime.rs) | Coordina el estado, recibe señales de ventana y decide cuándo guardar, dibujar, actualizar una condición o dormir. |
| [native/window.rs](../src/native/window.rs) y [native/input.rs](../src/native/input.rs) | Instancia única, ventana del editor, mensajes, DPI, teclado, ratón y traducción a eventos de egui. |
| [native/graphics.rs](../src/native/graphics.rs) y [native/overlay.rs](../src/native/overlay.rs) | Dispositivo y presentación del editor, ventana por capas de la mira, mapa de bits y monitores. |
| [native/shell.rs](../src/native/shell.rs) y [native/actions.rs](../src/native/actions.rs) | Bandeja, portapapeles, atajos, diálogos de archivo, arranque opcional, integridad, perfiles y operaciones de importación y exportación. |

## Del cambio de un control al píxel

1. El bucle Win32 reúne señales en el mismo hilo. La aplicación crea el dispositivo Direct3D al mostrar el editor. Usa dos búferes DXGI con `FLIP_DISCARD`. Si la creación por hardware falla, recurre a [WARP](https://learn.microsoft.com/en-us/windows/win32/direct3darticles/directx-warp). También se puede forzar con `--software`. Si falla la presentación por hardware, descarta los objetos gráficos e intenta reconstruirlos por software.
2. El editor modifica el modelo y conserva hasta 64 pasos de historial del diseño activo. Un diseño puede pertenecer a varios perfiles. Un perfil selecciona la mira mediante su identificador y aporta pantalla, desplazamientos, escala y seguimiento opcional de ventana.
3. El motor recorre las capas visibles en orden. Primero calcula la extensión de sus formas y efectos. Aplica giro y desplazamiento por capa, escala global y del perfil y fase de la animación. El tamaño de la escena se limita a 1024 píxeles de lado. En combinaciones extremas reduce la escala para conservar el contenido. Los contornos, sombras y resplandores se calculan para trazos vectoriales. Una imagen admite tinte, tamaño, posición, giro y alfa.
4. Para un monitor se parte de su rectángulo físico. Para una ventana se usan `GetClientRect` y `ClientToScreen` sobre su área cliente. Si falta el monitor configurado se utiliza la pantalla principal disponible. En ejes de longitud impar el dibujo recibe una corrección de medio píxel. El zoom del editor queda fuera de este cálculo.
5. La mira usa un DIB BGRA de 32 bits con alfa premultiplicada. Se reutiliza mientras mantenga sus dimensiones. [UpdateLayeredWindow](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-updatelayeredwindow) recibe sólo ese mapa de bits. Con una mira vacía o completamente fuera de los monitores, la ventana se oculta y el diagnóstico indica el problema.
6. La superposición usa `WS_EX_LAYERED`, `WS_EX_TRANSPARENT`, `WS_EX_NOACTIVATE`, `WS_EX_TOPMOST` y `WS_EX_TOOLWINDOW`. Responde `HTTRANSPARENT` y `MA_NOACTIVATE` a los mensajes correspondientes. Las reglas de composición y destino del ratón están documentadas por Microsoft en [ventanas por capas](https://learn.microsoft.com/en-us/windows/win32/winmsg/window-features#layered-windows).

## Eventos, recursos y latencia

`MsgWaitForMultipleObjectsEx` permite suspender el hilo hasta la siguiente señal o vencimiento. Se conserva la última combinación presentada de diseño, escala, posición, paridad de los ejes y calibración. Una mira estática sin cambios no requiere rasterización periódica. Una animación activa, con movimiento permitido, utiliza intervalos nominales de 33 ms en automático, 83 ms en ahorro y 16 ms en máximo rendimiento. Son intervalos del temporizador, no garantías de cadencia.

El editor solicita nuevas presentaciones según los eventos y el plazo devuelto por egui. Al minimizar se libera Direct3D, el contexto de egui y la caché de previsualización. El motor limita a seis las imágenes decodificadas en caché y la vista previa conserva hasta 64 miniaturas. El historial y los diseños duplicados pueden compartir los datos PNG con `Arc<str>`.

El manifiesto declara Per Monitor V2. Se procesan cambios de DPI, configuración, resolución y energía. Las notificaciones de [SetWinEventHook](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwineventhook) llegan fuera del proceso observado mediante `WINEVENT_OUTOFCONTEXT`. Si faltan, el seguimiento de posición usa un intervalo de 300 ms con la mira fija y el perfil automático puede consultar el primer plano cada segundo.

El registro de combinaciones se hace con [RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey). El programa comunica los conflictos y libera los registros al salir. Ocultar y emergencia retiran la ventana directamente desde `WM_HOTKEY`, incluso dentro de un diálogo nativo. El siguiente ciclo consolida los cambios del modelo. La emergencia también desactiva la calibración y el cambio automático de perfil.

Las llamadas `unsafe` se concentran en las interfaces con Windows. Los comentarios locales describen la validez de referencias y búferes. Los recursos de ventana, GDI, COM, atajos y bandeja se liberan según sus propietarios. El mapa de bits anterior se vuelve a seleccionar antes de liberar el propio. Los procedimientos de ventana no guardan referencias mutables a `Desktop`. La lectura del búfer de la interfaz para guardar vistas PNG se compila exclusivamente bajo `cfg(test)`.

## Contratos de datos y recuperación

- **Configuración**. El esquema 1 contiene biblioteca, perfiles, índice actual y preferencias. No hay un cupo fijo de perfiles. Se aplican los límites de memoria disponible y los 64 MiB de JSON. Cada diseño admite hasta 32 capas. La validación rechaza campos desconocidos en los tipos de intercambio, datos fuera de rango, versiones incompatibles y vínculos rotos.
- **Diseño o perfil**. `Package` incluye `version`, `design` y, opcionalmente, `profile`. Al importar, se asigna un identificador local y se ajusta la referencia. Se valida el resultado antes de sustituir la colección. Este contrato también puede servir en el futuro para una galería externa. La biblioteca actual funciona sin servicios.
- **Código**. `VTX1-` precede al JSON comprimido con zlib y codificado en Base64 apto para URL, sin relleno. El paquete expandido está limitado a 4 MiB. El código contiene los datos, por lo que se debe revisar su contenido antes de compartirlo.
- **Recursos**. Se aceptan PNG y WebP de hasta 8 MiB y 2048 píxeles por lado. El SVG simple tiene límites de 512 KiB, 4096 nodos y 32 niveles. Se deshabilitan DTD, resolución externa, scripts y referencias a imágenes. Se integran copias PNG de hasta 512 píxeles de lado mayor. El SVG exportado requiere capas visibles vectoriales.
- **Escritura**. La ruta normal es `%LOCALAPPDATA%\Vertice`. Con `portable.flag` se usa `Datos` junto al ejecutable. Tras 350 ms de inactividad se escribe un temporal exclusivo en la misma carpeta, se sincroniza y se sustituye el destino con `MoveFileExW`. Se mantiene `settings.prev.json`. Al cerrar se intenta completar lo pendiente. Un corte antes del guardado puede perder las últimas ediciones.
- **Recuperación**. Un archivo principal inválido se aparta con el prefijo `damaged-` y se intenta cargar la copia anterior con la mira oculta. Si ambas fallan se recuperan los valores iniciales. Antes de restaurar una copia o reiniciar se conserva el estado previo en `before-restore-*.json` o `before-reset-*.json`. El registro local rota al superar 512 KiB.

## Alcance de la integración con Windows

El perfil automático solicita `PROCESS_QUERY_LIMITED_INFORMATION` para identificar el ejecutable de la ventana activa. Las condiciones opcionales de visibilidad consultan el botón derecho o el gatillo izquierdo del mando XInput 0. Si falta el mando se espera un segundo entre consultas. No se capturan imágenes del juego, se alteran sus entradas ni se accede a su memoria.

La composición de escritorio se dirige a ventanas normales y sin bordes. La [descripción de Xbox Game Bar](https://learn.microsoft.com/en-us/xbox/game-bar/overview) y la [guía de creación de widgets](https://learn.microsoft.com/en-us/xbox/game-bar/quickstart/introduction) requieren una aplicación con el contrato de activación del widget y una interfaz UWP/XAML específica. Esta distribución Win32 no incluye ese componente ni ofrece pantalla completa exclusiva. Si el juego bloquea las superposiciones, hay que respetar el bloqueo.

La comprobación de una actualización calcula SHA-256 con [BCryptHash](https://learn.microsoft.com/en-us/windows/win32/api/bcrypt/nf-bcrypt-bcrypthash) y compara el resultado con el valor proporcionado por el usuario. La autenticidad depende del canal por el que se obtuvo el valor. No hay descarga automática, instalación silenciosa de actualizaciones, publicidad ni telemetría.

## Compilación y distribución

`scripts/Prepare.ps1` prepara Rust 1.100.1, LLVM-MinGW y NSIS 3.13 dentro de `.dev`. Cargo compila los destinos `x86_64-pc-windows-gnullvm` y `aarch64-pc-windows-gnullvm` con `--locked`. Release usa optimización 3, ThinLTO, una unidad de generación y eliminación de símbolos. El script de compilación sustituye los prefijos de rutas locales por `/vertice` y `/cargo` en los diagnósticos del ejecutable Release. `build.rs` incorpora icono, manifiesto y datos de versión.

El instalador utiliza un iniciador NSIS de 32 bits que selecciona el binario nativo de 64 bits. Se registra bajo HKCU para la cuenta actual. Por separado hay ejecutables independientes y archivos ZIP portátiles. El empaquetado reúne las [licencias y la procedencia de los recursos](RECURSOS.md), incrusta las dos capturas en la guía local y genera el manifiesto SHA-256. La [matriz de pruebas](PRUEBAS.md) distingue la ejecución real de la compilación cruzada.
