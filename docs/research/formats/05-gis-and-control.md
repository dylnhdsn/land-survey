# Family 5: control, geodetic and GIS reference data

What a survey tool reads to know **where control is and what the coordinates mean**: NGS datasheets and services, CORS
coordinate and log files, transformation programs, geoid and shift grids, coordinate system definitions, site
calibrations, and the public land, elevation and flood data that a boundary or ALTA survey refers to.

Conventions of this file:

- Every link was opened on 2026-12-24 unless it is marked "(not opened)". "Read 2026-12-24" applies to all sources.
- **[unverified]** marks a statement from general knowledge that was not checked against a source in this session.
- **Tested** means: real files or live answers were read by unit F2c with small readers written from the entry; they are not in the repository.
- Fields are classed **raw** (an observation), **reduced** (computed or corrected from observations), **coordinate**
  (a position, height, or a grid value that changes one) or **meta**. Almost nothing in this family is raw.
- Column numbers count from 1. Byte offsets count from 0. Types: `i16`, `i32` = two's-complement integers; `f32`, `f64` = IEEE 754.
- LE = little-endian, BE = big-endian.

## Status of the National Spatial Reference System (read this first)

State on 2026-12-24, as NGS's own pages give it. Import code must not assume that "NAD 83 / NAVD 88" is the end of the list.

