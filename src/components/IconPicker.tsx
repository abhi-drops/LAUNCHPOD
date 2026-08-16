import { useMemo, useState } from "react";
import { ICON_NAMES, getIcon } from "../lib/icons";
import type { IconRef } from "../types";

const PAGE_SIZE = 60;

type Props = {
  value: IconRef;
  onChange: (icon: IconRef) => void;
};

function IconPicker({ value, onChange }: Props) {
  const [query, setQuery] = useState("");
  const [visibleCount, setVisibleCount] = useState(PAGE_SIZE);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return ICON_NAMES;
    return ICON_NAMES.filter((name) => name.toLowerCase().includes(q));
  }, [query]);

  const visible = filtered.slice(0, visibleCount);

  return (
    <div className="icon-picker">
      <input
        value={query}
        placeholder="Search icons…"
        onChange={(e) => {
          setQuery(e.currentTarget.value);
          setVisibleCount(PAGE_SIZE);
        }}
      />
      <div className="icon-picker-grid">
        {visible.map((name) => {
          const Icon = getIcon(name);
          if (!Icon) return null;
          const selected = name === value.name;
          return (
            <button
              key={name}
              type="button"
              className={selected ? "icon-picker-item selected" : "icon-picker-item"}
              onClick={() => onChange({ set: "lucide", name })}
              title={name}
            >
              <Icon size={28} primaryColor="currentColor" />
            </button>
          );
        })}
      </div>
      {visibleCount < filtered.length && (
        <button type="button" onClick={() => setVisibleCount((c) => c + PAGE_SIZE)}>
          Load more ({filtered.length - visibleCount} remaining)
        </button>
      )}
    </div>
  );
}

export default IconPicker;
