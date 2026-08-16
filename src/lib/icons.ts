import * as Icons from "@animated-color-icons/lucide-react";
import type { AnimatedIconProps } from "@animated-color-icons/lucide-react";
import type { ComponentType } from "react";

export const ICON_NAMES: string[] = Object.keys(Icons).sort();

export function getIcon(name: string): ComponentType<AnimatedIconProps> | undefined {
  return Icons[name];
}
