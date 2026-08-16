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
      <div className="modal modal-wide">
        <header className="modal-topbar">
          <h2>{project ? "Edit project" : "New project"}</h2>
          <button type="button" className="modal-close" onClick={onClose} aria-label="Close">
            ✕
          </button>
        </header>

        <div className="modal-split">
          <div
            className="modal-pane modal-pane-appearance"
            style={{ ["--pane-tint" as string]: `${draft.color}14` }}
          >
            <div className="identity-preview" style={{ borderColor: draft.color }}>
              {SelectedIcon && <SelectedIcon size={56} primaryColor={draft.color} />}
            </div>

            <div className="field-group">
              <label className="field-label" htmlFor="project-name">
                Project name
              </label>
              <input
                id="project-name"
                className="field-lg"
                value={draft.name}
                placeholder="e.g. Storefront API"
                onChange={(e) => setDraft({ ...draft, name: e.currentTarget.value })}
                autoFocus
              />
            </div>

            <div className="field-group">
              <span className="field-label">Color</span>
              <ColorSwatchPicker
                value={draft.color}
                onChange={(color) => setDraft({ ...draft, color })}
              />
            </div>

            <div className="field-group field-group-grow">
              <span className="field-label">Icon</span>
              <IconPicker value={draft.icon} onChange={(icon) => setDraft({ ...draft, icon })} />
            </div>
          </div>

          <div className="modal-pane modal-pane-config">
            <div className="pane-heading">
              <h3>Services</h3>
              <p>Folders this project launches, and how each one opens.</p>
            </div>

            {draft.services.length > 0 && (
              <div className="service-table-head">
                <span />
                <span>Name</span>
                <span>Location</span>
                <span>Command</span>
                <span>Opens in</span>
                <span />
              </div>
            )}

            <div className="service-table-body">
              {draft.services.map((row) => (
                <ServiceRowEditor
                  key={row.id}
                  row={row}
                  onChange={updateRow}
                  onDelete={() => deleteRow(row.id)}
                />
              ))}
              {draft.services.length === 0 && (
                <p className="empty-hint">No services yet — add the folders this project should open.</p>
              )}
            </div>

            <button type="button" className="add-row-btn" onClick={addRow}>
              + Add service
            </button>
          </div>
        </div>

        <footer className="modal-actions">
          {project && (
            <button type="button" onClick={handleDelete} disabled={deleting} className="ghost-danger">
              {deleting ? "Deleting…" : "Delete"}
            </button>
          )}
          <button type="button" onClick={onClose}>
            Cancel
          </button>
          <button
            type="button"
            className="btn-primary"
            onClick={handleSave}
            disabled={saving || !draft.name}
          >
            {saving ? "Saving…" : "Save project"}
          </button>
        </footer>
      </div>
    </div>
  );
}

export default ProjectEditorModal;
