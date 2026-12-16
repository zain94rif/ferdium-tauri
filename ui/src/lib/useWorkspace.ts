import { useEffect, useMemo, useState } from "react";
import {
  api,
  errorMessage,
  type CreateServiceInput,
  type NotificationOutcome,
  type RecipeSummary,
  type Service,
} from "./commands";

/** State aplikasi + aksi terhadap command Tauri. Tanpa logika render. */
export function useWorkspace() {
  const [services, setServices] = useState<Service[]>([]);
  const [recipes, setRecipes] = useState<RecipeSummary[]>([]);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [dndEnabled, setDndEnabled] = useState(false);
  const [adding, setAdding] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    void (async () => {
      try {
        const [loadedServices, loadedRecipes, settings] = await Promise.all([
          api.listServices(),
          api.listRecipes(),
          api.getSettings(),
        ]);
        setServices(loadedServices);
        setRecipes(loadedRecipes);
        setDndEnabled(settings.dndEnabled);
        setSelectedId(loadedServices[0]?.id ?? null);
      } catch (cause) {
        setError(errorMessage(cause));
      } finally {
        setLoading(false);
      }
    })();
  }, []);

  const selected = useMemo(
    () => services.find((service) => service.id === selectedId) ?? null,
    [services, selectedId],
  );

  const selectedRecipe = useMemo(
    () => recipes.find((recipe) => recipe.id === selected?.recipeId),
    [recipes, selected],
  );

  async function reload(currentId: string | null) {
    const loaded = await api.listServices();
    setServices(loaded);
    if (!loaded.some((service) => service.id === currentId)) {
      setSelectedId(loaded[0]?.id ?? null);
    }
  }

  async function create(input: CreateServiceInput) {
    const created = await api.createService(input);
    setServices((current) => [...current, created]);
    setSelectedId(created.id);
    setAdding(false);
  }

  async function remove(id: string) {
    await api.deleteService(id);
    setServices((current) => current.filter((service) => service.id !== id));
    if (selectedId === id) {
      setSelectedId(null);
    }
  }

  async function move(id: string, delta: number) {
    const index = services.findIndex((service) => service.id === id);
    const target = index + delta;
    if (index < 0 || target < 0 || target >= services.length) {
      return;
    }
    const next = [...services];
    [next[index], next[target]] = [next[target], next[index]];
    setServices(next);
    try {
      await api.reorderServices(next.map((service) => service.id));
    } catch (cause) {
      setError(errorMessage(cause));
      await reload(id);
    }
  }

  function select(id: string) {
    setSelectedId(id);
    void api.focusService(id).catch((cause) => setError(errorMessage(cause)));
  }

  function previewNotification(id: string): Promise<NotificationOutcome> {
    return api.previewNotification(id, "Notifikasi uji dari Ferdium");
  }

  async function toggleDnd() {
    try {
      const settings = await api.setDnd(!dndEnabled);
      setDndEnabled(settings.dndEnabled);
    } catch (cause) {
      setError(errorMessage(cause));
    }
  }

  return {
    services,
    recipes,
    selected,
    selectedRecipe,
    selectedId,
    dndEnabled,
    adding,
    error,
    loading,
    openAdd: () => setAdding(true),
    closeAdd: () => setAdding(false),
    clearError: () => setError(null),
    create,
    remove,
    move,
    select,
    previewNotification,
    toggleDnd,
  };
}
