import { useState } from "react";
import type { PlatformInfo } from "../lib/platform";

type Props = {
  platform: PlatformInfo;
  value: string;
  onSave: (terminal: string) => void;
  onClose: () => void;
};

function TerminalSettingsModal({ platform, value, onSave, onClose }: Props) {
  const [draft, setDraft] = useState(value);
  const trimmed = draft.trim();

  return (
    <div className="modal-backdrop">
      <div className="modal terminal-settings-modal">
        <header className="modal-topbar">
          <h2>Terminal</h2>
          <button type="button" className="modal-close" onClick={onClose} aria-label="Close">
            ✕
          </button>
        </header>

        <div className="terminal-settings-body">
          <label className="field-group">
            <span className="field-label">Terminal override</span>
            <input
              list="known-terminals"
              placeholder={
                platform.detectedTerminal
                  ? `Auto-detect (using ${platform.detectedTerminal})`
                  : "Auto-detect (no supported terminal found)"
              }
              value={draft}
              onChange={(e) => setDraft(e.currentTarget.value)}
              spellCheck={false}
            />
            <datalist id="known-terminals">
              {platform.knownTerminals.map((name) => (
                <option key={name} value={name} />
              ))}
            </datalist>
          </label>

          <p className="terminal-settings-help">
            Leave blank to auto-detect. Pick a name from the list to use that terminal
            (gnome-terminal opens one window with a tab per service; the others open one window
            per service). Or enter your own command prefix, such as <code>foot -e</code>, and
            each service's shell command is appended to it.
          </p>

          <div className="terminal-settings-actions">
            <button type="button" onClick={onClose}>
              Cancel
            </button>
            <button
              type="button"
              className="terminal-settings-save"
              onClick={() => {
                onSave(trimmed);
                onClose();
              }}
            >
              Save
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}

export default TerminalSettingsModal;
