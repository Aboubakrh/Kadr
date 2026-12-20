import { cx } from '../cx';

interface SwitchProps {
  readonly checked: boolean;
  readonly onChange: (checked: boolean) => void;
  readonly label: string;
  readonly disabled?: boolean;
}

const TRANSITION = 'duration-state-change ease-state-change';

export function Switch({ checked, onChange, label, disabled = false }: SwitchProps) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      disabled={disabled}
      onClick={() => {
        onChange(!checked);
      }}
      className={cx(
        'relative inline-flex h-6 w-11 shrink-0 cursor-pointer items-center rounded-full p-0.5 transition-colors disabled:cursor-not-allowed disabled:opacity-40',
        TRANSITION,
        checked ? 'bg-on-surface' : 'bg-surface-container border border-outline-variant',
      )}
    >
      <span
        className={cx(
          'inline-block h-5 w-5 rounded-full transition-transform',
          TRANSITION,
          checked ? 'translate-x-5 bg-surface-container-lowest' : 'translate-x-0 bg-on-surface-variant',
        )}
      />
    </button>
  );
}
