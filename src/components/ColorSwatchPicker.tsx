const PRESET_COLORS = [
  "#3FA34D", // green
  "#2F8FD8", // blue
  "#D6873F", // amber
  "#D64545", // red
  "#8A5FD6", // violet
  "#3FBFB0", // teal
  "#D63F8E", // pink
  "#6B7280", // slate
  "#C9A227", // gold
  "#4F6BD6", // indigo
  "#7FA83F", // olive
  "#D65F3F", // rust
  "#3FA3A3", // cyan
  "#A83F6B", // maroon
];

type Props = {
  value: string;
  onChange: (color: string) => void;
};

function ColorSwatchPicker({ value, onChange }: Props) {
  return (
    <div className="color-swatch-picker">
      {PRESET_COLORS.map((color) => (
        <button
          key={color}
          type="button"
          className={color.toLowerCase() === value.toLowerCase() ? "swatch selected" : "swatch"}
          style={{ backgroundColor: color }}
          onClick={() => onChange(color)}
          aria-label={color}
          title={color}
        />
      ))}
      <input
        className="color-hex-input"
        value={value}
        placeholder="#RRGGBB"
        onChange={(e) => onChange(e.currentTarget.value)}
      />
    </div>
  );
}

export default ColorSwatchPicker;
