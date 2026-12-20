import {
  FRAME_RATES,
  RESOLUTIONS,
  type EncoderId,
  type EncoderPreference,
  type FrameRate,
  type Resolution,
  type Settings,
} from '@/domain/settings';
import { Icon, SegmentedPill, SelectMenu } from '../../../components/ui';
import { ENCODER_LABELS, RESOLUTION_LABELS } from '../../../components/labels';
import { useSettingsStore } from '../../../composition';
import { SettingsCard, SettingsRow } from './SettingsCard';

const RESOLUTION_OPTIONS = RESOLUTIONS.map((value) => ({ value, label: RESOLUTION_LABELS[value] }));
const FPS_OPTIONS = FRAME_RATES.map((fps) => ({ value: String(fps) as `${FrameRate}`, label: `${fps} fps` }));

function encoderLabel(preference: EncoderPreference, available: readonly EncoderId[]): string {
  if (preference !== 'auto') return ENCODER_LABELS[preference];
  const effective = available[0];
  return effective === undefined ? 'Automatique' : ENCODER_LABELS[effective];
}

export function VideoCard({ video }: { video: Settings['video'] }) {
  const encoders = useSettingsStore((s) => s.capabilities.encoders);
  const update = (patch: Partial<Settings['video']>) => {
    void useSettingsStore.getState().update('video', patch);
  };
  const encoderOptions = [
    { value: 'auto' as const, label: 'Automatique' },
    ...encoders.map((id) => ({ value: id, label: ENCODER_LABELS[id] })),
  ];
  return (
    <SettingsCard title="Vidéo">
      <div className="divide-y divide-surface-container">
        <SettingsRow label="Résolution">
          <SegmentedPill<Resolution> ariaLabel="Résolution" options={RESOLUTION_OPTIONS} value={video.resolution} onChange={(resolution) => { update({ resolution }); }} />
        </SettingsRow>
        <SettingsRow label="Cadence">
          <SegmentedPill
            ariaLabel="Cadence"
            options={FPS_OPTIONS}
            value={`${video.frameRate}`}
            onChange={(fps) => { update({ frameRate: Number(fps) as FrameRate }); }}
          />
        </SettingsRow>
        <SettingsRow label="Encodeur" last>
          <SelectMenu<EncoderPreference>
            label="Encodeur"
            options={encoderOptions}
            value={video.encoder}
            onChange={(encoder) => { update({ encoder }); }}
            trigger={() => (
              <span className="h-9 px-gutter-lg rounded-full bg-surface border border-outline-variant hover:bg-surface-container inline-flex items-center gap-gutter-sm font-label text-label-md text-on-surface transition-colors duration-state-change ease-state-change">
                <span>{encoderLabel(video.encoder, encoders)}</span>
                <Icon name="expand_more" className="text-on-surface-variant" />
              </span>
            )}
          />
        </SettingsRow>
      </div>
    </SettingsCard>
  );
}
