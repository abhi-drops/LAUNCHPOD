// @animated-color-icons/lucide-react ships no type declarations — this is a
// minimal shim matching its real runtime shape (verified by reading
// node_modules/@animated-color-icons/lucide-react/Atom.jsx directly):
// ~1,933 named exports, each a forwardRef React component with these props.
declare module "@animated-color-icons/lucide-react" {
  import type { ComponentType, CSSProperties } from "react";

  export type AnimatedIconProps = {
    size?: number;
    color?: string;
    primaryColor?: string;
    secondaryColor?: string;
    strokeWidth?: number;
    className?: string;
    label?: string;
    style?: CSSProperties;
  };

  const icons: Record<string, ComponentType<AnimatedIconProps>>;
  export = icons;
}
