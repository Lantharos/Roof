import { feed } from "@lantharos/adler/shell";

export type Role = "normal" | "default" | "cancel" | "destructive";

export interface Button {
  label: string;
  role: Role;
}

export interface Alert {
  id: number;
  title: string;
  message: string;
  buttons: Button[];
  field: { text: string; placeholder: string } | null;
  details: string | null;
  sheet: { window: string; top: number } | null;
  appId: string | null;
}

export const alerts = feed<Alert[]>("alerts");
