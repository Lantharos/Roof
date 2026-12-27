import { describe, expect, test } from "bun:test";

import { ruleOf } from "./pattern.ts";
import { plan } from "./phrase.ts";

const NOW = new Date(2026, 10, 5, 12, 0).getTime();
const read = (text: string, locale = "en-GB") => plan(text, NOW, locale);
const written = (time: number) => {
  const date = new Date(time);
  const two = (value: number) => String(value).padStart(2, "0");
  return `${date.getFullYear()}-${two(date.getMonth() + 1)}-${two(date.getDate())} ${two(date.getHours())}:${two(date.getMinutes())}`;
};
const shown = ({ title, when }: ReturnType<typeof plan>) => [title, when && written(when.start) + (when.allDay ? " all day" : "")];

describe("dates and times", () => {
  test.each([
    ["dentist tuesday 3pm", "Dentist", "2026-11-10 15:00"],
    ["call bob tomorrow at 9", "Call bob", "2026-11-06 09:00"],
    ["call bob tomorrow at 3", "Call bob", "2026-11-06 15:00"],
    ["lunch with ana at noon today", "Lunch with ana", "2026-11-05 12:00"],
    ["book flights next friday", "Book flights", "2026-11-13 00:00 all day"],
    ["book flights friday", "Book flights", "2026-11-06 00:00 all day"],
    ["tea at 14:30", "Tea", "2026-11-05 14:30"],
    ["tea at 9:15 pm", "Tea", "2026-11-05 21:15"],
    ["tea at 8am", "Tea", "2026-11-06 08:00"],
    ["tea at 8", "Tea", "2026-11-05 20:00"],
    ["tea at 8 p.m.", "Tea", "2026-11-05 20:00"],
    ["renew passport 3 march 2027", "Renew passport", "2027-03-03 00:00 all day"],
    ["renew passport on 3rd of march", "Renew passport", "2027-03-03 00:00 all day"],
    ["renew passport march 3", "Renew passport", "2027-03-03 00:00 all day"],
    ["renew passport dec 3rd, 2026", "Renew passport", "2026-12-03 00:00 all day"],
    ["renew passport 2027-01-02", "Renew passport", "2027-01-02 00:00 all day"],
    ["renew passport 24/12", "Renew passport", "2026-12-24 00:00 all day"],
    ["stretch in 30 minutes", "Stretch", "2026-11-05 12:30"],
    ["stretch in an hour", "Stretch", "2026-11-05 13:00"],
    ["stretch in half an hour", "Stretch", "2026-11-05 12:30"],
    ["oil change in 3 weeks", "Oil change", "2026-11-26 00:00 all day"],
    ["oil change next month", "Oil change", "2026-12-05 00:00 all day"],
    ["pay invoice the 20th", "Pay invoice", "2026-11-20 00:00 all day"],
    ["pay invoice the 2nd", "Pay invoice", "2026-12-02 00:00 all day"],
    ["film tonight", "Film", "2026-11-05 20:00"],
    ["film tomorrow evening at 9", "Film", "2026-11-06 21:00"],
    ["run this weekend", "Run", "2026-11-07 00:00 all day"],
    ["standup thursday 3pm", "Standup", "2026-11-05 15:00"],
    ["standup thursday 9am", "Standup", "2026-11-12 09:00"],
  ])("%s", (text, title, when) => expect(shown(read(text))).toEqual([title, when]));

  test("the day comes first or second as people write it", () => {
    expect(shown(read("party 3/4", "en-US"))[1]).toBe("2027-03-04 00:00 all day");
    expect(shown(read("party 3/4", "en-GB"))[1]).toBe("2027-04-03 00:00 all day");
  });

  test.each(["buy 3 lemons", "march on washington", "sat nav repair", "do the laundry", "watch a sad film", "buy christmas presents", "order 1.5 litres of paint"])(
    "%s says no time", (text) => expect(shown(read(text))).toEqual([text.charAt(0).toUpperCase() + text.slice(1), null]),
  );
});

