import { useCallback, useEffect, useMemo, useState } from 'react';
import type { CaptureSelection } from '@/application/useCases';
import type { MonitorInfo, WindowInfo } from '@/domain/recording';
import type { Settings } from '@/domain/settings';
import { ports, useSettingsStore } from '../../../composition';

export interface CaptureSources {
  readonly monitors: readonly MonitorInfo[];
  readonly windows: readonly WindowInfo[];
  readonly monitor: MonitorInfo | null;
  readonly window: WindowInfo | null;
  readonly selection: CaptureSelection;
  readonly selectMonitor: (id: string) => void;
  readonly selectWindow: (id: string) => void;
  readonly refreshWindows: () => void;
}

/** Écrans et fenêtres disponibles ; l'écran choisi est mémorisé dans les réglages. */
export function useCaptureSources(settings: Settings | null): CaptureSources {
  const [monitors, setMonitors] = useState<readonly MonitorInfo[]>([]);
  const [windows, setWindows] = useState<readonly WindowInfo[]>([]);
  const [windowId, setWindowId] = useState<string | null>(null);

  useEffect(() => {
    void ports.capture.listMonitors().then(setMonitors);
  }, []);

  const refreshWindows = useCallback(() => {
    void ports.capture.listWindows().then(setWindows);
  }, []);

  useEffect(() => {
    if (settings?.capture.mode === 'window') refreshWindows();
  }, [settings?.capture.mode, refreshWindows]);

  const wantedMonitor = settings?.capture.monitorId ?? null;
  const monitor = monitors.find((m) => m.id === wantedMonitor) ?? monitors[0] ?? null;
  const window = windows.find((w) => w.id === windowId) ?? null;

  const selection = useMemo<CaptureSelection>(
    () => ({ monitorId: monitor?.id ?? null, windowId: window?.id ?? null }),
    [monitor?.id, window?.id],
  );

  return {
    monitors,
    windows,
    monitor,
    window,
    selection,
    selectMonitor: (id) => {
      void useSettingsStore.getState().update('capture', { monitorId: id });
    },
    selectWindow: setWindowId,
    refreshWindows,
  };
}
