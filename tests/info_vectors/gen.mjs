// Vectors for `Info`, produced by real Luxon.
//
// Reference build: moment/luxon master at commit f427515 ("Rewrite
// Duration#shiftTo and normalize..."), which is later than the published
// 3.7.2 release and unreleased; its `VERSION` still says "3.7.2". The
// checked-in vectors are the answers of that commit. Regenerate them from a
// checkout of exactly that commit:
//
//   git clone https://github.com/moment/luxon && git -C luxon checkout f427515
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

const locales = ["en-US", "en-GB", "de", "fr", "es", "it", "pt-BR", "nl", "ru", "ja", "id"];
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
