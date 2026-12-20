import { create } from 'zustand';
import { matchesQuery, sortByNewest, type VideoMetadata } from '@/domain/recording';
import type { IStoragePort } from '../ports';

export interface LibraryStore {
  readonly videos: readonly VideoMetadata[];
  readonly selectedId: string | null;
  readonly query: string;
  readonly busy: boolean;
  readonly error: string | null;
  readonly refresh: (select?: string | null) => Promise<void>;
  readonly select: (id: string) => void;
  readonly setQuery: (query: string) => void;
  readonly run: (operation: () => Promise<unknown>) => Promise<boolean>;
}

export function visibleVideos(store: Pick<LibraryStore, 'videos' | 'query'>): VideoMetadata[] {
  return store.videos.filter((video) => matchesQuery(video, store.query));
}

export function selectedVideo(store: Pick<LibraryStore, 'videos' | 'selectedId'>): VideoMetadata | null {
  return store.videos.find((video) => video.id === store.selectedId) ?? null;
}

export function createLibraryStore(storage: IStoragePort) {
  const store = create<LibraryStore>()((set, get) => ({
    videos: [],
    selectedId: null,
    query: '',
    busy: false,
    error: null,
    refresh: async (select) => {
      const videos = sortByNewest(await storage.listVideos());
      const wanted = select ?? get().selectedId;
      const selectedId = videos.some((v) => v.id === wanted) ? wanted : (videos[0]?.id ?? null);
      set({ videos, selectedId });
    },
    select: (id) => {
      set({ selectedId: id });
    },
    setQuery: (query) => {
      set({ query });
    },
    run: async (operation) => {
      set({ busy: true, error: null });
      try {
        await operation();
        return true;
      } catch (error) {
        set({ error: error instanceof Error ? error.message : String(error) });
        return false;
      } finally {
        set({ busy: false });
      }
    },
  }));
  storage.onLibraryChange((selected) => {
    void store.getState().refresh(selected);
  });
  return store;
}

export type LibraryStoreHook = ReturnType<typeof createLibraryStore>;
