import { useRef } from 'react';
import type { CaptureTarget } from '@/domain/recording';
import type { Settings } from '@/domain/settings';
import { AnnotationLayer } from '../../../components/annotation/AnnotationLayer';
import { Icon } from '../../../components/ui';
import { CameraBubblePreview } from './CameraBubblePreview';
import { useStudioAnnotations } from './studioAnnotations';
import { usePreviewImage } from './usePreviewImage';

interface PreviewStageProps {
  readonly settings: Settings;
  readonly target: CaptureTarget | null;
}

/** Scène 16:9 : aperçu en direct de la source, dessin d'essai et bulle caméra. */
export function PreviewStage({ settings, target }: PreviewStageProps) {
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
        <div className="absolute inset-0 flex items-center justify-center text-on-surface-variant">
          <Icon name="desktop_windows" className="text-[32px]" />
        </div>
      )}
      <AnnotationLayer store={useStudioAnnotations} annotation={settings.annotation} className="z-10" />
      <CameraBubblePreview stageRef={stageRef} camera={settings.camera} />
    </div>
  );
}
