import { symbol, type Accessor } from "@lantharos/adler";

import { palette } from "../../../../app/palette.ts";
import { Glyph, Row } from "../portal/rows.tsx";
import {
  BY_HAND,
  COLOR,
  colorModesOffered,
  LONG_EDGE,
  MONOCHROME,
  ONE_SIDED,
  SHORT_EDGE,
  sidesOffered,
  type Choices,
  type Margins,
  type Orientation,
  type PageChoice,
} from "./choices.ts";
import { Entry, Field, Pick, Segments, Stepper, type Segment } from "./controls.tsx";
import { papers } from "./paper.ts";
import { pageChoices, status, type PrintDetails } from "./printers.ts";

export type Typing = "copies" | "ranges" | null;

const PAGES: Record<PageChoice, string> = { all: "All", current: "Current", selection: "Selection", ranges: "Range" };
const ORIENTATIONS: Record<Orientation, string> = { portrait: "Portrait", landscape: "Landscape" };
const MARGINS: Record<Margins, string> = { default: "Default", none: "None", narrow: "Narrow", wide: "Wide" };
const SIDES: Record<string, string> = { [ONE_SIDED]: "Off", [LONG_EDGE]: "Long edge", [SHORT_EDGE]: "Short edge", [BY_HAND]: "By hand" };
const COLOR_MODES: Record<string, string> = { [COLOR]: "Color", [MONOCHROME]: "Black and white" };

function labelled<T extends string>(values: T[], labels: Record<T, string>): Segment<T>[] {
  return values.map((value) => ({ value, label: labels[value] }));
}

export function PrinterGlyph() {
  return <Glyph name="printer" />;
}

export interface FormProps {
  details: PrintDetails;
  choices: Accessor<Choices>;
  update: (changes: Partial<Choices>) => void;
  setCopies: (copies: number) => void;
  copiesText: Accessor<string>;
  typing: Accessor<Typing>;
  type: (field: Typing) => void;
  pickPrinter?: () => void;
  pickPaper: () => void;
}

export function Form(props: FormProps) {
  const { details, choices, update, typing, type } = props;
  const printer = () => choices().printer;
  const arrow = props.pickPrinter && <image class="size-3.5 shrink-0" src={symbol("pan-end")} fit="contain" tint={palette["ink-62"]} />;
  const choosePages = (pages: PageChoice) => {
    update({ pages });
    type(pages === "ranges" ? "ranges" : null);
  };
  return (
    <view class="flex-col gap-2">
      <view class="mb-1 flex-col">
        <Row picture={<PrinterGlyph />} title={printer().description} subtitle={status(printer())} filled trailing={arrow} onClick={props.pickPrinter} />
      </view>
      <Field label="Copies">
        <Stepper
          value={() => choices().copies}
          most={printer().maxCopies}
          set={(copies) => {
            type(null);
            props.setCopies(copies);
          }}
          count={
            <view class="w-12 flex-col">
              <Entry text={() => (typing() === "copies" ? props.copiesText() : String(choices().copies))} typing={() => typing() === "copies"} focus={() => type("copies")} />
            </view>
          }
        />
      </Field>
      {pageChoices(details, printer()).length > 1 && (
        <Field label="Pages">
          <Segments options={labelled(pageChoices(details, printer()), PAGES)} chosen={() => choices().pages} choose={choosePages} />
        </Field>
      )}
      {() =>
        choices().pages === "ranges" && (
          <Entry text={() => choices().ranges} hint="For example 1-3, 5" typing={() => typing() === "ranges"} focus={() => type("ranges")} />
        )
      }
      {choices().paper && papers(printer().media).length > 1 && (
        <Field label="Paper">
          <Pick label={() => choices().paper?.name ?? ""} open={props.pickPaper} />
        </Field>
      )}
      {details.layout && (
        <Field label="Orientation">
          <Segments options={labelled(["portrait", "landscape"], ORIENTATIONS)} chosen={() => choices().orientation} choose={(orientation) => update({ orientation })} />
        </Field>
      )}
      {details.layout && (
        <Field label="Margins">
          <Segments options={labelled(["default", "none", "narrow", "wide"], MARGINS)} chosen={() => choices().margins} choose={(margins) => update({ margins })} />
        </Field>
      )}
      <Field label="Two-sided">
        <Segments options={labelled(sidesOffered(printer()), SIDES)} chosen={() => choices().sides} choose={(sides) => update({ sides })} />
      </Field>
      {colorModesOffered(printer()).length > 1 && (
        <Field label="Color">
          <Segments options={labelled(colorModesOffered(printer()), COLOR_MODES)} chosen={() => choices().colorMode} choose={(colorMode) => update({ colorMode })} />
        </Field>
      )}
    </view>
  );
}
