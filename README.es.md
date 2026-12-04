<div align="center">

<img src="ui/brand/cerberus-launcher-pixel.svg" alt="Cerberus Launcher" width="200" />

# Cerberus Launcher

**Una sola biblioteca para tus juegos de PC, los recomps nativos de clásicos de consola y tus propias ROMs.**

[![Última versión](https://img.shields.io/github/v/release/rogeriojunior31/CerberusLauncher?label=descargar&color=ff5a3c)](https://github.com/rogeriojunior31/CerberusLauncher/releases/latest)
[![Descargas totales](https://img.shields.io/github/downloads/rogeriojunior31/CerberusLauncher/total?label=descargas&color=2ea44f)](https://github.com/rogeriojunior31/CerberusLauncher/releases)
[![Descargas de la última versión](https://img.shields.io/github/downloads/rogeriojunior31/CerberusLauncher/latest/total?label=%C3%BAltima%20versi%C3%B3n&color=2ea44f)](https://github.com/rogeriojunior31/CerberusLauncher/releases/latest)
[![Licencia: MIT](https://img.shields.io/badge/licencia-MIT-blue)](LICENSE)
![Windows 10/11](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6?logo=windows)
![Hecho con Rust](https://img.shields.io/badge/hecho%20con-Rust%20%2B%20Tauri%20%2B%20Leptos-orange?logo=rust)

[English](README.md) · [Português (Brasil)](README.pt-BR.md) · **Español**

[Descargar](https://github.com/rogeriojunior31/CerberusLauncher/releases/latest) · [Documentación (en inglés)](docs/README.md) · [Novedades (en portugués)](CHANGELOG.md) · [Contribuir (en inglés)](CONTRIBUTING.md)

<img src="docs/screenshots/home.jpg" alt="Pantalla de inicio de Cerberus" width="900" />

</div>

---

## ¿Qué es Cerberus?

Cerberus es un launcher de juegos para Windows, gratuito y de código abierto, escrito por completo en Rust. Hace estas cosas:

- **Reúne tus juegos de PC.** Los juegos de Steam, Epic y la app de Xbox aparecen solos, y también los de tus cuentas de Epic y Microsoft que aún no están instalados (y los de PC Game Pass, si estás suscrito). Puedes añadir cualquier `.exe` a mano.
- **Instala y actualiza recomps.** Un *recomp* es una versión nativa para PC de un juego de consola que la comunidad reconstruyó a partir del código original (Zelda 64: Recompiled, Ship of Harkinian, Unleashed Recompiled y muchos más). Cerberus descarga cada uno directamente de las versiones oficiales de sus desarrolladores y le entrega **tu propia copia** del juego.
- **Juega tus clásicos.** Las ROMs de tus carpetas se abren en RetroArch, que Cerberus instala y configura por ti, con RetroAchievements.
- **Sigue tus logros.** Steam, Xbox, Epic y RetroAchievements en una sola página, con insignias, rareza y un aviso en cuanto desbloqueas uno.

> [!IMPORTANT]
> Cada recomp y cada clásico necesita una copia del juego que te pertenezca. Las fuentes de Hydra que añadas pueden ofrecer descargas HTTP(S), que solo se hacen cuando las pides. Usa solo fuentes en las que confíes.

> [!NOTE]
> Cerberus habla **español**, **inglés** y **portugués de Brasil**. Sigue el idioma de Windows, y puedes elegir uno en la configuración inicial o en **Configuración → Apariencia → Idioma**.

## Funciones

| | |
|---|---|
| <img src="docs/screenshots/library.jpg" alt="Biblioteca" /> | **Biblioteca**<br>Steam, Epic, la app de Xbox y tus propios juegos en un solo lugar, empezando por lo que está instalado. El mismo juego en dos tiendas es una sola tarjeta con los dos logotipos, y su página te deja elegir qué tienda lo instala o lo abre. Lo que instalas o desinstalas desde una tienda aparece en segundos. Tienes favoritos, colecciones, juegos ocultos, arte personalizado de SteamGridDB, y tiempo de juego e historial de cada juego. Todo juego que puedes abrir ahora mismo también está en el menú lateral, en **Listos para jugar**. |
| <img src="docs/screenshots/discover.jpg" alt="Descubrir" /> | **Descubrir**<br>Más de 2.000 recomps y ports nativos. Puedes buscar por juego, consola o autor, y filtrar por género o por lo que añade un recomp (control, logros, multijugador, pantalla panorámica, mods). Las instalaciones vienen de las versiones de los desarrolladores en GitHub, GitLab o Forgejo, con verificación de checksum. Puedes pausar y reanudar las descargas. Los juegos de las fuentes que añadiste aparecen aparte, en **Juegos de tus listas**. |
| <img src="docs/screenshots/game-page.jpg" alt="Página del juego" /> | **Página del juego**<br>Tiempo de juego, versiones, partidas guardadas, ajustes del juego, mods, capturas y gestión, todo en una página. Los juegos de tienda muestran los DLC que tienes y se pueden desinstalar o verificar desde su tienda. **Configuración fácil** encuentra tu copia en tus carpetas de ROMs y la entrega como cada recomp la espera: una ROM, una carpeta extraída, una ISO, una imagen de Xbox o Xbox 360, un CHD o un CSO. |
| <img src="docs/screenshots/achievements.jpg" alt="Logros" /> | **Logros**<br>Steam, Xbox, Epic y RetroAchievements en una sola página: tus platinos (juegos al 100%), los que están más cerca, los más fáciles que te faltan, los más raros, los últimos desbloqueos y la lista completa de cada juego con su rareza. Cada cuenta dice cuándo se actualizó, y **Actualizar** pregunta de nuevo. Un aviso aparece sobre el juego en cuanto desbloqueas uno. |
| <img src="docs/screenshots/big-picture.jpg" alt="Big Picture Mode" /> | **Big Picture Mode**<br>Una interfaz para la TV, para jugar desde el sofá. Puedes usar control, teclado o ratón, y se abre a pantalla completa en el monitor que elijas. Tiene sus propios filtros de Biblioteca (incluidos los juegos no instalados, que **A** instala desde su tienda), logotipos de tienda en las portadas, géneros en Descubrir, una pestaña de Logros y avisos del tamaño de la TV. |
| <img src="docs/screenshots/news.jpg" alt="Noticias" /> | **Noticias**<br>Las actualizaciones pendientes de tus recomps, los últimos anuncios de los desarrolladores de tus juegos de Steam y lo que pasó últimamente con cada juego. |

### Y además

- **Centro de logros:** cada juego con logros de Steam, Xbox, Epic y RetroAchievements, los últimos desbloqueos, tus platinos, los juegos más cerca del 100% y la lista completa de cada juego con rareza y logros secretos. Las insignias de RetroAchievements (superado, completado, dominado) aparecen como medallas, las de hardcore en dorado. Un juego que llegó al 100% sigue siendo platino cuando un DLC añade logros, y los logros que una tienda retiró quedan aparte, en **Revocadas**. Steam funciona directamente desde este PC; con tu clave gratuita de la Steam Web API cubre toda tu cuenta.
- **Tus cuentas:** inicia sesión en Epic y Microsoft (Xbox) en **Configuración → Cuentas** para ver los juegos que tienes y sus logros. Cerrar sesión no borra tus logros: vuelven cuando entras de nuevo. Los juegos de **PC Game Pass** aparecen solo si los activas (son para suscriptores), con el catálogo de tu región de Windows.
- **A tu gusto:** tema Oscuro o Negro (OLED), cinco colores de acento, tamaño de ventana del 90% al 125%, y un buscador en **Configuración** que te lleva directo a cualquier opción.
- **Tus datos en un archivo:** **Configuración → Almacenamiento → Copiar mis datos** guarda la biblioteca, favoritos, colecciones, notas, tiempo de juego, logros, portadas elegidas y configuración en un `.zip` (nunca tus claves ni contraseñas). **Restaurar desde una copia** lo trae de vuelta, en este PC o en otro. Las claves y tokens se guardan cifrados para tu cuenta de Windows.
- **Copias de seguridad de partidas:** después de cada sesión, antes de actualizar y antes de desinstalar. Cerberus guarda las 10 copias más recientes y puede copiarlas a la nube mediante cualquier carpeta sincronizada (OneDrive, Google Drive, Dropbox). RetroArch y los emuladores independientes (salvo xemu) también tienen copias de seguridad.
- **Mods:** mods con un clic de Thunderstore y GameBanana, incluidos Ship of Harkinian, Starship, SpaghettiKart, Ghostship, Unleashed y Marathon Recompiled.
- **Herramientas durante el juego:** <kbd>F12</kbd> hace una captura solo de la ventana del juego. <kbd>Ctrl</kbd>+<kbd>F12</kbd> (o **View + Menu** en el control) abre un menú encima del juego, con tiempo de juego, capturas, "volver a Cerberus" y "cerrar el juego". **Configuración → Durante el juego** activa o desactiva cada uno, elige la esquina de los avisos de logros y puede minimizar Cerberus mientras juegas.
- **Filtros visuales:** Nítido, Colores vivos, CRT y Película, aplicados con ReShade.
- **Explicación de los cierres:** cuando un juego se cierra con un error, Cerberus te dice la causa y dónde está el registro del juego: una DLL que falta, un runtime de Visual C++ antiguo o un fallo.
- **DLSS:** Cerberus muestra qué versión de DLSS usa un juego. Puedes cambiarla por una DLL que ya tengas y volver a la original cuando quieras.
- **Integración con Steam:** añade cualquier juego a Steam (para Steam Deck y Big Picture), o crea un acceso directo en el escritorio que abre el juego con Cerberus.
- **Emuladores independientes:** 20, desde DuckStation, PCSX2, RPCS3, PPSSPP, Dolphin y Cemu hasta shadPS4, Vita3K, Xenia, Azahar, melonDS, Flycast, Mesen, ares y MAME, instalados desde sus versiones oficiales o encontrados en tu PC, eligiendo quién abre cada consola (o cualquier otro programa tuyo). Sus partidas tienen copia de seguridad, y los juegos que tus emuladores ya conocen se suman a tus clásicos.
- **Clásicos de varios discos:** los juegos en varios discos aparecen como un solo juego, y cambias de disco desde el menú de RetroArch.
- **Integración con Windows:** icono en la bandeja, inicio con Windows, notificaciones que eliges una a una, y una sola copia de Cerberus abierta a la vez.
- **Controles:** **Configuración → Controles** lista los controles conectados (Xbox, PlayStation, Nintendo) y te deja probar cada botón.
- **Idiomas:** español, inglés y portugués de Brasil, según Windows o elegido en la configuración. El instalador también habla los tres.

## Descarga e instalación

1. Descarga **`Cerberus-Launcher_<versión>_x64-setup.exe`** de la [última versión](https://github.com/rogeriojunior31/CerberusLauncher/releases/latest).
2. Ejecútalo. Se instala solo para tu usuario, así que no pide permisos de administrador.
3. En la última página, deja marcado **Ejecutar Cerberus Launcher**. Se abre la guía de configuración.

<img src="docs/screenshots/installer.png" alt="Instalador" width="380" />

> [!WARNING]
> El instalador aún no está firmado, así que Windows SmartScreen puede decir *"Windows protegió tu PC"*. Haz clic en **Más información** y luego en **Ejecutar de todas formas**.

**Requisitos:**
- Windows 10 u 11, de 64 bits.
- Microsoft WebView2. El instalador lo añade si tu PC no lo tiene.
- Para los clásicos: Cerberus instala RetroArch, y algunos sistemas necesitan archivos de BIOS de tu propia consola.

## Primeros pasos

La primera vez que se abre, Cerberus hace unas pocas preguntas en una guía corta. Puedes cambiar cada respuesta después en **Configuración**.

<img src="docs/screenshots/first-run.jpg" alt="Configuración inicial" width="700" />

1. **Idioma:** automático (según Windows), Português (Brasil), English o Español.
2. **Cómo juegas:** en el escritorio o en la TV. Si eliges TV, Cerberus se abre directamente en Big Picture Mode.
3. **Tus carpetas de ROMs:** Cerberus las revisa y te muestra cuáles de tus juegos ya tienen un recomp.
4. **Dónde se instalan los recomps,** con el espacio libre de cada disco.
5. **Partidas en la nube:** una carpeta que OneDrive, Google Drive o Dropbox mantiene sincronizada.
6. **Todo listo:** tus juegos que tienen recomp, y lo demás que Cerberus encontró en este PC: juegos de Steam y Epic, y RetroArch.

### Instalar un recomp

1. Abre **Descubrir** y busca un juego, por ejemplo *Mario Kart 64*.
2. Haz clic en **Instalar**. Cerberus descarga la versión de los desarrolladores y verifica el archivo.
3. En la página del juego, **Configuración fácil** muestra la copia que encontró en tus carpetas de ROMs. Si no encontró ninguna, elige el archivo tú.
4. Haz clic en **Jugar**. A partir de ahora se registran el tiempo de juego, las copias de seguridad de partidas y el historial.

### Añadir cualquier otro juego

Haz clic en **+** (Añadir juego) al final del menú lateral y elige el `.exe` del juego. Cerberus encuentra su nombre y su portada, y puedes cambiar los dos.

Algunos juegos abren un launcher antes del juego. Para esos, elige qué programa cuenta como jugar en **Gestionar → Proceso seguido**.

### Atajos

| Mientras juegas | Teclado | Control |
|---|---|---|
| Captura de la ventana del juego | <kbd>F12</kbd> | **View + RB** |
| Abrir o cerrar el menú del juego | <kbd>Ctrl</kbd>+<kbd>F12</kbd> | **View + Menu**, o mantén **View** |
| Moverte, elegir y volver en ese menú | Flechas, <kbd>Enter</kbd>, <kbd>Esc</kbd> | Cruceta, **A**, **B** |

| En Big Picture Mode | Teclado | Control |
|---|---|---|
| Cambiar de sección | <kbd>Re Pág</kbd> / <kbd>Av Pág</kbd> | **LB** / **RB** |
| Jugar, página del juego, opciones | <kbd>Enter</kbd>, <kbd>Y</kbd>, <kbd>X</kbd> | **A**, **Y**, **X** |
| Volver | <kbd>Esc</kbd> | **B** |
| Salir de Big Picture Mode | <kbd>F11</kbd> | Mantén **Menu** |

## Dónde están tus datos

| Qué | Dónde |
|---|---|
| El programa | `%LOCALAPPDATA%\Cerberus Launcher` |
| Biblioteca, configuración, historial, capturas, copias de seguridad de partidas y los recomps instalados por defecto | `%APPDATA%\app.cerberus.launcher` |

Desinstalar desde Windows (**Configuración → Aplicaciones**) quita el programa y sus accesos directos. **Tus datos se quedan**, salvo que marques la casilla para borrar también la biblioteca, las copias de seguridad de partidas y los recomps descargados.

## Preguntas frecuentes

<details>
<summary><b>¿Es legal? ¿De dónde salen los juegos?</b></summary>

Cerberus no aloja juegos. Los recomps son proyectos de código abierto que sus desarrolladores publican en GitHub, GitLab o Forgejo, y cada uno necesita datos de **una copia del juego que te pertenezca**. Las descargas directas de las fuentes de Hydra que añadas son opcionales y solo ocurren cuando haces clic en Instalar.
</details>

<details>
<summary><b>El menú del juego o la captura no funcionan en un juego.</b></summary>

Los dos necesitan que el juego esté en una ventana o en pantalla completa sin bordes. En pantalla completa exclusiva no se puede mostrar nada encima del juego, y las capturas salen negras: Cerberus te avisa en vez de guardarlas. Las dos funciones también necesitan que el juego se abra desde Cerberus.
</details>

<details>
<summary><b>¿Es seguro cambiar el DLSS?</b></summary>

Cerberus guarda la DLL original del juego y puede volver a ponerla cuando quieras. Una actualización del juego o una verificación de archivos de Steam también la traen de vuelta, y Cerberus no la deshace. No cambies el DLSS en juegos en línea con anti-cheat.
</details>

<details>
<summary><b>Me faltan algunos logros de Steam.</b></summary>

Sin una clave, Cerberus lee solo lo que Steam sincronizó en este PC. Conecta tu clave gratuita de la Steam Web API en **Configuración → Cuentas → Steam**, y pon **Detalles del juego** en **Público** en la configuración de privacidad de Steam. Mira [Logros (en inglés)](docs/guide/achievements.md).
</details>

<details>
<summary><b>¿Puedo usar el RetroArch que ya tengo?</b></summary>

Sí: en **Configuración → Emulación**, indica a Cerberus tu `retroarch.exe`.
</details>

<details>
<summary><b>Un recomp que me gusta no está en el catálogo.</b></summary>

Usa **Pedir un recomp** en Descubrir, o [abre un issue](https://github.com/rogeriojunior31/CerberusLauncher/issues/new/choose) (en español también vale). El catálogo se actualiza sin una nueva versión de Cerberus.
</details>

## Documentación

La documentación completa, en inglés, está en **[docs/](docs/README.md)**:

- **Primeros pasos:** [Instalación](docs/getting-started/installation.md) · [Primera apertura](docs/getting-started/first-launch.md)
- **Guía:** [Inicio y Noticias](docs/guide/home-and-news.md) · [Biblioteca](docs/guide/library.md) · [Recomps](docs/guide/recomps.md) · [Configuración fácil](docs/guide/easy-setup.md) · [Clásicos](docs/guide/classics.md) · [Logros](docs/guide/achievements.md) · [Partidas guardadas](docs/guide/saves.md) · [Mods](docs/guide/mods.md) · [Mientras juegas](docs/guide/in-game.md) · [Big Picture Mode](docs/guide/big-picture.md) · [Gestionar un juego](docs/guide/managing-games.md) · [Configuración](docs/guide/settings.md)
- **Ayuda:** [Solución de problemas](docs/help/troubleshooting.md) · [Preguntas frecuentes](docs/help/faq.md) · [Datos y privacidad](docs/help/data-and-privacy.md)
- **Desarrollo:** [Arquitectura](docs/development/architecture.md) · [Compilar](docs/development/building.md) · [Catálogo de recomps](docs/development/catalog.md) · [Fuentes del catálogo](docs/development/catalog-sources.md) · [Traducciones](docs/development/translations.md) · [Publicar versiones](docs/development/releasing.md)

## Compilar desde el código

Necesitas Rust 1.100 o más nuevo, el target `wasm32-unknown-unknown`, [Trunk](https://trunkrs.dev) y la [CLI de Tauri](https://tauri.app):

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
cargo install tauri-cli --version "^2" --locked

cargo tauri dev      # ejecutar con recarga en vivo
cargo tauri build    # instalador de Windows en target/release/bundle/nsis
cargo test --workspace
```

Mira **[Compilar](docs/development/building.md)** para los detalles, y **[Arquitectura](docs/development/architecture.md)** para ver cómo está organizado el código.

## Contribuir

Los reportes de errores, pedidos de recomps y pull requests son bienvenidos. Empieza por [CONTRIBUTING.md](CONTRIBUTING.md). Las traducciones al español están en `shared/locales/es.json`: si ves un texto raro o sin traducir, abre un issue o un pull request.

## Créditos

- Algunas ideas de comportamiento vienen de [RecompLauncher](https://github.com/elripalda/RecompLauncher) y [Hydra](https://github.com/hydralauncher/hydra). Cerberus las implementa de nuevo desde cero.
- El catálogo de recomps combina la lista propia de Cerberus con la lista pública de [recomplauncher.com](https://recomplauncher.com). Puedes desactivar esa lista en la configuración.
- Las portadas de los clásicos vienen de [libretro-thumbnails](https://github.com/libretro-thumbnails). El arte de la comunidad viene de [SteamGridDB](https://www.steamgriddb.com), con tu propia clave de API gratuita.
- Las imágenes de consolas en Configuración › Emulación vienen de [Hydra](https://github.com/hydralauncher/hydra) (MIT) y de fotos de dominio público de Evan Amos (Wikimedia Commons); los iconos de emuladores vienen de cada proyecto. Mira `ui/emulation/LICENSE.md`.
- Fuentes: [Figtree](https://github.com/erikdkennedy/figtree) y [Archivo](https://github.com/Omnibus-Type/Archivo), bajo la SIL Open Font License 1.1.
- Cada recomp pertenece a sus desarrolladores. Apoya sus proyectos.

## Licencia

[MIT](LICENSE) © colaboradores de Cerberus Launcher
