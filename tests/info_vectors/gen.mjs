// Vectors for `Info`, produced by real Luxon 3.7.2.
//
// Development-time tool only: nothing in `cargo build` or `cargo test` runs it.
// The test reads the checked-in `luxon.tsv`.
//
//   node tests/info_vectors/gen.mjs <path to luxon/src/luxon.js> > tests/info_vectors/luxon.tsv
//
// Columns: function, locale, numbering system or `-`, length or `-`, then the
// values.
import { pathToFileURL } from "node:url";

const { Info, Settings } = await import(pathToFileURL(process.argv[2]).href);
Settings.defaultLocale = "en-US";

const locales = ["en-US", "en-GB", "de", "fr", "es", "it", "pt-BR", "nl", "ru", "ja"];
const row = (...cells) => console.log(cells.flat().join("\t"));

for (const locale of locales) {
  for (const nu of [null, "arab", "hanidec"]) {
    const opts = nu ? { locale, numberingSystem: nu } : { locale };
    const tag = nu || "-";
    for (const length of ["numeric", "2-digit", "narrow", "short", "long"]) {
      row("months", locale, tag, length, Info.months(length, opts));
      row("monthsFormat", locale, tag, length, Info.monthsFormat(length, opts));
    }
    for (const length of ["narrow", "short", "long"]) {
      row("weekdays", locale, tag, length, Info.weekdays(length, opts));
      row("weekdaysFormat", locale, tag, length, Info.weekdaysFormat(length, opts));
    }
  }
  for (const length of ["narrow", "short", "long"]) {
    row("eras", locale, "-", length, Info.eras(length, { locale }));
  }
  row("meridiems", locale, "-", "-", Info.meridiems({ locale }));
  row("startOfWeek", locale, "-", "-", Info.getStartOfWeek({ locale }));
  row("minimumDays", locale, "-", "-", Info.getMinimumDaysInFirstWeek({ locale }));
  row("weekend", locale, "-", "-", Info.getWeekendWeekdays({ locale }));
}
