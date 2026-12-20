import { useCallback, useRef, useState } from 'react';
import type { Settings } from '@/domain/settings';
import { IconButton } from '../../../components/ui';
import { useDismiss } from '../../../hooks/useDismiss';
import { DockDivider } from './DockDivider';
import { DockPaintActions } from './DockPaintActions';
import { DockRecordingControls } from './DockRecordingControls';
import { DockToolSwitcher } from './DockToolSwitcher';
import { ToolsPopover } from './ToolsPopover';

/** Dock M3 flottant (52 px) centré en bas, avec popover de réglages ancré à droite. */
export function ControlDock({ settings }: { settings: Settings }) {
  const [popoverOpen, setPopoverOpen] = useState(false);
  const ref = useRef<HTMLDivElement>(null);
  const close = useCallback(() => {
    setPopoverOpen(false);
  }, []);
  useDismiss(ref, popoverOpen, close);
  return (
    <div ref={ref} className="fixed bottom-6 left-1/2 -translate-x-1/2 z-30">
      {popoverOpen && <ToolsPopover settings={settings} />}
      <div
        data-interactive
        role="region"
        aria-label="Contrôles"
        className="h-[52px] p-gutter-sm rounded-full bg-surface-container-lowest border border-outline-variant shadow-dock flex items-center gap-gutter-sm"
      >
        <DockRecordingControls />
        <DockDivider />
        <DockToolSwitcher tool={settings.annotation.tool} />
        <DockDivider />
        <DockPaintActions color={settings.annotation.color} />
        <DockDivider />
        <IconButton
          icon="tune"
          label="Réglages"
          aria-expanded={popoverOpen}
          variant={popoverOpen ? 'selected' : 'ghost'}
          onClick={() => {
            setPopoverOpen(!popoverOpen);
          }}
        />
      </div>
    </div>
  );
}
