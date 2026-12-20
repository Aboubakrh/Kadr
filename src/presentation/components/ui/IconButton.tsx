import type { ButtonHTMLAttributes } from 'react';
import { cx, STATE_TRANSITION } from '../cx';
import { Icon } from './Icon';

type Variant = 'ghost' | 'quiet' | 'plain' | 'selected';

interface IconButtonProps extends Omit<ButtonHTMLAttributes<HTMLButtonElement>, 'children'> {
  readonly icon: string;
  readonly label: string;
  readonly variant?: Variant;
}

const VARIANTS: Record<Variant, string> = {
  ghost: 'text-on-surface-variant hover:text-on-surface hover:bg-surface-container',
  quiet: 'text-on-surface-variant hover:text-on-surface',
  plain: 'text-on-surface hover:bg-surface-container',
  selected: 'bg-secondary-container text-on-secondary-container',
};

export function IconButton({ icon, label, variant = 'ghost', className, ...rest }: IconButtonProps) {
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      className={cx('inline-flex items-center justify-center w-9 h-9 rounded-full shrink-0 disabled:opacity-40', STATE_TRANSITION, VARIANTS[variant], className)}
      {...rest}
    >
      <Icon name={icon} />
    </button>
  );
}
