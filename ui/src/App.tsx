import { AddServiceDialog } from "./features/services/AddServiceDialog";
import { ServiceSidebar } from "./features/services/ServiceSidebar";
import { ServiceView } from "./features/services/ServiceView";
import { useWorkspace } from "./lib/useWorkspace";

export default function App() {
  const workspace = useWorkspace();

  return (
    <div className="app-shell">
      <ServiceSidebar
        services={workspace.services}
        recipes={workspace.recipes}
        selectedId={workspace.selectedId}
        dndEnabled={workspace.dndEnabled}
        loading={workspace.loading}
        onSelect={workspace.select}
        onAdd={workspace.openAdd}
        onToggleDnd={workspace.toggleDnd}
      />

      <main className="content">
        {workspace.selected ? (
          <ServiceView
            service={workspace.selected}
            recipe={workspace.selectedRecipe}
            onDelete={workspace.remove}
            onMove={workspace.move}
            onTestNotification={workspace.previewNotification}
          />
        ) : (
          <section className="empty">
            <h1>Belum ada layanan</h1>
            <p>Tambahkan layanan pertama dari katalog untuk memulai.</p>
            <button type="button" className="button primary" onClick={workspace.openAdd}>
              Tambah layanan
            </button>
          </section>
        )}
      </main>

      {workspace.adding && (
        <AddServiceDialog
          recipes={workspace.recipes}
          onClose={workspace.closeAdd}
          onCreate={workspace.create}
        />
      )}

      {workspace.error && (
        <div className="toast" role="alert">
          <span>{workspace.error}</span>
          <button type="button" className="button ghost" onClick={workspace.clearError}>
            Tutup
          </button>
        </div>
      )}
    </div>
  );
}
