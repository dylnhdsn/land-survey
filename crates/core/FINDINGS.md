# Findings in the research documents

What was wrong or unclear in `docs/research/` while `core` was written. The documents are corrected later, in one unit.

## 1. `math/01-geodesy.md` G.1, example 2: last digit

- **Wrong:** 2963503.91 survey ft = 903277.7984 m.
- **Evidence:** 2963503.91 · 1200/3937 in exact fractions is 903277.79832…, so 903277.7983 m. The other numbers of the example are right.
- **Code:** gives 903277.7983. The vector `length-state-plane-easting.json` has the right value and a note.

## 2. `math/01-geodesy.md` G.1, arpents: called "not confirmed", but confirmed elsewhere

- **Unclear:** G.1 says that the arpent sides rest on secondary pages, and points to table 2-3 of the BLM Manual. `math/04-cogo.md` D.2 and `math/02-observations.md` G.2 have both regional values from the Manual itself, 2-43 and table 2-2.
- **Evidence:** D.2 cites section, table and page. The coordinator reports that this is already corrected in commit 44943cd, which was not in this branch.
- **Code:** has both regional sides, 191.994 ft and 192.500 ft. The French arpent is left out, because no document confirms it.

## 3. `math/01-geodesy.md` G.1, vara and league: which foot

- **Unclear:** the metre column of the table uses the international foot for varas and leagues, but the same entry says that old deeds mean the survey foot, and that Texas law gives both. The difference is 2 ppm.
- **Evidence:** 5000 · 25/9 ft is 4233.333 m with the international foot and 4233.342 m with the survey foot; the table prints 4233.33.
- **Code:** the foot is part of the unit, `vara-texas-international` or `vara-texas-us-survey`. There is no default.
