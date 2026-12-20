import type { Settings } from '@/domain/settings';
import { ShortcutsCard } from './ShortcutsCard';
import { StorageCard } from './StorageCard';
import { VideoCard } from './VideoCard';

export function SettingsScreen({ settings }: { settings: Settings }) {
  return (
    <main className="h-full overflow-y-auto bg-surface py-10 px-gutter-xl">
      <div className="w-full max-w-[720px] mx-auto flex flex-col gap-gutter-xl">
        <ShortcutsCard shortcuts={settings.shortcuts} />
        <VideoCard video={settings.video} />
        <StorageCard directory={settings.storage.directory} />
      </div>
    </main>
  );
}
