import type { CameraShape, Settings } from '@/domain/settings';
import { SegmentedPill, Switch, type SegmentOption } from '../../../../components/ui';
import { useSettingsStore } from '../../../../composition';
import { RailRow } from './RailRow';

type CameraFormat = CameraShape | 'hidden';

const FORMATS: readonly SegmentOption<CameraFormat>[] = [
  { value: 'circle', label: 'Cercle' },
  { value: 'square', label: 'Carré' },
  { value: 'hidden', label: 'Masquée' },
];

interface CameraBlockProps {
  readonly camera: Settings['camera'];
}

export function CameraBlock({ camera }: CameraBlockProps) {
  const update = (patch: Partial<Settings['camera']>) => {
    void useSettingsStore.getState().update('camera', patch);
  };
  const format: CameraFormat = camera.enabled ? camera.shape : 'hidden';
  return (
    <div className="flex flex-col gap-gutter-md p-gutter-md rounded-md bg-surface border border-outline-variant">
      <div className="px-gutter-xs">
        <RailRow
          icon="videocam"
          label="Caméra"
          trailing={
            <Switch
              label="Caméra"
              checked={camera.enabled}
              onChange={(enabled) => {
                update({ enabled });
              }}
            />
          }
        />
      </div>
      <SegmentedPill
        ariaLabel="Format"
        layout="grid"
        size="compact"
        options={FORMATS}
        value={format}
        onChange={(next) => {
          update(next === 'hidden' ? { enabled: false } : { enabled: true, shape: next });
        }}
      />
    </div>
  );
}
