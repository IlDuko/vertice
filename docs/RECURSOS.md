# Recursos visuales y licencias

Vértice usa una marca geométrica propia. El icono de Windows se genera con `scripts/icon.rs` y la barra lateral lo dibuja con formas vectoriales en `src/ui/style.rs`. Las 36 miras iniciales se definen como geometría y colores en `src/presets.rs`. La retícula que se ve en las vistas previas siempre la genera el mismo motor que utiliza la superposición.

Las dos escenas son ilustraciones originales de referencia, generadas para este proyecto mediante el modo integrado de ImageGen. Se partió de texto, sin imágenes de entrada. Los originales PNG de 1672 × 941 se codificaron en JPEG con calidad 85 para reducir el tamaño del ejecutable. No se usan capturas de videojuegos ni se lee el contenido de la pantalla del usuario para construir estas vistas. Los otros dos fondos se dibujan como superficies de color.

## Alpino

Archivo de distribución en [assets/alpine.jpg](../assets/alpine.jpg). Instrucción final de generación en su idioma original.

> Use case: stylized-concept. Asset: original wide 16:9 full-bleed environment plate for testing reticle contrast in a desktop overlay designer. Create a beautiful, believable, AAA real-time game rendering of a quiet, empty outdoor mountaintop training complex. Eye-level first-person view looking across a contemporary brutalist concrete courtyard, deep charcoal industrial catwalk and shadowed wall in the left foreground, sunlit weathered warm beige walls, orange-painted steel trim and shipping containers on right, stairs, distant pine trees, layered majestic rugged blue alpine peaks and peach clouds in bright pale blue sky in background. Strong graphical arrangement of light and shadow, crisp tactile material textures, subtle atmospheric haze, warm late-afternoon raking sunlight and cool deep slate-blue shadows, precise perspective. Calm slightly shaded midtone wall at the EXACT center for later reticle overlay. Make it feel like an unedited high fidelity competitive videogame screenshot. Empty location only. No people, arms, guns, targets, HUD, markings, reticle, crosshair, logos, text or watermark.

## Neón

Archivo de distribución en [assets/neon.jpg](../assets/neon.jpg). Instrucción final de generación en su idioma original.

> Use case: stylized-concept. Asset: original wide 16:9 full-bleed second environment plate for testing reticle contrast in a desktop overlay designer. Create a beautiful, believable, high fidelity real-time 3D videogame screenshot, empty rain-slick Japanese rooftop service lane at night overlooking tall urban towers under a deep indigo twilight sky. Eye-level first-person view, straight on into a recessed industrial doorway with a dark grey shutter, stairs at left, weathered pipes, cables, subtle neon magenta and deep blue lighting, small practical warm amber lanterns at right, puddle reflections, restrained mist. Make center mid-distance dark and uncluttered. Crisp material details and natural atmospheric depth. No characters, no arms, no weapon, no targets, no HUD, no reticle, no crosshair, no logos, no text or watermark.

## Dependencias

`scripts/Licenses.ps1` genera `LICENCIAS.txt` a partir de los paquetes fijados por `Cargo.lock` para las dos plataformas. Agrupa los textos idénticos y conserva la relación con cada paquete. Los avisos ausentes en determinados archivos de crates.io se incluyen en `licenses/`. El informe recoge también los avisos del entorno de ejecución Rust, LLVM-MinGW, MinGW-w64, NSIS y las fuentes integradas de egui.

La aplicación utiliza Segoe UI y Segoe MDL2 Assets desde Windows cuando están disponibles. Esos archivos de Microsoft permanecen en el sistema. Las imágenes que incorpore el usuario se almacenan en su propia biblioteca. Conviene revisar los derechos de uso antes de compartirlas en un código, copia o diseño.
