import { formatAccelerator, SHORTCUT_ACTIONS, type ShortcutMap } from '@/domain/settings';
import { Keycap } from '../../../components/ui';
import { SHORTCUT_LABELS } from '../../../components/labels';
import { SettingsCard, SettingsRow } from './SettingsCard';
import { useShortcutCapture } from './useShortcutCapture';

export function ShortcutsCard({ shortcuts }: { shortcuts: ShortcutMap }) {
  const { listening, conflict, toggle } = useShortcutCapture(shortcuts);
  return (
    <SettingsCard title="Raccourcis">
      <div className="divide-y divide-surface-container">
        {SHORTCUT_ACTIONS.map((action, index) => (
          <SettingsRow key={action} label={SHORTCUT_LABELS[action]} last={index === SHORTCUT_ACTIONS.length - 1}>
            <div className="flex items-center gap-gutter-md">
              {listening === action && conflict !== null && <span className="font-body text-body-sm text-primary">{conflict}</span>}
              <Keycap
                label={listening === action ? 'Appuyez sur une touche' : formatAccelerator(shortcuts[action])}
                listening={listening === action}
                ariaLabel={`Modifier le raccourci ${SHORTCUT_LABELS[action]}`}
                onClick={() => {
                  toggle(action);
                }}
              />
            </div>
          </SettingsRow>
        ))}
      </div>
    </SettingsCard>
  );
}
