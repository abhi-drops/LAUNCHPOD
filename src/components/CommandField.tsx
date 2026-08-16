import { useState } from "react";
import { parseCommandSteps } from "../lib/commandSteps";
import CommandEditorModal from "./CommandEditorModal";

type Props = {
  value: string;
  onChange: (command: string) => void;
  label: string; // e.g. "Command", "Check command" — used as the modal title
  placeholder?: string; // shown on the trigger button when empty
  stepPlaceholder?: string; // shown inside each step input in the editor, e.g. "e.g. pgrep -x nginx"
  presets?: string[];
  className?: string;
};

function CommandField({
  value,
  onChange,
  label,
  placeholder,
  stepPlaceholder,
  presets,
  className,
}: Props) {
  const [editing, setEditing] = useState(false);
  const stepCount = value.trim() ? parseCommandSteps(value).length : 0;

  return (
    <>
      <button
        type="button"
        className={className ? `command-field-trigger ${className}` : "command-field-trigger"}
        onClick={() => setEditing(true)}
        title={value || placeholder}
      >
        <span className={value ? "command-field-text" : "command-field-text placeholder"}>
          {value || placeholder || "No command"}
        </span>
        {stepCount > 1 && <span className="command-step-badge">{stepCount}</span>}
      </button>

      {editing && (
        <CommandEditorModal
          label={label}
          value={value}
          presets={presets}
          stepPlaceholder={stepPlaceholder}
          onSave={onChange}
          onClose={() => setEditing(false)}
        />
      )}
    </>
  );
}

export default CommandField;
