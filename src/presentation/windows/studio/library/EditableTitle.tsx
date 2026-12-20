import { useLayoutEffect, useRef, type KeyboardEvent } from 'react';

interface EditableTitleProps {
  readonly title: string;
  readonly onCommit: (title: string) => void;
}

/** Titre modifiable sur place : Entrée valide, Échap annule. */
export function EditableTitle({ title, onCommit }: EditableTitleProps) {
  const ref = useRef<HTMLHeadingElement>(null);
  useLayoutEffect(() => {
    if (ref.current !== null) ref.current.textContent = title;
  }, [title]);
  const onKeyDown = (event: KeyboardEvent<HTMLHeadingElement>) => {
    if (event.key === 'Enter') {
      event.preventDefault();
      event.currentTarget.blur();
    } else if (event.key === 'Escape') {
      event.currentTarget.textContent = title;
      event.currentTarget.blur();
    }
  };
  return (
    <h1
      ref={ref}
      contentEditable
      suppressContentEditableWarning
      spellCheck={false}
      aria-label="Titre de la vidéo"
      onKeyDown={onKeyDown}
      onBlur={(event) => {
        onCommit(event.currentTarget.textContent ?? '');
      }}
      className="font-title text-title-lg text-on-surface outline-none focus:bg-surface-container-lowest focus:px-gutter-sm rounded-sm transition-colors truncate select-text"
    />
  );
}
