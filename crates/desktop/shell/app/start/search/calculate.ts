import { formats } from "../../../../../../app/i18n/index.ts";
import { copyText } from "../../pickers/index.ts";
import { closeStart } from "../state.ts";
import { answer } from "./answers/answers.ts";
import { evaluate } from "./calculator/expression.ts";
import { convert } from "./calculator/units.ts";
import { symbolIcon } from "./icons.ts";
import type { SearchItem } from "./item.ts";

function result(text: string, locale: string): string | undefined {
  const number = new Intl.NumberFormat(locale, { maximumSignificantDigits: 12 });
  const decimal = number.format(1.5).includes(",") ? "," : ".";
  const value = evaluate(text, true, decimal);
  if (value !== null) return number.format(value);
  const converted = convert(text, decimal);
  if (converted?.to.dimension === "currency") {
    return new Intl.NumberFormat(locale, { style: "currency", currency: converted.to.symbol }).format(converted.value);
  }
  if (converted) return number.format(converted.value) + " " + converted.to.symbol;
  const zone = Intl.DateTimeFormat().resolvedOptions().timeZone;
  const found = answer(text, { locale, now: Date.now(), zone });
  if (!found) return;
  switch (found.kind) {
    case "number":
      return number.format(found.value) + (found.percent ? "%" : "");
    case "time":
      return new Intl.DateTimeFormat(locale, { timeZone: found.at.zone, timeStyle: "short" }).format(found.instant);
    case "date":
      return new Intl.DateTimeFormat(locale, { dateStyle: "long", timeZone: "UTC" }).format(Date.UTC(found.date.year, found.date.month - 1, found.date.day));
    case "span":
      return new Intl.ListFormat(locale).format(
        Object.entries(found.parts)
          .filter(([unit, count]) => count || unit === found.unit && !Object.values(found.parts).some(Boolean))
          .map(([unit, count]) => new Intl.NumberFormat(locale, { style: "unit", unit: unit.slice(0, -1), unitDisplay: "long" }).format(count)),
      );
  }
}

export function calculate(text: string): SearchItem | undefined {
  if (!text) return;
  const title = result(text, formats());
  if (!title) return;
  return { key: "answer", preview: "answer", title, description: text, icon: symbolIcon("accessories-calculator"), activate: () => { copyText(title); closeStart(); } };
}
