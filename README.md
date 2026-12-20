# Kadr

Enregistreur d'écran de bureau (Tauri v2 + React/TypeScript) : bulle webcam flottante, calque d'annotation en direct (pinceau lissé, pointeur laser) et bibliothèque avec découpe et export.

## Prérequis

- Node.js 20+ et Rust stable.
- FFmpeg dans le `PATH` (ou chemin dans `KADR_FFMPEG`) : `build.rs` le copie comme sidecar `src-tauri/binaries/ffmpeg-<triple>`.
- Linux : `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`, serveur X11 (ou XWayland).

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

## Limites connues

- Linux : la capture utilise `x11grab`, une session Wayland pure n'est pas prise en charge.
- Le code Windows (`gdigrab`, `dshow`) et macOS (`avfoundation`) n'a été compilé et testé que sous Linux.
- L'audio système demande un périphérique de bouclage : moniteur PulseAudio/PipeWire sous Linux, « Mixage stéréo » sous Windows, BlackHole sous macOS.
