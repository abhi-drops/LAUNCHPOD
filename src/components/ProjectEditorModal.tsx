import { useState } from "react";
import type { Project, ServiceRow } from "../types";
import { saveProject } from "../lib/projectStore";
import ServiceRowEditor from "./ServiceRowEditor";

// Icon/color pickers land in checkpoint 6 — fixed placeholders until then.
const PLACEHOLDER_ICON = { set: "lucide" as const, name: "Rocket" };
const PLACEHOLDER_COLOR = "#3FA34D";

type Props = {
  project: Project | null; // null = creating a new project
  onClose: () => void;
  onSaved: (project: Project) => void;
};

function emptyProject(): Project {
  const now = new Date().toISOString();
  return {
    id: crypto.randomUUID(),
    name: "",
    color: PLACEHOLDER_COLOR,
    icon: PLACEHOLDER_ICON,
    services: [],
    createdAt: now,
    updatedAt: now,
  };
}

function emptyRow(): ServiceRow {
  return {
    id: crypto.randomUUID(),
    name: "",
    path: "",
    command: "",
    openWith: "terminal",
    enabled: true,
  };
}

function ProjectEditorModal({ project, onClose, onSaved }: Props) {
  const [draft, setDraft] = useState<Project>(project ?? emptyProject());
  const [saving, setSaving] = useState(false);

  function updateRow(updated: ServiceRow) {
    setDraft({
      ...draft,
      services: draft.services.map((r) => (r.id === updated.id ? updated : r)),
    });
  }

  function deleteRow(id: string) {
    setDraft({ ...draft, services: draft.services.filter((r) => r.id !== id) });
  }

  function addRow() {
    setDraft({ ...draft, services: [...draft.services, emptyRow()] });
  }

  async function handleSave() {
    setSaving(true);
    try {
      const toSave: Project = { ...draft, updatedAt: new Date().toISOString() };
      await saveProject(toSave);
      onSaved(toSave);
      onClose();
    } finally {
      setSaving(false);
    }
  }

  return (
    <div className="modal-backdrop">
      <div className="modal">
        <h2>{project ? "Edit Project" : "New Project"}</h2>
        <input
          value={draft.name}
          placeholder="Project name"
          onChange={(e) => setDraft({ ...draft, name: e.currentTarget.value })}
        />

        <div className="service-rows">
          {draft.services.map((row) => (
            <ServiceRowEditor
              key={row.id}
              row={row}
              onChange={updateRow}
              onDelete={() => deleteRow(row.id)}
            />
          ))}
        </div>
        <button type="button" onClick={addRow}>
          + Add row
        </button>

        <div className="modal-actions">
          <button type="button" onClick={onClose}>
            Cancel
          </button>
          <button type="button" onClick={handleSave} disabled={saving || !draft.name}>
            {saving ? "Saving…" : "Save"}
          </button>
        </div>
      </div>
    </div>
  );
}

export default ProjectEditorModal;
