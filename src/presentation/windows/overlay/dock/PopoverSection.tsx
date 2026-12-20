import type { ReactNode } from 'react';
import { cx } from '../../../components/cx';
import { Icon } from '../../../components/ui';

interface PopoverSectionProps {
  readonly icon: string;
  readonly title: string;
  readonly value: string;
  readonly className: string;
  readonly children: ReactNode;
}

export function PopoverSection({ icon, title, value, className, children }: PopoverSectionProps) {
  return (
    <div className={cx('flex flex-col gap-gutter-md', className)}>
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-gutter-sm">
          <Icon name={icon} className="text-on-surface" />
          <span className="font-title text-title-sm text-on-surface">{title}</span>
        </div>
        <span className="font-label text-label-md text-on-surface-variant tabular-nums">{value}</span>
      </div>
      {children}
    </div>
  );
}
