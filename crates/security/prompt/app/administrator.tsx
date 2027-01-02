import { post } from "@lantharos/adler/shell";

import { t } from "../../../../app/i18n/index.ts";
import { Dialog } from "./dialog.tsx";
import { Glyph, List, Row } from "./portal/rows.tsx";

export function Administrator(props: { kiosk: boolean }) {
  const choose = (action: string) => post("answer", { action });
  return (
    <Dialog
      icon="system-lock-screen"
      title={t("administrator-managed")}
      description={t("administrator-choose")}
      choices={[{ label: t("administrator-cancel"), pick: () => choose("cancel") }]}
    >
      <List>
        {props.kiosk && <Row picture={<Glyph name="system-reboot" />} title={t("administrator-restart")} onClick={() => choose("restart")} />}
        <Row picture={<Glyph name="preferences-system" />} title={t("administrator-settings")} onClick={() => choose("settings")} />
        <Row
          picture={<Glyph name="system-log-out" />}
          title={props.kiosk ? t("administrator-leave") : t("administrator-sign-out")}
          onClick={() => choose(props.kiosk ? "leave" : "logout")}
        />
      </List>
    </Dialog>
  );
}
