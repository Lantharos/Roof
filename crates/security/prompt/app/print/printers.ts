import { t } from "../../../../../app/i18n/index.ts";
import type { PageChoice } from "./choices.ts";

export interface Printer {
  name: string;
  description: string;
  location: string;
  paused: boolean;
  accepting: boolean;
  isDefault: boolean;
  media: string[];
  mediaDefault: string;
  sides: string[];
  sidesDefault: string;
  colorModes: string[];
  colorModeDefault: string;
  maxCopies: number;
  pageRanges: boolean;
}

export interface Preferences {
  printer?: string;
  copies?: number;
  collate?: boolean;
  pages?: PageChoice;
  ranges?: string;
  size?: [width: number, height: number];
  orientation?: "portrait" | "landscape";
  sides?: string;
  colorMode?: string;
}

export interface PrintDetails {
  appName: string | null;
  acceptLabel: string;
  printers: Printer[];
  preferences: Preferences;
  pages: PageChoice[];
  rangesNeedSupport: boolean;
  layout: boolean;
}

export function status(printer: Printer): string {
  if (!printer.accepting) return t("print-printer-not-accepting");
  return printer.paused ? t("print-printer-paused") : printer.location;
}

export function pageChoices(details: PrintDetails, printer: Printer): PageChoice[] {
  return details.pages.filter((pages) => pages !== "ranges" || !details.rangesNeedSupport || printer.pageRanges);
}
