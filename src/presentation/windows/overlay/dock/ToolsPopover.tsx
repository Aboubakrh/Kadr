import { BRUSH_WIDTH_MAX, BRUSH_WIDTH_MIN, LASER_LIFETIMES_MS } from '@/domain/annotation';
import { formatSeconds } from '@/domain/recording';
import { CAMERA_SIZE_PX, CAMERA_SIZES, type CameraSize, type Settings } from '@/domain/settings';
import { ColorSwatches, SegmentedPill, Slider } from '../../../components/ui';
import { CAMERA_SIZE_LABELS } from '../../../components/labels';
import { useSettingsStore } from '../../../composition';
import { PopoverSection } from './PopoverSection';
import { BrushPreview } from './BrushPreview';

const LASER_OPTIONS = LASER_LIFETIMES_MS.map((ms) => ({ value: String(ms), label: formatSeconds(ms / 1000) }));
const SIZE_OPTIONS = CAMERA_SIZES.map((value) => ({ value, label: CAMERA_SIZE_LABELS[value] }));

/** Réglages contextuels : pinceau, durée du laser, taille de la caméra. */
export function ToolsPopover({ settings }: { settings: Settings }) {
  const { annotation, camera } = settings;
  const store = useSettingsStore.getState();
  return (
    <div
      data-interactive
      role="dialog"
      aria-label="Réglages"
      className="absolute bottom-16 right-0 w-80 bg-surface-container-lowest rounded-lg border border-outline-variant shadow-popover p-5 flex flex-col divide-y divide-surface-container"
    >
      <PopoverSection icon="brush" title="Pinceau" value={`${annotation.brushWidth} px`} className="pb-gutter-lg">
        <div className="flex items-center gap-gutter-md">
          <Slider
            label="Pinceau"
            min={BRUSH_WIDTH_MIN}
            max={BRUSH_WIDTH_MAX}
            value={annotation.brushWidth}
            valueText={`${annotation.brushWidth} px`}
            onChange={(brushWidth) => void store.update('annotation', { brushWidth })}
          />
          <BrushPreview color={annotation.color} width={annotation.brushWidth} />
        </div>
        <ColorSwatches variant="popover" value={annotation.color} onChange={(color) => void store.update('annotation', { color })} />
      </PopoverSection>
      <PopoverSection icon="adjust" title="Laser" value={formatSeconds(annotation.laserLifetimeMs / 1000)} className="py-gutter-lg">
        <SegmentedPill
          ariaLabel="Durée"
          layout="grid"
          size="popover"
          tone="primary"
          bordered={false}
          options={LASER_OPTIONS}
          value={String(annotation.laserLifetimeMs)}
          onChange={(ms) => void store.update('annotation', { laserLifetimeMs: Number(ms) })}
        />
      </PopoverSection>
      <PopoverSection icon="videocam" title="Caméra" value={`${CAMERA_SIZE_PX[camera.size]} px`} className="pt-gutter-lg">
        <SegmentedPill<CameraSize>
          ariaLabel="Taille"
          layout="grid"
          size="popover"
          tone="raised"
          bordered={false}
          options={SIZE_OPTIONS}
          value={camera.size}
          onChange={(size) => void store.update('camera', { size })}
        />
      </PopoverSection>
    </div>
  );
}
