import { toggleAnnotationMode } from '@/application/useCases';
import { ANNOTATION_TOOLS, type AnnotationTool } from '@/domain/annotation';
import { IconButton } from '../../../components/ui';
import { TOOL_ICONS, TOOL_LABELS } from '../../../components/labels';
import { useSettingsStore } from '../../../composition';
import { useStudioAnnotations } from './studioAnnotations';

interface ToolReadinessPillProps {
  readonly tool: AnnotationTool;
}

/** Outil de départ, essayable sur l'aperçu ; revenir à la souris efface l'essai. */
export function ToolReadinessPill({ tool }: ToolReadinessPillProps) {
  const select = (next: AnnotationTool) => {
    if (next === 'cursor') useStudioAnnotations.getState().clear();
    void toggleAnnotationMode(useSettingsStore.getState(), next);
  };
  return (
    <div role="toolbar" aria-label="Outils" className="inline-flex items-center gap-gutter-xs p-1 rounded-full bg-surface-container border border-outline-variant">
      {ANNOTATION_TOOLS.map((option) => (
        <IconButton
          key={option}
          icon={TOOL_ICONS[option]}
          label={option === 'cursor' ? 'Curseur' : TOOL_LABELS[option]}
          aria-pressed={option === tool}
          variant={option === tool ? 'selected' : 'quiet'}
          onClick={() => {
            select(option);
          }}
        />
      ))}
    </div>
  );
}
