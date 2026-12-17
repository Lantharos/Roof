import { t } from "../../../../../../app/i18n/index.ts";

const sizes = {
  small: () => t("widgets-size-small"),
  wide: () => t("widgets-size-wide"),
  tall: () => t("widgets-size-tall"),
  large: () => t("widgets-size-large"),
  "extra-wide": () => t("widgets-size-extra-wide"),
  "extra-large": () => t("widgets-size-extra-large"),
};

export type WidgetSize = keyof typeof sizes;
export const sizeName = (size: WidgetSize) => sizes[size]();
