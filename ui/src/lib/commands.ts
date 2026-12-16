import { invoke } from "@tauri-apps/api/core";

export interface RecipeSummary {
  id: string;
  name: string;
  version: string;
  serviceUrl: string;
  icon: string | null;
  hasSound: boolean;
}

export interface Service {
  id: string;
  recipeId: string;
  name: string;
  team: string | null;
  sortOrder: number;
  enabled: boolean;
  settings: unknown;
  createdAt: number;
  updatedAt: number;
}

export type NotificationOutcome = "delivered" | "suppressedDnd" | "duplicate";

export interface RuntimeSettings {
  dndEnabled: boolean;
}

export interface CreateServiceInput {
  recipeId: string;
  name: string;
  team?: string;
}

export interface ApiError {
  code: string;
  message: string;
}

export const api = {
  listRecipes: () => invoke<RecipeSummary[]>("list_recipes"),
  listServices: () => invoke<Service[]>("list_services"),
  createService: (input: CreateServiceInput) => invoke<Service>("create_service", { input }),
  deleteService: (id: string) => invoke<void>("delete_service", { id }),
  reorderServices: (ids: string[]) => invoke<void>("reorder_services", { ids }),
  focusService: (id: string) => invoke<void>("focus_service", { id }),
  getSettings: () => invoke<RuntimeSettings>("get_settings"),
  setDnd: (enabled: boolean) => invoke<RuntimeSettings>("set_dnd", { enabled }),
  previewNotification: (serviceId: string, title: string) =>
    invoke<NotificationOutcome>("preview_notification", { serviceId, title }),
};

export function errorMessage(error: unknown): string {
  if (typeof error === "object" && error !== null && "message" in error) {
    const candidate = error as ApiError;
    return candidate.code ? `${candidate.code}: ${candidate.message}` : candidate.message;
  }
  return String(error);
}
