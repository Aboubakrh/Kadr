import { useEffect, useState } from 'react';
import type { Settings } from '@/domain/settings';
import { LevelMeter, Switch } from '../../../../components/ui';
import { ports, useSettingsStore } from '../../../../composition';
import { useMicrophoneLevel, useSystemAudioLevel } from '../../../../hooks/useLevel';
import { usePageVisible } from '../../../../hooks/usePageVisible';
import { RailRow } from './RailRow';

interface AudioRowProps {
  readonly icon: string;
  readonly label: string;
  readonly checked: boolean;
  readonly level: number;
  readonly disabled?: boolean;
  readonly onChange: (checked: boolean) => void;
}

function AudioRow({ icon, label, checked, level, disabled = false, onChange }: AudioRowProps) {
  return (
    <div className="flex flex-col gap-gutter-sm px-gutter-lg py-gutter-md rounded-md bg-surface border border-outline-variant">
      <RailRow icon={icon} label={label} trailing={<Switch label={label} checked={checked} disabled={disabled} onChange={onChange} />} />
      <LevelMeter level={checked ? level : 0} />
    </div>
  );
}

export function AudioBlock({ audio, systemAvailable }: { audio: Settings['audio']; systemAvailable: boolean }) {
  const visible = usePageVisible();
  const [micLabel, setMicLabel] = useState('Micro');
  const micLevel = useMicrophoneLevel(audio.microphone && visible);
  const systemLevel = useSystemAudioLevel(audio.systemAudio && systemAvailable && visible);
  const hasSignal = micLevel > 0;
  useEffect(() => {
    if (!hasSignal) return;
    void ports.media.microphoneLabel().then((label) => {
      if (label !== null) setMicLabel(label);
    });
  }, [hasSignal]);
  const update = (patch: Partial<Settings['audio']>) => {
    void useSettingsStore.getState().update('audio', patch);
  };
  return (
    <div className="flex flex-col gap-gutter-sm">
      <AudioRow icon="mic" label={micLabel} checked={audio.microphone} level={micLevel} onChange={(microphone) => { update({ microphone }); }} />
      <AudioRow
        icon="volume_up"
        label="Audio système"
        checked={audio.systemAudio && systemAvailable}
        disabled={!systemAvailable}
        level={systemLevel}
        onChange={(systemAudio) => { update({ systemAudio }); }}
      />
    </div>
  );
}