| Question | What the NGS pages say today | Source |
|---|---|---|
| What is official now? | NAD 83 and NAVD 88 are "still the official" datums. The current NSRS stays official while the modernized one is tested. | [New Datums](https://geodesy.noaa.gov/datums/newdatums/index.shtml), [Release](https://www.ngs.noaa.gov/datums/newdatums/release.shtml) |
| What is on the beta site? | All main parts: Data Delivery System (new station and mark pages), OPUS Static, NCAT, NAPGD2022, the four frames, SPCS2022. The last three carry the word "Finalized"; the site as a whole is still "preliminary", "not final", without "authoritative NGS data". | [beta.ngs.noaa.gov](https://beta.ngs.noaa.gov/) |
| How long does the test run? | "until at least March 2027". NGS had said testing lasts at least 6 months after the last part reaches beta; the Iowa DOT dates that release 2026-09-15. | same; [Iowa DOT notice](https://iowadot.gov/announcement/2026-10-08/natfr2022-beta-testing) |
| What must still happen? | A vote of the Federal Geodetic Control Subcommittee, then a Federal Register notice, then several months in which the parts move to the official site. The pages still say "likely in mid 2026" (FAQ) and "likely in early to mid 2026" (Release) for the vote; that date has passed and no page read here reports the vote. The beta FAQ says "likely in mid 2027", and an outside report quotes NGS with September 2027 for the switch: see [01](../01-land-surveying.md), 4.3. Do not program a date. | [Release](https://www.ngs.noaa.gov/datums/newdatums/release.shtml), [FAQ](https://geodesy.noaa.gov/datums/newdatums/FAQNewDatums.shtml) |
| Last day to put control into the present NSRS | **2027-01-13** for OPUS Projects and differential levelling submissions. | [FAQ](https://geodesy.noaa.gov/datums/newdatums/FAQNewDatums.shtml) |
| What replaces NAD 83? | NATRF2022, PATRF2022, CATRF2022, MATRF2022 (North America, Pacific, Caribbean, Mariana). All equal ITRF2020 at epoch 2020.00 and then rotate with their plate (Euler pole parameters, EPP2022). | [beta site](https://beta.ngs.noaa.gov/) |
| What replaces NAVD 88 and GEOID18? | NAPGD2022 with GEOID2022, a purely gravimetric geoid. | [Track our progress](https://geodesy.noaa.gov/datums/newdatums/TrackOurProgress.shtml) |
| What happens to the text datasheet? | New geodetic mark pages replace "the current ASCII text file version of datasheets". | same |
| What happens to OPUS Share, OPUS-RS? | The FAQ says OPUS-Share is dropped; the progress page says sharing is kept, with caveats. The two pages contradict each other. OPUS-RS is not carried over. | FAQ; progress page; [NC update, June 2026](https://geodeticsurvey.nc.gov/docs/NGS_NCGSAC_202606_update.pdf) |

Note that the pages are not in step: the "Track our progress" page still lists the Data Delivery System, OPUS and NCAT Beta 2
as "pending for beta release", while the beta home page offers all three. The beta home page is the newer statement.

**Consequences for the data layer.** (1) A coordinate is not usable without *frame, realization, epoch*; the new frames move
relative to ITRF2020, so epoch stops being optional. (2) Store the original datum tag text as read. (3) A height needs *datum
and geoid model* by name. (4) Plan the datasheet reader as a reader of an archive format: files will exist for decades, new
ones may stop. (5) SPCS2022 zones are not SPCS83 zones; never infer the zone set from a state name.

## NGS datasheet (DSDATA text format, `.dat`, `.txt`)

**Verdict:** specified here, tested on 1 837 marks

### 1. Name, maker, versions
"Digital Survey Data" (DSDATA), the text datasheet of the U.S. National Geodetic Survey. Written by the NGS program
`datasheet95` (version 8.12.5.21 on 2026-12-24), delivered one mark at a time as a web page, by query, or as monthly state
archives. There is no format version number in the file. Read by people, by many GIS scripts, by survey software with an
"NGS datasheet" import, and by NGS's own `dsselect`.

### 2. Status of the specification
Public: [The DSDATA Format, dsdata.pdf](https://geodesy.noaa.gov/DATASHEET/dsdata.pdf), 49 pages, dated 2026-12-03 in its footer.
It describes the order, content and meaning of the lines with examples, but **it gives almost no column numbers**. The column
tables below were measured on two live datasheets ([HV1846](https://www.ngs.noaa.gov/cgi-bin/ds_mark.prl?PidBox=HV1846) (read before its robots.txt was seen),
[KE0888](https://www.ngs.noaa.gov/cgi-bin/ds_mark.prl?PidBox=KE0888)) and agree with the PDF's examples. No licence or patent
restricts a reader; no terms are stated on the pages read.

### 3. Container
- ASCII, fixed layout, by the PDF 80 columns; shorter where trailing blanks are removed. **Text lines (col 8 = `.`) run up to 87 columns** in the archives: do not cut at 80.
- One file holds one or more datasheets. Order of a file: optional metadata line `PROGRAM = datasheet95, VERSION = ...`;
  datasheets; last line `***retrieval complete.`; optional `Elapsed Time = hh:mm:ss`. Live output puts a blank before the
  asterisks (` *** retrieval complete.`): match with a pattern, not by equality. No such line means a cut-off file.
- **A new datasheet starts at the only line with a non-blank column 1:** `1    National Geodetic Survey, Retrieval Date = DECEMBER 24, 2026 04:03:03 EST`.
  The second line has the PID in 2-7 and asterisks from column 9. There is no end-of-datasheet line.
- Marks that may not be published give a reason text instead of data. Treat text without a PID in 2-7 as a message.
- Web pages wrap the same text in HTML with links inside the lines. Strip tags and decode entities **before** applying columns.
- **Units:** written on each value: `(meters)`, `(feet)` (heights in U.S. survey feet: H × 39.37/12), `MT`, `sFT` (U.S. survey
  foot), `iFT` for the international foot where a state uses it (the letters `iFT` are **[unverified]**: the PDF states only that the
  foot type is always shown, and none of the 1 837 marks tested has a foot line, because the territories publish metres only). Latitudes and longitudes in degrees, minutes, seconds with `(N)`/`(S)`, `(E)`/`(W)`: **no sign**. A
  mark in Guam can carry a **west longitude above 180** (`215 20 36.19639(W)` in the PDF): subtract from 360 to get east.
- **Coordinate order:** latitude, longitude; north, east; X, Y, Z.
- **Accuracy is partly encoded in the number of digits** (see "method" below). Keep the digits as written. Missing digits
  are blanks: `24 33 25.  (N)`. `**(meters)` means "not published".

### 4. Record types in full

**4.1 The line key.** Columns 2-7 hold the PID (two capitals, four digits). **Column 8** tells what kind of line it is:

| Col 8 | Section | Class |
|---|---|---|
| blank | basic data, headers, supplementary values, accuracy, superseded values, history; tell them apart by the label from col 10 | mixed |
| `*` | current survey control | coordinate |
| `*` with a second `*` in col 9 | warning (`**This station is located in a suspected subsidence area (see below).`) | meta |
| `.` | free text: how each value was determined, and warnings | meta |
| `;` | projected coordinates | coordinate |
| `!` | elevation factor, scale factor, combined factor (seen in live files; **not in the PDF**) | reduced |
| `:` | grid azimuth to the primary azimuth mark | reduced |
| <code>&#124;</code> | box of reference objects | reduced |
| `_` | national grid address, or a monument attribute | coordinate / meta |
| `+` | continuation of the `_` line above | meta |
| `'` | description and recovery text | meta |

**4.2 Basic metadata** (col 8 blank; label from col 10; `-` in col 22; value from col 25). All **meta**.

| Label | Value | Shown |
|---|---|---|
| `CORS`, `FBN`, `CBN`, `PACS`, `SACS`, `HT_MOD`, `WATER LEVEL`, `DATUM ORIG`, `TIDAL BM` | a sentence naming the category; several lines possible | if it applies |
| `DESIGNATION` | name of the mark; often not equal to the stamping | always |
| `CORS_ID` | 4 characters | CORS or its monument |
| `PID` | same as cols 2-7 | always |
| `STATE/COUNTY` | `SS/COUNTY` (the `-` follows the label at once); some codes are NGS's own | always |
| `COUNTRY` | code or name | always |
| `USGS QUAD` or `NTS MAPSHEET` | map sheet name and year | always, may be empty |

**4.3 Current survey control** (col 8 = `*`), introduced by the header `*CURRENT SURVEY CONTROL` and a rule of `_`. **Coordinate.**

| Line | Columns | Field |
|---|---|---|
| Position | 10-21 | datum with its realization in brackets, e.g. `NAD 83(2011)` |
| | 23-31 | `POSITION-` |
| | 33-34, 36-37, 39-46 | latitude degrees, minutes, seconds (up to 5 decimals) |
| | 47-49 | `(N)` or `(S)` |
| | 51-53, 55-56, 58-65 | longitude degrees, minutes, seconds |
| | 66-68 | `(W)` or `(E)` |
| | 72-79 | method: `ADJUSTED` (5 decimals), `HD_HELD1` (2), `HD_HELD2` (1), `SCALED` (0), `NO CHECK` (5) |
| Ellipsoid height | 10-21; 23-31 | datum; `ELLIP HT-` |
| | 32-41 | height, right-aligned, 3 decimals |
| | 43-50 | `(meters)` |
| | 59-68 | adjustment date `(mm/dd/yy)`; the day can be `??` |
| | 72-79 | `ADJUSTED` or `NO CHECK` |
| Epoch | 10-21; 23-27; 31; 34-40 | datum; `EPOCH`; `-`; decimal year. Printed for 2007 and later realizations, and earlier ones where the crust moves |
| Orthometric height | 10-16 | vertical datum (`NAVD 88`, `LMSL`, `NGVD 29`, `PRVD02`, `ASVD02`, `NMVD03`, `GUVD04`, `VIVD09`) |
| | 18-31 | `ORTHO HEIGHT -` |
| | 32-41; 43-50 | height; `(meters)`; `VERTCON3` heights print `(+/-2cm)` here instead (metres all the same) |
| | 53-62; 65-70 | height in U.S. survey feet; `(feet)` |
| | 72-79 | method, table below |
| Vertical epoch | same shape as Epoch | `NAVD 88 EPOCH - 2009.55`, only in the subsiding area of south-east Texas |

The value `10-21` for the datum is a 12-character field; the epoch line of the vertical datum uses the same field.

Methods of orthometric heights and the decimals (metres/feet) that go with them. Decimals are those
of the PDF's examples; read them from the number itself, because the number of digits is the only sign of the quality:

| Method | Meaning |
|---|---|
| `ADJUSTED` | least squares adjustment of levelling (3/2) |
| `GPS OBS` | from GNSS and a geoid model, H = h − N; to the cm (2/1) or the dm (1/0), by project standard |
| `N HEIGHT` | geoid height subtracted from an ellipsoid height where there was no NAVD 88 control (2/1) |
| `LEVELING` | precise levelling not adjusted by least squares (2/1) |
| `ADJ UNCH` | manually entered output of an adjustment, unverified |
| `POSTED` | old levelling fitted to NAVD 88, left out of the general adjustment; use with caution (3/2) |
| `READJUSTED` | readjusted because of crustal motion or another cause (3/2) |
| `RESET` | 3rd order, computed from levelling tied to one bench mark (2/1) |
| `COMPUTED` | uncorrected height differences |
| `GPSCONLV` | levelling tied to one GNSS height; use with caution (2/1) |
| `H LEVEL` | levelling between control points not tied to a bench mark (1/0) |
| `VERT ANG` | vertical angles (1/0) |
| `VERTCON3`, `VERTCON2` | NGVD 29 height shifted with VERTCON 3.0 / 2.1 (`VERTCON3`: 2/1) |
| `NOT PUB` | station in a dynamic region; height withheld, digits are `**` |
| `SCALED` | from a topographic map (0/0) |

**4.4 Supplementary values** (after the second rule; col 8 blank; `-` in col 26).

| Label (col 10) | Value columns | Unit columns | Source columns 72- | Class |
|---|---|---|---|---|
| `xxxx orthometric height was determined with geoid model NAME` | model name at the end | | | meta |
| `GEOID HEIGHT` | 32-41 | 43-50 `(meters)` | geoid model | reduced (N) |
| `NAD 83(2011) X`, `Y`, `Z` (datum 10-21, axis 23) | 28-41, with thousands commas | 43-50 | `COMP` | coordinate |
| `LAPLACE CORR` | 32-41 | 43-51 `(seconds)` | deflection model | reduced |
| `DYNAMIC HEIGHT` | 32-41; feet 53-62 | 43-50; 65-70 | `COMP` | reduced |
| `MODELED GRAVITY` | 28-40, commas | 43-48 `(mgal)` | `NAVD 88` | reduced |

`GEOID HEIGHT` can occur **twice**: first the historic model that produced the published height (right after the line
"... was determined with geoid model"), then the current model. The two lines look the same; only the order and the model
name tell them apart. Laplace correction = geodetic azimuth − astronomic azimuth = η·tan φ.

**4.5 Accuracy** (quality, class **meta**/quality).

| Line | Layout |
|---|---|
| `HORZ ORDER` , `ELLP ORDER`, `VERT ORDER` | label 10-19, `-` in 26, text from 29: order word, class word from 39. Values: `SPECIAL (CORS)`, `A`, `B`, `FIRST`...`FIFTH`, with `CLASS 0`, `CLASS I`, `CLASS II`; also `THIRD ?`, `?`, `* POSTED, SEE BELOW`, `* READJUSTED, SEE BELOW`, `(See Below)` |
| `NETWORK` (sixth of eight fixed lines) | 21-24 horizontal 95 % (cm, circular); 28-31 ellipsoid height 95 % (cm); 43-46, 50-53, 57-60 standard deviation (1 σ, cm) of north, east, height; 66-76 correlation of latitude and longitude. **Split on blanks**: the numbers can be wider (`42.60 142.75`), and the last four can be missing |

Covariance of the mark (north, east, up, m²): C_NN = s_N², C_EE = s_E², C_UU = s_h², C_NE = r·s_N·s_E, with s in metres
(divide by 100). C_NU and C_EU are not published. Pre-2007 marks have an order only; NGS's tolerance for ellipsoid height
order is a relative accuracy `b = s/d` (mm per km), not a sigma: 0.5, 0.7, 1.0, 1.3, 2.0, 3.0, 6.0, 15, 30, 60 mm/km from
first order class 1 down to fifth order class 2. Do not turn an order into a covariance without telling the user.

**4.6 Methodology text** (col 8 = `.`). Sentences, one topic per group, groups parted by lines with a PID only. Keep them as text;
these patterns are worth extracting: `adjusted by the National Geodetic Survey in <Month Year>`, `established by <method>`,
`estimated accuracy of +/- N`, `designated as VM nnnn`, `The dynamic height is computed ...`, `The Laplace correction was computed from <model>`,
and any line that starts `*` or contains `should be used with CAUTION`.

**4.7 Projections** (col 8 = `;`). First a text line names the position used
(`.. The following values were computed from the NAD 83(2011) position.`), then a header line, then:

| Columns | Field | Class |
|---|---|---|
| 9-21 | system and zone: `SPC MD`, `SPC VA N`, `UTM  18` | meta |
| 22 | `-` | |
| 24-36 | north, thousands commas | coordinate |
| 39-50 | east, thousands commas | coordinate |
| 54-56 | `MT`, `sFT` (right-aligned, from 53) | meta |
| 58-67 | grid scale factor, 8 decimals; empty when scaled | reduced |
| 71-80 | convergence: sign, degrees, minutes, seconds | reduced |

Each zone gives a metre line and, for state plane, a foot line. Neighbour zones follow. Scaled marks print no decimals and an
"Estimated Accuracy" instead of factor and convergence. Geodetic azimuth = grid azimuth + convergence (arc-to-chord not included).

`!` lines: zone 9-21; elevation factor 26-35; `x`; scale factor 42-51; `=`; combined factor 58-67.
Elevation factor uses the ellipsoid height (or H + N where none is published **[unverified]**).

`_U.S. NATIONAL GRID SPATIAL ADDRESS: 18SUJ2338106977(NAD 83)`: zone, 100 km square, equal numbers of easting and northing digits.

**4.8 Azimuth marks.** `:` lines: header `Primary Azimuth Mark ... Grid Az`, then zone 9-21, `-` 22, name from 25, azimuth 66-76
as `ddd mm ss.s`, clockwise from **grid** north of that zone.

Box lines (`|` in col 8 and col 78): 10-15 PID of the object, 17-51 name, 53-66 distance (`458.703 METERS`, `APPROX. 0.8 KM`, or blank),
68-76 **geodetic** azimuth packed as `dddmmss.s` or only `dddmm` (`28759` = 287° 59'; `0860205.9` = 86° 02' 05.9"). Width of the azimuth decides its form. Class **reduced**.

**4.9 Superseded survey control** (after the header `SUPERSEDED SURVEY CONTROL`; same as current, but col 8 blank). **Coordinate**, history only.

| Line | Columns |
|---|---|
| Position | 10-21 datum, 22 `-`; latitude 25-26, 28-29, 31-38, `(N)` 39-41; longitude 46-48, 50-51, 53-60, `(W)` 61-63; `AD(epoch)` 65-75 with an empty bracket when there is none; order from 77 (`0`, `1`, `2`, `3`, `A`, `B`, `c`) |
| Ellipsoid height | `ELLIP H` 10-16; date `(mm/dd/yy)` 18-27; height to 36; `(m)` 39-41; `GP(epoch)` 65-75; order 77, class 79 |
| Orthometric height | datum 10-16; date 18-27 or blank; metres decimal-aligned from 30; `(m)` 39-41; feet from 53; `(f)` 61-63; method 65-75 (`ADJUSTED`, `SUPERSEDED`, `LEVELING`, `ADJ UNCH`, `VERT ANG`); order 77, class 79 |
| Orthometric height by GNSS | datum, date, metres, `(m)`, then `GEOID99 model used GPS OBS` or `GEOID03 model used GP(2004.65)`: no feet |

Unknown parts of a date are `??`. If there is nothing, one text line says `.No superseded survey control is available for this station.`

**4.10 Monumentation** (col 8 = `_`, label up to a colon, value after it; `+` continues). **Meta.** Labels seen in the PDF:
`MARKER` (`code = text`), `SETTING` (`code = text`), `STAMPING`, `MARK LOGO`, `PROJECTION`, `MAGNETIC`, `STABILITY` (`A` most reliable, `B`
probably holds, `C` may hold, `D` questionable or unknown), `SATELLITE`, `ROD/PIPE-DEPTH`, `SLEEVE-DEPTH `; seen live and not in the PDF:
`SP_SET` (free text about the setting). Accept any label. The code lists are in the FGCS Bluebook, Annex P. In a `SATELLITE` value
the words "NOT SUITABLE" / "SUITABLE" and the date matter.

**4.11 History.** Header `HISTORY - Date Condition Report By`, then lines with `HISTORY` 10-16, `-` 22, date 24-31
(`yyyy`, `yyyymmdd` or `UNK`), condition 33-48 (`MONUMENTED`, `GOOD`, `POOR`, `MARK NOT FOUND`, `SEE DESCRIPTION`, ...), agency code from 50. **Meta.**

**4.12 Description and recovery** (col 8 = `'`, text from col 9). Headers `STATION DESCRIPTION` and `STATION RECOVERY (yyyy)` stand on
their own lines with col 8 blank. First text line: `DESCRIBED BY <agency> <year> (<initials>)` or `RECOVERY NOTE BY ...`.
Join the lines with a blank. Distances and directions in this text are the ties that a field crew needs. **Meta.**

**Annotated excerpt** (HV1846, retrieved 2026-12-24 from ds_mark.prl, shortened):

```text
1    National Geodetic Survey, Retrieval Date = DECEMBER 24, 2026 04:03:03 EST
 HV1846 ***********************************************************************
 HV1846  DESIGNATION -  MERIDIAN STONE
 HV1846* NAD 83(2011) POSITION- 38 53 38.16944(N) 077 02 11.55811(W)   ADJUSTED
 HV1846* NAD 83(2011) ELLIP HT-   -26.883 (meters)        (06/27/12)   ADJUSTED
 HV1846* NAD 83(2011) EPOCH   -  2010.00
 HV1846* NAVD 88 ORTHO HEIGHT -     5.204 (meters)       17.07  (feet) ADJUSTED
 HV1846  GEOID HEIGHT    -        -32.078 (meters)                     GEOID18
 HV1846  VERT ORDER      -  FIRST     CLASS 0
 HV1846  NETWORK    0.55   0.69           0.25   0.19   0.35     -0.05512653
 HV1846;SPC MD       -   136,232.779   396,829.770   MT  0.99994990   -0 01 22.6
 HV1846!SPC MD       -   1.00000422  x   0.99994990  =   0.99995412
 HV1846:SPC MD       -  OLD POST OFFICE FINIAL                   086 03 28.5
 HV1846| HV4531 WEST BASE                           133.960 METERS 28759     |
 HV1846  ELLIP H (09/11/02)  -26.845  (m)                       GP(       ) 4 2
 HV1846  NGVD 29 (07/19/86)    5.4    (m)           18.     (f) VERT ANG
 HV1846_SATELLITE: THE SITE LOCATION WAS REPORTED AS SUITABLE FOR
 HV1846+SATELLITE: SATELLITE OBSERVATIONS - April 10, 2014
 HV1846  HISTORY     - 19920427 GOOD             NGS
 HV1846'RECOVERED AS DESCRIBED.
```

Reading it: position 38° 53' 38.16944" N, 77° 02' 11.55811" W in NAD 83(2011) epoch 2010.00; h = −26.883 m; H = 5.204 m by
levelling. Check: h − N = −26.883 + 32.078 = 5.195 m, 9 mm from H: that is normal, H is levelled and N is a model. s_N = 0.0025 m,
s_E = 0.0019 m, s_h = 0.0035 m. Combined factor 1.00000422 × 0.99994990 = 0.99995412. Grid azimuth 86° 03' 28.5" + convergence
(−0° 01' 22.6") = 86° 02' 05.9", which is the geodetic azimuth printed in the box for the same object.

**Tested.** A parser written from these tables was run on both live datasheets and on seven whole archives of 20 December 2026 (Guam, American Samoa, Virgin Islands, Micronesia and three areas with foreign marks: files GU, AS, VQ, FM, MQ, NB, HO, 1.3 MB zipped; `GU.ZIP`: section 8). Result for 1 837 marks: all position lines fit the columns, with `(N)`, `(S)` and only `(W)`;
490 west longitudes are over 180°; 240 `NETWORK` lines have six numbers; 2 311 grid lines and 5 301 box lines fit; 4 895 superseded lines fit. No line type was unknown. `(E)` never occurred.
249 heights read `**(meters)  **(feet)` with an empty method: height withheld. Method, unit and factor columns can be empty; that is not an error.

### 5. What is lost or ambiguous
- **Raw observations: none.** Neither vectors nor level differences are in the sheet.
- Vertical accuracy is an order and class only; no sigma of H; no covariance between marks. Local accuracies are on a separate linked page.
- `NAD 83(CORS)` means NAD 83(CORS96), `NAD 83(2007)` means NAD 83(NSRS2007). Tags with a year between 1986 and 2007 mean different
  things in different states (HARN or FBN).
- Mixed ages: position, h and H can come from different adjustments and epochs, so h − N need not equal H.
- `ELLIP HT` decimals do not state the accuracy. `Significant digits in the geoid height do not necessarily reflect accuracy.`
- State archives and the web page can differ in spacing; copies printed from the web lose the leading blank. Detect the PID
  by pattern `[A-Z]{2}\d{4}` at column 1 or 2 and shift.

### 6. Mapping to the neutral model
| Lines | Becomes |
|---|---|
| `*` position, h, epoch + `NETWORK` | control coordinate with uncertainty |
| `*` orthometric height, order/class, method, vertical epoch | control coordinate (height), with quality text |
| X, Y, Z; projections; USNG | derived: recompute and use as a check, do not store as separate control |
| reference objects, azimuth marks | point with code and attributes, plus a direction/distance tie marked **reduced** |
| superseded control | control coordinate, flagged superseded, with date |
| monument, history, description, methodology | metadata of the mark |
| Laplace correction, gravity, dynamic height, combined factor | does not fit: attributes of the mark |

### 7. Open readers and writers
- None that is alive was found. A Go parser "dsdata" is described in a
  [post](https://www.dev.to/carterharrison/hardest-text-file-to-parse-1hln), but its repository answers 404 today.
- NGS `dsselect` ([notes](https://geodesy.noaa.gov/pub/pcsoft/dsselect/dsselect.asc) (not opened)): selects records from DSDATA files; a PC program, not a library.
- For coordinates only, the JSON services below avoid the parser.

### 8. Public samples
- Any mark: `https://www.ngs.noaa.gov/cgi-bin/ds_mark.prl?PidBox=<PID>` (read before its robots.txt was seen); HV1846 (GNSS and levelled, box score, superseded data) and KE0888 (classical, order only) cover most lines.
- [State archives](https://geodesy.noaa.gov/pub/DS_ARCHIVE/DataSheets/): one ZIP per state (3 KB to 45 MB), holding `xx.txt` (the datasheets, after a title page) and `xx.nonpub.dat` (a list of marks without a sheet, with reason codes: read it as text, it has another layout), regenerated monthly ([readme](https://geodesy.noaa.gov/pub/DS_ARCHIVE/readme.txt)). No terms stated.
- The same directory has [shapefiles](https://geodesy.noaa.gov/pub/DS_ARCHIVE/) per state and `BETA_PRODUCTS` (contents not examined).
- Tested archive: `GU.ZIP`, 271 114 bytes, SHA-256 `3080171f53306b5a`.

### 9. Sources
[dsdata.pdf](https://geodesy.noaa.gov/DATASHEET/dsdata.pdf); the two live sheets; the archive pages above. Read 2026-12-24.

## NGS web services (JSON over HTTP)

**Verdict:** specified here, tested on live answers

### 1 to 3. Name, status, container
Public, no key, GET requests, JSON answers: [overview](https://geodesy.noaa.gov/web_services/). UTF-8 JSON; **numbers arrive as strings** in the
mark and NCN services and a missing value is a string with one blank (`" "`), but as numbers in the geoid service. Latitude, longitude
input either decimal degrees (west negative) or `N404500.0`, `W0804500.0` (DDMMSS.s, DDDMMSS.s). Units are metres unless a `units`
parameter exists. No terms of use are stated on the pages read. Expect these services to change with NSRS modernization.

### 4. Services

| Service | Request | Parameters |
|---|---|---|
| Marks by PID | `https://geodesy.noaa.gov/api/nde/pid?pid=AB1234,JV2187` | comma list |
| Marks in a box | `/api/nde/bounds?minlat=&maxlat=&minlon=&maxlon=` | at most 500 answers: shrink the box until fewer come back |
| Marks in a radius | `/api/nde/radial?lat=&lon=&radius=&units=` | `units`: MILE (default), METER, KILOMETER, FOOT; at most 500 |
| CORS station | `/api/nde/cors?id=1lsu` | 4 characters |
| Nearest CORS | `/api/nde/ncors?x=&y=&z=` | ECEF metres; 9 stations with `corsId`, `name`, `distance` |
| Field meanings | [`/api/nde/meta`](https://geodesy.noaa.gov/api/nde/meta) | |
| Geoid height | `/api/geoid/ght?lat=40.0&lon=W0800000.0&model=14` | model: 1 GEOID99, 2 G99SSS, 3 GEOID03, 4 USGG2003, 5 GEOID06, 6 USGG2009, 7 GEOID09, 9 experimental, 11 USGG2012, 12 GEOID12A, 13 GEOID12B, 14 GEOID18 (default) |
| NCAT from latitude/longitude | `/api/ncat/llh?lat=&lon=&eht=&inDatum=&outDatum=` | optional `spcZone`, `utmZone`, `a`, `invf`, `orthoHt`, `inVertDatum`, `outVertDatum` |
| NCAT from state plane | `/api/ncat/spc?spcZone=&northing=&easting=&units=&inDatum=&outDatum=` | `units`: `m` (default), `usft`, `ift`; same optional parameters |
| also | UTM, XYZ, USNG inputs; gravity; VDatum tidal; OPUS shared solutions | see the overview |

NCAT datum words (region decides which are valid): `USSD`, `NAD27`, `NAD83(1986)`, `NAD83(HARN)`, `NAD83(FBN)`, `NAD83(NSRS2007)`, `NAD83(2011)`,
`NAD83(PA11)`, `NAD83(MA11)`, `NAD83(1992)`, `(1993)`, `(1997)`, `(2002)`, `PR40`, `OHD`, `SG1897`, `SG1952`, `SP1897`, `SP1952`, `SL1952`, `AS62`, `GU63`;
vertical `NGVD29`, `NAVD88`, `GUVD63`, `GUVD04`, `NMVD03`, `VIVD09`, `PRVD02`, `ASVD02`, `LT` ([table](https://geodesy.noaa.gov/web_services/ncat/index.shtml)).

**Mark / NCN response fields** (all strings). Coordinates: `lat`, `lon` (degrees), `latDms`, `lonDms`, `ellipHeight`, `posDatum`, `epoch`, `posSource`, `posOrder`,
`orthoHt`, `vertDatum`, `vertSource`, `vertOrder`, `vertClass`, `vertEpoch`, `x`, `y`, `z`, `spcZone`, `spcNorthing`, `spcEasting`, `utmZone`, `utmNorthing`, `utmEasting`.
Reduced: `geoidHt` (called `geoidHeight` in the metadata list), `geoidModel`, `dynamicHt`, `modeledGravity`, `spcConvergence`, `spcCombinedFactor`,
`utmConvergence`, `utmCombinedFactor`. Quality: `netAccHz` (95 %, 2-D), `netAccEh` (95 %), `netAccN`, `netAccE`, `netAccU` (1 σ), `netCorrNE`; centimetres as on
the datasheet. Meta: `pid`, `corsId`, `name`, `stCounty`, `quad`, `monumentType`, `stamping`, `setting`, `stability`, `pacsSacs`, `condition`, `lastRecovered`, `lastRecoveredBy`,
`htMod`, `satUse`.

Real excerpt, from the [NCN API page](https://geodesy.noaa.gov/web_services/ncn-api.shtml):

```json
{"pid":"DF5754","corsId":"1LSU","latDms":"N302426.70948","lonDms":"W0911048.91478","ellipHeight":"-5.208",
 "posDatum":"NAD 83(2011)","epoch":"2010.00","netAccHz":"0.28","netAccEh":"0.44","netAccN":"0.10","netAccE":"0.13",
 "netAccU":"0.22","netCorrNE":"0.04930200","orthoHt":"21.87","vertDatum":"NAVD 88","vertSource":"GPS OBS","dynamicHt":" "}
```

Geoid response: `geoidModel`, `station`, `lat`, `latDms`, `lon`, `lonDms`, `units`, `geoidHeight`, `error`. **Real:** 40° N, 80° W, model 14: `"geoidHeight": -33.203, "error": 0.034` (m; the error is a 95 % figure by [math 01](../math/01-geodesy.md), E.5).

**NCAT response** (all strings; `"N/A"` = not asked or not possible; **thousands commas inside the numbers**, unlike the mark service):

| Fields | Meaning | Class |
|---|---|---|
| `ID`, `nadconVersion`, `vertconVersion`, `srcDatum`, `destDatum`, `srcVertDatum`, `destVertDatum` | run and datums; keep them with the result | meta |
| `srcLat`, `srcLatDms`, `srcLon`, `srcLonDms`, `srcEht`, `srcOrthoht`; the same with `dest` | input and result; degrees (west negative), `N400559.94549`, metres | coordinate |
| `deltaLat`, `deltaLon` | shift in **metres** | reduced |
| `sigLat`, `sigLon`; `sigLat_m`, `sigLon_m`; `sigEht`, `sigOrthoht` | error of the shift in arc-seconds; in metres; heights in metres | quality |
| `heightUnits`; `spcZone`; `spcNorthing_m`, `spcEasting_m`, the same with `_usft`, `_ift` | grid coordinates of the result in three units | coordinate |
| `spcConvergence`, `spcScaleFactor`, `spcCombinedFactor`; `utmZone`, `utmNorthing`, `utmEasting`, `utmConvergence`, `utmScaleFactor`, `utmCombinedFactor`; `x`, `y`, `z`; `usng` | derived values | reduced / coordinate |

**Real:** 40.1, −105.2, NAD 27 to NAD 83(1986): `"destLat": "40.0999848578"`, `"destLon": "-105.2005412866"`, `"deltaLat": "-1.681"`, `"deltaLon": "-46.155"`, `"sigLat": "0.002495"`, `"sigLat_m": "0.0770"`, `"spcZone": "CO N-0501"`, `"spcNorthing_usft": "1,279,410.346"`. The same shift computed from the grid files agrees to 10⁻¹⁰ degree (entry NGS `.b`).

**Tested** 2026-12-24: `pid`, `cors`, `ncors`, `ght`, `llh` and `spc` all answered. The answer for HV1846 has every value of the datasheet above; `vertOrder` is the digit `1`, not `FIRST`; `spcZone` is `MD`; `stability` a letter.

### 5 to 9
**Lost:** superseded values, methodology text, descriptions; NGS itself says the text datasheet is the comprehensive source.
**Mapping:** control coordinate with uncertainty; metadata. **Open readers:** any JSON library. **Samples:** the example URLs on the service pages
(geoid, NCAT, [data explorer](https://geodesy.noaa.gov/web_services/data-explorer.shtml), NCN). **Sources:** the linked pages, plus
[llh](https://geodesy.noaa.gov/web_services/ncat/lat-long-height-service.shtml) and [spc](https://geodesy.noaa.gov/web_services/ncat/spc-service.shtml). Read 2026-12-24.

## NGS CORS coordinate files (`ssss_20.coord.txt` and the list files)

**Verdict:** specified here, tested

### 1 to 3. Name, status, container
Published position and velocity of each station of the NOAA CORS Network, one text sheet per station and lists per frame.
**The old address is dead:** since 2026-11-01 `geodesy.noaa.gov/corsdata/` answers "410 gone"; the data is on
[NOAA Open Data](https://noaa-cors-pds.s3.amazonaws.com/index.html) (not opened) as described on
[NCN data and products](https://geodesy.noaa.gov/CORS/data.shtml). Paths: `coord/coord_20/ssss_20.coord.txt` (ITRF2020 generation, MYCS3, published
2025-06-10), older generations in `coord/coord_YY/`; lists `itrf2020_xyz.comp.txt`, `itrf2020_geo.comp.txt`, `nad83_2011_xyz.comp.txt`, `nad83_2011_geo.comp.txt`, the same
with `pa11`, `ma11`, and `.htdp.txt` where the velocity is modelled by HTDP. The layout is not documented; it is shown by the files themselves. ASCII in a box drawn
with `_` and `|`. Metres, metres/year, degrees-minutes-seconds with a hemisphere letter **after** the number.

### 4. Structure of the station file
1. Title lines, retrieval date.
2. Block **Antenna Reference Point (ARP)** with name and `PID = `.
3. Sub-blocks, each with a heading: `<FRAME> POSITION (EPOCH yyyy.y)` or `<FRAME> VELOCITY`, then a provenance line (`Computed in Apr 2025 using data
   through gpswk 2237.` or `Transformed from ...`), then three lines.
   Frames: `ITRF2020`, `NAD_83 (2011)` (also `PA11`, `MA11`).

| Line pattern | Fields | Class |
|---|---|---|
| `X = <f> m  latitude = dd mm ss.sssss N` | X; latitude | coordinate |
| `Y = <f> m  longitude = ddd mm ss.sssss W` | Y; longitude | coordinate |
| `Z = <f> m  ellipsoid height = <f> m` | Z; h | coordinate |
| `VX = <f> m/yr  northward = <f> m/yr` (and VY/eastward, VZ/upward) | velocity | coordinate |

4. Block **L1 Phase Center of the current GPS antenna** with antenna code, install date, the L1-L2 offset, its own PID, and positions. A sentence says its velocity equals the ARP's.
5. Notes, and dated lines `The position & velocity were revised in ...`.

Real excerpt ([1LSU](https://noaa-cors-pds.s3.amazonaws.com/coord/coord_20/1lsu_20.coord.txt)):

```text
| NAD_83 (2011) POSITION (EPOCH 2010.0)                                       |
| Transformed from ITRF2020 (epoch 2020.0) position in Apr 2025.              |
|     X =   -113402.181 m     latitude    =  30 24 26.70942 N                 |
|     Y =  -5504362.817 m     longitude   = 091 10 48.91510 W                 |
|     Z =   3209404.368 m     ellipsoid height =   -5.204   m                 |
```

Parse by the words before `=`, not by columns.

**List files** ([geodetic](https://noaa-cors-pds.s3.amazonaws.com/coord/coord_20/nad83_2011_geo.comp.txt), [Cartesian](https://noaa-cors-pds.s3.amazonaws.com/coord/coord_20/nad83_2011_xyz.comp.txt); about 2,460 lines each): line 1 creation date, line 3 the frame in words, a heading between two rules of
`_`, then one station per line. Split on blanks:

| File | Tokens |
|---|---|
| `..._geo...` | site, epoch, lat d, m, s, `N`/`S`, lon d, m, s, `E`/`W`, ellipsoid height (m), Vn, Ve, Vu (**mm/yr**), country, state, status |
| `..._xyz...` | site, epoch, x, y, z (m), Vx, Vy, Vz (**mm/yr**), country, state, status |

```text
AB13  2010.00  56 18 26.37873 N  158 30 13.58512 W   487.039   -27.8    16.3     8.2    US      AK      Operational
```

Velocities are millimetres per year here and metres per year in the station file. In the files of 2026-12-24 every one of the 2 460 stations has all 17 (geodetic) or 11 (Cartesian) tokens. Status is
`Operational` (1 577), `Decommissioned` (748), `Non-Operational` (105), `IGS_not_CORS` (21) or `Suspended` (9): only the first can be used for new work.
**Tested:** `1lsu_20.coord.txt` (6 052 bytes, SHA-256 `ba9dd2be6d42827b`), `nad83_2011_geo.comp.txt` (285 916, `38506e7372899400`), `nad83_2011_xyz.comp.txt` (273 585, `9f4524f42e0c858c`). For 1LSU all three give the same position.

### 5 to 9
**Ambiguous:** ARP and L1 phase centre are both given; use the ARP with an absolute antenna calibration. No covariance in the file. The web service gave
−5.208 m for the same station's NAD 83 height in its documentation example, the file −5.204 m: always store the solution (MYCS3) and date.
**Mapping:** control coordinate (with epoch and velocity), metadata. **Open readers:** none found. **Samples:** the 1LSU file and the two lists above.
Terms ([registry page](https://registry.opendata.aws/noaa-ncn/)): open to the public, "can be used as desired"; attribution requested, no implied endorsement, changed data must not be called original. **Sources:** the linked pages, read 2026-12-24.

## IGS site log (`ssssmrccc_ccyymmdd.log`, `ssss.log`)

**Verdict:** specified here, tested

### 1 to 3. Name, status, container
Text form of the International GNSS Service that records the whole equipment history of a permanent station. Version 2.0 (nine-character station ID) replaced the
older form with the four-character ID; NGS CORS logs keep both IDs. Public: [blank form v2.0](https://files.igs.org/pub/station/general/blank_v2.0.log) (read before its robots.txt was seen) and
[instructions v2.0](https://files.igs.org/pub/station/general/sitelog_instr_v2.0.txt). No licence is stated. ASCII, at most 80 columns. Field line: label in columns 6-30, `:` in
column 31, value from 33. A continuation line has blanks and `:` in column 31. Sections `n.` start in column 1. Metres, degrees; dates `CCYY-MM-DDThh:mmZ` (UTC),
periods `start/end`. X, Y, Z in ITRF. Latitude `±DDMMSS.SS`, longitude `±DDDMMSS.SS`, **east positive**, packed: `-0911048.91` is −91° 10' 48.91".

### 4. Sections in full (all **meta** unless marked)

| Section | Fields in order |
|---|---|
| 0 Form | Prepared by; Date Prepared; Report Type (`NEW`/`UPDATE`); If Update: Previous Site Log, Modified/Added Sections |
| 1 Site Identification of the GNSS Monument | Site Name; Nine Character ID; Monument Inscription; IERS DOMES Number; CDP Number; Monument Description; Height of the Monument; Monument Foundation; Foundation Depth; Marker Description; Date Installed; Geologic Characteristic; Bedrock Type; Bedrock Condition; Fracture Spacing; Fault zones nearby; Distance/activity; Additional Information |
| 2 Site Location Information | City or Town; State or Province; Country or Region (ISO, 3 letters); Tectonic Plate; Approximate Position: X, Y, Z coordinate (m), Latitude (N is +), Longitude (E is +), Elevation (m, ellips.) (**coordinate**, approximate only); Additional Information |
| 3.n Receiver | Receiver Type (20 characters, from `rcvr_ant.tab`); Satellite System; Serial Number; Firmware Version; Elevation Cutoff Setting; Date Installed; Date Removed; Temperature Stabiliz.; Additional Information |
| 4.n Antenna | Antenna Type (20 characters: model in 1-16, radome in 17-20); Serial Number; Antenna Reference Point; Marker->ARP Up Ecc. (m); North Ecc; East Ecc (**reduced**, F8.4); Alignment from True N (degrees, clockwise +); Antenna Radome Type; Radome Serial Number; Antenna Cable Type; Cable Length; Date Installed; Date Removed; Additional Information |
| 5.n Surveyed Local Ties | Tied Marker Name; Usage; CDP Number; DOMES Number; dx, dy, dz (m), from the GNSS marker to the tied mark, in ITRS (**reduced**); Accuracy (mm); Survey method; Date Measured; Additional Information |
| 6.n Frequency Standard | Standard Type; Input Frequency; Effective Dates; Notes |
| 7.n Collocation | Instrumentation Type; Status; Effective Dates; Notes |
| 8.1.n Humidity, 8.2.n Pressure, 8.3.n Temperature | Sensor Model; Manufacturer; Serial Number; Data Sampling Interval (s); Accuracy; Aspiration (not for pressure); Height Diff to Ant (m); Calibration date; Effective Dates; Notes |
| 8.4.n Water vapour radiometer; 8.5.n Other | as above with Distance to Antenna; free text |
| 9.1.n, 9.2.n, 9.3.n Local conditions | Radio Interferences + Observed Degradations; Multipath Sources; Signal Obstructions; each with Effective Dates and Additional Information |
| 10.n Episodic effects | Date; Event |
| 11, 12 Contacts | on-site and responsible agency: agency, address, contact names, telephone, e-mail (personal data: do not copy into a project) |
| 13 More information | data centres, links, drawings, antenna graphic |

Reading rules: `3.x`, `4.x`, ... is the unfilled template at the end of a list: skip it. A value that is still a template text in brackets (`(A9)`, `(CCYY-MM-DDThh:mmZ)`, `(m)`) is empty.
An open period has the template in Date Removed. Values may carry units (`30.0 m`, `0 deg`). Match labels without the bracketed hint, because real files vary (`Elevation (m)` for `Elevation (m,ellips.)`).
To find the antenna for an observation, take the 4.n block with installed ≤ time < removed.

**Tested** on two logs: NGS `1lsu.log.txt` (28 794 bytes, SHA-256 `6ea4d7f62707c2c1`) and IGS `ac2300usa_20260624.log` (13 104, `d1ce0c6162e2f35a`): labels, colon in column 31 and packed angles as above. Dates may lack the time (`2003-03-01`). The older NGS log has both IDs, the IGS one only the nine characters. **Real:** `Latitude (N is +)      : +302426.73` = 30° 24' 26.73" N; `Longitude (E is +)     : -0911048.94` = 91° 10' 48.94" W.

Constructed example (**invented** antenna and numbers), in the layout described above:

```text
4.1  Antenna Type             : TESTANT 1       NONE
     Serial Number            : 0000000001
     Marker->ARP Up Ecc. (m)  :   0.1234
     Date Installed           : 2021-08-09T00:00Z
     Date Removed             : (CCYY-MM-DDThh:mmZ)
```

### 5 to 9
**Lost:** the antenna calibration itself (ANTEX is separate); coordinates are approximate. **Mapping:** metadata (equipment history), eccentricity for the raw GNSS epoch data. **Open readers:** none examined.
**Samples:** [IGS directory](https://files.igs.org/pub/station/log/) (read before its robots.txt was seen), e.g. [AC23](https://files.igs.org/pub/station/log/ac2300usa_20260624.log); NGS
[1LSU log](https://noaa-cors-pds.s3.amazonaws.com/station_log/1lsu.log.txt). Terms: the NOAA data is open; none stated for the IGS directory. **Sources:** the links, read 2026-12-24.

## GeodesyML

**Verdict:** partly specified (site log part laid out here and tested; measurement part by element names)

**1. Name.** XML exchange format for geodetic data of the Australian and New Zealand survey committee (ICSM), led by Geoscience Australia; schema versions 0.4, 0.5 and 0.6. In practice it is the XML form of the site log; the IGS accepts site metadata "in an IGS site log (ASCII) or GeodesyML" ([guidelines](https://international-gnss-service.github.io/IGS_CORS_Guidelines/en/data/metadata)).
**2. Status.** Public: XSD files, code lists and examples in the [IGS copy](https://github.com/International-GNSS-Service/GeodesyML). Its README names no licence.
**3. Container.** UTF-8 XML on GML 3.2; root `geo:GeodesyML`, namespace `urn:xml-gov-au:icsm:egeodesy:0.5` (the number is the version: match without it). Objects stand beside one another under the root and point to each other by `xlink:href="#id"`. The CRS is an attribute, `srsName="EPSG:7789"` (Cartesian) or `EPSG:7912` (latitude, longitude, height). Metres, degrees; dates `YYYY-MM-DDZ` or with time.

**4. Elements** (from the 0.5 schemas; `siteLog.xsd` has the same names in 0.6; `?` optional, `*` repeated).

| Object | Children in order | Class |
|---|---|---|
| `siteLog` | formInformation, siteIdentification, siteLocation, gnssReceiver?*, gnssAntenna?*, surveyedLocalTie?*, frequencyStandard?*, collocationInformation?*, humiditySensor?*, pressureSensor?*, temperatureSensor?*, waterVaporSensor?*, otherInstrumentation?*, radioInterference?*, multipathSource?*, signalObstruction?*, localEpisodicEffect?*, siteOwner?, siteContact?*, siteMetadataCustodian, siteDataCenter?*, siteDataSource?, moreInformation?, dataStream? : the sections of the IGS log, below | meta |
| `gnssAntenna` | manufacturerSerialNumber, igsModelCode, antennaReferencePoint, marker-arpUpEcc., marker-arpNorthEcc., marker-arpEastEcc. (**the full stop belongs to the name**), alignmentFromTrueNorth, antennaRadomeType, radomeSerialNumber, antennaCableType, antennaCableLength, dateInstalled, dateRemoved (as in the sample) | meta; eccentricities reduced |
| `approximatePositionITRF` | cartesianPosition, geodeticPosition, each a `gml:Point` with `gml:pos` | coordinate |
| Measurements | `HorizontalAngle` (base, angle), `DirectionSet` (direction*, directionPairQuality), `GNSSBaselineCluster` (Baseline*, baselinePairQuality), `GNSSPointCluster`; a line has atSetup, toSetup, atNode, atHeight, toNode, toHeight, value, quality; covariance between lines and between points | **raw or reduced**: the schema can carry observations with full covariance. No file with them was found |

**Real** (`MOBS.xml`, Melbourne): `<gml:pos srsName="EPSG:7912">-37.82941634 144.9753351 40.674</gml:pos>`: latitude, longitude, ellipsoidal height. Antenna `<geo:igsModelCode codeSpace="urn:igs-org:gnss-antenna-model-code" ... codeListValue="ASH701945C_M">ASH701945C_M</geo:igsModelCode>`, `<geo:marker-arpUpEcc.>0.0</...>`, `<geo:dateInstalled>2002-10-21Z</geo:dateInstalled> <geo:dateRemoved/>`: still in place, because the end date is empty.

**5. Ambiguous.** The schema makes most elements optional, so an empty element and a missing one both mean "unknown". **6. Mapping.** Metadata (equipment history), control coordinate (approximate only); the measurement objects would map to direction set and GNSS vector.
**7. Readers.** [GeodesyML-Java-Bindings](https://github.com/GeoscienceAustralia/GeodesyML-Java-Bindings) (Java, BSD-style licence of Geoscience Australia, quiet). **8. Tested.** [`MOBS.xml`](https://github.com/GeoscienceAustralia/GeodesyML-Java-Bindings/tree/master/src/test/resources) (55 820 bytes, SHA-256 `9b8a4ba376dae02b`; same licence): well-formed, elements as above. Not covered here: the content of the remaining sections element by element; take them from the XSD. **9.** Read 2026-12-24.

## NCAT, VDatum and HTDP inputs and outputs

**Verdict:** specified here and tested (text inputs, NCAT and VDatum service answers, HTDP output); the columns of NCAT's and VDatum's result **files** were not had

| | NCAT | VDatum | HTDP |
|---|---|---|---|
| Purpose | conversion, NADCON 5 and VERTCON 3 shifts | tidal, orthometric, ellipsoidal and 3-D frames | frames and time, crustal motion |
| Input file | `.txt`, `.text`, `.csv`, at most 500 KB on the web page; comma; columns ID, latitude, longitude (further columns by choice of conversion) | any text table; delimiter comma, space, semicolon or tab; column indexes **from 0**; also LAS/LAZ 1.0-1.2, 1.4, SHP, Esri ASCII raster | comma-delimited, forms below; Bluebook files |
| Longitude | west negative | −180..180, west negative, **longitude first** | **west positive** |
| Vertical | orthometric to orthometric or ellipsoidal to ellipsoidal only | all, with a geoid name | ellipsoid height, metres |
| No value | | `-999999` | |
| Offline | Java jar with command line; grids `.b` (NADCON 5 big-endian, VERTCON 3 little-endian) | Java jar | Fortran source and exe |
| Source | [NCAT page](https://geodesy.noaa.gov/NCAT/) | [command line guide](https://vdatum.noaa.gov/docs/userguide_cmd.html), [guide](https://vdatum.noaa.gov/docs/userguide.html), [API](https://vdatum.noaa.gov/docs/services.html) | [user guide](https://geodesy.noaa.gov/TOOLS/Htdp/HTDP-user-guide.pdf), [source](https://raw.githubusercontent.com/noaa-ngs/htdp/master/htdp.f) |

**HTDP record forms** (menu texts in `htdp.f`; TEXT is at most 24 characters):

| Use | Record | Units | Class |
|---|---|---|---|
| displacement, velocity | `LAT,LON,TEXT` | degrees, west + | coordinate |
| transform positions | `LAT,LON,EHT,TEXT` | degrees west +, m | coordinate |
| transform positions | `X,Y,Z,TEXT` | m | coordinate |
| with own velocities | `X,Y,Z,Vx,Vy,Vz,TEXT` | m, **m/year** | coordinate |
| transform velocities | `LAT,LON,VN,VE,VU,TEXT` | degrees west +, **mm/year** | coordinate |

Source's own examples: `40.731671553,112.212671753,34.241,SALT` and `-86682.104,-5394026.861,3391189.647,SALT`. With Bluebook input HTDP also updates directions, angles, distances, azimuths and GNSS vectors to a new date (**raw/reduced**).

**VDatum command line** (4.x): `java -jar vdatum.jar ihorz:<datum>[:geo|utm|spc|xyz:<unit>:<zone>] [ivert:<datum>[:m|ft|us_ft[:height|sounding[:<geoid>]]]] ohorz:... [overt:...] -file:txt:<delimiter>,<x col>,<y col>[,<z col>[,append][,skip<n>]]:<in>;<out folder> [epoch:<in>:<out>] region:<n>`.
Excerpt from the guide: header `ID,longitude,latitude,elevation`, row `H10536,-82.738573,27.602627,35.8102`, read with `txt:comma,1,2,3,skip1`. If header lines are not skipped, they come out as `-999999.0,...`. A log file per input records the settings.
Its API is a GET request to `https://vdatum.noaa.gov/vdatumweb/api/convert` with `s_x, s_y, s_z, region, s_h_frame, s_coor, s_h_unit, s_h_zone, s_v_frame, s_v_unit, s_v_elevation, s_v_geoid`, the same with `t_`, and `epoch_in, epoch_out`; the JSON answer has `t_x, t_y, t_z` and a vertical `uncertainty`. **All values come as text.** **Real answer** to the row above (NAD83_2011 ellipsoidal to NAVD88 with geoid18, 2026-12-24), shortened: `{"region":"CONTIGUOUS","s_h_frame":"NAD83_2011","s_v_geoid":"geoid18","s_x":"-82.738573","s_y":"27.602627","s_z":"35.8102","t_v_frame":"NAVD88","t_x":"-82.738573","t_y":"27.602627","t_z":"60.146","uncertainty":"0.060"}`: H = h - N, N = -24.336 m. Values left out in the question are filled in silently in the answer (`s_v_geoid`, epoch `0.0`): store the answer whole. A failed question gives `{"errorCode":412,"message":"..."}`. NCAT's answer: see the web services entry.

**HTDP output, real** ([Ex6_NAmerica.out](https://github.com/noaa-ngs/htdp/tree/master/output), version 3.6.0, from the input line `39,98,370,Kansas`):
```text
 TRANSFORMING POSITIONS FROM NAD_83(2011/CORS96/2007) (EPOCH = 01-01-2010 (2010.0000))
                          TO ITRF2020 or IGS20/IGb20  (EPOCH = 01-01-2020 (2020.0000))
   39.0000060350   98.0000124108   368.974    Kansas
```
Latitude, longitude **west positive**, ellipsoid height in m, name. Frames and epochs stand only in the head: read them. The single-point form (`Ex5_trans.out`) gives the same point as `39 00  0.02173 N`, `98 00  0.04468 W`, 368.974, with X, Y, Z and velocities in **mm/yr**: 0.02173" = 0.0000060°, so the two agree. Displacements (`Ex1_disp1.out`): name, latitude, longitude, north, east, up in m.

**Lost:** none of the text files names its own datum, unit or epoch; only the run settings do: save them with the result. **Mapping:** point; control coordinate; metadata (settings). **Open code:** HTDP Fortran source in [noaa-ngs/htdp](https://github.com/noaa-ngs/htdp) (work of the U.S. government, no copyright in the United States; rights reserved elsewhere);
PROJ can use the same NOAA grids. **Samples, tested** (size, start of SHA-256): `Ex6_NAmerica.txt` (137, `e690b2fe8c69`), `Ex6_NAmerica.out` (834, `4749529dc7f2`), `Ex5_trans.out` (690, `d6e7e7417515`), `Ex7_vel_trans.out` (998, `ee4ace109935`), `Ex1_disp1.out` (365, `1a3b6383a591`) from the same repository; `Ex4_bfile` there is a Bluebook file with its updated output. HTDP's guide says all its transformations are built on ITRF94 and that some differ from EPSG's; do not mix them silently.

# Geoid and transformation grids

Checked field by field on 2026-12-24 by unit F2c against the documents named in each entry, and tested on real files. Compare before coding. Mistakes here give shifts that look plausible.

| Format | Byte order | Header | First node | Row direction | Longitude sign | Value and unit | No value |
|---|---|---|---|---|---|---|---|
| NGS geoid `.bin` | LE or BE, by download | 44 bytes | SW | W→E, rows S→N | east, 0-360 | geoid height, m, f32 | none defined |
| NGS `.b` | BE (NADCON 5), LE (VERTCON 3 and the GEOID2022 beta file read); test the header | 52 bytes with record marks | SW | W→E, S→N | east, 0-360; **shift positive east** | NADCON 5 arc-seconds; VERTCON 3 and GEOID2022 metres | **−999 in VERTCON 3** (seen in a file); NADCON 5: none seen |
| NADCON `.las/.los` | LE | one record | SW | W→E, S→N | origin east (−180..180); **shift positive west** | arc-seconds, f32 | none defined |
| GTX | BE | 40 bytes | SW | W→E, S→N | east, may be 0-360; in the longitude shift files `nclo` and `hpgnlo` the **shift is positive west** | per grid, f32 | −88.8888 |
| NTv2 `.gsb` | LE or BE | 176 + 176 per sub-grid | **SE** | **E→W**, S→N | **positive west** (header and shift) | arc-seconds, f32 | none defined |
| BYN | header LE, data by flag | 80 bytes | **NW** | W→E, **N→S** | east | i16/i32 ÷ factor, m | 32767 or 9999×factor |
| ISG | text | keywords | NW | W→E, N→S | east | m or ft | in header |
| GTG | TIFF | TIFF tags | by GeoTIFF | by GeoTIFF | east, unless metadata says west | in metadata | tag |

**True for all formats of this chapter** (so the entries do not repeat it):

- Grids hold nodes, not cells, unless noted. H = h − N. Grid values are class **coordinate** (they change a coordinate), headers **meta**. Nothing is raw.
- **Mapping** (point 6): metadata of the project's coordinate system; a grid can be shown as a surface. An error grid gives the uncertainty of a transformed coordinate.
- **Interpolation is part of the result**, up to 17 mm in the mountains. Rules and formulas are in [math 01](../math/01-geodesy.md), D.7 and E.5: NADCON 5 and VERTCON 3 biquadratic; GEOID18 and older NGS geoids a natural cubic spline on 6×6 nodes (NGS's program INTG; VDatum's page says biquadratic for geoids, so NGS's own two tools differ); NTv2 bilinear (its guide prescribes it); GEOID2022 bicubic.
- Terms: NGS and NOAA files are works of the U.S. government; no terms stand on the pages. PROJ and GDAL and their test files are MIT, unless a grid has its own licence.
- Sample files: SHA-256 is given by its first 16 digits; the bytes are in `research-samples/grids/` of the unit, not in the repository.

## NGS geoid grids `.bin` and `.asc`

**Verdict:** specified here, tested

**1. Name.** Hybrid and gravimetric geoid models of NGS (GEOID18, GEOID12B), and deflection grids in the same layout. NGS names its xGEOID files `.b`; none was opened, so decide by the size (point 5). Read by NGS `INTG` and `XNTG` and by most survey software. No version number in the file.
**2. Status.** Public: [GEOID18 readme](https://geodesy.noaa.gov/GEOID/GEOID18/files/geoid18_readme.txt), 10 September 2019.

**3-4. Layout.** Header of 44 bytes, without Fortran record marks:

| Offset | Type | Name | Meaning | **Real**: `g2018p0.bin`, little-endian |
|---|---|---|---|---|
| 0 | f64 | SLAT | southernmost latitude, degrees | 15.0 |
| 8 | f64 | WLON | westernmost longitude, degrees **east 0-360** | 291.0 (= 69° W) |
| 16 | f64 | DLAT | latitude step | 0.01666666666667 (1′) |
| 24 | f64 | DLON | longitude step | 0.01666666666665 |
| 32 | i32 | NLAT | rows | 361 |
| 36 | i32 | NLON | columns | 301 |
| 40 | i32 | IKIND | always 1 = f32 data. Read it in both byte orders and take the one that gives 1 | 1 |

Then NLAT × NLON f32 metres: node (row r, column c, from 0) at offset 44 + 4·(r·NLON + c), latitude SLAT + r·DLAT, longitude WLON + c·DLON. **Real:** the first three values are −29.2936, −29.3314, −29.3710 m: the geoid at 15° N and 69°, 68° 59′, 68° 58′ W.
Compute positions from the rounded step (1/60), not from the 13 digits stored: over 300 columns the error is harmless (10⁻⁹ degree), but comparing limits with `=` fails.

Text form `.asc`: the seven header numbers on the first line, then the values in the same order, **eight to a line**; split on blanks and ignore the lines.

**5. Ambiguous.** The file names neither its model nor its datum: keep the file name (`g2018u0`: year, area). GEOID18 takes NAD 83(2011) heights to NAVD 88 (PRVD02, VIVD09 in the islands); with WGS 84 or ITRF heights the result is wrong by over a metre.
GEOID18 little-endian and ASCII files fetched before 2019-11-26 held wrong cells (about 1 in 500; [download page](https://geodesy.noaa.gov/GEOID/GEOID18/downloads.shtml)): fetch again. No accuracy in this grid. This layout is **not** the `.b` layout: decide by the size (44 + 4·n against 52 + rows·(4·columns + 8)).
**7. Readers.** NGS `INTG` ([source](https://github.com/noaa-ngs/intg)); PROJ and GDAL only after conversion to GTG.
**8. Tested.** `g2018p0.bin` in three forms from the [download page](https://geodesy.noaa.gov/GEOID/GEOID18/downloads.shtml): `Format_pc` (434 688 bytes, `2c5237a442837890`), `Format_unix` (434 688, `e9c5b82348bedd1e`), `Format_ascii` ZIP (346 264, `e6739be3da0615d0`). The size equals 44 + 4·361·301. All 108 661 text values equal the little-endian file. **The two binary forms are not identical:** the little-endian one is rounded to 0.1 mm, the big-endian one is not. The unpacked text has 1 114 149 bytes, the readme says 1 100 430: do not check the text form by its size.
**9. Sources.** Linked above, read 2026-12-24.

## NGS `.b` grids (NADCON 5, GEOCON, VERTCON 3, GEOID2022 beta)

**Verdict:** specified here, tested against NCAT

**1. Name.** General grid format of NGS, from the 1990s. Read by NCAT, VDatum's makers, GDAL.
**2. Status.** Public: [The ".b" format](https://www.ngs.noaa.gov/NCAT/dot-b_format.pdf); also [NOAA TR NOS NGS 63](https://geodesy.noaa.gov/library/pdfs/NOAA_TR_NOS_NGS_0063.pdf), section 10.2 (14 MB, not opened again by this check).

**3-4. Layout.** Fortran unformatted sequential: each record stands between two 4-byte marks that hold its length.

| Offset | Type | Meaning | **Real**: NAD 27 → NAD 83(1986), CONUS, big-endian |
|---|---|---|---|
| 0 | i32 | mark | 44 |
| 4 | f64 | latitude of the SW node, degrees | 24.0 |
| 12 | f64 | longitude of the SW node, degrees east 0-360 | 235.0 (= 125° W) |
| 20, 28 | f64 | latitude step, longitude step | 0.25, 0.25 |
| 36, 40 | i32 | rows, columns | 105, 237 |
| 44 | i32 | `ikind`: 1 = f32; 0 = i32; 2 = i16; −1 = i16 in a special code for heights | 1 |
| 48 | i32 | mark | 44 |
| 52 + r·(s·columns + 8) | | record of row r, from the south: mark, values from west to east, mark (s = bytes per value) | first mark 948 = 4·237 |

File size = 52 + rows·(s·columns + 8). Byte order: try both and keep the one with a plausible header. Do not rely on the marks: a GDAL test file has zeros there.
For `ikind` −1 the report gives height = I/10 + 3000 (GDAL refuses such files; none was found to test).

**Units and signs.** The file has no unit field; the names carry it.

| Product | File name | Unit | Sign |
|---|---|---|---|
| NADCON 5 | `nadcon5.<old>.<new>.<region>.<lat, lon or eht>.<trn or err>.<date>.b` | arc-seconds for lat and lon | **positive north and positive east**: new = old + value/3600. This is the opposite of the old `.los` files |
| VERTCON 3 | `vertcon_3.0_<date>.<old>.<new>.<region>.oht.<trn or err>.b` | **metres** | H(new) = H(old) + value |

`trn` is the shift, `err` its estimated error. The unit of the `eht` files was not tested.

**5. Ambiguous.** Datums only in the file name. **No-data trap:** VERTCON 3 fills nodes outside its area with **−999**; neither document says so. In the Virgin Islands file 7770 of 8107 nodes are −999. Refuse a point whose window touches one.
**7. Readers.** GDAL [NOAA_B](https://raw.githubusercontent.com/OSGeo/gdal/master/frmts/raw/noaabdataset.cpp) (MIT, active); PROJ through GTG.
**8. Tested.** From the [NADCON 5 archive](https://geodesy.noaa.gov/pub/nadcon5/20160901release/Builds/) and the [VERTCON 3 archive](https://geodesy.noaa.gov/pub/vertcon3/20190601release/Builds/):

| File | Bytes | SHA-256 | What the test showed |
|---|---|---|---|
| `nadcon5.nad27.nad83_1986.conus.lat.trn.20160901.b` | 100 432 | `62246c39146ea4a4` | size agrees; 40.1° N, 105.2° W, biquadratic: −0.054512″ |
| `nadcon5.nad27.nad83_1986.conus.lon.trn.20160901.b` | 100 432 | `d629ca34ee55062b` | the same point: −1.948632″, **so the new longitude is further west**. Result 40.0999848579, −105.2005412866; [NCAT](https://geodesy.noaa.gov/NCAT/) gives 40.0999848578, −105.2005412866 |
| `nadcon5.sp1897.sp1952.stpaul.lat.trn.20160901.b` | 8 608 | `23e9c7c97c1d175a` | 31 × 67 nodes, size agrees |
| `vertcon_3.0_20190601.lt.vivd09.vi.oht.trn.b` | 33 448 | `197e8d5fca140db4` | little-endian; 121 × 67; valid values 0.079 to 0.241 |
| `vertcon_3.0_20190601.ngvd29.navd88.conus.oht.trn.b` | 2.4 MB, only bytes 0-51 and one node read | | 521 × 1181, step 0.05°; node 40.1° N, 105.2° W = 0.94588; NCAT turns 1500.000 m NGVD 29 into 1500.946 m NAVD 88 |

**9. Sources.** Linked above, read 2026-12-24.

## NADCON `.las` / `.los` (and `.geo`)

**Verdict:** specified here, tested

**1. Name.** Shift grids of NADCON 1 to 4.2 (NGS), NAD 27 to NAD 83(1986) and on to the state HARNs. A pair: `.las` latitude, `.los` longitude; `.geo` is a geoid in the same layout. Not to be confused with lidar `.las`: that begins with `LASF`. Replaced by NADCON 5, but still in old software.
**2. Status.** Layout from report 63, section 10.1 (see above) and GDAL's [loslasdataset.cpp](https://raw.githubusercontent.com/OSGeo/gdal/master/frmts/raw/loslasdataset.cpp).

**3-4. Layout.** Direct-access file, little-endian, record length L = 4·(columns + 1).

| Offset | Type | Meaning | **Real**: `wyhpgn.los` (Wyoming HARN) |
|---|---|---|---|
| 0 | 56 characters | `NADCON EXTRACTED REGION` (`GEOID EXTRACTED REGION` in `.geo`) | the first |
| 56 | 8 characters | `NADGRD` (`GEOGRD`) | `NADGRD` |
| 64, 68, 72 | i32 | columns, rows, 1 | 33, 21, 1 |
| 76, 80 | f32 | west longitude (−180..180), longitude step | −111.5, 0.25 |
| 84, 88 | f32 | south latitude, latitude step | 40.5, 0.25 |
| 92 | f32 | angle | 0 |
| 96 to L | | filler, zero | 40 zero bytes |
| L·(r+1) | 4 bytes, then f32 × columns | row r from the south: unused word, values west to east | 0; 0.007869, 0.009296, 0.010902 |

Arc-seconds (`.geo`: metres). **Longitude shift positive west:** λ(new, east +) = λ(old) − shift/3600. Note the order: longitude comes before latitude, columns before rows.
**5. Ambiguous.** No datum names inside. The report says the American Samoa grids of NADCON 4.2 and earlier were stored inverted.
**7. Readers.** GDAL LOSLAS (MIT); PROJ after conversion to GTG.
**8. Tested.** [`wyhpgn.los`](https://github.com/OSGeo/gdal/tree/master/autotest/gdrivers/data/loslas) (2 992 bytes, `a05d41903e7ee0bf`): size = L·(rows + 1) = 136·22. The matching `.las` is not in the repository. The sign was not tested by a point.
**9. Sources.** Linked above, read 2026-12-24.

## GTX

**Verdict:** specified here, tested

**1. Name.** Shift grid of NOAA VDatum (version 3 and later binary, version 2 text). Read by PROJ, GDAL and many survey products.
**2. Status.** Public: [NOAA page](https://vdatum.noaa.gov/docs/gtx_info.html).

**3-4. Layout.** Always **big-endian**, no record marks:

| Offset | Type | Meaning | **Real**: `hydroc1.gtx` |
|---|---|---|---|
| 0 | f64 | latitude of the SW node, degrees | 42.25 |
| 8 | f64 | longitude of the SW node, degrees east; −180..180 or 0-360 | 276.75 (= 83.25° W) |
| 16, 24 | f64 | latitude step, longitude step | 0.05, 0.05 |
| 32, 36 | i32 | rows, columns | 11, 21 |
| 40 | f32 × rows × columns | south to north, west to east | 0.8888, then −88.8888 ... |

No value: −88.8888, as f32 −88.88880157: compare with a tolerance. Files before October 2009 can hold f64: if the size is 40 + 8·rows·columns, read f64.
Text form: the six header numbers on one line, then one value per line.

Units and signs by content (NOAA's table):

| Name | Content | Unit |
|---|---|---|
| `ncla`, `hpgnla` | latitude shift, positive north | arc-seconds |
| `nclo`, `hpgnlo` | longitude shift, **positive west** | arc-seconds |
| `vcn` | NAVD 88 relative to NGVD 29 | **millimetres** |
| `g18` and similar | geoid height: NAVD 88 relative to the ellipsoid | m |
| `tss` | NAVD 88 relative to local mean sea level | m |
| `mhhw`, `mhw`, `mtl`, `dtl`, `mlw`, `mllw` | the tidal surface relative to local mean sea level; MHHW and MHW positive, MLW and MLLW negative | m |

"A relative to B" is the height of surface A above B. So a height above MLLW = height above LMSL − value of `mllw`.
**5. Ambiguous.** Neither unit nor datums are inside; the name tells it. PROJ guesses: it treats values over 1000 in size as missing.
**7. Readers.** PROJ [grids.cpp](https://raw.githubusercontent.com/OSGeo/PROJ/master/src/grids.cpp), GDAL (both MIT, active).
**8. Tested.** Each size equals 40 + 4·rows·columns: [`hydroc1.gtx`](https://github.com/OSGeo/gdal/tree/master/autotest/gdrivers/data/gtx) (964 bytes, `c296d58383a1dbfa`); from the [PROJ tests](https://github.com/OSGeo/PROJ/tree/master/data/tests) `egm96_15_downsampled.gtx` (259 240, `d04f9af2e817e1b4`; 180 × 360, −106.34 to 82.59 m: the known range of the world geoid), `test_nodata.gtx` (104, `0e4aafe35c425fa0`), `nkgrf03vel_realigned_z_extract.gtx` (140, `ab830eab6d81ed7a`; velocities, not heights). VDatum's own grids come only inside large packages and were not tested.
**9. Sources.** Linked above, read 2026-12-24.

## NTv2 `.gsb` (binary) and `.gsa` (text)

**Verdict:** specified here, tested; now based on the maker's guide

**1. Name.** National Transformation version 2, Canada, 1995; the usual horizontal shift grid in Canada, Australia, France, Germany, Spain and others. Read by nearly all survey and GIS software.
**2. Status.** Public: *NTv2 Developer's Guide*, 17 October 1995, printed as Appendix B of Ontario's standard GO-ITS 45.2. The Ontario address is dead; read in an [archive copy](https://web.archive.org/web/20140127204822/http://www.mgs.gov.on.ca/stdprodconsume/groups/content/@mgs/@iandit/documents/resourcelist/stel02_047447.pdf) (566 374 bytes; not from the issuer's own server). It speaks of "licensed" developers of the Canadian software; the format is read freely by open projects.

**3. Container.** A chain of **16-byte records**. A header record: 8 characters of keyword (blank-padded), 8 bytes of value (8 characters, padded with blanks: strip blanks and zero bytes; f64; or i32 and 4 unused bytes). Byte order is not declared: the i32 at offset 8 must be 11; if not, swap. Both orders are in circulation. Angles are in the unit of `GS_TYPE`, in practice seconds of arc: every file met says `SECONDS`; refuse any other word, the factors below are for seconds.
**Longitudes are positive WEST**, in the header and in the shifts.

**4. Records.** Overview header, 11 records = 176 bytes (**meta**):

| Offset | Keyword | Type | Meaning | **Real**: `ntf_r93.gsb` |
|---|---|---|---|---|
| 0 | `NUM_OREC` | i32 | records in this header | 11 |
| 16 | `NUM_SREC` | i32 | records in each sub-grid header | 11 |
| 32 | `NUM_FILE` | i32 | number of sub-grids | 1 |
| 48 | `GS_TYPE` | text | unit of angles and shifts | `SECONDS` |
| 64 | `VERSION` | text | version of the model, free | `IGN07_01` |
| 80, 96 | `SYSTEM_F`, `SYSTEM_T` | text | source, target system; can be blank | `NTF`, `RGF93` |
| 112, 128 | `MAJOR_F`, `MINOR_F` | f64 | source ellipsoid semi-axes, m | 6378249.2, 6356515.0 |
| 144, 160 | `MAJOR_T`, `MINOR_T` | f64 | target ellipsoid semi-axes, m | 6378137.0, 6356752.314140 |

Sub-grid header, 11 records = 176 bytes:

| Offset in it | Keyword | Type | Meaning | **Real** |
|---|---|---|---|---|
| 0 | `SUB_NAME` | text | name | `FRANCE` |
| 16 | `PARENT` | text | `NONE`, or the `SUB_NAME` of the enclosing grid | `NONE` |
| 32, 48 | `CREATED`, `UPDATED` | text | dates, no fixed form | `31/10/07`, blank |
| 64, 80 | `S_LAT`, `N_LAT` | f64 | south, north limits | 147600″ = 41°, 187200″ = 52° N |
| 96, 112 | `E_LONG`, `W_LONG` | f64 | east, west limits, **west positive, so W_LONG > E_LONG** | −36000″ = 10° **east**, 19800″ = 5.5° west |
| 128, 144 | `LAT_INC`, `LONG_INC` | f64 | steps, positive | 360″, 360″ |
| 160 | `GS_COUNT` | i32 | number of nodes | 17316 |

Then `GS_COUNT` nodes of 16 bytes (**coordinate**): f32 latitude shift, longitude shift (positive west), latitude accuracy, longitude accuracy. **Real**, first node (41° N, 10° E): 0.378842″, 1.280714″, 0.0648, 0.0856.
After the last sub-grid: keyword `END` and 8 bytes (zero in all files seen).

Columns m = round((W_LONG − E_LONG)/LONG_INC) + 1 = 156; rows n = round((N_LAT − S_LAT)/LAT_INC) + 1 = 111; m·n must equal `GS_COUNT`.
**Node order:** from the **south-east** corner **west** along the row, rows from south to north. Node k: row = k div m, col = k mod m, φ = S_LAT + row·LAT_INC, λ(west +) = E_LONG + col·LONG_INC.

**Use** (guide, sections 3 to 5): bilinear, for shifts and accuracies alike. With p = 3600 φ and q = −3600 λ (λ east positive, degrees): x = (q − E_LONG)/LONG_INC, y = (p − S_LAT)/LAT_INC; col = floor(x), row = floor(y), but at most m − 2 and n − 2; u = x − col, v = y − row; k = row·m + col.
value = (1−u)(1−v)·node[k] + u(1−v)·node[k+1] + (1−u)v·node[k+m] + uv·node[k+m+1] (k+1 is the node to the west, k+m the one to the north). The cap at m − 2 and n − 2 makes the formula hold on the outer edge too.
φ′ = φ + dφ/3600; λ′(east +) = λ − dλ/3600. In reverse, iterate (guide): start with the target point itself, take the shift there, set point = target − shift, take the shift at the new point, and so on. The guide gives no limit; ours: stop below 1e-10 degree, give up after 10 rounds, choose the sub-grid anew in each round.
Choice of sub-grid: start with the grids whose parent is `NONE`; go down to a child as long as one contains the point. A point on the **south or east** limit is inside, one on the **north or west** limit is outside, so the neighbour or the parent applies; only if no other grid has it, the grid itself is used, with the edge nodes (if that holds for several, take the deepest; the guide does not say so, it is our rule). Sub-grids may stand in any order: link by `PARENT`. Two grids with the same parent do not overlap by the rule above; if two contain the point all the same, the file is faulty: warn, take the first. A point outside every top-level grid gets **no result**, never a zero shift.

`.gsa`, the text form, is Esri's own proposal, not Canada's ([README](https://github.com/Esri/ntv2-file-routines)): the same 11 + 11 lines `KEYWORD value`, then per line two numbers (latitude shift, longitude shift positive west) or four (the same and their accuracies), the 11 lines and nodes repeated for each sub-grid, and a last line `END`; tokens parted by blanks, `#` starts a comment, a value with blanks stands in quotes.
**Real** (from that page): `S_LAT 150585.0` ... `GS_COUNT 1365`, `1.28485203 18.76392555 0.0 0.0`.

**5. Ambiguous.** Datum names are 8 free characters: no code. An accuracy of 0 or −1 is "not given" for that node (0 in all of BETA2007); if one of the four nodes of a cell has none, give no accuracy for the point (our rule). The unit of the accuracies is **open**: Esri states metres, the guide names none and does not say which statistic: show them as information, do not use them as a sigma. There is no no-data value.
**7. Readers.** PROJ, GDAL (MIT, active); Esri ntv2-file-routines (C, Apache 2.0, quiet).
**8. Tested**, every sub-grid read to its last node, `END` found in each. From the [PROJ tests](https://github.com/OSGeo/PROJ/tree/master/data/tests): `ntf_r93.gsb` (277 424 bytes, `08734dadf9158cee`); `BETA2007.gsb`, Germany (83 696, `6588e7b5fcca7dfa`; 52° N 10° E gives −4.93586″, +4.36902″ west: 51.99862893, 9.99878638); `ntv2_0_downsampled.gsb`, a thinned Canadian file with **7 sub-grids in two levels** (245 824, `adf5357f48a3cc83`; blank system names). From [GDAL](https://github.com/OSGeo/gdal/tree/master/autotest/gdrivers/data/ntv2): `test_ntv2_be.gsb` (432, `576b2510cb488067`) and `test_ntv2_le.gsb` (432, `77e992d5c44c35b1`), the same content in both byte orders.
**9. Sources.** Linked above, read 2026-12-24.

**Relatives.** *NTv1* (Appendix A of the guide; `.dat`): big-endian in the file seen; 12 header records of 16 bytes: `HEADER` (i32 12 at offset 8), `S LAT`, `N LAT`, `E LONG`, `W LONG` (limits), `N GRID`, `W GRID` (steps to the north and to the west) (f64 at offset 8 of the record, **degrees**, west positive), `TYPE` (text: unit of the shifts, real: `SECONDS`; refuse another word), `FROM`, `TO` (text: source and target system), then two records of two f64 without keyword: source ellipsoid semi-major and semi-minor axis, then the target's (real: 6378206.4, 6356583.8; 6378137.0, 6356752.314). Nodes: two f64, latitude and longitude shift, seconds, the latter positive west; same node order, columns and rows computed as above. Tested on the first 64 KB of `ntv1_can.dat` (PROJ).
Both relatives are used like NTv2: bilinear, shifts added to latitude and subtracted from the east-positive longitude.
*CTable2* (PROJ; little-endian): 160-byte header: `CTABLE V2.0` in 16 characters, name in 80, at 96 f64 longitude of the west edge (**east positive**, so negative in America), south latitude, longitude step, latitude step in **radians**, at 128 i32 columns, rows, then 24 bytes that PROJ does not read; nodes from the south-west corner **east** along the row, rows from south to north, each of two f32, **longitude shift first**, radians, positive west. Tested on `conus` (264 424 bytes, `504d184f9a9f6e6c`): 273 × 121 nodes from 131° W, 20° N, step 0.25°.

## BYN (Natural Resources Canada)

**Verdict:** specified here, tested on a reduced file

**1. Name.** Geoid models CGG2013, CGG2010, height transformations HT2 and velocity grids of the Canadian Geodetic Survey; `.err` holds the errors in the same layout. Read by GPS-H, GDAL and many survey products.
**2. Status.** Public description, version of 26 June 2023 ([PDF](https://webapp.csrs-scrs.nrcan-rncan.gc.ca/geod/tools-outils/sample_doc_files/NRCan_Geoid_GridFormat_EN_2023.pdf); its server did not answer this check, unit M1 read it on the same day: [math 01](../math/01-geodesy.md), E.5). An older version stands in GDAL's [byndataset.h](https://raw.githubusercontent.com/OSGeo/gdal/master/frmts/raw/byndataset.h) and agrees except where noted.

**3-4. Layout.** Header of 80 bytes, little-endian:

| Offset | Type | Field | **Real**: `cgg2013ai08_reduced.byn` |
|---|---|---|---|
| 0, 4, 8, 12 | i32 | south, north, west, east limits, arc-seconds (east +) | 42000, 318000, −606000, −42000 |
| 16, 18 | i16 | north-south step, east-west step, arc-seconds | 12000, 12000 |
| 20 | i16 | 0 regional, 1 global | 0 |
| 22 | i16 | type: 0 undefined, 1 geoid or height conversion, 2 and 3 deflections N-S and E-W, 4 gravity, 5 elevation | 0 |
| 24 | f64 | factor | 1000.0 |
| 32 | i16 | bytes per value, 2 or 4 | 4 |
| 34 | i16 | vertical datum: 0 unspecified, 1 CGVD28, 2 CGVD2013, 3 NAVD 88; new in 2023: 4 NAPGD2022 | 2 |
| 36, 38 | i16 | 2023: frame in which the geoid does not move, and its realization; before: spare, 0 | 1, 0 |
| 40 | i16 | 0 data, 1 error, 2 velocity, 3 velocity error | 0 |
| 42 | i16 | sub-type; for type 1: 0 geoid height, 1 height anomaly, 2 hybrid; 2023 also 3 and 4, datum conversion | 0 |
| 44 | i16 | 0 ITRF/WGS 84, 1 NAD83(CSRS); 2023 also 2 NATRF2022 | 0 |
| 46 | i16 | ellipsoid: 0 GRS80, 1 WGS84, 2 ALT1, 3 GRS67, 4 ELLIP1, 5 ALT2, 6 ELLIP2, 7 Clarke 1866 | 0 |
| 48 | i16 | byte order of the data: 0 big, 1 little | 0 |
| 50 | i16 | 1 = limits and steps are stored divided by 1000: **multiply them by 1000 when reading**. 0 = take them as they are | 0 |
| 52, 60 | f64 | W0 (m²/s²), GM (m³/s²) | 0, 0 |
| 68 | i16 | 0 tide free, 1 mean tide, 2 zero tide | 0 |
| 70 | i16 | realization of the frame, e.g. 2005 | 0 |
| 72 | f32 | epoch, decimal year | 0 |
| 76, 78 | i16 | 0 point values, 1 mean values; spare, zero | 0, 0 |

Data: rows from **north** to south, west to east; value = integer / factor. Rows = (N − S)/step + 1 = 24, columns = (E − W)/step + 1 = 48; size 80 + 24·48·4 = 4688. No value: 32767 (i16) or 9999 × factor (i32).
**Real:** the first four data bytes are `00 00 2D BA`; the flag at 48 says big-endian: 11706, that is 11.706 m (was `00 00 2C BA`, 11450 and 11.450 m, corrected from the BYN finding of geodesy, part 3) at 88° 20′ N, 168° 20′ W.
On the flag at 50: GDAL's code multiplies by 1000, and the sizes it checks fit that; [math 01](../math/01-geodesy.md), E.5, says the same. No file with the flag set was read.
**5. Ambiguous.** Rounding by the factor; otherwise the best self-description of the binary geoid formats. The reduced sample shows that header codes may be left at 0.
**7. Readers.** GDAL BYN (MIT, active).
**8. Tested.** [`cgg2013ai08_reduced.byn`](https://github.com/OSGeo/gdal/tree/master/autotest/gdrivers/data/byn) (4 688 bytes, `af28c9c433dd1fb6`), a CGG2013 grid thinned by GDAL's developers. A complete file from NRCan was not to be had: the server did not answer.
**9. Sources.** Linked above, read 2026-12-24.

## ISG format (International Service for the Geoid)

**Verdict:** specified here (2.0 and 1.x), tested on headers of real models

**1. Name.** Text format of the [ISG](https://www.isgeoid.polimi.it/Geoid/format_specs.html) archive in Milan, versions 1.0 (2016), 1.01 (2018), 2.0 (2020).
**2. Status.** Public: [version 2.0](https://www.isgeoid.polimi.it/Geoid/ISG_format_v20_20200625.pdf), 25 June 2020. Each data file begins with its own licence text.

**3-4. Layout.** Optional free comment; a line that begins with `begin_of_head`; header; a line that begins with `end_of_head`; data split on blanks. Header lines are `keyword : text` or `keyword = number`; `---` means not applicable or unknown. Order of keywords is recommended, not fixed.

| Keywords of 2.0 in order | Values |
|---|---|
| `model name`, `model year`, `model type` | text; type `gravimetric`, `geometric`, `hybrid` |
| `data type`, `data units`, `data format`, `data ordering` | `geoid`/`quasi-geoid`; `meters`/`feet`; `grid`/`sparse`; `N-to-S, W-to-E`, or `lat, lon, N`, `east, north, N` (`zeta` for height anomaly) |
| `ref ellipsoid`, `ref frame`, `height datum`, `tide system` | `GRS80`; `ITRF2014`; name; `tide-free`, `mean-tide`, `zero-tide` |
| `coord type`, `coord units`, `map projection`, `EPSG code` | `geodetic`/`projected`; `dms`/`deg`/`meters`/`feet`; text; code of the frame |
| `lat min`, `lat max`, `lon min`, `lon max`, `delta lat`, `delta lon` | `39°50'00"` or decimal; for projected data `north min`, `north max`, `east min`, `east max`, `delta north`, `delta east`; for sparse data the extent, deltas `---` |
| `nrows`, `ncols`, `nodata` | integers (sparse: number of points, 3); e.g. `-9999.0000` |
| `creation date`, `ISG format` | `dd/mm/yyyy`; `2.0` |

Sparse data: one point per line, latitude, longitude, value (or east, north, value). Longitudes run −180..180, or 0..360 where the area crosses 180°.
Versions 1.x have fewer keywords (`model name`, `model type`, `units`, `reference`, limits, deltas, `nrows`, `ncols`, `nodata`, `ISG format`), always rows from the north, decimal degrees.

**5. Trap.** 2.0 says the limits are **nodes**: rows = (max − min)/delta + 1. Files of 1.x give the **edges of cells**: rows = (max − min)/delta, and the first value lies half a step inside. The 2.0 document's own example 1 (4 rows over 1° 20′ at 20′) still follows the edge rule, its example 2 the node rule. **Decide by arithmetic for each file.** Rounded deltas are common (`0.0167` for 1′): derive the step from range and count. The degree sign comes as Latin-1 or UTF-8.
**7. Readers.** GDAL, inside the [AAIGrid driver](https://raw.githubusercontent.com/OSGeo/gdal/master/frmts/aaigrid/aaigriddataset.cpp) (MIT, active).
**8. Tested**, [GDAL test files](https://github.com/OSGeo/gdal/tree/master/autotest/gdrivers/data/isg). **Real** header of Japan's GSIGEO2024 (`header_dms.isg`, 805 bytes, `dfaf66395caddb30`, header only): `lat min = 15°00'00"`, `lat max = 50°00'00"`, `delta lat = 0°01'00"`, `nrows = 2101`; 35·60 + 1 = 2101: node rule. **Real** header of Argentina's GEOIDEAR16 (`approx_georeferencing_warning.isg`, 480 bytes, `f9f7740bf3f65d71`, version 1.0): −57.0091 to −20.0083 with `delta lat = 0.0167`, `nrows = 2220`; 37.0008·60 = 2220: edge rule, and the printed delta is rounded. `test.isg` (872, `988b2eb233168d16`, the example of version 1.0): 1.0/0.25 = 4 rows: edge rule. No complete model was read: they are larger and have a licence each.
**9. Sources.** Linked above, read 2026-12-24.

## GTG: PROJ geodetic TIFF grids (`.tif`)

**Verdict:** specified here (what lies on top of GeoTIFF), tested

**1. Name.** The form in which all grids of PROJ-data are shipped, also by range requests from cdn.proj.org. **2. Status.** Public: [specification](https://proj.org/en/stable/specifications/geodetictiffgrids.html), version 0.3; each grid has its own licence.
**3. Container.** GeoTIFF (tags and keys: [family 4](04-point-clouds-and-imagery.md) and [family 3](03-exchange-and-cad.md)): one image (IFD) per sub-grid, one sample per component, f32 or scaled integers; byte order from the TIFF header. GeoKeys give the source (interpolation) CRS; pixel-is-point is advised. Tag 42113 `GDAL_NODATA` holds the no-value, tag 42112 `GDAL_METADATA` holds XML.

**4. Metadata items** (**meta**; samples **coordinate**):

| Item | Meaning |
|---|---|
| `TYPE` | `HORIZONTAL_OFFSET`, `GEOGRAPHIC_3D_OFFSET`, `ELLIPSOIDAL_HEIGHT_OFFSET`, `VERTICAL_OFFSET_GEOGRAPHIC_TO_VERTICAL` (geoid), `VERTICAL_OFFSET_VERTICAL_TO_VERTICAL`, `GEOCENTRIC_TRANSLATION`, `VELOCITY`, `DEFORMATION_MODEL` |
| `DESCRIPTION` per sample | `latitude_offset`, `longitude_offset`, `geoid_undulation`, `vertical_offset`, accuracies, ... |
| `UNITTYPE` per sample | default arc-second for angles, metre for lengths |
| `positive_value` on the longitude sample | `east` (default) or `west` |
| `OFFSET`, `SCALE` per sample | value = raw·scale + offset |
| `target_crs_epsg_code` or `target_crs_wkt`; `source_crs_epsg_code` or `_wkt` | target CRS; source CRS if it is not the interpolation CRS |
| `grid_name`, `parent_grid_name` | nesting; each sub-grid is a further IFD, coarse before fine |
| `interpolation_method`, `area_of_use`, `constant_offset` | optional |

**Real**, NAD 83(1986) to HARN around San Francisco, 5 × 5 nodes, two samples: tag 33550 = 0.05, 0.05; tag 33922 = pixel (0, 0) at −122.55, 37.90; key 1025 = 2 (point): the first node is exactly there, rows go south. Key 2048 = 4269. XML: `<Item name="target_crs_epsg_code">4152</Item>`, `<Item name="interpolation_method">biquadratic</Item>`, `<Item name="positive_value" sample="1">east</Item>`, `<Item name="DESCRIPTION" sample="0" role="description">latitude_offset</Item>`. No `UNITTYPE`: arc-seconds. First node +0.005258″, −0.005713″.

A geoid sample is **added to H to get h**. **5. Ambiguous.** Very little; accuracy only if the producer gave it.
**7. Readers.** PROJ, GDAL (MIT, active).
**8. Tested**, from the [PROJ tests](https://github.com/OSGeo/PROJ/tree/master/data/tests): `us_noaa_nadcon5_nad83_1986_nad83_harn_conus_extract_sanfrancisco.tif` (1 285 bytes, `76be03b6f9b5b600`, above); `test_hgrid_positive_west.tif` (764, `25584e7a2e31e241`): `positive_value` = `west`; `test_vgrid_uint16_with_scale_offset.tif` (556, `d90a40dfcfeef957`): u16, scale 0.5, offset −5, raw 12 = 1.0.
**9. Sources.** Linked above, read 2026-12-24. **Advice:** GTG is the best single internal form for all grids of this chapter.

# Coordinate system definitions

For this whole chapter: contents are **meta**, plus derived coordinates where a file lists control points. They map to the neutral model as project metadata (coordinate reference system). None carry observations, except calibration files that list point pairs.

## WKT 2:2019

**Verdict:** specified here, tested (enough for a parser; numeric constraints per method are in the standard)

### 1 to 2. Name and status
"Well-known text representation of coordinate reference systems", [OGC 18-010r7](https://docs.ogc.org/is/18-010r7/18-010r7.html), the same text as ISO 19162:2019; free to read, OGC document terms. Earlier: WKT 2:2015 (OGC 12-063r5), WKT 1 (next entry). Written by PROJ, GDAL, LAS 1.4, GeoPackage, many GIS.

### 3. Lexical rules
- Text in any encoding of the carrier. An object is `KEYWORD[ item , item , ... ]`. Brackets `[ ]` or `( )`; an opening and its closing one must be of the same kind.
- Items: number (`12`, `-0.5`, `1.5E-7`), quoted text `"..."` with `""` for a quote mark, date-time (unquoted, `2014-07-01T12:00Z`), enumeration (unquoted), or a nested object.
- Keywords and enumerations ignore case; an underscore is part of the word. White space outside quotes has no meaning.
- **Skip an unknown keyword together with its brackets**; do not fail. A generic tree parser first, then interpretation, is the right design.
- **Units** are explicit (`LENGTHUNIT["metre",1]`: factor to metre, radian, second, unity). If missing: metre, degree, unity. One contradiction in the text: for projection parameters clause 9.3.4 says missing length units mean metres, Annex B.6.3 says the axis unit of the projected CRS. Warn when a file relies on it.
- **Coordinate order** is that of the `AXIS` objects (with `ORDER[n]`): geographic CRSs of EPSG are latitude, longitude.

### 4. Grammar
Notation: `?` optional, `*` any number, `+` one or more, `|` choice. Commas between items are left out. `SEIR` = `USAGE* ID* REMARK?`. Alternative keywords are in brackets; read all.

**Coordinate reference systems**

| Object | Content |
|---|---|
| `GEOGCRS` (GEOGRAPHICCRS), `GEODCRS` (GEODETICCRS) | name DYNAMIC? (DATUM \| ENSEMBLE) PRIMEM? CS AXIS+ unit? SEIR. GEOGCRS for an ellipsoidal CS, GEODCRS for a Cartesian (geocentric) or spherical one |
| `PROJCRS` (PROJECTEDCRS) | name (BASEGEOGCRS \| BASEGEODCRS) CONVERSION CS AXIS+ unit? SEIR |
| `BASEGEOGCRS`, `BASEGEODCRS` | name DYNAMIC? (DATUM \| ENSEMBLE) PRIMEM? ANGLEUNIT? ID* |
| `VERTCRS` (VERTICALCRS) | name DYNAMIC? (VDATUM \| ENSEMBLE) CS AXIS unit? GEOIDMODEL? SEIR |
| `ENGCRS` (ENGINEERINGCRS) | name EDATUM CS AXIS+ unit? SEIR: **the right type for a local site grid** |
| `PARAMETRICCRS`, `TIMECRS` | name PDATUM or TDATUM, CS AXIS unit? SEIR |
| `DERIVEDPROJCRS` | name BASEPROJCRS DERIVINGCONVERSION CS AXIS+ unit? SEIR: **a site calibration on top of a projection fits here** |
| derived geographic, vertical, engineering, ... | as the plain type, with a base object (BASEGEOGCRS, BASEVERTCRS, BASEENGCRS, BASEPARAMCRS, BASETIMECRS) and `DERIVINGCONVERSION` |
| `COMPOUNDCRS` | name CRS CRS+ SEIR: horizontal, then vertical (or time) |
| `BOUNDCRS` | SOURCECRS[crs] TARGETCRS[crs] ABRIDGEDTRANSFORMATION SEIR (the heir of TOWGS84) |
| `COORDINATEMETADATA` | crs EPOCH[year]?: EPOCH is required for a dynamic CRS |

**Components**

| Object | Content |
|---|---|
| `DATUM` (GEODETICDATUM, TRF) | name ELLIPSOID ANCHOR? ID*. **PRIMEM follows as a sibling, not inside** |
| `ENSEMBLE` | name MEMBER[name ID*]+ ELLIPSOID? `ENSEMBLEACCURACY[m]` ID* |
| `VDATUM` (VRF, VERTICALDATUM), `EDATUM` (ENGINEERINGDATUM), `PDATUM`, `TDATUM` | name ANCHOR? ID* (TDATUM: name CALENDAR? TIMEORIGIN? ID*) |
| `ELLIPSOID` (SPHEROID) | name semi-major inverse-flattening LENGTHUNIT? ID*. **0 means sphere**. Other planets: `TRIAXIAL` with name, semi-major, semi-median, semi-minor axis, LENGTHUNIT? ID* |
| `PRIMEM` (PRIMEMERIDIAN) | name longitude ANGLEUNIT? ID* |
| `DYNAMIC` | `FRAMEEPOCH[year]` `MODEL[name ID*]?` (VELOCITYGRID) |
| `CONVERSION` | name METHOD (PARAMETER \| PARAMETERFILE)* ID* |
| `METHOD` (PROJECTION) | name ID* |
| `PARAMETER` | name value unit ID* |
| `PARAMETERFILE` | name filename ID* |
| `CS` | type, dimension, ID*. Types: `ellipsoidal` 2, 3; `Cartesian` 2, 3; `spherical` 3 (2); `vertical` 1; `affine` 2, 3; `cylindrical` 3; `polar` 2; `linear` 1; `ordinal` 1-3; `parametric` 1; `temporalDateTime`, `temporalCount`, `temporalMeasure` 1. The axes follow **after** CS as siblings |
| `AXIS` | "name (abbreviation)" direction, `ORDER[n]`? unit? ID*. Directions: `north`, `east`, `south`, `west` and the 12 points between, `up`, `down`, `geocentricX/Y/Z`, `clockwise`/`counterClockwise` with `BEARING[n]`, `forward`, `aft`, `port`, `starboard`, `columnPositive` ..., `displayRight` ..., `future`, `past`, `towards`, `awayFrom`, `unspecified`. `north`/`south` may have `MERIDIAN[long ANGLEUNIT]` (polar projections) |
| units | `LENGTHUNIT`, `ANGLEUNIT`, `SCALEUNIT`, `PARAMETRICUNIT`, `TIMEUNIT` (TEMPORALQUANTITY), old `UNIT`: name factor ID* |
| `USAGE` | `SCOPE["..."]` then `AREA["..."]`, `BBOX[south,west,north,east]`, `VERTICALEXTENT[min,max,unit]`, `TIMEEXTENT[start,end]`, at least one |
| `ID` | authority code version? `CITATION["..."]`? `URI["..."]`? |
| `GEOIDMODEL` | name ID? |
| `REMARK` | text |

**Operations**

| Object | Content |
|---|---|
| `COORDINATEOPERATION` | name VERSION? SOURCECRS TARGETCRS METHOD (PARAMETER \| PARAMETERFILE)* INTERPOLATIONCRS? `OPERATIONACCURACY[m]`? SEIR |
| `POINTMOTIONOPERATION` | name VERSION? SOURCECRS METHOD (PARAMETER \| PARAMETERFILE)* OPERATIONACCURACY? SEIR |
| `CONCATENATEDOPERATION` | name VERSION? SOURCECRS TARGETCRS (STEP[operation or conversion])+ OPERATIONACCURACY? SEIR |
| `ABRIDGEDTRANSFORMATION` | name VERSION? METHOD (PARAMETER \| PARAMETERFILE)* SEIR |

**Codes that U.S. surveying needs** (EPSG, from Annex F): methods 9807 Transverse Mercator, 9802 Lambert Conic Conformal (2SP), 9801 (1SP), 9812/9815 Hotine Oblique Mercator A/B, 9818 American Polyconic; NTv2 9615, NADCON 9613, NADCON 5 1075.
Parameters 8801 latitude and 8802 longitude of natural origin, 8805 scale factor, 8806 false easting, 8807 false northing; 8821, 8822 false origin; 8823, 8824 standard parallels; 8826, 8827 easting and northing at false origin. Match by code first, by name second (names vary; ignore case, blanks, underscores).

**Excerpt** (clause 9.5, example 2 of the standard, shortened):

```text
PROJCRS["NAD27 / Texas South Central",
  BASEGEOGCRS["NAD27",DATUM["North American Datum 1927",
    ELLIPSOID["Clarke 1866",20925832.164,294.97869821,LENGTHUNIT["US survey foot",0.304800609601219]]]],
  CONVERSION["Texas South Central SPCS27",METHOD["Lambert Conic Conformal (2SP)",ID["EPSG",9802]],
    PARAMETER["Latitude of false origin",27.83333333333333,ANGLEUNIT["degree",0.0174532925199433],ID["EPSG",8821]],
    PARAMETER["Easting at false origin",2000000.0,LENGTHUNIT["US survey foot",0.304800609601219],ID["EPSG",8826]]],
  CS[Cartesian,2],AXIS["(X)",east],AXIS["(Y)",north],LENGTHUNIT["US survey foot",0.304800609601219]]
```

Read with the tables: the ellipsoid axis is in **feet** here (20925832.164 × 0.3048006096 = 6378206.4 m), PRIMEM is missing (Greenwich), no ORDER (order as written: X, then Y).

### 5 to 9
**Lost:** realization and epoch only if the writer uses the right datum name, FRAMEEPOCH and EPOCH; grid files are named, not contained; combined scale factors of a project have no standard object except a derived CRS. **Mapping:** metadata. **Open readers:** PROJ (MIT, active; also GDAL, pyproj).
**Sources:** the standard, read 2026-12-24.
**Tested.** All keywords and the order of items above were compared with the grammar of 18-010r7. A small tree parser (names, brackets, quotes, commas, as in section 3) read 52 example strings of the standard; the others hold remarks or left-out parts and are not strict WKT.
**Real**, EPSG 2264 from the [registry](https://apps.epsg.org/api/v1/CoordRefSystem/2264/export/?format=wkt) (1 272 bytes, SHA-256 `0fab71f73f381a40`; terms: entry "EPSG codes") and from [spatialreference.org](https://spatialreference.org/ref/epsg/2264/) (1 753 bytes, `71e5085266eb77be`, written by PROJ): `PROJCRS["NAD83 / North Carolina (ftUS)", BASEGEOGCRS["NAD83", DATUM["North American Datum 1983", ELLIPSOID["GRS 1980",6378137,298.257222101,LENGTHUNIT["metre",1]]], PRIMEM["Greenwich",0,...], ID["EPSG",4269]], CONVERSION[..., METHOD["Lambert Conic Conformal (2SP)",ID["EPSG",9802]], PARAMETER["Latitude of false origin",33.75,...,ID["EPSG",8821]], ...`: ellipsoid in metres, false easting 2 000 000 US survey feet.

## WKT 1 and its dialects, Esri `.prj`

**Verdict:** specified here, tested

**1-2.** From OGC 99-049 and 01-009; never fully unambiguous, so dialects exist. Described from Annex C of 18-010r7 and GDAL's [list of WKT problems](https://gdal.org/en/stable/tutorials/wktproblems.html). Found in `.prj` files next to shapefiles, LAS files, GeoTIFF citations, survey software exports. **3.** Same brackets, quotes and numbers as WKT 2. A `.prj` is one line of text.

**4. Structure**

| Object | Content |
|---|---|
| `GEOGCS` | name DATUM PRIMEM UNIT(angle) (AXIS AXIS)? AUTHORITY? |
| `PROJCS` | name GEOGCS PROJECTION[name] PARAMETER[name,value]* UNIT(length) (AXIS AXIS)? AUTHORITY? (flat: projection and parameters are siblings) |
| `GEOCCS` | name DATUM PRIMEM UNIT (AXIS ×3)? AUTHORITY? |
| `VERT_CS` | name VERT_DATUM[name,type] UNIT AXIS? AUTHORITY? (Esri writes `VERTCS` with VDATUM or DATUM and PARAMETERs **[unverified]**) |
| `LOCAL_CS` | name LOCAL_DATUM[name,type] UNIT AXIS* AUTHORITY? |
| `COMPD_CS` | name CS CS AUTHORITY? |
| `FITTED_CS` | name PARAM_MT[...] CS |
| `DATUM` | name SPHEROID[name,a,1/f] TOWGS84[dx,dy,dz,rx,ry,rz,ppm]? AUTHORITY? |
| `AUTHORITY` | "EPSG","2264" (text, not number) |

**Differences that break imports**

| Point | OGC form / GDAL | Esri | WKT 2 |
|---|---|---|---|
| detect by | `GEOGCS`, `PROJCS`, `AUTHORITY` | names with `GCS_`, `D_`; no AUTHORITY, AXIS or TOWGS84 | keywords ending in `CRS`, `ID` |
| datum name | `North_American_Datum_1983` | `D_North_American_1983` | with blanks |
| Lambert | `Lambert_Conformal_Conic_2SP`, `_1SP` | `Lambert_Conformal_Conic` for both: decide by the parameters | method name and code |
| Albers and others | `latitude_of_center`... | `Central_Meridian`, `Latitude_Of_Origin`, `Standard_Parallel_1` | |
| length parameters | in the unit of PROJCS | same | own unit |
| angular parameters | in the unit of GEOGCS | same | own unit |
| PRIMEM | unit of GEOGCS (specification) | always degrees (GDAL too) | own unit |
| TOWGS84 rotations | position vector (GDAL, method 9606); not fixed by the specification | none | BOUNDCRS |
| axis order when AXIS is missing | east, north; in files longitude, latitude is usual even where EPSG says latitude first | east, north | AXIS required |
| foot | `Foot_US` 0.3048006096012192, `foot` 0.3048 | same; `Foot_US` | factor |

**Real**, Esri style, the whole of [`Stacks.prj`](https://github.com/OSGeo/gdal/tree/master/autotest/ogr/data/shp) (579 bytes, SHA-256 `49fb88a4dae7583f`; GDAL test file, MIT):

```text
PROJCS["NAD_1983_StatePlane_Texas_South_Central_FIPS_4204_Feet",GEOGCS["GCS_North_American_1983",DATUM["D_North_American_1983",SPHEROID["GRS_1980",6378137.0,298.257222101]],PRIMEM["Greenwich",0.0],UNIT["Degree",0.017453292519943295]],PROJECTION["Lambert_Conformal_Conic"],PARAMETER["False_Easting",1968500.0],PARAMETER["False_Northing",13123333.33333333],PARAMETER["Central_Meridian",-99.0],PARAMETER["Standard_Parallel_1",28.38333333333333],PARAMETER["Standard_Parallel_2",30.28333333333334],PARAMETER["Latitude_Of_Origin",27.83333333333333],UNIT["Foot_US",0.30480060960121924]]
```

Reading it: two parallels, so the two-parallel Lambert (method 9802); false easting 1 968 500 US survey feet = 600 000 m; angles in degrees. The same zone type written by PROJ for EPSG 2264 (549 bytes, `80f40435dccbbe4c`) ends in `UNIT["US survey foot",0.304800609601219]`: **match units by the factor, not by the name.**

An older kind of `.prj` (Arc/Info 7) is a list of lines `Projection STATEPLANE`, `Zunits NO`, `Units FEET`, `Parameters`, ... GDAL's `importFromESRI` reads geographic, UTM, state plane, Albers, Lambert, polar, Mercator and some more of them.
**5.** `D_North_American_1983` does not say the realization (1986, HARN, 2011 differ by up to a metre); no epoch; vertical datum usually missing. **7.** PROJ, GDAL (MIT). **8.** The [EPSG registry](https://epsg.org/) exports; Esri's lists of WKIDs on GitHub (named on the [ArcGIS page](https://developers.arcgis.com/documentation/spatial-references/)). **9.** Read 2026-12-24.

## PROJ strings and PROJJSON

**Verdict:** specified here (PROJJSON at object level; PROJ strings: general parameters)

**1-2.** [PROJJSON](https://proj.org/en/stable/specifications/projjson.html), schema v0.7 (PROJ 9.2.1 and later), the JSON form of WKT 2:2019, convertible without loss. PROJ strings: [parameters](https://proj.org/en/stable/usage/projections.html); MIT; PROJ 9.9.1 is current. PROJ strings are fit for operations (pipelines), not for the identity of a CRS.

**3-4. PROJ string:** `+key=value` tokens parted by blanks.

| Key | Meaning |
|---|---|
| `+proj` | projection: `lcc`, `tmerc`, `utm`, `omerc`, `longlat`, `geocent`, ... |
| `+lat_0 +lon_0 +lat_1 +lat_2` | origin, central meridian, parallels: degrees, **east positive** |
| `+k_0` (`+k` old) | scale |
| `+x_0 +y_0` | false easting, northing: **always metres**, whatever `+units` says |
| `+ellps`, `+a +b +rf`, `+datum`, `+towgs84`, `+nadgrids`, `+geoidgrids` | figure and shifts |
| `+units` (`m`, `us-ft`, `ft`), `+to_meter` | horizontal unit of output |
| `+vunits`, `+vto_meter` | vertical unit |
| `+axis`, `+pm`, `+lon_wrap`, `+over`, `+zone`, `+south`, `+type=crs`, `+no_defs` | others |
| `+proj=pipeline +step ... +inv` | [chain of operations](https://proj.org/en/stable/operations/pipeline.html); angles are radians between steps |

Constructed example: `+proj=lcc +lat_0=33.75 +lon_0=-79 +lat_1=36.1666666666667 +lat_2=34.3333333333333 +x_0=609601.219202438 +y_0=0 +ellps=GRS80 +units=us-ft +type=crs` (North Carolina, EPSG 2264; the values agree with the registry: 2 000 000 US survey feet = 609601.219202 m).

**PROJJSON objects** (required members; from the [schema](https://proj.org/en/stable/schemas/v0.7/projjson.schema.json)):

| `type` | Required | Often also |
|---|---|---|
| `GeographicCRS`, `GeodeticCRS` | `name`, one of `datum`, `datum_ensemble` | `coordinate_system`, `deformation_models` |
| `ProjectedCRS`, `Derived...CRS` | `name`, `base_crs`, `conversion`, `coordinate_system` | |
| `VerticalCRS` | `name`, `datum` or `datum_ensemble` | `coordinate_system`, `geoid_model` / `geoid_models` |
| `EngineeringCRS`, `ParametricCRS`, `TemporalCRS` | `name`, `datum` | `coordinate_system` |
| `CompoundCRS` | `name`, `components[]` | |
| `BoundCRS` | `source_crs`, `target_crs`, `transformation` | |
| `GeodeticReferenceFrame` | `name`, `ellipsoid` | `anchor`, `anchor_epoch`, `prime_meridian` |
| `DynamicGeodeticReferenceFrame`, `DynamicVerticalReferenceFrame` | plus `frame_reference_epoch` | |
| `DatumEnsemble` | `name`, `members[]`, `accuracy` | `ellipsoid` |
| `Conversion` | `name`, `method` | `parameters[]` of `name`, `value`, `unit` |
| `Transformation` | `name`, `source_crs`, `target_crs`, `method`, `parameters` | `interpolation_crs`, `accuracy` |
| `ConcatenatedOperation` | `name`, `source_crs`, `target_crs`, `steps[]` | `accuracy` |
| `PointMotionOperation` | `name`, `source_crs`, `method`, `parameters` | |
| `CoordinateMetadata` | `crs` | `coordinateEpoch` |
| `coordinate_system` | `subtype`, `axis[]` of `name`, `abbreviation`, `direction`, `unit` | |
| `id` / `ids` (one of them only) | `authority`, `code` | `version`, `authority_citation`, `uri` |
| usage | | `scope`, `area`, `bbox{south_latitude,west_longitude,north_latitude,east_longitude}`, or `usages[]` |

A plain number means metre, degree or unity; otherwise `{ "value": , "unit": }`. **5.** Nothing against WKT 2. A PROJ string loses datum name, epoch, axis order, area and codes. **7.** PROJ, GDAL, pyproj (MIT). **8. Tested**, from [spatialreference.org](https://spatialreference.org/ref/epsg/2264/): EPSG 2264 (2 444 bytes, SHA-256 `c80e651174835f26`): `type` = `ProjectedCRS`; **real** parameter `{"name": "Easting at false origin", "value": 2000000, "unit": {"type": "LinearUnit", "name": "US survey foot", "conversion_factor": 0.304800609601219}, "id": {"authority": "EPSG", "code": 8826}}`, while angles carry the plain word `"degree"`. EPSG 6318 (1 026 bytes, `45c0e1b254081feb`): `GeographicCRS`, datum "NAD83 (National Spatial Reference System 2011)". A `remarks` text can stand beside `id`. **9.** Read 2026-12-24.
**Advice:** PROJJSON is a good internal form for CRSs; keep the original text beside it.

## EPSG codes and the registry

**Verdict:** specified here (as a data source)

**1-2.** EPSG Geodetic Parameter Dataset, IOGP, [epsg.org](https://epsg.org/), v13.112 today. Codes are integers per object type: `EPSG:6318` could name a CRS and also another kind of object, so store the type too. **3.** Web registry, downloads (Access, SQL scripts), WKT and GML exports; registration is needed for the dataset downloads, but the WKT of a single object came without a login from `https://apps.epsg.org/api/v1/CoordRefSystem/<code>/export/?format=wkt`. PROJ ships a copy as `proj.db`.

**Terms of use** ([text](https://epsg.org/terms-of-use.html), revised 2016-04-08), in short: no charge; use counts as acceptance; **distribution for profit is forbidden**, but the data may be part of a commercial package when the price rests on added value; ownership by IOGP must be acknowledged in any publication or transmission; the terms must be passed on to those who receive the data; changed data must not be attributed to EPSG,
except the listed equivalent changes (units, 1SP/2SP, sign convention of rotations, file name characters); no warranty. **Action for the product:** show the acknowledgement and link the terms.

**5.** Codes for "NAD83" (4269) mean the 1986 realization or "unknown": NAD 83(2011) is 6318 (both checked in the registry's data). SPCS2022 codes: not checked. **6.** metadata. **7.** PROJ (MIT). **8.** Not applicable. **9.** Read 2026-12-24.

## Site calibration and maker coordinate files

**Verdict:** two layouts are specified here and carry the whole calibration: Trimble JobXML (schema) and the TDS / Survey Pro raw records. The makers' own calibration files are closed or unpublished: `.dc` partly known, `.cal`, `.cfg`, `TRFSET.DAT`, Carlson `.loc`/`.dat`, Topcon `.gc3` unknown

**1-3.** A site calibration (localization) fits GNSS positions to the coordinates of a job. Written by every field program. Both open layouts are text: JobXML is XML in **metres and decimal degrees** ([schema 6.30](https://ww2.trimble.com/schema/JobXML/6_2/JobXMLSchema-6.30.xsd), 527 098 bytes, public, no licence stated); the TDS records are comma separated lines in the units of the job (`MO` record; see family 1), read here from the [totalopenstation documentation](https://totalopenstation.readthedocs.io/en/stable/input_formats/tds.html), a third party.

**4. The same calibration in both layouts.** Class **meta** unless marked.

| Item | JobXML element | TDS record and field |
|---|---|---|
| System | `CoordinateSystemRecord`: `SystemName`, `ZoneName`, `DatumName`, `ZoneID`, `ProjectedCoordinateReferenceSystemEPSG`, `CompoundCoordinateReferenceSystemEPSG` | `CS`: `CO`, `ZG`, `ZN`, `DN` |
| Projection | `ProjectionRecord/Projection`: `Type` (NoProjection, ScaleOnly, Plane, TransverseMercator, Lambert2Parallel, ...), `CentralLatitude`, `CentralLongitude`, `OriginHeight`, `FalseNorthing`, `FalseEasting`, `Scale`, `Parallel1`, `Parallel2`, `Azimuth`, ... | `PJ` / `PE`: `TP`, `LA`, `LN`, `HT`, `N `, `E `, `EL`, `SC`, `OO`, `OT`, ... |
| Ground scale | `ProjectionRecord/LocalSite`: `Type` (Grid, KeyedInGroundScaleFactor, CalculatedGroundScaleFactor), `ProjectLocationLatitude`, `...Longitude`, `...Height`, `GroundScaleFactor`, `NorthingOffset`, `EastingOffset` | `ST`: `LA`, `LN`, `HT`, `SC`, `N `, `E ` |
| Datum shift | `DatumRecord`: `Type` (NoDatum, ThreeParameter, SevenParameter, GridDatum, RTCMGrid), `RotationX/Y/Z`, `TranslationX/Y/Z`, `Scale`, `GridName`, frame and epoch | `DT`, `DG` |
| **Horizontal fit** | `HorizontalAdjustmentRecord`: `Type` (NoAdjustment, PlaneAdjustment), `OriginNorth`, `OriginEast`, `TranslationNorth`, `TranslationEast`, `Rotation`, `ScaleFactor` | `HA`: `N `, `E `, `TH`, `TE`, `RT`, `SF` (the field list says `SF`, the sample line `SC`: accept both) |
| **Vertical fit** | `VerticalAdjustmentRecord`: `Type` (NoAdjustment, InclinedPlane, GeoidModel, GeoidModelAndInclinedPlane), `OriginNorth`, `OriginEast`, `SlopeNorthPerUnit`, `SlopeEastPerUnit`, `ConstantAdjustment`, `GeoidName` (without the `.ggf` extension) | `VA`: `PV` (1 inclined plane, 2 geoid, 3 both), `N `, `E `, `LZ` constant, `SO` slope north, `SA` slope east, `GN` geoid |
| **Point pairs** | `CalibrationPointRecord`: `GridPointName`, `WGS84PointName`, `Dimension` (0D, 1D, 2D, 3D), `HorizontalResidual`, `VerticalResidual`, `Residual3D`, `GridResidual` (`DeltaNorth`, `DeltaEast`, `DeltaElevation`): residuals **reduced** | `CT`: `PN`, `DM`, `RH`, `RV`; then `RP`: `N `, `E `, `EL`, `--` = local coordinates (**coordinate**) |

Record forms of the TDS documentation (`%s` = a value): `HA,N %s,E %s,TH%s,TE%s,RT%s,SC%s` and `VA,PV%s,N %s,E %s,LZ%s,SO%s,SA%s,GN%s`. Fields are blank when there is no adjustment.

**The arithmetic**, from Trimble's [Access Calculations Reference](https://help.trimblegeospatial.com/TrimbleAccess/latest/en/PDFs/Access-Calculations-Reference.pdf), unweighted least squares:
- horizontal: N′ = aN + bE + ΔN, E′ = −bN + aE + ΔE, a = k cos φ, b = k sin φ; one point gives a shift only (k = 1, φ = 0);
- vertical: H′ − H = ΔH + (E − E₁)·slope east + (N − N₁)·slope north, origin at one of the points; with a geoid model the plane is fitted to the heights above the geoid.
- **Printing error in the guide:** it gives φ = tan⁻¹(a/b); its own definitions give φ = tan⁻¹(b/a). Checked with numbers: k = 1.00012, φ = 0.75°, shifts 150 and −80 turn (1000, 1000), (1000, 2000), (2000, 1500) into (1163.1255, 906.9432), (1176.2166, 1906.9775), (2169.7054, 1393.8691); a new fit returns 1.000120 and 0.75000° with b/a, 89.25° with a/b (constructed).

**Maker files.**

| File | Maker | What is known | Layout |
|---|---|---|---|
| `.dc` | Trimble | text, one record per line: a two-character record type, a two-character source code, then fixed columns. The [STAR*TSC manual](https://s3.microsurvey.com/support/Knowledgebase/SN_Troubleshooter/StarTSC.pdf) prints a **real** file whose header has `65KI`, `64KI>`, `49KI1`, `C8NM2`, `50KI`, `81KI1` before the first point. They stand where the ellipsoid, projection, datum, horizontal and vertical adjustment belong, but are empty there and not explained: that meaning is an **inference** | **unknown** for these records. A user who [asked Trimble's forum](https://community.trimble.com/discussion/structure-of-a-dc-file) for the structure got no document |
| `.cal`, `.cfg` | Trimble machine control | WorksOS takes `.dc`, `.cal` and `.jxl` as calibration files ([help](https://help.fieldsystems.trimble.com/worksos/calibration-coordinate-system-files.htm)) | **unknown** |
| `TRFSET.DAT` | Leica | only the name, from general knowledge **[unverified]** | **unknown**; use HeXML or LandXML (family 3) |
| `.dat`, also `.loc` | Carlson SurvCE / SurvPC | saved from the localization dialog; parameters from projected to local coordinates ([tutorial](https://update.carlsonsw.com/manuals/SurvCE/online/source/Tutorial2.html), from its search extract) | **unknown**; RW5 comments repeat the settings |
| `.gc3` | Topcon MAGNET | only the name **[unverified]** | **unknown** |

Searched 2026-12-24: record names and numbers of `.dc`; the Carlson file with its residual names; `TRFSET.DAT`; GitHub for JobXML calibration elements. Carlson's own record PDF refused the fetch (403).
**5. Lost or ambiguous.** The direction of the fit (projected to local, or back) and the sign of `Rotation` and `RT` are stated in neither layout, and the guide's equations have no origin while the records have one. **So never apply the numbers blindly:** compute the point pairs both ways, keep the one that reproduces the residuals to 1 mm, and refuse the file when neither does. In the `.jxl` the geoid is a name only.
**6. Mapping.** Metadata (coordinate system of the job) and control coordinates (the pairs). An EPSG code cannot replace a calibration; in WKT 2 it is a `DERIVEDPROJCRS`, or an `ENGCRS` with a transformation.
**7. Readers.** totalopenstation documents the TDS records (GPL-3.0 project; whether its code reads `HA` and `VA` was not checked). **8. Samples: none with a calibration was found** (searches above), so the two layouts are **not tested on a real file**; ask the owner's own jobs for one. **9.** Links above, read 2026-12-24.

# Land records

## BLM PLSS data: CadNSDI and GCDB

**Verdict:** specified here, tested: published layers with the corner points, and the GCDB files `.LX`, `.RAW`, `.SID`. Not specified: `.SD`, `.LSA`, `.CON`, `.PGC` of the same system

**1-2.** The Geographic Coordinate Data Base (GCDB) is the BLM's computation of the Public Land Survey System from plats, notes and control; CadNSDI is the standard form in which it is published. [Map service](https://gis.blm.gov/arcgis/rest/services/Cadastral/BLM_Natl_PLSS_CadNSDI/MapServer?f=pjson); state files at [data.gov](https://catalog.data.gov/dataset/blm-id-cadnsdi-plss-intersected) (not opened), Utah at [UGRC](https://gis.utah.gov/products/sgid/cadastre/cadnsdi/).
**3.** File geodatabase and shapefile downloads (ZIP), and an ArcGIS REST service: `/<layer>/query?where=...&outFields=*&f=geojson`, at most 2000 records per call. The service is in Web Mercator (3857); ask with `outSR=4269` or 4326. Source datum NAD 83, realization not stated.

**4.** The state download of Utah holds: `PLSSTownship`, `PLSSFirstDivision`, `PLSSSecondDivision`, `PLSSIntersected`, `PLSSSpecialSurvey`, `PLSSPoint`, `MeanderedWater`, `ConflictedAreas`, `MetadataGlance`, `SurveySystem`. Fields of the national service (type and width from the service; polygons are **parcel**, all else **meta**):

| Layer | Fields |
|---|---|
| 1 Township | `STATEABBR` 2, `PRINMERCD` 2, `PRINMER` 40, `TWNSHPNO` 3, `TWNSHPFRAC` 1, `TWNSHPDIR` 1, `RANGENO` 3, `RANGEFRAC` 1, `RANGEDIR` 1, `TWNSHPDPCD` 1 (duplicate code), `PLSSID` 16, `TWNSHPLAB` 20, `SRVNAME` 60, `SURVTYP` 2, `SURVTYPTXT` 50, `SOURCEDATE` date, `SOURCEREF` 100, `STEWARD` 50, `SECSRVNAME` 60, `ORIGID` 50; editing fields |
| 2 Section (first division) | `PLSSID` 50, `FRSTDIVID` 50, `FRSTDIVTYP` 2, `FRSTDIVTXT` 50, `FRSTDIVNO` 10, `FRSTDIVDUP` 1, `FRSTDIVLAB` 20, `SURVTYP`, `SURVTYPTXT`, `SOURCEDATE`, `SOURCEREF` |
| 3 Intersected (smallest pieces) | fields of 1 and 2, plus `SECDIVID` 50, `SECDIVTYP` 1, `SECDIVNO` 50, `SECDIVSUF` 10, `SECDIVNOTE` 50, `SECDIVLAB` 255, `SURVNO` 50, `SURVSUF` 5, `SURVNOTE` 50, `SURVLAB` 255, `QSEC` 4, `QQSEC` 4, `GOVLOT` 255, `SECDIVTXT` 50, `SURVID` 50, `SURVTYPTXT` 50, `SRVNAME` 60, `SURVDIV` 255, `SOURCEREF` 255, `SOURCEDATE`, `RECRDAREATX` 20, `RECRDAREANO` f64, `GISACRE` f64, `REVISEDDATE` |

`PLSSID` joins the layers. **Real** (township 1 South, 69 West, 6th Meridian, Colorado): `"PLSSID": "CO060010S0690W0"` = state `CO`, meridian `06`, township `001`, fraction `0`, `S`, range `069`, fraction `0`, `W`, duplicate `0`. Section 4 adds `SN040` (type `SN`, number `04`, duplicate `0`); the piece `CO060010S0690W0SN340ASWSE` is section 34, `A` = aliquot part, `SWSE` = SW¼ of the SE¼, `"RECRDAREATX": "40 Acres"`, `"GISACRE": 39.46875309`. `Shape.STArea()` is in Web Mercator square metres: **never use it as an area** (here 271 842 m² against 40 acres = 161 874 m²).

**Corner points** are published by state offices, not in the national service: [Nevada](https://gis.blm.gov/nvarcgis/rest/services/BLM_Nevada_Public_Land_Survey_System/PLSS_Point/FeatureServer/0) (1 532 663 points), [Utah](https://services1.arcgis.com/99lidPhWCzftIe9K/ArcGIS/rest/services/UtahPLSSGCDBPoints/FeatureServer/0). Definitions from Nevada's metadata:

| Field | Meaning | Class |
|---|---|---|
| `PLSSID`, `POINTID`, `POINTLAB` | township; `PLSSID` + `_` + six-digit corner number (below); that number as label | meta |
| `XCOORD`, `YCOORD` | longitude / east, latitude / north, in the system named by `COORDSYS` and `HDATUM` | coordinate |
| `ZCOORD`; `ELEV` | observed height; **average height of the whole township, not of the corner** | coordinate; meta |
| `ERRORX`, `ERRORY`, `ERRORZ` | error "typically computed from a least squares analysis" | quality |
| `RELYNUMB`, `RELYTXT` (Nevada); `RELY` (Utah) | reliability as number and as text | quality |
| `HDATUM`, `VDATUM`, `COORDSYS`, `COORDMETH`; Utah also `COORDPROC` | datums, system, method | meta |
| `STEWARD1`, `STEWARD2`, `LOCAL1` to `LOCAL4`, `SURVEYYEAR` (Nevada), `REVISEDDATE` (ms since 1970) | keeper, local names, dates | meta |

**Real**, Nevada: `"POINTID": "NV210220N0500E0_950104", "XCOORD": -116.34600161, "YCOORD": 39.79500244, "ELEV": 6000.0, "RELYTXT": "561", "ERRORX": 561.0, "ERRORY": 555.0, "HDATUM": "NAD83", "COORDMETH": "Least Square Adjustment"`. **Real**, Utah: `"ERRORX": 14, "ERRORY": 34, "RELY": "34 Feet"`. Reading them:
- **Unit: feet.** Utah writes it in `RELY`; Nevada's metadata leaves the unit out. Check it for each state.
- The reliability is the larger of the two errors: true for 1 474 664 of the 1 474 904 Nevada points with `ERRORX` > 0.
- Only 142 796 Nevada points (9 %) have an `ERRORX` between 0 and 5 ft. `ERRORX` = 0 (35 856 points) and an empty reliability (21 904) do not mean "exact"; treat them as unknown.
- The Utah record's `XCOORD` (−112.24683042) lies about 66 m from its own geometry (−112.24758398): take the geometry, and report a difference.
- `COORDMETH` is free text (`Global Positioning System` and `Global Postioning System` both occur).

**GCDB files** (ASCII, blank separated, one township per file), from the BLM Oregon State Office's *GCDB User's Guide*, read in the [copy of Ada County](https://gisprod.adacounty.id.gov/apps/acdscpf/cpfpdfs/BLMGCDBUserGuide.pdf). First line: `TWP 23S RNG 12E PM WILL OR DATE 92/08/11`.

| File | Fields in order | Class |
|---|---|---|
| `.LX` (points and lines) | point id; latitude `DDMMSS.ssss`; longitude `DDDMMSS.ssss`, **west positive, NAD 27**; mean height of the township (ft); reliability code; largest misclosure of the traverse in ft (for control: circle of error); three drawing fields (line number, line type, pen 1 skip, 2 down, 3 draw, 4 up); state plane or UTM X; Y (state plane in feet). A line `ORIGIN` precedes the points; its fields are not explained | coordinate, computed |
| `.RAW` (R-file) | from id; to id; distance in **chains**; quadrant 1 NE, 2 SE, 3 SW, 4 NW; bearing `DDMMSS.`, referred to the true meridian; source number | **reduced: record bearings and distances** |
| `.SID` (Z-file) | source number; agency; acceptance date `DD-MMM-YYYY`; survey procedure code (01 original, 02 dependent resurvey, 03 independent resurvey, ...); surveyor | meta |

Reliability codes: 1 = 1 ft or less, 2 = 3 ft, 3 = 10 ft, 4 = 40 ft, 5 = 100 ft, 6 = 200 ft, 7 = over 200 ft, 8 = possibly fraudulent. **Real**: `.LX` `100100 433151.2031 1211955.1123 5400.00 4 40 1 0 2 1779369.92 680496.86`; `.RAW` `240200 200200 39.975 4 894800. 2` = 39.975 chains (2 638.35 ft), N 89°48'00" W, source 2.

**Corner numbers.** Six digits: the first three grow from the west (100) to the east boundary (700), the last three from the south (100) to the north boundary (700). Section corners are full hundreds, quarter corners end in 40, sixteenth corners in 20 or 60: `100140` is the quarter corner on the west line of section 31. Prefixes 703 to 999 are special surveys (meanders, mineral surveys, tracts). Two numbers may have the same position.
**5.** Not a legal survey ("NO legal significance" in the guide); positions range from GNSS-measured corners to digitised maps, and the polygon layers do not say which: join to the points by `PLSSID`. The published layers have no bearings and distances of record; `.RAW` has. **6.** Parcel (section, aliquot part, lot); corner → search coordinate with its error, never as a found corner; `.RAW` → direction and distance of record. **7.** GDAL (file geodatabase, shapefile, REST; MIT). For the GCDB files none was found.
**8. Tested** 2026-12-24: one record from each of layers 1 to 3 (query by `PLSSID`), two Nevada points (3 674 bytes, SHA-256 `281885d398c297d2`) and one Utah point. `.LX`: the 17 points printed in the guide, computed from NAD 27 to Oregon South state plane 1927, give the file's X within 0.005 ft and Y within 0.034 ft. `.RAW` and `.SID` only by the guide's own listings: no GCDB file for download was found. Not read: BLM's WinGMM guide (19 MB, over this study's size limit), which may explain the other files. Terms: federal data; the services state none beyond asking for acknowledgement (Nevada). **9.** Read 2026-12-24.

## BLM GLO records

**Verdict:** partly specified

[glorecords.blm.gov](https://glorecords.blm.gov/reference/default.aspx): land patents, survey plats, field notes, land status records, control document index. **What is known:** search by state, meridian, township, range, section; images are viewed page by page; several pages can be saved as one PDF ([BLM Oregon instructions](https://blm.gov/or/landrecords/files/glo-website-instructions.pdf), search extract). BLM's rule for its own offices ([PIM 2022-012, attachment 3](https://www.blm.gov/sites/default/files/docs/2022-10/PIM2022-012_att3.pdf), read) says: field note pages are archived as **TIFF** and published on the site as **JPEG 2000**, odd sequence numbers for `.tif`, even for `.jp2`. The site itself is a script application and gave no text to a plain fetch, so resolution, bulk access and terms are **unknown** here (searched again 2026-12-24). Not every state's records are there.
**Container:** scanned images, no georeference. **Classes:** content is record of **raw** chains and bearings, but only as a picture. **Lost:** everything until someone reads the image. **Mapping:** image / scan with metadata (state, meridian, township, range, survey type, approval date, accession number); calls typed in from it become direction and distance observations "of record" (1 chain = 66 ft, 1 link = 0.66 ft).
**Open readers:** any image library; JPEG 2000 see family 4. **Samples:** none could be had by a plain fetch, so not tested. Read 2026-12-24.

## County parcel and assessor data

**Verdict:** partly specified (no common format exists); one county service tested

Written by thousands of counties. **Containers:** shapefile, file geodatabase, ArcGIS REST service, GeoJSON for geometry; CSV, fixed-width or database dumps for the assessor roll. **CRS:** `.prj` or service `spatialReference`; often state plane in U.S. feet, realization seldom given. **Fields differ in every county;** plan a mapping screen with these targets:

| Target | Typical content | Class |
|---|---|---|
| parcel number (APN, PIN) | text; keep leading zeros and dashes; never a number | meta |
| owner, mailing address | personal data: import only if needed | meta |
| situs address, legal description (often cut off) | text | meta |
| deed book/page, plat book/page, recording date | key to the record documents | meta |
| assessed area, computed area | acres or ft² | meta / reduced |
| polygon | digitised, not surveyed | parcel |

**Lost:** accuracy, source of the lines, curves (often broken into chords), easements. **Rule:** use it to find records and neighbours, never as boundary evidence. **Mapping:** parcel, metadata. **Open readers:** GDAL (MIT). **Terms:** per county, some forbid resale.

**Real, tested** ([King County, WA](https://gismaps.kingcounty.gov/arcgis/rest/services/Property/KingCo_Parcels/MapServer/0), one record, 2026-12-24): fields `MAJOR` = `990610` (text 6), `MINOR` = `0000` (text 4), `PIN` = `9906100000` (text 10), `Shape.STArea()` = 20220.829, `Shape.STLength()` = 820.636. **Trap found:** the layer is kept in EPSG:2926 (Washington North, U.S. feet) and the area is **square feet** of that system, but the geometry arrives in **Web Mercator** (`wkid` 102100). Its area computed from the points is 4 140 m², 2.2 times too large; divided by the scale squared it is 20 209 ft² and agrees. Always ask with `outSR` = the layer's `sourceSpatialReference`, and never compute from Web Mercator. The unit of `STArea` is not stated anywhere in the record.

This field list is general practice, seen in part in that one service; no national standard was opened (the FGDC cadastral standard and `nationalcad.org` did not answer).

# Elevation and flood data

## USGS 3DEP

**Verdict:** partly specified (the containers are specified in other families)

usgs.gov refuses automated reading (403). This entry rests on the open data registry, on the Lidar Base Specification **1.2** (2014) read at pubs.usgs.gov, and on two services tested 2026-12-24.

| Product | Form | Class |
|---|---|---|
| Lidar point cloud | LAZ, LAS 1.4, by project and tile; see the point cloud family | **raw**-like measured points (adjusted, classified) |
| Same, streamed | Entwine Point Tiles in the public bucket `usgs-lidar-public` (us-west-2), **Web Mercator** (tested, below); the LAZ bucket `usgs-lidar` is requester-pays, and some of its data lacks CRS information ([registry](https://registry.opendata.aws/usgs-lidar/)) | same |
| DEM (1 m, 1/3", 1", ...) | GeoTIFF; no-data −999999 by specification version 2.1; metres | reduced (surface) |
| Breaklines, metadata | geodatabase or shapefile; XML | linework, meta |

Requirements: [Lidar Base Specification](https://pubs.usgs.gov/publication/tm11B4); the newest is 2025 rev. A, June 2025, according to [usgs.gov](https://www.usgs.gov/3DEP/lidarspec) (not opened). Version 1.2 ([PDF](https://pubs.usgs.gov/tm/11b4/Version1.2/tm11-B4.pdf), 2 162 251 bytes) asks for LAS 1.4, point formats 6 to 10, Adjusted GPS time, CRS as WKT, NAVD 88 through the newest hybrid geoid in the conterminous states, and **one** CRS per project (a large area is split into subprojects with one each): read horizontal and vertical datum, unit and geoid from the file and its metadata, per project; do not assume.
Finding data: The National Map download API `https://tnmaccess.nationalmap.gov/api/v1/products` ([documentation](https://tnmaccess.nationalmap.gov/api/v1/docs), a script page). **Tested:** `products?datasets=Lidar Point Cloud (LPC)&bbox=<W,S,E,N>&max=1&outputFormat=JSON` answers `total` (163) and `items[]` with `title`, `publicationDate`, `sizeInBytes`, `format` = `LAZ`, `downloadURL`, `metaUrl`. The names of the data sets come from `/api/v1/datasets`.
**Streamed form, real** ([`IA_FullState/ept.json`](https://s3-us-west-2.amazonaws.com/usgs-lidar-public/IA_FullState/ept.json), 2 507, `c33bff450876`): `"dataType":"laszip"`, `"points":167692896718`, `"reprojection":{"in":"EPSG:26915","out":"EPSG:3857"}`, `srs.horizontal` = `3857`, X, Y, Z as int32 with `scale` 0.01 and `offset`. So the original CRS is named in `reprojection.in`, positions are rounded to 0.01 of a Mercator metre, and **no vertical datum is given**: use the LAZ tiles for survey work.
**Lost:** geoid model often only in the metadata report; Web Mercator tiles stretch horizontal distances. **Mapping:** surface, scan, metadata. **Open readers:** GDAL (MIT), PDAL (BSD), LASzip (see that family). **Samples:** the registry page's bucket listing; terms: U.S. public domain (registry page). Read 2026-12-24.

## FEMA flood data (NFHL) for ALTA surveys

**Verdict:** partly specified; the main table tested on a live service

National Flood Hazard Layer: the digital flood insurance rate maps as file geodatabase, shapefile and map service. The specification is FEMA's "FIRM Database Technical Reference", newest found November 2024 ([PDF](https://www.fema.gov/sites/default/files/documents/fema_rm-firm-database-technical-reference-nov-2024.pdf) (2.1 MB, not opened: fema.gov answers 403, tried again 2026-12-24). Field meanings below come from the [metadata of the University of Florida's copy](https://www.geoplan.ufl.edu/agol/metadata/htm/dfirm_sfha_sv.htm), read in full, and field types from two services:

| Layer / field | Meaning | Class |
|---|---|---|
| `S_FLD_HAZ_AR` | flood hazard polygons | linework / meta |
| `DFIRM_ID` (6) | state code (2 digits) + community number (4), or state + county (3 digits) + `C` for a countywide study | meta |
| `FLD_ZONE` (17) | zone: A, AE, AO, AH, VE, X, D, ... | meta |
| `ZONE_SUBTY` (72 characters) | subtype, e.g. floodway, 0.2 % chance | meta |
| `SFHA_TF` (1) | `T` when the area is a Special Flood Hazard Area (any A or V zone) | meta |
| `STATIC_BFE` | base flood elevation where it is constant; filled only then. Its "no value" is not stated in the texts read; commonly −9999 **[unverified]**; treat every negative number below −1000 as none | reduced |
| `LEN_UNIT` (16) | unit of `STATIC_BFE` and `DEPTH`, normally feet; filled only with them | meta |
| `DEPTH`, `VELOCITY`, `VEL_UNIT` | depth of zone AO, velocity | reduced; meta |
| `STUDY_TYP`, `SOURCE_CIT` | kind of study, key to the source | meta |
| `S_XS`: `XS_LTR`, `STREAM_STN`, `WSEL_REG`, `STRMBED_EL`, `V_DATUM`, `LEN_UNIT` | cross sections with the regulatory water surface elevation | reduced |
| `V_DATUM` (17) | vertical datum of the elevation | meta |
| `S_FIRM_PAN`, `S_BFE` | map panels with effective date; BFE lines **[unverified]** | meta; linework |

For an ALTA/NSPS survey (Table A item 3 of the 2026 standards: flood zone classification from the Flood Insurance Rate Maps, "depicted by scaled map location and graphic plotting only", [NSPS form](https://cdn.ymaws.com/nsps.us.com/resource/resmgr/alta_standards/2026_ALTA-NSPS_Fillable_Tabl.pdf)) the tool needs: community number, panel number and suffix, effective date, zone(s), and the text of the zone; letters of map change are separate. BFEs may be in NGVD 29 on old maps: compare datums before using them.
**Lost:** scale and accuracy of the zone line. **Mapping:** linework, metadata. **Open readers:** GDAL (MIT). **Real, tested** (Esri's public copy, [USA_Flood_Hazard_Reduced_Set](https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_Flood_Hazard_Reduced_Set_gdb/FeatureServer/0)): `DFIRM_ID` `29189C`, `FLD_AR_ID` `29189C_4851`, `STUDY_TYP` `NP`, `FLD_ZONE` `AH`, `ZONE_SUBTY` null, `SFHA_TF` `T`, `STATIC_BFE` 464, `V_DATUM` `NAVD88`, `LEN_UNIT` `Feet`. This copy keeps `STATIC_BFE` as a **whole number** where FEMA's field is a double: a copy may have lost decimals. In a state's copy of the cross sections ([Idaho](https://gis.idwr.idaho.gov/hosting/rest/services/Regulatory/CrossSections/MapServer/0)) one record has `WSEL_REG` 1768.5, `V_DATUM` `NGVD29` and `LEN_UNIT` **null**: the old datum is still met, and the unit may be missing.
**Samples:** FEMA's own service `hazards.fema.gov` did not answer (tried twice on 2026-12-24); the [mirror at NASA](https://maps.nccs.nasa.gov/mapping/rest/services/hifld_open/national_flood_hazard/MapServer/5) (not opened: no answer) lists the fields. Read 2026-12-24.

## Index rows

| Format | Family | Maker | Text/binary | Specification status | Raw observations | Covariance/quality | Coordinate system | Open reader (licence) | Public samples (count) | Verdict |
|---|---|---|---|---|---|---|---|---|---|---|
| NGS datasheet | 5 | NGS | text | public PDF, 2026-12-03; columns measured | no | σ N, E, h, correlation; orders | datum, realization, epoch | none alive found | 1 837 marks tested | specified here, tested |
| NGS web services | 5 | NGS | JSON | public pages | no | as datasheet; geoid error | datum, epoch in fields | any JSON library | live answers tested | specified here, tested |
| CORS coordinate files | 5 | NGS | text | by example | no | none | frame and epoch in text | none found | 2 460 stations tested | specified here, tested |
| IGS site log | 5 | IGS | text | public v2.0 | no | tie accuracy | ITRF, approximate | none examined | 2 tested | specified here, tested |
| GeodesyML | 5 | Geoscience Australia | XML | public XSD, read | no | unknown | GML | GeodesyML Java bindings (not checked) | 1 tested | partly specified (site log part here, tested) |
| NCAT / VDatum / HTDP files | 5 | NGS, NOAA | text | public guides, source | HTDP through Bluebook | VDatum vertical uncertainty | outside the file | HTDP source (U.S. government work) | 5 files, 2 services tested | specified here, tested |
| NGS geoid `.bin` | 5 | NGS | binary | public readme | no | no | file name only | GDAL/PROJ through conversion | tested | specified here, tested |
| NGS `.b` | 5 | NGS | binary | public report 63 | no | separate error grids | file name only | GDAL (MIT) | tested | specified here, tested |
| NADCON `.las/.los` | 5 | NGS | binary | public report 63 | no | no | none | GDAL (MIT) | tested | specified here, tested |
| NADCON 5, VERTCON 3 grids (NGS `.b`) | 5 | NGS | binary | public | no | error grids | per product | PROJ, as GTG (MIT) | tested, agrees with NCAT | specified here, tested (entry NGS `.b`) |
| GTX | 5 | NOAA | binary or text | public page | no | no | file name only | PROJ, GDAL (MIT) | tested | specified here, tested |
| NTv2 | 5 | NRCan | binary or text | maker's guide (archived copy); 3 open readers | no | per node | 8-character names | PROJ, GDAL (MIT) | tested | specified here, tested |
| BYN | 5 | NRCan | binary | public PDF (2023) | no | `.err` file | codes in header | GDAL (MIT) | 1 tested (reduced) | specified here, tested on a reduced file |
| ISG | 5 | ISG | text | public PDF 2.0 | no | no | names, EPSG code | GDAL (MIT) | headers tested | specified here, headers tested |
| GTG | 5 | PROJ | TIFF | public v0.3 | no | optional samples | codes or WKT | PROJ, GDAL (MIT) | tested | specified here, tested |
| WKT 2:2019 | 5 | OGC/ISO | text | public 18-010r7 | no | ensemble, operation accuracy | is one | PROJ (MIT) | 52 examples parsed | specified here, tested |
| WKT 1, Esri `.prj` | 5 | OGC, Esri | text | public, dialects | no | no | is one | PROJ, GDAL (MIT) | tested | specified here, tested |
| PROJ string, PROJJSON | 5 | PROJ | text, JSON | public, schema 0.7 | no | accuracy members | is one | PROJ (MIT) | documentation examples | specified here |
| EPSG registry | 5 | IOGP | database | public, terms | no | accuracy of operations | is one | PROJ (MIT) | not applicable | specified here |
| Calibration files (.dc, .cal, TRFSET, .gc3, ...) | 5 | Trimble, Leica, Carlson, Topcon, MicroSurvey | mixed | JobXML schema and TDS records public; others unpublished | no | residuals in some | maker's own | none found | 0 | partly specified (JobXML, TDS records, not tested); others closed: use JobXML or the report |
| CadNSDI / GCDB | 5 | BLM | geodatabase, SHP, REST | fields from the service; GCDB guide of BLM Oregon | no | in the point layer | NAD 83 | GDAL (MIT) | layers and GCDB files tested | specified here, tested |
| GLO records | 5 | BLM | images | web site only; TIFF and JPEG 2000 by BLM rule | as pictures | no | none | image libraries | 0 | partly specified |
| County parcels | 5 | counties | mixed | none common | no | no | state plane mostly | GDAL (MIT) | 1 service tested | partly specified |
| 3DEP | 5 | USGS | LAZ, GeoTIFF, EPT | public specification 1.2 read, newest not | point clouds | in reports | per project | GDAL (MIT), PDAL (BSD) | 2 services tested | partly specified |
| FEMA NFHL | 5 | FEMA | geodatabase, SHP, REST | public PDF, refused access; field list from a university copy | no | no | NAD 83 [unverified]; services give Web Mercator | GDAL (MIT) | 2 services tested | partly specified |

## Weak spots

1. **Datasheet columns** are measured, not stated by NGS. They held on 1 837 marks of territories and foreign areas; `(E)`, tidal sheets and foot lines of a state with the international foot (`iFT`) were not seen.
2. **NTv2** rests on the maker's guide in an archived copy, not from the issuer. What its entry marks as open stays open.
3. **Grids** were tested on real files, large ones in parts. BYN was tested on a reduced file of the PROJ and GDAL kind, not on one from NRCan; ISG on headers.
4. **WKT 2 tables** give content and order, not every numeric or combination rule (allowed CS types per CRS, axis constraints). A parser written from the tables read 52 of the standard's 93 examples; of the 41 others, which hold remarks or left-out parts, only five were looked at.
5. **Calibration**: JobXML and the TDS records are laid out, but **no real file with a calibration was found**, so the arithmetic was not tested on one. The makers' own files stay unknown. The user's own exports are the way forward.
6. Could not be read (403, no answer, script pages): the GCDB files `.SD`, `.LSA`, `.CON`, `.PGC`; resolution and terms of **GLO** images; the 2025 **3DEP** specification (1.2 was read); the **FEMA** technical reference (a university's field list was read instead).
7. **County parcels** rest on general practice and one tested service.
8. **NSRS modernization** status is a snapshot. NGS pages contradict each other; look again before coding, at the latest in January and in March 2027.
9. Output columns of NCAT and VDatum result files were not captured. SPCS2022 definitions, beta datasheet products and the new mark pages were not analysed.
