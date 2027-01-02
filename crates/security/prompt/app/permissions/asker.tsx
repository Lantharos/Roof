import { app } from "@lantharos/adler/shell";

export function appPicture(appId: string) {
  const icon = appId && app(appId).icon;
  return icon ? <image class="size-11 mb-2" src={icon} fit="contain" /> : undefined;
}

export function appKnown(appId: string): boolean {
  return !!appId && !!app(appId).file;
}

export function appName(appId: string): string {
  const info = app(appId);
  return info.file ? info.name : appId;
}
