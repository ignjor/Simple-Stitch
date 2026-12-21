import { create } from "zustand";
import { createJSONStorage, persist } from "zustand/middleware";

interface HoopFavoritesState {
  favoriteIds: string[];
  toggleFavorite: (hoopId: string) => void;
}

export const HOOP_FAVORITES_STORAGE_KEY = "simple-stitch.hoop-favorites";

/**
 * Favoritos de bastidores como preferencia local del usuario.
 *
 * Solo persiste el listado de IDs; los datos del bastidor viven en el catálogo
 * (`src/domain/hoops.ts`) y nunca se duplican en el almacenamiento.
 */
export const useHoopFavoritesStore = create<HoopFavoritesState>()(
  persist(
    (set) => ({
      favoriteIds: [],
      toggleFavorite: (hoopId) =>
        set((state) => ({
          favoriteIds: state.favoriteIds.includes(hoopId)
            ? state.favoriteIds.filter((id) => id !== hoopId)
            : [...state.favoriteIds, hoopId],
        })),
    }),
    {
      name: HOOP_FAVORITES_STORAGE_KEY,
      storage: createJSONStorage(() => localStorage),
      partialize: (state) => ({ favoriteIds: state.favoriteIds }),
    },
  ),
);
