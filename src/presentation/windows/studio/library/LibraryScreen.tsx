import { useEffect, useState } from 'react';
import type { TrimRange } from '@/application/ports';
import { selectedVideo } from '@/application/stores/useLibraryStore';
import { deleteVideo, exportVideo, renameVideo, trimVideo } from '@/application/useCases';
import { Icon, Snackbar } from '../../../components/ui';
import { ports } from '../../../composition';
import { useLibraryStore } from './libraryStore';
import { RecordingList } from './RecordingList';
import { VideoHeader } from './VideoHeader';
import { VideoPlayer } from './VideoPlayer';

export function LibraryScreen() {
  const video = useLibraryStore(selectedVideo);
  const busy = useLibraryStore((s) => s.busy);
  const error = useLibraryStore((s) => s.error);
  const [trim, setTrim] = useState<TrimRange | null>(null);
  const run = (operation: () => Promise<unknown>) => useLibraryStore.getState().run(operation);

  useEffect(() => {
    void run(() => useLibraryStore.getState().refresh());
  }, []);
  useEffect(() => {
    setTrim(null);
  }, [video?.id]);

  return (
    <div className="h-full grid grid-cols-[68fr_32fr] min-h-0">
      <main className="bg-surface p-gutter-2xl flex flex-col justify-center gap-gutter-xl min-w-0">
        {video === null ? (
          <div className="flex flex-col items-center gap-gutter-sm text-on-surface-variant">
            <Icon name="video_library" className="text-[32px]" />
            <p className="font-body text-body-md">Vos enregistrements apparaîtront ici</p>
          </div>
        ) : (
          <>
            <VideoPlayer video={video} trim={trim} onTrimChange={setTrim} />
            <VideoHeader
              video={video}
              trimming={trim !== null}
              busy={busy}
              onRename={(title) => void run(() => renameVideo(ports.storage, video, title) ?? Promise.resolve())}
              onTrim={() => {
                setTrim({ startMs: 0, endMs: video.durationMs });
              }}
              onCancelTrim={() => {
                setTrim(null);
              }}
              onApplyTrim={() => {
                if (trim === null) return;
                void run(() => trimVideo(ports.storage, video, trim)).then((ok) => {
                  if (ok) setTrim(null);
                });
              }}
              onDelete={() => void run(() => deleteVideo(ports.storage, video))}
              onExport={() => void run(() => exportVideo(ports.storage, video))}
            />
          </>
        )}
      </main>
      <RecordingList />
      <Snackbar message={error} onDismiss={() => { useLibraryStore.setState({ error: null }); }} />
    </div>
  );
}
