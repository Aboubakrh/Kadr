# Kadr — Plan d'exécution

Référence visuelle unique : `design/screens/*` (prototypes Stitch) et `design/tailwind.config.js` (tokens M3 Light).

Vérification complète après chaque tâche :
`npx tsc --noEmit` · `npm run lint` · `npm run build` · `npm test` ·
`cargo check` · `cargo clippy -- -D warnings` · `cargo test` (manifest `src-tauri/Cargo.toml`).

## Phase 1 — Initialisation
- [ ] 1.1 Projet Vite + React 18 + TypeScript `strict`, ESLint (flat config), Vitest, Tailwind (tokens Stitch).
- [ ] 1.2 Projet Tauri v2 (`src-tauri`), capabilities, 3 fenêtres déclarées, sidecar FFmpeg résolu par `build.rs`.
- [ ] 1.3 Arborescence Clean Architecture front (`domain`, `application`, `infrastructure`, `presentation`) et back (`domain`, `application`, `infrastructure`, `commands`).
- [ ] 1.4 Tokens M3 Light (`presentation/theme`), polices Roboto / Roboto Mono / Material Symbols Rounded embarquées (hors ligne).

## Phase 2 — Domaine (TS + Rust) avec tests
- [ ] 2.1 `domain/annotation` : `Stroke`, `LaserPoint`, lissage Bézier quadratique par points milieux, expiration laser, historique undo.
- [ ] 2.2 `domain/recording` : machine à états `idle → recording ↔ paused → idle`, chronométrage, `RecordingConfig`, `VideoMetadata`.
- [ ] 2.3 `domain/settings` : raccourcis (parse/format d'accélérateurs), préférences vidéo, stockage, annotation, valeurs par défaut.
- [ ] 2.4 Domaine Rust miroir (serde + thiserror) : session d'enregistrement, réglages, métadonnées vidéo, erreurs typées.

## Phase 3 — Fenêtres et raccourcis (Rust)
- [ ] 3.1 `window_manager.rs` : `main`, `overlay` (plein écran, transparent, always-on-top, click-through), `webcam` (sans bordure, déplaçable).
- [ ] 3.2 `OverlayService` : modes Souris / Pinceau / Laser, zone interactive du dock en mode Souris (suivi du curseur).
- [ ] 3.3 `shortcut_adapter.rs` : enregistrement dynamique des raccourcis globaux depuis les réglages, émission d'évènements.
- [ ] 3.4 Ports et adaptateurs front : `IWindowControlPort`, bus d'évènements typé, synchronisation inter-fenêtres.

## Phase 4 — Interfaces
- [ ] 4.1 Primitives UI M3 : `SegmentedPill`, `Switch`, `IconButton`, `Keycap`, `Slider`, `LevelMeter`, `Icon`.
- [ ] 4.2 Coquille `main` (barre supérieure, navigation à onglets) + écran Studio (aperçu, bulle, outils, rail de configuration).
- [ ] 4.3 Moteur Canvas 60 FPS (pinceau lissé, laser dégradé) + fenêtre `overlay` (dock flottant, popover Réglages, sélection de zone).
- [ ] 4.4 Fenêtre `webcam` (bulle cercle/carré, tailles, déplacement) + VU-mètres (micro WebAudio, audio système FFmpeg).

## Phase 5 — Enregistrement et bibliothèque
- [ ] 5.1 `ffmpeg_encoder.rs` : détection GPU (`h264_nvenc`, `h264_qsv`, `h264_vaapi`, `h264_videotoolbox`) et repli `libx264`, pipeline unique écran + micro + audio système.
- [ ] 5.2 `RecordingService` : segments sur pause/reprise, concaténation finale, vignette, métadonnées.
- [ ] 5.3 `LibraryService` + `fs_repository.rs` : liste, renommage, découpe, suppression, export.
- [ ] 5.4 Écran Bibliothèque : lecteur, barre de lecture, découpe, recherche, liste.

## Phase 6 — Réglages et finalisation
- [ ] 6.1 Réglages persistants (JSON) : raccourcis éditables, résolution, cadence, encodeur, dossier.
- [ ] 6.2 Écran Paramètres aligné sur le prototype.
- [ ] 6.3 Audit Clean Code (règle de dépendance, DRY, < 150 lignes par composant, zéro `any`) et build vert complet.
