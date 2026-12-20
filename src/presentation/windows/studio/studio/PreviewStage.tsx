import { useRef } from 'react';
import type { CaptureTarget } from '@/domain/recording';
import type { Settings } from '@/domain/settings';
import { AnnotationLayer } from '../../../components/annotation/AnnotationLayer';
import { SYSTEM_PICKER_LABEL } from '../../../components/labels';
import { Icon } from '../../../components/ui';
import { CameraBubblePreview } from './CameraBubblePreview';
import { useStudioAnnotations } from './studioAnnotations';
import { usePreviewImage } from './usePreviewImage';

interface PreviewStageProps {
  readonly settings: Settings;
  readonly target: CaptureTarget | null;
  /** Sous Wayland, pas d'aperçu : le système fait choisir la source au démarrage. */
  readonly systemPicker: boolean;
}

/** Scène 16:9 : aperçu en direct de la source, dessin d'essai et bulle caméra. */
export function PreviewStage({ settings, target, systemPicker }: PreviewStageProps) {
  const stageRef = useRef<HTMLDivElement>(null);
  const image = usePreviewImage(target);
  return (
    <div
      ref={stageRef}
      className="w-full max-w-[920px] aspect-video bg-surface-container-lowest rounded-lg border border-outline-variant relative overflow-hidden"
    >
      {image !== null ? (
        <img src={image} alt="Aperçu de la capture" className="absolute inset-0 w-full h-full object-contain pointer-events-none" />
      ) : (
        <div className="absolute inset-0 flex flex-col items-center justify-center gap-gutter-sm text-on-surface-variant">
          <Icon name={systemPicker ? 'screen_share' : 'desktop_windows'} className="text-[32px]" />
          {systemPicker && <span className="font-label text-label-md">{SYSTEM_PICKER_LABEL}</span>}
        </div>
      )}
      <AnnotationLayer store={useStudioAnnotations} annotation={settings.annotation} className="z-10" />
      <CameraBubblePreview stageRef={stageRef} camera={settings.camera} />
    </div>
  );
}