describe("reminders", () => {
  test.each([
    ["remind me to call Mum in 5 hours", "en-GB", "Call Mum", "2026-11-05 17:00"],
    ["in 5 hours remind me to call Mum", "en-GB", "Call Mum", "2026-11-05 17:00"],
    ["remind me tomorrow to water the plants", "en-GB", "Water the plants", "2026-11-06 09:00"],
    ["erinnere mich in 5 Stunden an die Wäsche", "de-DE", "Die Wäsche", "2026-11-05 17:00"],
    ["erinnere mich morgen um 9 Mama anzurufen", "de-DE", "Mama anzurufen", "2026-11-06 09:00"],
    ["më kujto të marr bukë pas 5 orësh", "sq-AL", "Marr bukë", "2026-11-05 17:00"],
    ["më kujto të marr bukë nesër në orën 9", "sq-AL", "Marr bukë", "2026-11-06 09:00"],
    ["podsjeti me da nazovem mamu za 5 sati", "hr-HR", "Nazovem mamu", "2026-11-05 17:00"],
    ["podsjeti me da nazovem mamu sutra u 9", "hr-HR", "Nazovem mamu", "2026-11-06 09:00"],
  ])("%s", (text, locale, title, when) => {
    const found = read(text, locale);
    expect(shown(found)).toEqual([title, when]);
    expect(found).toMatchObject({ asked: true, reminds: true, reminder: 0 });
    expect(found.when!.end).toBe(found.when!.start);
  });

  test("without a time it leaves the time open", () => {
    expect(read("remind me to buy milk")).toMatchObject({ title: "Buy milk", asked: true, when: null });
  });

  test("how long before is in the words", () => {
    expect(read("dentist friday at 3, remind me 2 hours before")).toMatchObject({ title: "Dentist", reminder: 120 });
    expect(read("dad's birthday 2 may, 3 days before")).toMatchObject({ title: "Dad's birthday", repeat: "yearly", reminder: 3 * 1440 - 540 });
  });
});

describe("how long", () => {
  const minutes = (text: string): unknown[] => {
    const { title, when } = read(text);
    return [title, written(when!.start), (when!.end - when!.start) / 60_000];
  };
  test.each([
    ["lunch with Ana tomorrow at 1", "Lunch with Ana", "2026-11-06 13:00", 60],
    ["workshop tomorrow 3-5pm", "Workshop", "2026-11-06 15:00", 120],
    ["workshop tomorrow from 11 to 1", "Workshop", "2026-11-06 11:00", 120],
    ["workshop tomorrow 14:00-15:30", "Workshop", "2026-11-06 14:00", 90],
    ["workshop tomorrow at 2 for 3 hours", "Workshop", "2026-11-06 14:00", 180],
    ["holiday 3 august to 10 august", "Holiday", "2027-08-03 00:00", 8 * 1440],
  ])("%s", (text, ...expected) => expect(minutes(text)).toEqual(expected));
});

describe("repeats", () => {
  test.each([
    ["pay rent every month on the 1st", "Pay rent", "2026-12-01 00:00 all day", "monthly", undefined],
    ["pay rent on the 1st of every month", "Pay rent", "2026-12-01 00:00 all day", "monthly", undefined],
    ["pay rent every 1st", "Pay rent", "2026-12-01 00:00 all day", "monthly", undefined],
    ["standup every weekday at 9", "Standup", "2026-11-06 09:00", "custom", "FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR"],
    ["gym every monday and thursday 7pm", "Gym", "2026-11-05 19:00", "custom", "FREQ=WEEKLY;BYDAY=MO,TH"],
    ["bins on tuesdays", "Bins", "2026-11-10 00:00 all day", "weekly", undefined],
    ["water plants every 3 days", "Water plants", "2026-11-05 00:00 all day", "custom", "FREQ=DAILY;INTERVAL=3"],
    ["stretch every day at 15 until 20 november", "Stretch", "2026-11-05 15:00", "custom", "FREQ=DAILY;UNTIL=20261120"],
    ["payroll every other week", "Payroll", "2026-11-05 00:00 all day", "custom", "FREQ=WEEKLY;INTERVAL=2"],
    ["vitamins daily", "Vitamins", "2026-11-05 00:00 all day", "daily", undefined],
    ["review the first monday of every month", "Review", "2026-12-07 00:00 all day", "custom", "FREQ=MONTHLY;BYDAY=1MO"],
    ["bookclub every last friday", "Bookclub", "2026-11-27 00:00 all day", "custom", "FREQ=MONTHLY;BYDAY=-1FR"],
    ["tax every 31 january", "Tax", "2027-01-31 00:00 all day", "yearly", undefined],
    ["mum's birthday 14 march", "Mum's birthday", "2027-03-14 00:00 all day", "yearly", undefined],
    ["Müll jeden Dienstag um 7:30", "Müll", "2026-11-10 07:30", "weekly", undefined],
    ["trening svaki utorak u 18", "Trening", "2026-11-10 18:00", "weekly", undefined],
  ])("%s", (text, title, when, repeat, rule) => {
    const found = read(text);
    expect([...shown(found), found.repeat, found.pattern ? ruleOf(found.pattern) : undefined]).toEqual([title, when, repeat, rule]);
  });
});
