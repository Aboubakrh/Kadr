import type { ButtonHTMLAttributes } from 'react';
import { cx, STATE_TRANSITION } from '../cx';

type Variant = 'primary' | 'inverse' | 'outlined' | 'tonal' | 'ghost';
type Size = 'sm' | 'md' | 'lg';

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  readonly variant?: Variant;
  readonly size?: Size;
}

const VARIANTS: Record<Variant, string> = {
  primary: 'bg-primary text-on-primary hover:opacity-90 transition-opacity duration-state-change ease-state-change',
  inverse: 'bg-on-surface text-surface-container-lowest hover:opacity-90 transition-opacity duration-state-change ease-state-change',
  outlined: cx('bg-surface-container-lowest border border-outline-variant text-on-surface hover:bg-surface-container', STATE_TRANSITION),
  tonal: cx('bg-surface border border-outline-variant text-on-surface hover:bg-surface-container', STATE_TRANSITION),
  ghost: cx('text-on-surface hover:bg-surface-container', STATE_TRANSITION),
};

const SIZES: Record<Size, string> = {
  sm: 'h-9 px-gutter-lg text-label-md',
  md: 'h-10 px-gutter-lg text-label-md',
  lg: 'h-12 px-gutter-xl text-label-lg',
};

/** Bouton pilule M3 ; le contenu (icône, libellé) est libre. */
export function Button({ variant = 'outlined', size = 'md', className, type = 'button', ...rest }: ButtonProps) {
  return (
    <button
      type={type}
      className={cx(
        'inline-flex items-center justify-center gap-gutter-sm rounded-full font-label whitespace-nowrap disabled:opacity-40 disabled:cursor-not-allowed',
        VARIANTS[variant],
        SIZES[size],
        className,
      )}
      {...rest}
    />
  );
}
