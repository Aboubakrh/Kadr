import { CAPTURE_MODES, type CaptureMode } from '@/domain/recording';
import type { Settings } from '@/domain/settings';
import { SegmentedPill } from '../../../../components/ui';
import { CAPTURE_MODE_LABELS } from '../../../../components/labels';
import { useRecordingStore, useSettingsStore } from '../../../../composition';
import type { CaptureSources } from '../useCaptureSources';
import { useRecordingActions } from '../useRecordingActions';
import { AudioBlock } from './AudioBlock';
import { CameraBlock } from './CameraBlock';
import { CaptureSourceRow } from './CaptureSourceRow';
import { RecordButton } from './RecordButton';

const MODES = CAPTURE_MODES.map((value) => ({ value, label: CAPTURE_MODE_LABELS[value] }));

interface ConfigurationRailProps {
  readonly settings: Settings;
  readonly sources: CaptureSources;
}

export function ConfigurationRail({ settings, sources }: ConfigurationRailProps) {
  const status = useRecordingStore((s) => s.state.status);
  const busy = useRecordingStore((s) => s.busy);
  const systemAudio = useSettingsStore((s) => s.capabilities.systemAudio);
  const { start, stop } = useRecordingActions(settings, sources.selection);
  return (
    <aside className="w-[340px] bg-surface-container-lowest border-l border-outline-variant p-gutter-xl flex flex-col justify-between shrink-0 overflow-y-auto">
      <div className="flex flex-col gap-gutter-lg">
        <SegmentedPill<CaptureMode>
          ariaLabel="Capture"
          layout="fill"
          size="rail"
          options={MODES}
          value={settings.capture.mode}
          onChange={(mode) => {
            void useSettingsStore.getState().update('capture', { mode });
          }}
        />
        <CaptureSourceRow mode={settings.capture.mode} sources={sources} />
        <CameraBlock camera={settings.camera} />
        <AudioBlock audio={settings.audio} systemAvailable={systemAudio} />
      </div>
      <div className="pt-gutter-xl">
        <RecordButton
          recording={status !== 'idle'}
          busy={busy}
          onStart={() => {
            void start();
          }}
          onStop={() => {
            void stop();
          }}
        />
      </div>
    </aside>
  );
}
