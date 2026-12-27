# Pruebas de Vértice 1.0.0

**Cierre de las pruebas locales el 26 de diciembre de 2026.** La plataforma ejecutada fue Windows 11 x64. Se generaron y examinaron ambos binarios nativos. La edición ARM64 necesita una comprobación en su plataforma. Este informe separa las pruebas ejecutadas, los escenarios calculados en memoria y las comprobaciones físicas pendientes.

## Equipo y herramientas

| Elemento | Entorno de prueba |
| --- | --- |
| Sistema | Windows 11 Enterprise LTSC, compilación 26100, x64 |
| CPU y memoria | Intel Core i5-12450H, 12 procesadores lógicos y 16 GiB instalados |
| Adaptadores enumerados | Intel UHD Graphics y NVIDIA GeForce RTX 2050. Se usó la selección predeterminada de Direct3D, sin forzar un adaptador concreto. |
| Pantalla real | Un monitor de 1920 × 1080, 144 Hz, 96 DPI, escala del 100 % |
| Herramientas | PowerShell 7.7.0, Rust 1.100.1, Clang 23.1.8 de LLVM-MinGW y NSIS 3.13 |
| Artefactos | Debug x64 y Release optimizado x64 y ARM64. El iniciador de instalación NSIS es de 32 bits y exige Windows de 64 bits. |

Los [extractos de las pruebas](EVIDENCIAS.txt) conservan las salidas relevantes. El [registro de rendimiento](rendimiento-x64.json) incluye la suma del ejecutable medido. Las versiones se fijan en `Cargo.lock` y en [Prepare.ps1](../scripts/Prepare.ps1).

## Resultado funcional

Las **40 pruebas ordinarias** de Rust pasaron. Se ejecutaron aparte **una prueba de vistas y tres de escritorio**. En total son 44 casos distintos con resultado satisfactorio, sin contar repeticiones ni sumar variantes manuales. Los casos que figuran como `ignored` durante la primera pasada necesitan una sesión de Windows o Direct3D y tienen su propia ejecución. La variante interactiva adicional que intenta muestrear el color del píxel durante la pulsación quedó sin confirmar.

| Área | Resultado y alcance |
| --- | --- |
| Preparación y compilación | Se ejecutaron `Prepare.ps1` y `Build.ps1 -Jobs 2`. Formato correcto con `cargo fmt --all --check` y Clippy sin advertencias con `--all-targets -D warnings` para x64 y ARM64. |
| Identificación de ejecutables | Las cabeceras PE indican AMD64 0x8664 y ARM64 0xAA64, subsistema Windows GUI y versión 1.0.0. Se revisaron las importaciones de ambos binarios. El empaquetado comprueba que las rutas locales de compilación y de la cuenta no aparezcan en los ejecutables Release. |
| Geometría y píxeles | Se comprobaron los 36 diseños distintos y los seis estilos, alfa, simetría, brazos y colores independientes, hueco, ancho impar, ejes de dimensiones impares, transformaciones, orden de capas, relleno, contorno, sombra, resplandor y animación. Se comprobó el límite físico de la superficie y el de las miniaturas. |
| Editor y navegación | Eventos de egui recorrieron los paneles, creación de formas, selección de brazos, deslizadores, color, HEX, controles RGB, visibilidad, duplicación, orden, eliminación, guías, cuadrícula, ajuste, zoom, vista ampliada, deshacer y rehacer. Se comprobaron los temas e idiomas, movimiento reducido y contraste de los colores evaluados. |
| Biblioteca | Se probaron alta, cambio de nombre, duplicación, cancelación de borrado, eliminación, favoritos, filtros, selección y conservación de valores al abrir los paneles. Los siete comandos de los menús de intercambio se comprobaron en memoria. |
| Intercambio | Importación de PNG, WebP y SVG simple. Pruebas de recursos incrustados, exportación de vectores, JSON de mira y perfil, código de texto y reasignación de identificadores. Los 36 diseños conservaron metadatos, píxeles y representación SVG tras compartirlos por código. Se verificaron la proporción y el alfa al normalizar una imagen, la reversibilidad del tinte y el límite del JSON expandido a 4 MiB y un byte por encima. Se rechazaron imágenes vacías, referencias externas, datos dañados, capas en exceso, esquemas desconocidos y valores inválidos. |
| Perfiles | El modelo conservó 5001 perfiles en un ciclo de serialización. Se probaron coincidencia de nombre de proceso, selección manual, cambio cíclico, centrado, escala, desplazamiento y emergencia. Los 5001 perfiles corresponden al modelo de datos, sin medir la usabilidad de un menú con esa cantidad. |
| Windows | Tres pasadas consecutivas de las pruebas nativas el día 26 verificaron color central, fondo transparente, ventana de destino, foco, conflictos de seis combinaciones y liberación posterior. Se comprobó la retirada síncrona de la mira con los mensajes de ocultar y emergencia. |
| Persistencia | Pruebas de sustitución mediante temporal, interrupción de escritura, copia de seguridad, fichero principal corrupto y corrupción de las dos copias. Se verificó recuperación con la mira oculta y el archivo dañado separado. El editor superó pruebas de restablecimiento, cancelación, deshacer y confirmación de restauración. |
| Integridad local | Se comprobó que el botón de verificación requiere 64 dígitos hexadecimales y que se envía la suma indicada. Se contrastó el cálculo de SHA-256 de Windows con un vector conocido. Se cotejaron las sumas de las copias distribuidas. La aplicación no instala actualizaciones por su cuenta. |

