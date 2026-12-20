# Kadr — Plan d'exécution

Référence visuelle unique : `design/screens/*` (prototypes Stitch) et `design/tailwind.config.js` (tokens M3 Light).

Vérification complète après chaque tâche :
`npx tsc --noEmit` · `npm run lint` · `npm run build` · `npm test` ·
`cargo check` · `cargo clippy -- -D warnings` · `cargo test` (manifest `src-tauri/Cargo.toml`).

## Phase 1 — Initialisation
- [x] 1.1 Projet Vite + React 18 + TypeScript `strict`, ESLint (flat config), Vitest, Tailwind (tokens Stitch).
  - `package.json`, `tsconfig.json` (strict, exactOptionalPropertyTypes, noUncheckedIndexedAccess), `eslint.config.js` (strictTypeChecked, max-lines 150, règles de couches), `vite.config.ts` multi-entrées, `tailwind.config.ts`.
- [x] 1.2 Projet Tauri v2 (`src-tauri`), capabilities, 3 fenêtres déclarées, sidecar FFmpeg résolu par `build.rs`.
  - `src-tauri/tauri.conf.json` (main/overlay/webcam, CSP, asset protocol, externalBin), `capabilities/default.json`, `build.rs` (copie ffmpeg depuis PATH ou `KADR_FFMPEG`), icônes.
- [x] 1.3 Arborescence Clean Architecture front (`domain`, `application`, `infrastructure`, `presentation`) et back (`domain`, `application`, `infrastructure`, `commands`).
  - `src/{domain,application,infrastructure,presentation}`, `src-tauri/src/{domain,application,infrastructure,commands}`, composition dans `presentation/composition.ts` et `bootstrap.rs`.
- [x] 1.4 Tokens M3 Light (`presentation/theme`), polices Roboto / Roboto Mono / Material Symbols Rounded embarquées (hors ligne).
  - `presentation/theme/tokens.ts` → Tailwind, `global.css` (@fontsource latin, material-symbols rounded).

## Phase 2 — Domaine (TS + Rust) avec tests
- [x] 2.1 `domain/annotation` : `Stroke`, `LaserPoint`, lissage Bézier quadratique par points milieux, expiration laser, historique undo.
  - `domain/annotation/{stroke,smoothing,laser,history,palette,tool}.ts` + tests Vitest.
- [x] 2.2 `domain/recording` : machine à états `idle → recording ↔ paused → idle`, chronométrage, `RecordingConfig`, `VideoMetadata`.
  - `domain/recording/{state,format,video,config}.ts` + tests (transitions invalides, durées, tailles).
