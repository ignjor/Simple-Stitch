import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

class MemoryStorage implements Storage {
  private readonly entries = new Map<string, string>();

  get length(): number {
    return this.entries.size;
  }

  clear(): void {
    this.entries.clear();
  }

  getItem(key: string): string | null {
    return this.entries.get(key) ?? null;
  }

  key(index: number): string | null {
    return Array.from(this.entries.keys())[index] ?? null;
  }

  removeItem(key: string): void {
    this.entries.delete(key);
  }

  setItem(key: string, value: string): void {
    this.entries.set(key, value);
  }
}

const storage = new MemoryStorage();

describe("favoritos de bastidores", () => {
  beforeEach(() => {
    storage.clear();
    vi.resetModules();
    vi.stubGlobal("localStorage", storage);
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("persiste los favoritos y los restaura al reabrir la aplicación", async () => {
    const first = await import("./hoopFavoritesStore");
    first.useHoopFavoritesStore.getState().toggleFavorite("hoop-100x100");
    first.useHoopFavoritesStore.getState().toggleFavorite("hoop-20x60");
    expect(first.useHoopFavoritesStore.getState().favoriteIds).toEqual([
      "hoop-100x100",
      "hoop-20x60",
    ]);
    expect(storage.getItem(first.HOOP_FAVORITES_STORAGE_KEY)).toContain(
      "hoop-100x100",
    );

    vi.resetModules();
    const second = await import("./hoopFavoritesStore");
    expect(second.useHoopFavoritesStore.getState().favoriteIds).toEqual([
      "hoop-100x100",
      "hoop-20x60",
    ]);

    second.useHoopFavoritesStore.getState().toggleFavorite("hoop-100x100");
    expect(second.useHoopFavoritesStore.getState().favoriteIds).toEqual([
      "hoop-20x60",
    ]);
  });
});