### Interacción y visualización

Durante la prueba en escritorio se abrió el editor, se seleccionó Halo, se creó un segundo perfil y se probaron los seis atajos globales predeterminados. Se observó el centro de pantalla en (960, 540) y el cambio a (960, 527) al seguir el área cliente. La casilla detrás de la mira respondió al clic. Se minimizó a la bandeja, se volvió a abrir y se verificó la selección. Se cambió el color del anillo de `#47CBFF` a `#FF5297` y se comprobaron deshacer, rehacer, cierre y persistencia.

El 23 de diciembre el receptor de prueba registró un clic en (102, 102) dentro del punto de radio 14 centrado en (110, 100). Antes del clic se verificó que el receptor seguía siendo el destino y que el centro era rojo. El día 26 se añadió una comprobación más estricta para leer el color exactamente al recibir `WM_LBUTTONDOWN`. Hubo intentos que agotaron el tiempo de espera y otro en el que una ventana ajena ocupaba el punto antes de mostrar la mira. La sesión de control de escritorio se detuvo con Esc. **No se da por aprobada esa comprobación simultánea**. Puede repetirse en un escritorio libre con `.\scripts\Test.ps1 -Click` pulsando el centro rojo cuando aparezca en la esquina superior izquierda. La comprobación automática de destino y foco funciona sin esa pulsación.

La prueba gráfica produjo **40 PNG** del búfer propio. Cada combinación generó diez vistas, incluidas las tres pestañas del diseñador y las tres de ajustes. Dos de las capturas reales se usan en la [guía ilustrada](Guia.html). Las vistas y las interacciones de egui prueban el editor. No equivalen a recorrer manualmente todos los cuadros de archivo de Windows.

| Tamaño del área de prueba | Escala de interfaz | Tema e idioma | Renderizado comprobado |
| --- | --- | --- | --- |
| 1244 × 785 | 100 % | Oscuro, español | Direct3D 11 por hardware |
| 930 × 535 | 100 % | Oscuro, español | Direct3D 11 por hardware |
| 1536 × 1000 | 150 % | Claro, inglés | WARP |
| 768 × 480 | 100 % | Claro, español | WARP |

Los cálculos de geometría se probaron con pantallas virtuales de 3440 × 1440 y 3840 × 2160, coordenadas negativas, centros pares e impares, espacios entre pantallas y ausencia del monitor guardado. La función de ajuste de interfaz se comprobó para siete tamaños de área, incluidos 1280 × 720 y 2560 × 1440, y cinco escalas entre 100 % y 300 %. Estas pruebas no cambiaron la resolución física del equipo.

## Rendimiento medido en Release x64

La muestra corresponde al Release x64 anterior al cambio de rutas de diagnóstico del compilador. La lógica Rust de la aplicación se mantuvo intacta. La sustitución de prefijos modifica los bytes del ejecutable. El JSON de rendimiento identifica el binario medido y `SHA256SUMS.txt` identifica los archivos finales.

El proceso usó una copia portátil nueva con la mira Vector fija, escala 1, visibilidad permanente, modo automático, perfil General y desplazamientos X = −855 e Y = −442. El editor se abrió sin reclamar el foco y podía quedar cubierto por otras ventanas. Después se minimizó. Se esperaron 2,2 segundos de estabilización por estado y se tomaron 30 muestras de memoria, aproximadamente una por segundo.

| Métrica del proceso | Editor abierto con mira | En bandeja con mira |
| --- | ---: | ---: |
| Duración medida | 30,331 s | 30,331 s |
| CPU media sobre el equipo | 0,1116 % | 0,0730 % |
| CPU equivalente a un procesador lógico | 1,3394 % | 0,8757 % |
| Memoria residente media | 70,70 MiB | 29,39 MiB |
| Intervalo de memoria residente | 70,69–70,70 MiB | 29,24–29,45 MiB |
| Memoria privada al final | 84,29 MiB | 9,80 MiB |
| Motor GPU con mayor ocupación media | 0,00000 % entre 18 contadores | Sin contadores del proceso |
| Identificadores de recursos al final | 455 | 324 |

