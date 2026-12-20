import type { RefObject } from 'react';
import type { Settings } from '@/domain/settings';
import { CameraVideo } from '../../../components/camera/CameraVideo';
import { cx } from '../../../components/cx';
import { useSettingsStore } from '../../../composition';
import { usePageVisible } from '../../../hooks/usePageVisible';
import { useBubbleDrag } from './useBubbleDrag';

const PREVIEW_SIZE = 136;
const PREVIEW_MARGIN = 16;

interface CameraBubblePreviewProps {
  readonly stageRef: RefObject<HTMLDivElement | null>;
  readonly camera: Settings['camera'];
}

/** Bulle caméra déplaçable : sa place dans l'aperçu fixe celle de la bulle à l'écran. */
export function CameraBubblePreview({ stageRef, camera }: CameraBubblePreviewProps) {
  const visible = usePageVisible();
  const { style, handlers } = useBubbleDrag({
    stageRef,
    size: PREVIEW_SIZE,
    margin: PREVIEW_MARGIN,
    anchor: camera.anchor,
    onDrop: (anchor) => {
      void useSettingsStore.getState().update('camera', { anchor });
    },
  });
  return (
    <div
      {...handlers}
      style={style}
      className={cx(
        'absolute border-2 border-surface-container-lowest overflow-hidden bg-surface-container shadow-bubble z-20 cursor-grab active:cursor-grabbing select-none touch-none',
        'transition-[border-radius,opacity] duration-state-change ease-state-change',
        camera.shape === 'circle' ? 'rounded-full' : 'rounded-lg',
        !camera.enabled && 'opacity-0 pointer-events-none',
      )}
    >
      <CameraVideo enabled={camera.enabled && visible} />
    </div>
  );
}
