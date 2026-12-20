import { useEffect } from 'react';
import { CameraVideo } from '../../components/camera/CameraVideo';
import { cx } from '../../components/cx';
import { ports, useRecordingStore, useSettingsStore } from '../../composition';

/**
 * Bulle caméra sans bordure : remplit sa fenêtre (dimensionnée par Rust)
 * et se déplace sur tout l'écran par glisser.
 */
export function WebcamApp() {
  const camera = useSettingsStore((s) => s.settings?.camera ?? null);
  const recording = useRecordingStore((s) => s.state.status !== 'idle');

  useEffect(() => {
    void useSettingsStore.getState().load();
  }, []);

  if (camera === null) return null;
  return (
    <div
      onPointerDown={(event) => {
        if (event.button === 0) void ports.windows.startDragging();
      }}
      className={cx(
        'w-screen h-screen overflow-hidden border-2 border-surface-container-lowest bg-surface-container cursor-grab active:cursor-grabbing select-none',
        'transition-[border-radius] duration-state-change ease-state-change',
        camera.shape === 'circle' ? 'rounded-full' : 'rounded-lg',
      )}
    >
      <CameraVideo enabled={camera.enabled && recording} />
    </div>
  );
}
