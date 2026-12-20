import { toggleAnnotationMode } from '@/application/useCases';
import { ANNOTATION_TOOLS, type AnnotationTool } from '@/domain/annotation';
import { Icon, SegmentedPill } from '../../../components/ui';
import { TOOL_ICONS, TOOL_LABELS } from '../../../components/labels';
import { useSettingsStore } from '../../../composition';

const OPTIONS = ANNOTATION_TOOLS.map((tool) => ({
  value: tool,
  label: (
    <span className="inline-flex items-center gap-1.5">
      <Icon name={TOOL_ICONS[tool]} />
      <span>{TOOL_LABELS[tool]}</span>
    </span>
  ),
}));

/** Souris / Pinceau / Laser ; le laser s'affiche en rouge tonal comme sur le prototype. */
export function DockToolSwitcher({ tool }: { tool: AnnotationTool }) {
  return (
    <SegmentedPill<AnnotationTool>
      ariaLabel="Outils"
      size="dock"
      bordered={false}
      transparent
      options={OPTIONS}
      value={tool}
      tone={(value) => (value === 'laser' ? 'primary' : 'secondary')}
      onChange={(next) => void toggleAnnotationMode(useSettingsStore.getState(), next)}
    />
  );
}
