import { open } from "@tauri-apps/plugin-dialog";
import type { ServiceRow } from "../types";
import CommandField from "./CommandField";

const COMMAND_PRESETS = ["git pull", "npm install", "npm run dev", "npm run build", "npm test"];

type Props = {
  row: ServiceRow;
  onChange: (row: ServiceRow) => void;
  onDelete: () => void;
};

function ServiceRowEditor({ row, onChange, onDelete }: Props) {
  async function pickPath() {
    const dir = await open({ directory: true });
    if (dir) onChange({ ...row, path: dir });
  }

  return (
    <div className="service-row">
      <input
        type="checkbox"
        checked={row.enabled}
        onChange={(e) => onChange({ ...row, enabled: e.currentTarget.checked })}
        title="Enabled"
      />
      <input
        className="service-row-name"
        value={row.name}
        placeholder="Name"
        onChange={(e) => onChange({ ...row, name: e.currentTarget.value })}
      />
      <button type="button" onClick={pickPath}>
        {row.path || "Choose folder…"}
      </button>
      <CommandField
        className="service-row-command"
        value={row.command}
        onChange={(command) => onChange({ ...row, command })}
        label="Command"
        placeholder="No command — click to add"
        presets={COMMAND_PRESETS}
      />
      <button
        type="button"
        onClick={() =>
          onChange({
            ...row,
            openWith: row.openWith === "terminal" ? "vscode" : "terminal",
          })
        }
      >
        {row.openWith === "terminal" ? "Terminal" : "VS Code"}
      </button>
      <button type="button" onClick={onDelete} aria-label="Delete row">
        ✕
      </button>
    </div>
  );
}

export default ServiceRowEditor;
