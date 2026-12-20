import { visibleVideos } from '@/application/stores/useLibraryStore';
import { Icon } from '../../../components/ui';
import { useLibraryStore } from './libraryStore';
import { RecordingCard } from './RecordingCard';

export function RecordingList() {
  const videos = useLibraryStore((s) => s.videos);
  const query = useLibraryStore((s) => s.query);
  const selectedId = useLibraryStore((s) => s.selectedId);
  const shown = visibleVideos({ videos, query });
  return (
    <aside className="bg-surface-container-lowest border-l border-outline-variant p-gutter-xl flex flex-col gap-gutter-lg min-w-0 min-h-0">
      <div className="h-11 px-gutter-lg rounded-full bg-surface border border-outline-variant flex items-center gap-gutter-sm shrink-0">
        <Icon name="search" className="text-on-surface-variant shrink-0" />
        <input
          type="text"
          placeholder="Rechercher"
          aria-label="Rechercher"
          value={query}
          onChange={(event) => {
            useLibraryStore.getState().setQuery(event.target.value);
          }}
          className="w-full bg-transparent border-0 p-0 font-body text-body-md text-on-surface placeholder:text-on-surface-variant outline-none"
        />
      </div>
      <div className="flex flex-col gap-gutter-md overflow-y-auto min-h-0">
        {shown.map((video) => (
          <RecordingCard
            key={video.id}
            video={video}
            active={video.id === selectedId}
            onSelect={() => {
              useLibraryStore.getState().select(video.id);
            }}
          />
        ))}
        {shown.length === 0 && <p className="font-body text-body-sm text-on-surface-variant px-gutter-xs">{videos.length === 0 ? 'Aucun enregistrement' : 'Aucun résultat'}</p>}
      </div>
    </aside>
  );
}
