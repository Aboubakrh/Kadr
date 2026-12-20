import { cx } from '../cx';

interface IconProps {
  readonly name: string;
  readonly className?: string;
}

/** Glyphe Material Symbols Rounded (20 px, graisse 300, comme les prototypes). */
export function Icon({ name, className }: IconProps) {
  return (
    <span className={cx('material-symbols-rounded text-[20px]', className)} aria-hidden="true">
      {name}
    </span>
  );
}
