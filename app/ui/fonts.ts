// The app's two fonts, as the prototype uses them: DM Sans for every text, DM Mono for an id.
//
// Q allowed the SIL Open Font License 1.1 for font files only, on 2026-11-29. The files and their
// licence texts sit side by side in app/assets/fonts/, unchanged from their sources:
//
// | File                 | Source                                                                        | Version |
// |----------------------|-------------------------------------------------------------------------------|---------|
// | DMSans-Variable.ttf  | google/fonts, ofl/dmsans/DMSans[opsz,wght].ttf, commit 5b35b7208dd4100571326fdf37f030b32a524232 | 4.004 |
// | DMMono-Regular.ttf   | google/fonts, ofl/dmmono/DMMono-Regular.ttf, commit 986a8089ce76db1064d1baf745dcde8cde756f45   | 1.000 |
// | OFL-DMSans.txt       | google/fonts, ofl/dmsans/OFL.txt, at the same commit as its font               |         |
// | OFL-DMMono.txt       | google/fonts, ofl/dmmono/OFL.txt, at the same commit as its font               |         |
//
// DM Sans is one variable file: its weight axis gives every weight the screens use, as the
// prototype's Google Fonts link serves them. The theme names both families with a system font
// after them (theme.json, `font-sans` and `font-mono`), so text still shows while a font loads
// or where a file is missing.
//
// Importing a file registers its font before the first frame, and the import's value is the
// family name stored in the file. The theme names the families by those names; config.test.ts
// holds the two to each other.

import DMMono from "../assets/fonts/DMMono-Regular.ttf";
import DMSans from "../assets/fonts/DMSans-Variable.ttf";

export const FAMILIES = { sans: DMSans, mono: DMMono } as const;
