import { useState } from "react";
import type { NotificationOutcome, RecipeSummary, Service } from "../../lib/commands";

interface Props {
  service: Service;
  recipe?: RecipeSummary;
  onDelete: (id: string) => Promise<void>;
  onMove: (id: string, delta: number) => Promise<void>;
  onTestNotification: (id: string) => Promise<NotificationOutcome>;
}

export function ServiceView({
  service,
  recipe,
  onDelete,
  onMove,
  onTestNotification,
}: Props) {
  const [notificationResult, setNotificationResult] = useState<string | null>(null);

  async function handleTestNotification() {
    const outcome = await onTestNotification(service.id);
    const labels: Record<NotificationOutcome, string> = {
      delivered: "Terkirim",
      suppressedDnd: "Ditahan oleh DND",
      duplicate: "Diabaikan (duplikat dalam 2 detik)",
    };
    setNotificationResult(labels[outcome]);
  }

  async function handleDelete() {
    if (window.confirm(`Hapus layanan "${service.name}"?`)) {
      await onDelete(service.id);
    }
  }

  return (
    <section className="service-view">
      <header className="service-header">
        <div>
          <p className="eyebrow">{recipe?.name ?? service.recipeId}</p>
          <h1>{service.name}</h1>
          <p className="muted">
            {service.team ?? "Tanpa tim"} · urutan {service.sortOrder + 1}
          </p>
        </div>
        <div className="service-actions">
          <button type="button" className="button ghost" onClick={() => onMove(service.id, -1)}>
            ↑
          </button>
          <button type="button" className="button ghost" onClick={() => onMove(service.id, 1)}>
            ↓
          </button>
          <button type="button" className="button ghost" onClick={handleTestNotification}>
            Tes notifikasi
          </button>
          <button type="button" className="button danger" onClick={handleDelete}>
            Hapus
          </button>
        </div>
      </header>

      <div className="placeholder">
        <h2>Webview layanan belum aktif</h2>
        <p>
          Kerangka ini baru menyelesaikan domain, SQLite, command Tauri, dan UI shell.
          Host webview nyata masuk pada Phase 2 setelah gate isolasi sesi.
        </p>
        <dl className="facts">
          <div>
            <dt>URL resep</dt>
            <dd>{recipe?.serviceUrl ?? "tidak diketahui"}</dd>
          </div>
          <div>
            <dt>ID layanan</dt>
            <dd>
              <code>{service.id}</code>
            </dd>
          </div>
          <div>
            <dt>Status</dt>
            <dd>Menunggu implementasi webview</dd>
          </div>
          <div>
            <dt>Uji notifikasi</dt>
            <dd>{notificationResult ?? "Belum diuji"}</dd>
          </div>
        </dl>
      </div>
    </section>
  );
}
