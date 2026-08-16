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

  function updateRow(updated: ServiceRow) {
    setRows((prev) => prev.map((r) => (r.id === updated.id ? updated : r)));
  }

  function resetToDefaults() {
    setRows(project.services);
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
          await invoke("open_in_iterm", {
            services: terminalRows.map((r) => ({
              name: r.name,
              path: r.path,
              command: r.command,
            })),
          });
          lines.push(`OK: opened ${terminalRows.length} iTerm tab(s)`);
        } catch (e) {
          lines.push(`FAIL: iTerm — ${e}`);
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

  return (
    <div className="modal-backdrop">
      <div className="modal" style={{ borderTop: `4px solid ${project.color}` }}>
        <div className="project-header-fields">
          {Icon && (
            <span className={launching ? "launch-icon-active" : undefined}>
              <Icon size={32} primaryColor={project.color} />
            </span>
          )}
          <h2>{project.name}</h2>
          <button type="button" onClick={onEdit} aria-label="Edit project" title="Edit project">
            ⚙
          </button>
        </div>

        <div className="service-rows">
          {rows.map((row) => (
            <LaunchRow key={row.id} row={row} onChange={updateRow} />
          ))}
        </div>

        {status.length > 0 && <pre className="status-log">{status.join("\n")}</pre>}

        <div className="modal-actions">
          <button type="button" onClick={onClose}>
            Close
          </button>
          <button type="button" onClick={resetToDefaults}>
            Reset to Defaults
          </button>
          <button type="button" onClick={handleLaunch} disabled={launching}>
            {launching ? "Launching…" : "Launch"}
          </button>
        </div>
      </div>
    </div>
  );
}

export default ProjectLaunchModal;
