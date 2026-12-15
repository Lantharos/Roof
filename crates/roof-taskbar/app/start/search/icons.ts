import { symbol, type AppInfo } from "@lantharos/adler";

import type { Icon } from "./item.ts";

const FOLDER = "folder";
const BY_EXTENSION: Record<string, string> = {
  pdf: "x-office-document",
  doc: "x-office-document",
  docx: "x-office-document",
  odt: "x-office-document",
  rtf: "x-office-document",
  xls: "x-office-spreadsheet",
  xlsx: "x-office-spreadsheet",
  ods: "x-office-spreadsheet",
  csv: "x-office-spreadsheet",
  ppt: "x-office-presentation",
  pptx: "x-office-presentation",
  odp: "x-office-presentation",
  png: "image-x-generic",
  jpg: "image-x-generic",
  jpeg: "image-x-generic",
  gif: "image-x-generic",
  webp: "image-x-generic",
  svg: "image-x-generic",
  heic: "image-x-generic",
  avif: "image-x-generic",
  mp3: "audio-x-generic",
  ogg: "audio-x-generic",
  flac: "audio-x-generic",
  wav: "audio-x-generic",
  opus: "audio-x-generic",
  m4a: "audio-x-generic",
  mp4: "video-x-generic",
  mkv: "video-x-generic",
  webm: "video-x-generic",
  mov: "video-x-generic",
  avi: "video-x-generic",
  zip: "package-x-generic",
  tar: "package-x-generic",
  gz: "package-x-generic",
  xz: "package-x-generic",
  zst: "package-x-generic",
  "7z": "package-x-generic",
  rar: "package-x-generic",
  html: "text-html",
  htm: "text-html",
  sh: "text-x-script",
  py: "text-x-script",
  iso: "media-optical",
};

export const symbolIcon = (name: string): Icon => ({ src: symbol(name), symbolic: true });

export const appIcon = (app: AppInfo): Icon => (app.icon ? { src: app.icon, symbolic: false } : symbolIcon("application-x-executable"));

export function fileIcon(name: string, folder: boolean): Icon {
  if (folder) return symbolIcon(FOLDER);
  const dot = name.lastIndexOf(".");
  const extension = dot > 0 ? name.slice(dot + 1).toLowerCase() : "";
  return symbolIcon(BY_EXTENSION[extension] ?? "text-x-generic");
}
