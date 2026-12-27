import { words } from "../../../start/search/answers/text.ts";

const phrases = (...list: string[]) => list.map((phrase) => phrase.split(" "));

export const REMIND = phrases(
  "remind me to", "remind me about", "remind me of", "remind me that", "remind me", "reminder", "remember to", "don't forget to", "dont forget to", "don't forget", "dont forget",
  "erinnere mich daran", "erinnere mich an", "erinnere mich", "erinner mich daran", "erinner mich an", "erinner mich", "nicht vergessen",
  "me kujto qe te", "me kujto te", "me kujto per", "me kujto", "kujtome te", "kujtome",
  "podsjeti me da", "podsjeti me na", "podsjeti me", "podseti me da", "podseti me na", "podseti me",
);
export const PLAN = phrases(
  "add an event", "add event", "new event", "create an event", "create event", "schedule", "neuer termin", "termin", "shto ngjarje", "ngjarje e re", "dodaj dogadjaj", "novi dogadjaj",
);
export const TASK = words("to that about an daran da te");
export const AT = words("at @ um gegen ne u oko");
export const ON = words("on am dem den ne me u dana this diesen dieses diese kete ovaj ovu ove");
export const LIMIT = words("by due before until bis vor deri do prije pre");
export const UNTIL = words("until till bis deri do");
export const FOR = words("for fur");
export const HOUR_NAMES = words("ora oren");
export const EVERY = words("every each jeden jede jedes jeder cdo svaki svake svako svakog svaku svakih");
export const OTHER = words("other zweite zweiten zweites dyte drugi drugu druge");
export const OF = words("of in des im te u");
export const THE = words("the");
export const NEVER_DAYS = words("now jetzt tani sad sada");
export const WORKING_DAYS = words("weekday weekdays workday workdays wochentag wochentags werktag werktags");
export const ON_WORKING_DAYS = words("weekdays workdays wochentags werktags");
export const WEEKENDS = words("weekend weekends wochenende fundjave fundjaven vikend vikenda");
export const BEFORE_IT = words("before ahead earlier notice vorher fruher para prije ranije pre");
export const BIRTHDAYS = words("birthday bday anniversary geburtstag jahrestag ditelindja ditelindje ditelindjen rodjendan rodendan godisnjica");
export const HALF = words("half halben halbe gjysme pola");
export const DANGLING = words("on at in by for due the every each of and um am bis und ne deri dhe u do i daran");

export const ADVERBS: ReadonlyMap<string, "days" | "weeks" | "months" | "years"> = new Map([
  ...["daily", "taglich", "perditshem", "perdite", "dnevno", "svakodnevno"].map((word) => [word, "days"] as const),
  ...["weekly", "wochentlich", "cdojave", "tjedno", "sedmicno", "nedeljno"].map((word) => [word, "weeks"] as const),
  ...["monthly", "monatlich", "cdomuaj", "mjesecno", "mesecno"].map((word) => [word, "months"] as const),
  ...["yearly", "annually", "jahrlich", "cdovit", "godisnje"].map((word) => [word, "years"] as const),
]);

export const DAY_PARTS: ReadonlyMap<string, number> = new Map([
  ...["morning", "vormittag", "fruh", "mengjes", "mengjesin", "ujutro", "ujutru"].map((word) => [word, 9] as const),
  ...["lunchtime", "midday"].map((word) => [word, 12] as const),
  ...["afternoon", "nachmittag", "pasdite", "popodne", "poslijepodne"].map((word) => [word, 14] as const),
  ...["evening", "abend", "mbremje", "mbremjen", "navecer", "uvece"].map((word) => [word, 18] as const),
  ...["tonight", "sonte", "veceras"].map((word) => [word, 20] as const),
]);

export const ORDER: ReadonlyMap<string, number> = new Map([
  ["first", 1], ["second", 2], ["third", 3], ["fourth", 4], ["last", -1],
  ["ersten", 1], ["zweiten", 2], ["dritten", 3], ["vierten", 4], ["letzten", -1],
  ["pare", 1], ["dyte", 2], ["trete", 3], ["katert", 4], ["fundit", -1],
  ["prvi", 1], ["drugi", 2], ["treci", 3], ["cetvrti", 4], ["zadnji", -1], ["posljednji", -1],
]);

const FORMS = [
  "sunday sundays sonntag sonntags diel diele dielen nedjelja nedjelju nedjeljom nedelja nedelju nedeljom",
  "monday mondays montag montags hene henen ponedjeljak ponedjeljkom ponedeljak ponedeljkom",
  "tuesday tuesdays dienstag dienstags marte marten utorak utorkom",
  "wednesday wednesdays mittwoch mittwochs merkure merkuren srijeda srijedu srijedom sreda sredu sredom",
  "thursday thursdays donnerstag donnerstags enjte enjten cetvrtak cetvrtkom",
  "friday fridays freitag freitags premte premten petak petkom",
  "saturday saturdays samstag samstags sonnabend shtune shtunen subota subotu subotom",
];
const SHORT = ["sun", "mon", "tue tues", "wed", "thu thur thurs", "fri", "sat"];
const WEEKLY = "sundays sonntags nedjeljom nedeljom mondays montags ponedjeljkom ponedeljkom tuesdays dienstags utorkom wednesdays mittwochs srijedom sredom "
  + "thursdays donnerstags cetvrtkom fridays freitags petkom saturdays samstags subotom";

const indexed = (lists: string[]) => new Map(lists.flatMap((list, day) => list.split(" ").map((word) => [word, day] as const)));

export const WEEKDAYS: ReadonlyMap<string, number> = indexed(FORMS);
export const SHORT_WEEKDAYS: ReadonlyMap<string, number> = indexed(SHORT);
export const EACH_WEEKDAY = words(WEEKLY);
