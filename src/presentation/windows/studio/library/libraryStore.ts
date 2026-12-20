import { createLibraryStore } from '@/application/stores/useLibraryStore';
import { ports } from '../../../composition';

export const useLibraryStore = createLibraryStore(ports.storage);
