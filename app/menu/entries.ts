export interface MenuIcon {
  src: string;
  symbolic: boolean;
}

export interface MenuAction {
  label: string;
  detail?: string;
  enabled?: boolean;
  checked?: boolean | null;
  icon?: MenuIcon | null;
  run: () => void;
}

export interface MenuGroup {
  label: string;
  enabled?: boolean;
  icon?: MenuIcon | null;
  open?: () => void;
  close?: () => void;
  children: () => MenuEntry[] | undefined;
}

export type MenuEntry = "separator" | MenuAction | MenuGroup;

export function isGroup(entry: MenuAction | MenuGroup): entry is MenuGroup {
  return "children" in entry;
}

export function choices(entries: MenuEntry[]): (MenuAction | MenuGroup)[] {
  return entries.filter((entry): entry is MenuAction | MenuGroup => entry !== "separator");
}

export function grouped(groups: MenuEntry[][]): MenuEntry[] {
  return groups.filter((group) => group.length > 0).flatMap((group, index) => (index > 0 ? ["separator", ...group] : group));
}
