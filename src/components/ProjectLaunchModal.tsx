import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { Project, ServiceRow } from "../types";
import { saveProject } from "../lib/projectStore";
import { getIcon } from "../lib/icons";

type Props = {
  project: Project;
  onClose: () => void;
  onUpdated: (project: Project) => void;
  onEdit: () => void;
};

type LaunchRowProps = {
  row: ServiceRow;
  onChange: (row: ServiceRow) => void;
};

function LaunchRow({ row, onChange }: LaunchRowProps) {
  return (
    <div className="launch-row">
      <input
        type="checkbox"
        checked={row.enabled}
        onChange={(e) => onChange({ ...row, enabled: e.currentTarget.checked })}
        title="Enabled"
      />
      <span className="launch-row-name">{row.name}</span>
      <span className="launch-row-path" title={row.path}>
        {row.path}
      </span>
      <button
        type="button"
        disabled={!row.enabled}
        className="open-with-toggle"
        onClick={() =>
          onChange({
            ...row,
            openWith: row.openWith === "terminal" ? "vscode" : "terminal",
          })
        }
      >
        {row.openWith === "terminal" ? "Terminal" : "VS Code"}
      </button>
    </div>
  );
}

function ProjectLaunchModal({ project, onClose, onUpdated, onEdit }: Props) {
  const [rows, setRows] = useState<ServiceRow[]>(project.services);
  const [launching, setLaunching] = useState(false);
  const [status, setStatus] = useState<string[]>([]);
  const [ignoreCommands, setIgnoreCommands] = useState(false);

  function updateRow(updated: ServiceRow) {
    setRows((prev) => prev.map((r) => (r.id === updated.id ? updated : r)));
  }

  function resetToDefaults() {
    setRows(project.services);
    setIgnoreCommands(false);
    setStatus([]);
  }

  async function handleLaunch() {
    setLaunching(true);
    const lines: string[] = [];
    try {
      const updated: Project = { ...project, services: rows, updatedAt: new Date().toISOString() };
      await saveProject(updated);
      onUpdated(updated);

      const enabled = rows.filter((r) => r.enabled);
      const terminalRows = enabled.filter((r) => r.openWith === "terminal");
      const vscodeRows = enabled.filter((r) => r.openWith === "vscode");

      if (terminalRows.length > 0) {
        try {
          await invoke("open_in_terminal", {
            services: terminalRows.map((r) => ({
              name: r.name,
              path: r.path,
              command: ignoreCommands ? "" : r.command,
            })),
          });
          lines.push(`OK: opened ${terminalRows.length} terminal session(s)`);
        } catch (e) {
          lines.push(`FAIL: terminal — ${e}`);
        }
      }

      for (const row of vscodeRows) {
        try {
          await invoke("open_in_vscode", { path: row.path });
          lines.push(`OK: ${row.name} (VS Code)`);
        } catch (e) {
          lines.push(`FAIL: ${row.name} — ${e}`);
        }
      }

      setStatus(lines);
    } finally {
      setLaunching(false);
    }
  }

  const Icon = getIcon(project.icon.name);
  const enabledCount = rows.filter((r) => r.enabled).length;

  return (
    <div className="modal-backdrop">
      <div className="modal modal-wide">
        <header className="modal-topbar">
          <h2>{project.name}</h2>
          <button type="button" className="modal-close" onClick={onClose} aria-label="Close">
            ✕
          </button>
        </header>

        <div className="modal-split">
          <div
            className="modal-pane modal-pane-appearance"
            style={{ ["--pane-tint" as string]: `${project.color}14` }}
          >
            <div
              className={launching ? "identity-preview launch-icon-active" : "identity-preview"}
              style={{ borderColor: project.color }}
            >
              {Icon && <Icon size={56} primaryColor={project.color} />}
            </div>

            <p className="identity-name">{project.name}</p>
            <p className="identity-stat">
              {enabledCount} of {rows.length} service{rows.length === 1 ? "" : "s"} enabled
            </p>

            <button type="button" className="edit-project-btn" onClick={onEdit}>
              ⚙ Edit project
            </button>
          </div>

          <div className="modal-pane modal-pane-config">
            <div className="pane-heading">
              <h3>Services</h3>
              <p>Choose what to open, then launch.</p>
            </div>

            {rows.length > 0 && (
              <div className="launch-table-head">
                <span />
                <span>Name</span>
                <span>Location</span>
                <span>Opens in</span>
              </div>
            )}

            <div className="service-table-body">
              {rows.map((row) => (
                <LaunchRow key={row.id} row={row} onChange={updateRow} />
              ))}
            </div>

            {status.length > 0 && <pre className="status-log">{status.join("\n")}</pre>}
          </div>
        </div>

        <footer className="modal-actions">
          <label className="ignore-commands-toggle">
            <input
              type="checkbox"
              checked={ignoreCommands}
              onChange={(e) => setIgnoreCommands(e.currentTarget.checked)}
            />
            Ignore commands on launch
          </label>
          <button type="button" onClick={onClose}>
            Close
          </button>
          <button type="button" onClick={resetToDefaults}>
            Reset to defaults
          </button>
          <button
            type="button"
            className="btn-primary"
            style={{ background: project.color }}
            onClick={handleLaunch}
            disabled={launching || enabledCount === 0}
          >
            {launching ? "Launching…" : "Launch"}
          </button>
        </footer>
      </div>
    </div>
  );
}

export default ProjectLaunchModal;
