import type { Settings } from '@/domain/settings';
import { SYSTEM_PICKER_LABEL } from '../../../../components/labels';
import { SelectMenu, type MenuOption } from '../../../../components/ui';
import type { CaptureSources } from '../useCaptureSources';
import { RailRow } from './RailRow';

interface CaptureSourceRowProps {
  readonly mode: Settings['capture']['mode'];
  readonly sources: CaptureSources;
}

const dimensions = (w: number, h: number) => `${w} x ${h}`;
const FRAME = 'px-gutter-lg py-gutter-md rounded-md bg-surface border border-outline-variant';

/** Ligne tonale « Écran 1 · 1920 x 1080 » : choix de l'écran ou de la fenêtre. */
export function CaptureSourceRow({ mode, sources }: CaptureSourceRowProps) {
  const isWindow = mode === 'window';
  if (isWindow && sources.systemPicker) {
    return (
      <div className={FRAME}>
        <RailRow icon="web_asset" label={SYSTEM_PICKER_LABEL} />
      </div>
    );
  }
  const options: MenuOption<string>[] = isWindow
    ? sources.windows.map((w) => ({ value: w.id, label: w.title, detail: dimensions(w.bounds.width, w.bounds.height) }))
    : sources.monitors.map((m) => ({ value: m.id, label: m.name, detail: dimensions(m.bounds.width, m.bounds.height) }));
  const current = isWindow ? sources.window : sources.monitor;
  const label = isWindow ? (sources.window?.title ?? 'Choisir une fenêtre') : (sources.monitor?.name ?? 'Aucun écran');
  return (
    <SelectMenu
      label={isWindow ? 'Fenêtre' : 'Écran'}
      options={options}
      value={current?.id ?? null}
      emptyText="Aucune fenêtre disponible"
      onOpen={isWindow ? sources.refreshWindows : undefined}
      onChange={isWindow ? sources.selectWindow : sources.selectMonitor}
      trigger={() => (
        <div className={`${FRAME} hover:bg-surface-container transition-colors duration-state-change ease-state-change`}>
          <RailRow
            icon={isWindow ? 'web_asset' : 'desktop_windows'}
            label={label}
            trailing={
              current !== null && (
                <span className="font-label text-label-md text-on-surface-variant tabular-nums shrink-0">
                  {dimensions(current.bounds.width, current.bounds.height)}
                </span>
              )
            }
          />
        </div>
      )}
    />
  );
}
