import type { ReactNode } from 'react';
import { cx, STATE_TRANSITION } from '../cx';

export interface SegmentOption<T extends string> {
  readonly value: T;
  readonly label: ReactNode;
  readonly ariaLabel?: string;
}

type Layout = 'inline' | 'fill' | 'grid';
type Size = 'tab' | 'rail' | 'compact' | 'setting' | 'popover' | 'dock';
type Tone = 'secondary' | 'primary' | 'raised';

interface SegmentedPillProps<T extends string> {
  readonly options: readonly SegmentOption<T>[];
  readonly value: T | null;
  readonly onChange: (value: T) => void;
  readonly ariaLabel: string;
  readonly role?: 'radiogroup' | 'tablist';
  readonly layout?: Layout;
  readonly size?: Size;
  readonly tone?: Tone | ((value: T) => Tone);
  readonly bordered?: boolean;
  /** Sans fond ni marge interne (segments du dock). */
  readonly transparent?: boolean;
  readonly disabled?: boolean;
}

const LAYOUTS: Record<Layout, string> = {
  inline: 'inline-flex items-center',
  fill: 'w-full flex items-center',
  grid: 'w-full grid grid-cols-3',
};

const SIZES: Record<Size, string> = {
  tab: 'px-gutter-lg py-1.5 text-label-md',
  rail: 'flex-auto py-1.5 px-gutter-md text-label-sm text-center',
  compact: 'py-1 px-gutter-sm text-label-sm text-center',
  setting: 'px-gutter-md py-1 text-label-md',
  popover: 'py-1 text-label-md text-center',
  dock: 'inline-flex items-center justify-center h-9 px-gutter-md text-label-md whitespace-nowrap',
};

const ACTIVE: Record<Tone, string> = {
  secondary: 'bg-secondary-container text-on-secondary-container',
  primary: 'bg-primary-container text-on-primary-container',
  raised: 'bg-surface-container-lowest border border-outline-variant text-on-surface',
};

/** Pilule segmentée M3 : onglets de navigation ou choix exclusifs. */
export function SegmentedPill<T extends string>({
  options,
  value,
  onChange,
  ariaLabel,
  role = 'radiogroup',
  layout = 'inline',
  size = 'setting',
  tone = 'secondary',
  bordered = true,
  transparent = false,
  disabled = false,
}: SegmentedPillProps<T>) {
  const isTab = role === 'tablist';
  return (
    <div
      role={role}
      aria-label={ariaLabel}
      className={cx(LAYOUTS[layout], 'rounded-full gap-gutter-xs', !transparent && 'p-1 bg-surface-container', bordered && 'border border-outline-variant')}
    >
      {options.map((option) => {
        const selected = option.value === value;
        const activeTone = typeof tone === 'function' ? tone(option.value) : tone;
        return (
          <button
            key={option.value}
            type="button"
            role={isTab ? 'tab' : 'radio'}
            aria-selected={isTab ? selected : undefined}
            aria-checked={isTab ? undefined : selected}
            aria-label={option.ariaLabel}
            tabIndex={selected ? 0 : -1}
            disabled={disabled}
            onClick={() => {
              onChange(option.value);
            }}
            className={cx(
              'rounded-full font-label disabled:opacity-40',
              STATE_TRANSITION,
              SIZES[size],
              selected ? ACTIVE[activeTone] : cx('text-on-surface-variant hover:text-on-surface', size === 'dock' && 'hover:bg-surface-container'),
            )}
          >
            {option.label}
          </button>
        );
      })}
    </div>
  );
}
