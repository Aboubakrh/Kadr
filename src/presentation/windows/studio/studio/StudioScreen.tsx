import type { CaptureTarget } from '@/domain/recording';
import type { Settings } from '@/domain/settings';
import { ConfigurationRail } from './rail/ConfigurationRail';
import { PreviewStage } from './PreviewStage';
import { ToolReadinessPill } from './ToolReadinessPill';
import type { CaptureSources } from './useCaptureSources';

interface StudioScreenProps {
  readonly settings: Settings;
  readonly sources: CaptureSources;
}

function previewTarget(settings: Settings, sources: CaptureSources): CaptureTarget | null {
  if (sources.systemPicker) return null;
  if (settings.capture.mode === 'window' && sources.window !== null) return { kind: 'window', windowId: sources.window.id };
  return sources.monitor === null ? null : { kind: 'screen', monitorId: sources.monitor.id };
}

export function StudioScreen({ settings, sources }: StudioScreenProps) {
  return (
    <div className="h-full grid grid-cols-[1fr_340px] min-h-0">
      <main className="bg-surface p-gutter-2xl flex flex-col items-center justify-center gap-gutter-lg min-w-0">
        <PreviewStage settings={settings} target={previewTarget(settings, sources)} systemPicker={sources.systemPicker} />
        <ToolReadinessPill tool={settings.annotation.tool} />
      </main>
      <ConfigurationRail settings={settings} sources={sources} />
    </div>
  );
}