El registro de la aplicación indicó **310 ms hasta la primera presentación del editor** y **312 ms hasta la primera presentación de la mira**. El cronómetro empieza al entrar en la rutina nativa de Rust y excluye la carga inicial del proceso por Windows. Se contó **una sola rasterización de la mira durante 69,035 s**, incluidos los cambios de estado. La muestra es una ejecución local, con recursos previamente utilizados durante el desarrollo. No representa una distribución estadística de arranques en frío.

La CPU se obtiene de la diferencia del tiempo de procesador dividida por el tiempo transcurrido y por 12 procesadores lógicos. Los MiB corresponden al conjunto de trabajo de Windows, con 1 MiB igual a 1 048 576 bytes. La GPU usa la diferencia de tiempo activo de los motores presentes tanto al inicio como al final, agrupados por PID. No incluye el trabajo del compositor de Windows. La falta de contadores en bandeja se conserva como `null`. Los valores observados cumplieron los objetivos de menos del 1 % de CPU total y 100 MB de RAM residente en estas dos muestras. Animaciones, imágenes grandes, controladores o cambios repetidos pueden dar otros resultados.

## Instalación, distribución y recuperación

**Instalador por usuario**. Se ejecutó silenciosamente en una ruta vacía con espacios y datos aislados. Las 19 comprobaciones incluyeron rechazo de carpetas ajenas o portátiles, selección del ejecutable x64 por SHA-256, registro de desinstalación, accesos directos, guía, licencias, reinstalación, bloqueo de una segunda ubicación y del reemplazo con el programa abierto. La aplicación instalada inició en bandeja con 36 diseños. Tras cerrar y desinstalar se verificó que desaparecían programa, accesos y registro propios y se conservaba la biblioteca de prueba.

**Portátil**. Se extrajo el ZIP x64. Sus 11 comprobaciones incluyeron el hash del binario, `portable.flag`, arranque minimizado con mira activa, apertura desde una segunda ejecución, instancia única, terminación abrupta de la copia de prueba, reinicio con WARP, integridad de preferencias, archivo truncado y restauración desde la copia. La configuración de la edición instalada permaneció intacta.

**Distribución**. `Test-Packages.ps1` compara los ocho artefactos del manifiesto, cabeceras PE, versión, dos imágenes de la guía y los cinco archivos de cada ZIP portátil. También compara individualmente los archivos del ZIP de fuentes con los originales, incluidos los manifiestos y `.cargo/config.toml`. Para verificar las copias entregadas se utilizan las sumas de `SHA256SUMS.txt`.

## Qué queda por comprobar en otros equipos

| Escenario | Comprobación pendiente |
| --- | --- |
| Windows 10, ARM64, equipos AMD y otras GPU | Ejecutar el instalador y la edición portátil nativa, comprobar arquitectura, interfaz, atajos, consumo y desinstalación. La evaluación actual de ARM64 cubre compilación, Clippy, cabeceras, importaciones y empaquetado. |
| Varios monitores físicos y suspensión | Calibrar en el secundario, mover una ventana entre escalas diferentes, cambiar resolución, suspender y reanudar, desconectar el secundario y verificar el retorno a la pantalla principal. |
| Entrada opcional | Probar un mando XInput real y las opciones al mantener y soltar el botón derecho. Se probaron los selectores de interfaz. No se verificó un mando físico. |
| Inicio al iniciar sesión | Comprobar el arranque automático y su retirada en una cuenta de prueba. Se verificaron en memoria las solicitudes de activación y desactivación de la casilla, sin modificar el inicio real de esta cuenta. |
| Juegos específicos | Revisar sus normas, usar una ventana o modo sin bordes autorizado y contrastar la posición y los clics. No se midieron FPS, latencia de entrada ni temperatura dentro de un juego. |
| Pantalla completa exclusiva | No se incluye widget de Xbox Game Bar. No hay garantía de visibilidad en pantalla completa exclusiva ni sobre ventanas que impiden la composición. |

Los ejecutables y el instalador no tienen firma Authenticode. La validación SHA-256 acredita coincidencia con la copia de referencia, sin sustituir la firma de un editor.

## Cómo repetir las pruebas

Desde la raíz del código fuente y con PowerShell 7, sigue los pasos de [compilación y pruebas](../README.md#compilar-probar-y-empaquetar). Para repetir el procedimiento de medición, ejecuta `.\scripts\Test-Performance.ps1 -Seconds 30 -OffsetX -855 -OffsetY -442` en una pantalla de 1920 × 1080. Omite los desplazamientos para medir con la mira centrada. Las copias de ejecución quedan bajo `.qa`. Las pruebas de instalación exigen que no exista una instalación previa de Vértice en esa cuenta.
