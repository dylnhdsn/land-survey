# Findings in the research documents

What was wrong or unclear in `docs/research/` while the readers were written. The documents are corrected later, in one unit. All places are in `formats/02-gnss.md` unless another file is named.

## 1. SP3 and RINEX clock: what `GLO` as time system means

- **Unclear:** the lists of both entries have `GLO` beside `UTC`. RINEX observation files use `GLO` for UTC; a separate `UTC` in the same list lets one think of UTC + 3 h. The entries do not say.
- **Evidence:** the lists of the entries "SP3", row `%c`, and "RINEX clock", row `TIME SYSTEM ID`. No sample has it.
- **Code:** refuses the file with `unclear-time-scale`; the caller can state the scale.

## 2. RINEX clock 3.04: first line

- **Unclear:** the entry gives the columns of the version (`F4.2` from column 1) and of the label, but not those of the file type and the system in the wide layout.
- **Code:** takes the first word between columns 10 and 40 as type and what stands between 41 and 65 as system. No published file could confirm it.

## 3. RINEX clock: several letters in the system field

- **Missing:** `Sample_Static.clk` of the NRCan examples writes `CLOCK DATA` as type and `EGR` as system.
- **Code:** reads it as a mixed file, repair `several-system-letters`.

## 4. RINEX clock 3.00: a blank system field

- **Unclear:** the rule "no time system in a GPS-only file: GPS time" does not say how a reader knows that the file is GPS only. `igs15904.clk` has a blank system field and lists only GPS satellites.
- **Code:** a blank field counts as GPS when no other system is in `PRN LIST`; the answer names the rule as the basis of the time scale.

## 5. RINEX clock: start and stop epoch of `# OF CLK REF`

- **Missing:** the columns.
- **Code:** keeps the text of the line with the reference.

## 6. ANTEX: time scale of `VALID FROM` and `VALID UNTIL`

- **Missing:** the entry names none.
- **Code:** keeps date and time as written, without a scale, and compares them as written.

## 7. ANTEX: how to tell a satellite block from a receiver block

- **Unclear:** the serial field holds `G01` for a satellite, which could also be a serial number.
- **Code:** a block is that of a satellite when columns 41 to 50 hold an SVN, a letter and three digits.

## 8. Hatanaka: picoseconds of RINEX 4.02

- **Missing:** the entry says that the epoch line is cut before the clock offset; the picosecond digits of 4.02 stand behind it. Whether a CRINEX file keeps them is not said.
- **Code:** expands what is there. A 4.02 file that went through Hatanaka compression has its epochs to 100 ns.

## 9. Excerpts from closed servers

- Some printed excerpts come from files of servers whose `robots.txt` bars us: the SP3, clock, ANTEX and `BAIE` ones, and those of RINEX 4. They were not used as tests. The tests for these records are written by hand and say so.

- The excerpts from the test data of georinex have no clear licence either: the repository is under MIT, but the data files carry no licence of their own. The vectors keep the layout of these excerpts, with lines written by hand and invented numbers.

## 10. RINEX 3: number of messages of E24

- **Wrong:** "The file holds E24 three times for the same Toc (sources 258, 513, 516)."
- **Evidence:** `BRDC00IGS_R_20201360000_01D_MN.rnx` holds it four times; the fourth has source 517, I/NAV of E1 and E5b merged. The table of samples has the right count, 4 records.
- **Code:** reads all four.

## 11. RINEX 2 navigation of gLAB: `DELTA-UTC` is shifted too

- **Missing:** the entry lists the lines in which gLAB leaves the columns, for observation files. In `demo.10n` the line `DELTA-UTC: A0,A1,T,W` is shifted by one column. Read by columns, A1 loses the last digit of its exponent, D-12 becomes D-1, and still looks like a number.
- **Code:** does not split at blanks, because the entry allows that for two labels only. It refuses the line, `unreadable-field`. In all formats a number that crosses the border of its field is refused.

## 12. RINEX 3 of gLAB: two more lines beside their columns

- **Missing:** in `obs3.01gage.10o` the clock offset of the second epoch stands one column too far left, so that the field holds the number without its minus sign. In both RINEX 3 files of gLAB the numbers of `ANTENNA: PHASECENTER` are too wide as well.
- **Code:** refuses these values, `unreadable-field`, and reads the rest. The epoch and its observations are kept.