- [x] 2.3 `domain/settings` : raccourcis (parse/format d'accélérateurs), préférences vidéo, stockage, annotation, valeurs par défaut.
  - `domain/settings/{shortcuts,settings}.ts` : accélérateurs, conflits, `patchSettings`, tailles caméra.
- [x] 2.4 Domaine Rust miroir (serde + thiserror) : session d'enregistrement, réglages, métadonnées vidéo, erreurs typées.
  - `src-tauri/src/domain/*` (recording, settings::validate, encoder, video, overlay, capture, error) + tests.

## Phase 3 — Fenêtres et raccourcis (Rust)
- [x] 3.1 `window_manager.rs` : `main`, `overlay` (plein écran, transparent, always-on-top, click-through), `webcam` (sans bordure, déplaçable).
  - `infrastructure/window_manager.rs` : géométrie overlay par moniteur, bulle webcam ancrée, `set_ignore_cursor_events`.
- [x] 3.2 `OverlayService` : modes Souris / Pinceau / Laser, zone interactive du dock en mode Souris (suivi du curseur).
  - `application/overlay_service.rs` + thread de suivi curseur (33 ms) dans `bootstrap.rs`, `domain/overlay::should_pass_through`.
- [x] 3.3 `shortcut_adapter.rs` : enregistrement dynamique des raccourcis globaux depuis les réglages, émission d'évènements.
  - `infrastructure/shortcut_adapter.rs` + `application/shortcut_coordinator.rs` (raccourcis d'annotation actifs seulement pendant l'enregistrement).
- [x] 3.4 Ports et adaptateurs front : `IWindowControlPort`, bus d'évènements typé, synchronisation inter-fenêtres.
  - `application/ports/*`, `infrastructure/tauri/ipc.ts` (contrat typé commandes/évènements), adaptateurs Tauri, `useInteractiveRegions`.

## Phase 4 — Interfaces
- [x] 4.1 Primitives UI M3 : `SegmentedPill`, `Switch`, `IconButton`, `Keycap`, `Slider`, `LevelMeter`, `Icon`.
  - `presentation/components/ui/*` (SegmentedPill, Switch, IconButton, Keycap, Slider, LevelMeter, SelectMenu, Snackbar, Icon).
- [x] 4.2 Coquille `main` (barre supérieure, navigation à onglets) + écran Studio (aperçu, bulle, outils, rail de configuration).
  - `windows/studio/shell/*`, `windows/studio/studio/*` (PreviewStage, CameraBubblePreview, rail de configuration).
- [x] 4.3 Moteur Canvas 60 FPS (pinceau lissé, laser dégradé) + fenêtre `overlay` (dock flottant, popover Réglages, sélection de zone).
  - `infrastructure/canvas/{AnnotationEngine,renderer}.ts`, `windows/overlay/*` (ControlDock, ToolsPopover, RegionSelector).
- [x] 4.4 Fenêtre `webcam` (bulle cercle/carré, tailles, déplacement) + VU-mètres (micro WebAudio, audio système FFmpeg).
  - `windows/webcam/WebcamApp.tsx`, `BrowserMediaAdapter` (RMS AnalyserNode), `infrastructure/audio_meter.rs` (astats).

## Phase 5 — Enregistrement et bibliothèque
- [x] 5.1 `ffmpeg_encoder.rs` : détection GPU (`h264_nvenc`, `h264_qsv`, `h264_vaapi`, `h264_videotoolbox`) et repli `libx264`, pipeline unique écran + micro + audio système.
  - `infrastructure/ffmpeg_encoder.rs` (détection `-encoders` + encodage test lavfi), `ffmpeg_command.rs` (x11grab/gdigrab/avfoundation, amix) + tests.
- [x] 5.2 `RecordingService` : segments sur pause/reprise, concaténation finale, vignette, métadonnées.
  - `application/recording_service.rs` : segments mkv, arrêt par `q`, concat `-c copy` → mp4 faststart, vignette JPEG, rollback.
- [x] 5.3 `LibraryService` + `fs_repository.rs` : liste, renommage, découpe, suppression, export.
  - `application/library_service.rs`, `infrastructure/fs_repository.rs` (sidecar JSON, tests tempfile), découpe ré-encodée.
- [x] 5.4 Écran Bibliothèque : lecteur, barre de lecture, découpe, recherche, liste.
  - `windows/studio/library/*` : VideoPlayer, PlaybackBar, TrimRail, EditableTitle, RecordingList (recherche).

## Phase 6 — Réglages et finalisation
- [x] 6.1 Réglages persistants (JSON) : raccourcis éditables, résolution, cadence, encodeur, dossier.
  - `application/settings_service.rs` (validation, observateurs), persistance JSON dans `fs_repository.rs`.
- [x] 6.2 Écran Paramètres aligné sur le prototype.
  - `windows/studio/settings/*` : ShortcutsCard (capture d'accord, conflits), VideoCard, StorageCard.
- [x] 6.3 Audit Clean Code (règle de dépendance, DRY, < 150 lignes par composant, zéro `any`) et build vert complet.
  - Aucun `any`/`@ts-ignore`/TODO, imports de couches contrôlés par ESLint, fichiers TS ≤ 150 lignes ; tsc, lint, build, 34 tests Vitest, cargo check, clippy -D warnings, 42 tests Rust : vert.

## Phase 7 — Compatibilité Wayland
- [x] 7.1 Portail `ScreenCast` (ashpd) : sélecteur du système, session ouverte pour tout l'enregistrement, nouvelle connexion PipeWire par segment.
  - `infrastructure/portal/{screencast,pipeline,segment}.rs`, `MediaEngine::{capture_backend, open_capture, close_capture}`, `CaptureTarget::Window { window_id: None }`.
- [x] 7.2 Chaîne GStreamer → FFmpeg : `pipewiresrc` en YUV4MPEG dans un tube lu par FFmpeg sur `/dev/fd/3` (arrêt par `q`), recadrage en fractions, taille réelle lue dans la vidéo.
  - `ffmpeg_command.rs` (`Crop`, `portal_video_input`, `parse_video_size`), test d'intégration réel (`cargo test -- --ignored`).
- [x] 7.3 Calque : zones de saisie natives GTK sous Linux (plus de suivi du curseur), fenêtres via XWayland.
  - `domain/overlay::pointer_capture`, `infrastructure/{input_shape,platform}.rs`, `OverlayService::refresh`.
- [x] 7.4 Studio : capacité `captureBackend`, source « Choisie au démarrage », aperçu désactivé sous Wayland ; détection audio Linux vérifiée par ouverture réelle.
