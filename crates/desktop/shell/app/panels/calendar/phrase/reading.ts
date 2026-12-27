import type { Lexicon } from "../../../start/search/answers/dates.ts";
import type { Day } from "../../../start/search/answers/days.ts";
import { Cursor } from "../../../start/search/answers/text.ts";

export class Reading extends Cursor {
  constructor(tokens: string[], readonly words: Lexicon, readonly today: Day, readonly now: number) {
    super(tokens);
  }
}
