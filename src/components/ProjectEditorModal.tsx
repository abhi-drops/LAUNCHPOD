import { useState } from "react";
import type { Project, ServiceRow } from "../types";
import { deleteProject, saveProject } from "../lib/projectStore";
import ServiceRowEditor from "./ServiceRowEditor";
import IconPicker from "./IconPicker";
import ColorSwatchPicker from "./ColorSwatchPicker";
import { getIcon } from "../lib/icons";

const DEFAULT_ICON = { set: "lucide" as const, name: "Rocket" };
const DEFAULT_COLOR = "#3FA34D";

type Props = {
  project: Project | null; // null = creating a new project
  onClose: () => void;
  onSaved: (project: Project) => void;
  onDeleted?: (id: string) => void;
};

function emptyProject(): Project {
  const now = new Date().toISOString();
  return {
    id: crypto.randomUUID(),
    name: "",
    color: DEFAULT_COLOR,
    icon: DEFAULT_ICON,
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

function ProjectEditorModal({ project, onClose, onSaved, onDeleted }: Props) {
  const [draft, setDraft] = useState<Project>(project ?? emptyProject());
  const [saving, setSaving] = useState(false);
  const [deleting, setDeleting] = useState(false);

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

  async function handleDelete() {
    if (!project) return;
    setDeleting(true);
    try {
      await deleteProject(project.id);
      onDeleted?.(project.id);
      onClose();
    } finally {
      setDeleting(false);
    }
  }

  const SelectedIcon = getIcon(draft.icon.name);

  return (
    <div className="modal-backdrop">
      <div className="modal">
        <h2>{project ? "Edit Project" : "New Project"}</h2>
        <div className="project-header-fields">
          {SelectedIcon && <SelectedIcon size={32} primaryColor={draft.color} />}
          <input
            value={draft.name}
            placeholder="Project name"
            onChange={(e) => setDraft({ ...draft, name: e.currentTarget.value })}
          />
        </div>

        <ColorSwatchPicker
          value={draft.color}
          onChange={(color) => setDraft({ ...draft, color })}
        />
        <IconPicker value={draft.icon} onChange={(icon) => setDraft({ ...draft, icon })} />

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
          {project && (
            <button type="button" onClick={handleDelete} disabled={deleting} className="ghost-danger">
              {deleting ? "Deleting…" : "Delete"}
            </button>
          )}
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
