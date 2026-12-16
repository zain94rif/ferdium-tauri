import type { RecipeSummary, Service } from "../../lib/commands";

interface Props {
  services: Service[];
  recipes: RecipeSummary[];
  selectedId: string | null;
  dndEnabled: boolean;
  loading: boolean;
  onSelect: (id: string) => void;
  onAdd: () => void;
  onToggleDnd: () => void;
}

export function ServiceSidebar({
  services,
  recipes,
  selectedId,
  dndEnabled,
  loading,
  onSelect,
  onAdd,
  onToggleDnd,
}: Props) {
  const recipeName = (id: string) => recipes.find((recipe) => recipe.id === id)?.name ?? id;

  return (
    <aside className="sidebar">
      <header className="brand">
        <span className="brand-mark">F</span>
        <div>
          <strong>Ferdium</strong>
          <small>Tauri skeleton</small>
        </div>
      </header>

      <div className="sidebar-actions">
        <button type="button" className="button primary block" onClick={onAdd}>
          + Layanan
        </button>
        <button
          type="button"
          className={`button block ${dndEnabled ? "active" : "ghost"}`}
          onClick={onToggleDnd}
          aria-pressed={dndEnabled}
        >
          {dndEnabled ? "DND aktif" : "DND mati"}
        </button>
      </div>

      <nav className="service-list" aria-label="Daftar layanan">
        {loading && <p className="muted">Memuat…</p>}
        {!loading && services.length === 0 && <p className="muted">Belum ada layanan.</p>}
        {services.map((service) => (
          <button
            key={service.id}
            type="button"
            className={`service-item ${service.id === selectedId ? "selected" : ""}`}
            onClick={() => onSelect(service.id)}
          >
            <span className="avatar" aria-hidden="true">
              {service.name.slice(0, 2).toUpperCase()}
            </span>
            <span className="service-meta">
              <span className="service-name">{service.name}</span>
              <span className="service-recipe">
                {recipeName(service.recipeId)}
                {service.team ? ` · ${service.team}` : ""}
              </span>
            </span>
          </button>
        ))}
      </nav>
    </aside>
  );
}
