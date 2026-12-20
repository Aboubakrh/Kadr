import { useCallback, useRef, useState, type ReactNode } from 'react';
import { useDismiss } from '../../hooks/useDismiss';
import { cx, STATE_TRANSITION } from '../cx';
import { Icon } from './Icon';

export interface MenuOption<T extends string> {
  readonly value: T;
  readonly label: string;
  readonly detail?: string;
}

interface SelectMenuProps<T extends string> {
  readonly options: readonly MenuOption<T>[];
  readonly value: T | null;
  readonly onChange: (value: T) => void;
  readonly label: string;
  /** Déclencheur : reçoit l'état d'ouverture. */
  readonly trigger: (open: boolean) => ReactNode;
  readonly align?: 'start' | 'end';
  readonly emptyText?: string;
  readonly onOpen?: (() => void) | undefined;
}

/** Menu déroulant M3 ancré sous son déclencheur. */
export function SelectMenu<T extends string>({ options, value, onChange, label, trigger, align = 'end', emptyText, onOpen }: SelectMenuProps<T>) {
  const [open, setOpen] = useState(false);
  const ref = useRef<HTMLDivElement>(null);
  const close = useCallback(() => {
    setOpen(false);
  }, []);
  useDismiss(ref, open, close);
  return (
    <div ref={ref} className="relative">
      <button
        type="button"
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-label={label}
        className="w-full text-left"
        onClick={() => {
          if (!open) onOpen?.();
          setOpen(!open);
        }}
      >
        {trigger(open)}
      </button>
      {open && (
        <ul
          role="listbox"
          aria-label={label}
          className={cx(
            'absolute z-40 mt-gutter-xs min-w-full max-h-72 overflow-y-auto py-gutter-xs rounded-md bg-surface-container-lowest border border-outline-variant shadow-popover',
            align === 'end' ? 'right-0' : 'left-0',
          )}
        >
          {options.length === 0 && <li className="px-gutter-lg py-gutter-sm text-body-sm text-on-surface-variant">{emptyText}</li>}
          {options.map((option) => (
            <li key={option.value} role="option" aria-selected={option.value === value}>
              <button
                type="button"
                onClick={() => {
                  onChange(option.value);
                  close();
                }}
                className={cx('w-full flex items-center gap-gutter-sm px-gutter-lg py-gutter-sm text-left hover:bg-surface-container', STATE_TRANSITION)}
              >
                <Icon name="check" className={cx('text-on-surface', option.value !== value && 'invisible')} />
                <span className="flex-1 min-w-0 truncate font-body text-body-md text-on-surface">{option.label}</span>
                {option.detail !== undefined && <span className="font-label text-label-sm text-on-surface-variant tabular-nums">{option.detail}</span>}
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
