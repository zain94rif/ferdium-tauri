import { useState, type FormEvent } from "react";
import { errorMessage, type CreateServiceInput, type RecipeSummary } from "../../lib/commands";

interface Props {
  recipes: RecipeSummary[];
  onClose: () => void;
  onCreate: (input: CreateServiceInput) => Promise<void>;
}

export function AddServiceDialog({ recipes, onClose, onCreate }: Props) {
  const [recipeId, setRecipeId] = useState(recipes[0]?.id ?? "");
  const [name, setName] = useState("");
  const [team, setTeam] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function handleSubmit(event: FormEvent) {
    event.preventDefault();
    if (!name.trim()) {
      setError("Nama layanan wajib diisi.");
      return;
    }
    setBusy(true);
    setError(null);
    try {
      await onCreate({
        recipeId,
        name: name.trim(),
        team: team.trim() ? team.trim() : undefined,
      });
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="dialog-backdrop" role="presentation" onClick={onClose}>
      <form
        className="dialog"
        aria-label="Tambah layanan"
        onClick={(event) => event.stopPropagation()}
        onSubmit={handleSubmit}
      >
        <h2>Tambah layanan</h2>

        <label className="field">
          <span>Resep</span>
          <select value={recipeId} onChange={(event) => setRecipeId(event.target.value)}>
            {recipes.map((recipe) => (
              <option key={recipe.id} value={recipe.id}>
                {recipe.name}
              </option>
            ))}
          </select>
        </label>

        <label className="field">
          <span>Nama</span>
          <input
            autoFocus
            value={name}
            maxLength={80}
            placeholder="Kerja"
            onChange={(event) => setName(event.target.value)}
          />
        </label>

        <label className="field">
          <span>Tim (opsional)</span>
          <input
            value={team}
            maxLength={80}
            placeholder="Support"
            onChange={(event) => setTeam(event.target.value)}
          />
        </label>

        {error && <p className="error">{error}</p>}

        <div className="dialog-actions">
          <button type="button" className="button ghost" onClick={onClose} disabled={busy}>
            Batal
          </button>
          <button type="submit" className="button primary" disabled={busy || !recipeId}>
            {busy ? "Menyimpan…" : "Simpan"}
          </button>
        </div>
      </form>
    </div>
  );
}
