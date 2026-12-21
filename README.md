# Kadr

Enregistreur d'écran de bureau (Tauri v2 + React/TypeScript) : bulle webcam flottante, calque d'annotation en direct (pinceau lissé, pointeur laser) et bibliothèque avec découpe et export.

## Prérequis

- Node.js 20+ et Rust stable.
- FFmpeg dans le `PATH` (ou chemin dans `KADR_FFMPEG`) : `build.rs` le copie comme sidecar `src-tauri/binaries/ffmpeg-<triple>`.
- Linux : `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`.
- Linux sous Wayland, en plus : `gstreamer1.0-tools`, `gstreamer1.0-pipewire` et le portail de votre bureau (`xdg-desktop-portal-gnome`, `-kde` ou `-wlr`, en général déjà installé).

## Commandes

```bash
npm install
```

```bash
npm run tauri dev
```

```bash
npm run tauri build
```

Vérification complète : `npx tsc --noEmit`, `npm run lint`, `npm run build`, `npm test`, puis `cargo check`, `cargo clippy -- -D warnings` et `cargo test` avec `--manifest-path src-tauri/Cargo.toml`.

## Architecture

| Couche | Front (`src/`) | Back (`src-tauri/src/`) |
| --- | --- | --- |
| Domaine | annotation, recording, settings (pur, testé) | recording, settings, encoder, video, overlay, capture |
| Application | ports, stores Zustand, cas d'usage | services (enregistrement, bibliothèque, réglages, overlay, raccourcis) |
| Infrastructure | adaptateurs Tauri, moteur Canvas, médias navigateur | FFmpeg, fenêtres, raccourcis globaux, système de fichiers, énumération des fenêtres |
| Présentation / Commandes | fenêtres `studio`, `overlay`, `webcam` | commandes IPC |

Les dépendances pointent vers le domaine ; ESLint interdit les imports inverses. Les compositions se font dans `presentation/composition.ts` et `bootstrap.rs`.

Fenêtres : `main` (Studio, Bibliothèque, Paramètres), `overlay` (plein écran transparent, clics traversants en mode Souris sauf sur le dock), `webcam` (bulle sans bordure déplaçable).

Enregistrement : un seul processus FFmpeg par segment (écran + micro + audio système mixés), encodeur matériel détecté (`h264_nvenc`, `h264_qsv`, `h264_vaapi`, `h264_videotoolbox`) avec repli `libx264`, segments concaténés sans ré-encodage à l'arrêt.

## Wayland

Kadr détecte une session Wayland (`WAYLAND_DISPLAY`) et change de méthode de capture :

- au clic sur « Enregistrer », le système affiche sa fenêtre de partage d'écran ; on y choisit l'écran (modes Écran entier et Zone) ou la fenêtre (mode Fenêtre) ;
- le flux PipeWire du portail est lu par GStreamer (`pipewiresrc`), puis encodé par FFmpeg comme en X11, avec le micro et l'audio système ;
- les fenêtres de Kadr passent par XWayland (`GDK_BACKEND=x11`, sauf si vous l'avez déjà défini) pour garder le calque et la bulle au premier plan ;
- le calque laisse passer les clics grâce à une zone de saisie limitée au dock, sans suivi du curseur (identique sous X11).

## Mesurer la fluidité sous Windows

Lancez une animation à l'écran (une vidéo en lecture, par exemple), puis :

```powershell
cd src-tauri
cargo test --lib windows_capture_bench -- --ignored --nocapture
```

Le test enregistre 8 s par duplication du bureau (`ddagrab`), puis 8 s par `gdigrab`, et affiche les images par seconde obtenues (`[bench] ...`). Il échoue si `ddagrab` ne tient pas 90 % de la cadence de 60 i/s. L'intégration continue (`.github/workflows/windows-capture.yml`) le lance sur chaque envoi, sur une machine Windows sans carte graphique : seul le repli sur `gdigrab` y est vérifié.

## Limites connues

- Wayland : pas d'aperçu en direct dans le Studio (il faudrait ouvrir le partage d'écran en permanence) ; en mode Zone, choisissez dans la fenêtre du système l'écran sur lequel la zone a été tracée.
- Wayland : les raccourcis globaux ne fonctionnent que lorsqu'une fenêtre de Kadr a le focus ; les boutons du dock restent disponibles.
- Windows : capture par duplication du bureau (`ddagrab`, FFmpeg 6.1 ou plus récent), copiée par la carte graphique pour rester fluide à 60 i/s ; repli automatique sur `gdigrab`, plus lent, si l'écran dépend d'une autre carte graphique ou que la zone chevauche deux écrans. Son par `dshow`. macOS (`avfoundation`) : non compilé ici.
- L'audio système demande un périphérique de bouclage : moniteur PulseAudio/PipeWire sous Linux, « Mixage stéréo » sous Windows, BlackHole sous macOS.
