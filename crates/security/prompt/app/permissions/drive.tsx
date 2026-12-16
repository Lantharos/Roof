import { post } from "@lantharos/adler";

import { t } from "../../../../../app/i18n/index.ts";
import { Dialog } from "../dialog.tsx";
import type { DrivePrompt } from "../feeds.ts";
import { appKnown, appName, appPicture } from "./asker.tsx";

const UNITS = ["kB", "MB", "GB", "TB", "PB"];

function sized(bytes: number): string {
  let size = bytes;
  let unit = "bytes";
  for (const next of UNITS) {
    if (size < 1000) break;
    size /= 1000;
    unit = next;
  }
  return unit === "bytes" ? `${bytes} bytes` : `${size.toFixed(1)} ${unit}`;
}

export function Drive(props: { prompt: DrivePrompt }) {
  const { prompt } = props;
  const name = appName(prompt.appId);
  const answer = (allow: boolean) => post("answer", { allow });
  return (
    <Dialog
      picture={appPicture(prompt.appId)}
      icon={appKnown(prompt.appId) ? "application-x-executable" : "drive-harddisk"}
      title={prompt.label ? t("drive-access-title", { app: name, drive: prompt.label }) : t("drive-access-title-unnamed", { app: name })}
      description={t("drive-access-body", { app: name, size: sized(prompt.size) })}
      choices={[
        { label: t("portal-deny"), pick: () => answer(false), suggested: true },
        { label: t("portal-allow"), pick: () => answer(true) },
      ]}
      preferred={0}
    />
  );
}
