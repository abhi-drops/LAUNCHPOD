import { useState } from "react";
import { joinCommandSteps, parseCommandSteps } from "../lib/commandSteps";

type Props = {
  label: string; // e.g. "Command", "Check command"
  value: string;
  presets?: string[];
  stepPlaceholder?: string;
  onSave: (command: string) => void;
  onClose: () => void;
};

function CommandEditorModal({
  label,
  value,
  presets,
  stepPlaceholder = "e.g. npm run dev",
  onSave,
  onClose,
}: Props) {
  const [steps, setSteps] = useState<string[]>(() => parseCommandSteps(value));

  function updateStep(index: number, text: string) {
    setSteps((prev) => prev.map((s, i) => (i === index ? text : s)));
  }

  function addStep(text = "") {
    setSteps((prev) => {
      // A single untouched blank step is a placeholder, not a real one —
      // fill it in rather than leaving it dangling above the new step.
      if (prev.length === 1 && prev[0] === "") return [text];
      return [...prev, text];
    });
  }

  function removeStep(index: number) {
    setSteps((prev) => (prev.length <= 1 ? [""] : prev.filter((_, i) => i !== index)));
  }

  function moveStep(index: number, direction: -1 | 1) {
    setSteps((prev) => {
      const target = index + direction;
      if (target < 0 || target >= prev.length) return prev;
      const next = [...prev];
      [next[index], next[target]] = [next[target], next[index]];
      return next;
    });
  }

  function handleSave() {
    onSave(joinCommandSteps(steps));
    onClose();
  }

  const preview = joinCommandSteps(steps);

  return (
    <div className="modal-backdrop">
      <div className="modal command-modal">
        <header className="modal-topbar">
          <h2>Edit {label.toLowerCase()}</h2>
          <button type="button" className="modal-close" onClick={onClose} aria-label="Close">
            ✕
          </button>
        </header>

        <div className="command-modal-body">
          <p className="command-modal-hint">Steps run in order, left to right — each one starts only if the last succeeded.</p>

          <div className="command-steps">
            {steps.map((step, i) => (
              <div className="command-step" key={i}>
                <span className="command-step-index">{i + 1}</span>
                <input
                  value={step}
                  placeholder={stepPlaceholder}
                  onChange={(e) => updateStep(i, e.currentTarget.value)}
                  autoFocus={i === steps.length - 1 && step === ""}
                />
                <div className="command-step-actions">
                  <button
                    type="button"
                    onClick={() => moveStep(i, -1)}
                    disabled={i === 0}
                    aria-label="Move step up"
                    title="Move up"
                  >
                    ↑
                  </button>
                  <button
                    type="button"
                    onClick={() => moveStep(i, 1)}
                    disabled={i === steps.length - 1}
                    aria-label="Move step down"
                    title="Move down"
                  >
                    ↓
                  </button>
                  <button
                    type="button"
                    onClick={() => removeStep(i)}
                    aria-label="Remove step"
                    title="Remove step"
                  >
                    ✕
                  </button>
                </div>
              </div>
            ))}
          </div>

          <button type="button" className="add-step-btn" onClick={() => addStep()}>
            + Add step
          </button>

          {presets && presets.length > 0 && (
            <div className="command-presets">
              <span className="field-label">Quick add</span>
              <div className="command-preset-chips">
                {presets.map((p) => (
                  <button
                    type="button"
                    key={p}
                    className="command-preset-chip"
                    onClick={() => addStep(p)}
                  >
                    {p}
                  </button>
                ))}
              </div>
            </div>
          )}

          <div className="command-preview">
            <span className="field-label">Preview</span>
            <pre>{preview || "No command — just opens the folder"}</pre>
          </div>
        </div>

        <footer className="modal-actions">
          <button type="button" onClick={onClose}>
            Cancel
          </button>
          <button type="button" className="btn-primary" onClick={handleSave}>
            Save
          </button>
        </footer>
      </div>
    </div>
  );
}

export default CommandEditorModal;
