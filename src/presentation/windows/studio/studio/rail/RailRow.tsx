import type { ReactNode } from 'react';
import { Icon } from '../../../../components/ui';

interface RailRowProps {
  readonly icon: string;
  readonly label: string;
  readonly trailing?: ReactNode;
}

/** Ligne icône + libellé + contrôle, commune aux blocs du rail. */
export function RailRow({ icon, label, trailing }: RailRowProps) {
  return (
    <div className="flex items-center justify-between gap-gutter-sm">
      <div className="flex items-center gap-gutter-sm min-w-0">
        <Icon name={icon} className="text-on-surface-variant shrink-0" />
        <span className="font-body text-body-md text-on-surface truncate">{label}</span>
      </div>
      {trailing}
    </div>
  );
}
