import { createSignal, onKey, open, type Child } from "@lantharos/adler";
import { post } from "@lantharos/adler/shell";

import { t } from "../../../../../app/i18n/index.ts";
import { Dialog, type Choice } from "../dialog.tsx";
import type { PrintPrompt } from "../feeds.ts";
import { List, Row } from "../portal/rows.tsx";
import { answered, defaultPrinter, forPrinter, ready, type Choices, type Wanted } from "./choices.ts";
import { Form, PrinterGlyph, type Typing } from "./form.tsx";
import { papers, sizeLabel } from "./paper.ts";
import { pageChoices, status, type PrintDetails, type Printer } from "./printers.ts";

type Picking = "printer" | "paper" | null;

const DIGITS = /^[0-9]$/;
const RANGE_KEYS = /^[0-9,\- –]$/;

function Picker(props: { title: string; children: Child }) {
  return (
    <view class="flex-col gap-2">
      <view class="text-[13px] font-medium text-ink-80">{props.title}</view>
      <List>{props.children}</List>
    </view>
  );
}

function Printing(props: { details: PrintDetails; title: string }) {
  const { details } = props;
  const wanted: Wanted = { ...details.preferences };
  const offeredPages = (printer: Printer) => pageChoices(details, printer);
  const first = defaultPrinter(details.printers, wanted.printer);
  const [choices, setChoices] = createSignal<Choices>(forPrinter(first, wanted, offeredPages(first)));
  const [picking, setPicking] = createSignal<Picking>(null);
  const [typing, setTyping] = createSignal<Typing>(null);
  const [copiesText, setCopiesText] = createSignal("");
  const update = (changes: Partial<Choices>) => {
    Object.assign(wanted, changes);
    setChoices({ ...choices(), ...changes });
  };
  const setCopies = (copies: number) => update({ copies: Math.min(Math.max(copies, 1), choices().printer.maxCopies) });
  const type = (field: Typing) => {
    setCopiesText(field === "copies" ? String(choices().copies) : "");
    setTyping(field);
  };
  const pick = (printer: Printer) => {
    wanted.printer = printer.name;
    setChoices(forPrinter(printer, wanted, offeredPages(printer)));
    setPicking(null);
  };

  onKey((key) => {
    const field = typing();
    if (!field || picking()) return;
    const editing = field === "copies" ? copiesText() : choices().ranges;
    const edited =
      key.key === "BackSpace"
        ? [...editing].slice(0, -1).join("")
        : key.text && !key.ctrl && !key.alt && (field === "copies" ? DIGITS : RANGE_KEYS).test(key.text)
          ? editing + key.text
          : null;
    if (edited === null) return;
    if (field === "ranges") return update({ ranges: edited });
    setCopiesText(edited);
    const typed = Number.parseInt(edited, 10);
    if (Number.isInteger(typed)) setCopies(typed);
  });

  const formChoices: Choice[] = [
    { label: t("portal-cancel"), pick: () => post("answer", {}) },
    {
      label: details.acceptLabel || t("print-accept"),
      enabled: () => ready(choices()),
      pick: () => post("answer", { choices: answered(choices()) }),
      suggested: true,
    },
  ];
  const back: Choice[] = [{ label: t("print-back"), pick: () => setPicking(null) }];
  return (
    <Dialog icon="printer" title={props.title} size="wide" choices={() => (picking() ? back : formChoices)}>
      {() => {
        const shown = picking();
        if (shown === "printer") {
          return (
            <Picker title={t("print-printer")}>
              {details.printers.map((printer) => (
                <Row
                  picture={<PrinterGlyph />}
                  title={printer.description}
                  subtitle={status(printer)}
                  chosen={() => printer.name === choices().printer.name}
                  checks
                  onClick={() => pick(printer)}
                />
              ))}
            </Picker>
          );
        }
        if (shown === "paper") {
          return (
            <Picker title={t("print-paper")}>
              {papers(choices().printer.media).map((paper) => (
                <Row
                  title={paper.name}
                  subtitle={sizeLabel(paper)}
                  chosen={() => paper.keyword === choices().paper?.keyword}
                  checks
                  onClick={() => {
                    wanted.size = [paper.width, paper.height];
                    setChoices({ ...choices(), paper });
                    setPicking(null);
                  }}
                />
              ))}
            </Picker>
          );
        }
        return (
          <Form
            details={details}
            choices={choices}
            update={update}
            setCopies={setCopies}
            copiesText={copiesText}
            typing={typing}
            type={type}
            pickPrinter={details.printers.length > 1 ? () => setPicking("printer") : undefined}
            pickPaper={() => setPicking("paper")}
          />
        );
      }}
    </Dialog>
  );
}

export function Print(props: { prompt: PrintPrompt }) {
  const { details } = props.prompt;
  const title = details.appName ? t("print-title-from-app", { appName: details.appName }) : t("print-title");
  if (details.printers.length) return <Printing details={details} title={title} />;
  return (
    <Dialog
      icon="printer"
      title={title}
      description={t("print-no-printers")}
      size="wide"
      choices={[
        { label: t("portal-cancel"), pick: () => post("answer", {}) },
        {
          label: t("print-open-settings"),
          pick: () => {
            open("luft-settings:printers");
            post("answer", {});
          },
          suggested: true,
        },
      ]}
    />
  );
}

export function TurnPages(props: { printer: string }) {
  const answer = (confirmed: boolean) => post("answer", { confirmed });
  return (
    <Dialog
      icon="printer"
      title={t("print-turn-pages-title")}
      description={t("print-turn-pages-description", { printer: props.printer })}
      choices={[
        { label: t("portal-cancel"), pick: () => answer(false) },
        { label: t("print-turn-pages-continue"), pick: () => answer(true), suggested: true },
      ]}
    />
  );
}
