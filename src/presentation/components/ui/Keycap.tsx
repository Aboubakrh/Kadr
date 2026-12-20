import { cx } from '../cx';

interface KeycapProps {
  readonly label: string;
  readonly listening?: boolean;
  readonly onClick?: () => void;
  readonly ariaLabel?: string;
}

const BASE = 'px-gutter-md py-1 rounded-sm bg-surface border font-mono text-mono-md text-on-surface tabular-nums';

export function Keycap({ label, listening = false, onClick, ariaLabel }: KeycapProps) {
  if (onClick === undefined) return <kbd className={cx(BASE, 'border-outline-variant')}>{label}</kbd>;
  return (
    <button
      type="button"
      onClick={onClick}
      aria-label={ariaLabel}
      aria-pressed={listening}
      className={cx(BASE, 'transition-colors duration-state-change ease-state-change', listening ? 'border-on-surface' : 'border-outline-variant hover:border-on-surface-variant')}
    >
      <kbd className="font-mono">{label}</kbd>
    </button>
  );
}
