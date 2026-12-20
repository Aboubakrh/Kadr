import type { ReactNode } from 'react';
import { cx } from '../../../components/cx';

export function SettingsCard({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="bg-surface-container-lowest rounded-lg border border-outline-variant p-gutter-xl flex flex-col gap-gutter-md">
      <h2 className="font-title text-title-md text-on-surface">{title}</h2>
      {children}
    </section>
  );
}

interface SettingsRowProps {
  readonly label: string;
  readonly children: ReactNode;
  /** Dernière ligne d'une liste divisée : pas de marge basse. */
  readonly last?: boolean;
}

export function SettingsRow({ label, children, last = false }: SettingsRowProps) {
  return (
    <div className={cx(last ? 'pt-gutter-md' : 'py-gutter-md', 'flex items-center justify-between gap-gutter-lg')}>
      <span className="font-body text-body-md text-on-surface">{label}</span>
      {children}
    </div>
  );
}
