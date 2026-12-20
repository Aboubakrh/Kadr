import { useRecordingStore } from '../../../composition';
import { BrandMark, SegmentedPill, type SegmentOption } from '../../../components/ui';
import { cx } from '../../../components/cx';
import type { StudioTab } from './useStudioNavigation';

const TABS: readonly SegmentOption<StudioTab>[] = [
  { value: 'studio', label: 'Studio' },
  { value: 'library', label: 'Bibliothèque' },
  { value: 'settings', label: 'Paramètres' },
];

interface TopAppBarProps {
  readonly tab: StudioTab;
  readonly onTabChange: (tab: StudioTab) => void;
}

export function TopAppBar({ tab, onTabChange }: TopAppBarProps) {
  const recording = useRecordingStore((s) => s.state.status !== 'idle');
  return (
    <header className="h-14 w-full bg-surface-container-lowest border-b border-outline-variant px-gutter-xl flex items-center justify-between shrink-0">
      <div className="flex items-center gap-gutter-sm min-w-[140px]">
        <BrandMark />
        <span className="font-title text-title-md text-on-surface tracking-tight">Kadr</span>
      </div>
      <nav aria-label="Navigation principale">
        <SegmentedPill role="tablist" ariaLabel="Navigation" size="tab" options={TABS} value={tab} onChange={onTabChange} />
      </nav>
      <div className="flex items-center justify-end min-w-[140px]">
        <span
          aria-hidden="true"
          className={cx('w-2 h-2 rounded-full transition-colors duration-state-change', recording ? 'bg-primary opacity-100' : 'bg-on-surface-variant opacity-50')}
        />
      </div>
    </header>
  );
}
