import { useEffect } from 'react';
import { useRecordingStore, useSettingsStore } from '../../composition';
import { Snackbar } from '../../components/ui';
import { LibraryScreen } from './library/LibraryScreen';
import { SettingsScreen } from './settings/SettingsScreen';
import { TopAppBar } from './shell/TopAppBar';
import { useStudioNavigation } from './shell/useStudioNavigation';
import { StudioScreen } from './studio/StudioScreen';
import { useCaptureSources } from './studio/useCaptureSources';
import { useRecordingShortcut } from './studio/useRecordingShortcut';

export function StudioApp() {
  const settings = useSettingsStore((s) => s.settings);
  const settingsError = useSettingsStore((s) => s.error);
  const recordingError = useRecordingStore((s) => s.error);
  const { tab, setTab } = useStudioNavigation();
  const sources = useCaptureSources(settings);
  useRecordingShortcut(settings, sources.selection);

  useEffect(() => {
    void useSettingsStore.getState().load();
  }, []);

  const error = recordingError ?? settingsError;
  return (
    <div className="h-screen w-full flex flex-col bg-surface">
      <TopAppBar tab={tab} onTabChange={setTab} />
      {settings !== null && (
        <div className="flex-1 min-h-0">
          {tab === 'studio' && <StudioScreen settings={settings} sources={sources} />}
          {tab === 'library' && <LibraryScreen />}
          {tab === 'settings' && <SettingsScreen settings={settings} />}
        </div>
      )}
      <Snackbar
        message={error}
        onDismiss={() => {
          useRecordingStore.getState().clearError();
          useSettingsStore.getState().clearError();
        }}
      />
    </div>
  );
}
