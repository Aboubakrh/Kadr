import { useEffect } from 'react';
import { AnnotationLayer } from '../../components/annotation/AnnotationLayer';
import { useRecordingStore, useSettingsStore } from '../../composition';
import { ControlDock } from './dock/ControlDock';
import { useOverlayAnnotations } from './overlayAnnotations';
import { RegionSelector } from './RegionSelector';
import { useInteractiveRegions } from './useInteractiveRegions';
import { useOverlayShortcuts } from './useOverlayShortcuts';

/** Calque plein écran transparent : sélection de zone, puis dessin et dock. */
export function OverlayApp() {
  const settings = useSettingsStore((s) => s.settings);
  const phase = useRecordingStore((s) => s.overlay.phase);
  const recording = phase === 'recording';
  const rootRef = useInteractiveRegions<HTMLDivElement>(recording);
  useOverlayShortcuts(recording);

  useEffect(() => {
    void useSettingsStore.getState().load();
  }, []);
  useEffect(() => {
    if (phase === 'hidden') useOverlayAnnotations.getState().clear();
  }, [phase]);

  if (settings === null) return null;
  return (
    <div ref={rootRef} className="fixed inset-0 overflow-hidden">
      {phase === 'selecting' && <RegionSelector settings={settings} />}
      {recording && (
        <>
          <AnnotationLayer store={useOverlayAnnotations} annotation={settings.annotation} />
          <ControlDock settings={settings} />
        </>
      )}
    </div>
  );
}
