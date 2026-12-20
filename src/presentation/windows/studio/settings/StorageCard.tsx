import { Button, Icon } from '../../../components/ui';
import { ports, useSettingsStore } from '../../../composition';
import { SettingsCard } from './SettingsCard';

export function StorageCard({ directory }: { directory: string }) {
  const change = async () => {
    const picked = await ports.storage.pickDirectory(directory);
    if (picked !== null) await useSettingsStore.getState().update('storage', { directory: picked });
  };
  return (
    <SettingsCard title="Stockage">
      <div className="pt-gutter-xs flex items-center justify-between gap-gutter-lg">
        <div className="flex items-center gap-gutter-sm min-w-0">
          <Icon name="folder" className="text-on-surface-variant shrink-0" />
          <span className="font-body text-body-md text-on-surface shrink-0">Dossier</span>
          <span title={directory} className="font-body text-body-md text-on-surface-variant pl-gutter-sm truncate select-text">
            {directory}
          </span>
        </div>
        <Button size="sm" className="shrink-0" onClick={() => void change()}>
          Changer
        </Button>
      </div>
    </SettingsCard>
  );
}
