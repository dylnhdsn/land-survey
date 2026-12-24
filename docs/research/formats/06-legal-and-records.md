# Family 6: Legal and record documents as data

Deeds, plats, field notes, title commitments, the XML that carries them to a recorder, and the data standards for land records. All links were read on 2026-12-24 unless marked "(not opened)".

These are not instrument files. A "record type" here is a part of a document, and a "field" is a value in that part. Two ideas run through the whole family:

- **A record value is evidence, not a measurement by the user.** `S 00°16'00" W, 867.90 feet` in a deed is what the deed says. It must be stored as text and as numbers, with its source, and never be adjusted or overwritten by a later measurement.
- **Every value read from an image is unconfirmed until a person or an independent check has confirmed it.** The best automatic check is the mathematics of the document: closure, area, arc = radius x angle.

## What is established and what is research

| Task | State | Basis |
|---|---|---|
| Parse a typed metes-and-bounds, Lot/Block or PLSS description that is already clean text | Established for the regular forms (grammars below); irregular wording needs a person | BLM writing rules; my grammar was run on three BLM examples and read every course |
| Compute closure and area and use them as an error check | Established | Worked results below |
| Read a clean modern typed deed by OCR, then have a person check it | Established as a product: Esri ships it in ArcGIS Pro and tells the user to edit the text and look at the misclosure | [Esri help](https://pro.arcgis.com/en/pro-app/latest/help/data/parcel-editing/extractcogofromdeeds.htm) |
| Read a plat drawing (labels tied to lines, curve tables, rotated text) without a person | Research. No measured rate found that would allow it | [Circinus, ISPRS 2024](https://isprs-annals.copernicus.org/articles/X-5-2024/25/2024/isprs-annals-X-5-2024-25-2024.pdf) works on tabulated descriptions, not on free drawings |
| Read 18th to 20th century handwriting (deed books, GLO notes) | Research with useful results; not safe for numbers without review | Studies below |
| Place an old description on the map from its words alone | Research; errors of many kilometres | Mioduski study below |
| Exchange of recorded documents as XML plus image | Established (PRIA) | Entry below |
| Exchange of the *courses* of a description as data in recording XML | Not provided by the PRIA 2.4 schemas; the description is one free-text attribute | Entry below |

### Published error rates (each with its conditions)

No study was found that gives a machine error rate for **bearings and distances as such**, on deeds, plats or GLO notes. The figures below are the nearest published ones. CER = character error rate, WER = word error rate.

| Study | Material and conditions | Result as stated |
|---|---|---|
| [Moulton, Smith, Santucci, Philadelphia Fed WP 26-54, 2026](https://www.philadelphiafed.org/-/media/FRBP/Assets/working-papers/2026/wp26-54.pdf) | Philadelphia deed books 1910-1965. Tested against 36,087 human transcriptions of deed portions, among them the metes-and-bounds descriptions, from deeds with a racial covenant. Length-weighted CER; 95th percentile in brackets | Amazon Textract: handwritten 28.1% (71.7), photostat 10.9% (71.4), typewritten 5.1% (27.8). Gemini 2.5 Flash, one page per image: 7.4% (37.6), 7.3% (54.7), 4.3% (34.9). Gemini, double page per image: 14.5% (78.5), 16.4% (93.4), 8.2% (77.5). olmOCR, single page: 11.2% (50.2), 7.8% (56.4), 3.4% (19.5) |
| [Humphries et al., arXiv 2411.03340](https://arxiv.org/abs/2411.03340) | 50 pages, 9,911 words, English handwriting 1761-1827, 33 hands, letters and legal papers; no surveying numbers singled out | Abstract: LLMs CER 5.7 to 7%, WER 8.9 to 15.9%; after LLM correction as low as 1.8% CER and 3.5% WER. These low values depend on the scoring variant; the strict tables show higher values (best corrected 5.7% CER, 13.8% WER) |
| [Bulacu et al., ICDAR 2009](https://www.ai.rug.nl/~mbulacu/icdar2009-bulacu-brink-vdzant-schomaker.pdf) | 6,740 handwritten number fields, **one** writer, 1903 | Whole field right: 90.9% overall; day 95.1%, decision number 91.5%, page reference 75.7%. Accuracy falls as the field gets longer |
| [Munim et al., arXiv 2611.38024](https://arxiv.org/abs/2611.38024) | Bengali land registers, model fine-tuned on about 130,000 pages, tested on unseen villages | Field score 95.0% and 96.8%. With a confidence threshold, 52.8% of index pages pass at 99.3% fully correct. Most errors are misread digits |
| [WIGLOSR documentation, Univ. of Wisconsin 2020](https://www.sco.wisc.edu/wp-content/uploads/2020/10/WIGLOSR_Database_Documentation_20.10.pdf) | **People**, not OCR, typed Wisconsin GLO notes (1832-1866); checked against the notes in randomly chosen townships | Witness-tree bearing (`Az1-4`) 208 errors in 18,052 values = 1.2%; witness-tree distance (`Dist1-4`) 177 in 18,052 = 1.0%. This is a floor to compare a machine with |
| [Mioduski, arXiv 2508.08266](https://arxiv.org/abs/2508.08266) | Location of Virginia land-grant abstracts 1695-1732 from **text**, 43 verified cases | Mean error 23 km (median 14 km) for one model, 19.2 km for a five-call ensemble, 71 km for a GIS analyst baseline |

Circinus reports its results as confusion-matrix figures only; I quote no number. Esri's FIG 2025 material names the usual mistakes of manual entry (transposed numbers, skipped courses, wrong quadrant) but gives no rate.

**Consequences for the tool**

1. A CER of 3.4% is about one wrong character in 29. A course such as `S 89°54'41" W 1325.26` has about 15 significant characters. If errors were independent (they are not), about 40% of the courses would have at least one. This is my estimate, not a study result.
2. Average rates hide total failures: see the 95th percentiles. Show confidence per field, not per document.
3. Language models make *plausible* errors. The Philadelphia paper shows readable but wrong words. A wrong bearing that looks right is worse than an unreadable one. Compare two different engines, and mark every difference.
4. Never let a model "repair" a course so that the figure closes. Report the misclosure and the candidates (one digit, one quadrant letter), and let the surveyor decide.
5. Keep for each value: page, box on the image, raw text, parsed value, engine and version, confidence, who confirmed it, when.

## Scanned deeds, plats and field notes (TIFF, PDF)

**Verdict:** partly specified (what to expect in the file and how to handle it; the TIFF and PDF byte layouts are published elsewhere and belong to a library)

**1. Name, maker, versions.** Image files made by recorders, title plants and archives. TIFF 6.0 (`.tif`, `.tiff`) and PDF, PDF/A (`.pdf`). Written by county recording systems, scanners and eRecording vendors.

**2. Specification and terms.** TIFF 6.0 and PDF 1.7 are published. [Florida Rule 1B-31.002](https://www.law.cornell.edu/regulations/florida/Fla-Admin-Code-Ann-R-1B-31-002) names both as the storage formats for electronically recorded documents and equates TIFF 6.0 with ISO 12639:2004 (TIFF/IT). The *content* is a public record, but terms for bulk use are set by each office. Copyright of plats: unknown, ask counsel.

**3. Container and what offices require.**

| Source | Rule |
|---|---|
| [PRIA submitter best practices 2022](https://www.pria.us/wp-content/uploads/Best_Practices_Submitters_07_28_2022_For_Publication.pdf) | 300 dpi, black and white; one multi-page file; TIFF, PDF or PDF/A as the office says; font at least 10 point |
| [Maricopa County, Arizona](https://legacy.recorder.maricopa.gov/pdf/DR_stds.pdf) | PDF or TIFF Group 4, 300 x 300 dpi, black and white only, at most 1 MB per page |
| [Georgia GSCCCA filer guide, draft May 2026](https://efile.gsccca.org/downloads/RE_FilerGuide.pdf) | Base64 in XML; MIME types image/tiff, image/tif, application/pdf; a document may be a set of single-page TIFFs |
| [BLM Arizona scanned plats](https://www.az.blm.gov/surveys/Scanned_Survey_Plats/READ%20ME.pdf) | TIFF images, in four quadrant folders, files named by township; no warranty |

There is no coordinate system. The image has pixel rows and columns; the TIFF tags for resolution give dots per inch **of the scanned sheet**. A drawing scale such as 1" = 100' is only in the text or the scale bar, and photocopies and microfilm change it. Do not scale distances from the image.

**4. Parts and fields to record on import.**

| Field | Type | Class | Rule |
|---|---|---|---|
| File name, size, SHA-256 | text | meta | Keep the original bytes unchanged |
| Page count, width, height, bits per sample, compression, dpi | integer, text | meta | From the file. Bitonal Group 4 loses grey levels that would help with faint writing |
| Source office, book, page, instrument number, date recorded | text | meta | Usually a stamp on page 1; not in the TIFF header |
| Rotation and deskew angle | degrees | meta | Store as a view property; do not rewrite the image |
| Existing text layer | text | meta | A PDF may contain an earlier OCR layer. Treat it as unconfirmed |
| Text regions: page, box, raw text, confidence | record | meta | Boxes in pixels, origin top left |
| Course values | see next entries | raw (as record evidence) | Only after parsing |

Real cases met during this work, all in public PDFs:

| Case | Where | Handling |
|---|---|---|
| Two text layers; each line doubled and interleaved (`T3.he estate`) | [Saint Paul title commitment](https://www.stpaul.gov/sites/default/files/planning-economic-development/attachment-j-title-commitment-310-maria-ave-remediated.pdf) | Compare glyph positions; drop duplicates; else render the page and OCR it |
| Degree sign lost: `N. 6321' E.` stands for 63°21' | [BLM Alaska guidelines](https://www.az.blm.gov/surveys/Library/2012_Alaska_Field_Survey_Plat_and_Field_Notes__guidelines_2013_v2.pdf) | Do not split digits by guess without a flag; minutes < 60 and degrees <= 90 help, but are not proof |
| The left column (chains) is separated from its narrative line | same | Extract by position on the page, not by reading order |
| Missing minute mark or unit word: the course is misread or skipped | [Esri help](https://pro.arcgis.com/en/pro-app/latest/help/data/parcel-editing/extractcogofromdeeds.htm) | Show the unread text; count "thence" against parsed courses |

**5. Lost or ambiguous.** Ink colour, erasures and pencil notes are lost in bitonal scans. Digits 3/8, 1/7, 5/6 and the marks ' and " are weak points [unverified as a ranking; Esri names 8 read as 3]. Margin notes, later stamps and marginal releases mix with the text.

**6. Neutral model.** Image + metadata. Parsed values become parcel, linework and point with code and attributes. The model needs an extra object that it does not have: **evidence link** (value to page and box, status, person).

**7. Open readers.** libtiff, Apache PDFBox, pdf.js, Tesseract, Kraken, docTR, olmOCR; licences and state not checked here **[unverified]**.

**8. Public samples.** [BLM Turkeytown original survey plat page](https://www.blm.gov/eastern-states/public-room/map/turkeytown-original-survey-plat) and [E.O.C. Ord survey plat page](https://www.blm.gov/eastern-states/public-room/map/edward-otho-cresap-ord-survey-plat) (one PDF each, US government); [Becker County, Minnesota, plats online](https://www.beckercountymn.gov/dept/recorder/plats_online.aspx) (terms not stated there); [BLM Arizona township plats](https://www.az.blm.gov/surveys/Scanned_Survey_Plats/READ%20ME.pdf).

**9. Sources.** As linked, read 2026-12-24. A 1998 patent, [US 5,761,328](https://patents.google.com/patent/US5761328A/en), covers turning scanned survey text into vectors. Google Patents shows "Expired - Lifetime" and says that this is not a legal conclusion.

## Deed (conveyance document)

**Verdict:** partly specified (the parts are listed; there is no fixed layout or order, and state law decides the wording)

**1. Name, maker, versions.** Warranty deed, quitclaim deed, grant deed, deed of trust, easement deed and others. Written by lawyers, title companies and owners. No version.

**2. Specification and terms.** No common specification. Each state sets form and recording rules. The description inside may follow the [BLM Specifications for Descriptions of Land, 2017](https://www.az.blm.gov/surveys/Library/2017%20Specs%20for%20Desc%20of%20Land.pdf) (US government); private deeds are not bound by it.

**3. Container.** Paper or scan; sometimes a word-processor file. Units, basis of bearings and datum are given in words, or not at all.

**4. Parts and fields.** Names of the PRIA attribute are given where PRIA has one, so that a reader can fill one record from either source.

| Part | Fields | Class | PRIA 2.4.1 place |
|---|---|---|---|
| Recorder's stamp | instrument number, book/volume, page, date and time, county, state, fees, page count | meta | `RECORDING_ENDORSEMENT` |
| Caption or title | kind of document | meta | `PRIA_DOCUMENT/@RecordableDocumentType` |
| Return to, prepared by | names, addresses | meta | `PARTIES/_RETURN_TO_PARTY`, `_PREPARED_BY_PARTY` |
| Execution date and place | date, city, county, state | meta | `EXECUTION` |
| Grantor (gives), grantee (receives) | name, alias, capacity, marital status, address | meta | `GRANTOR`, `GRANTEE` |
| Consideration | amount or "ten dollars and other..." | meta | `CONSIDERATION` |
| Words of grant | verb: grant, convey, quitclaim | meta | none |
| Legal description | see the three description entries | raw (record evidence) | `_LEGAL_DESCRIPTION/@_TextDescription` |
| Being clause, source of title | earlier book/page or document number | meta | `RECORDABLE_DOCUMENT/_ASSOCIATED_DOCUMENT` |
| Clauses | exception, reservation, "subject to", easement granted along with | meta | none (free text) |
| Parcel number, street address | tax identifier, address | meta | `PARCEL_IDENTIFICATION`, `PARSED_STREET_ADDRESS` |
| Signatures, witnesses, notary | names, dates, commission | meta | `SIGNATORY`, `WITNESS`, `NOTARY` |
| Exhibits | "Exhibit A": often the real place of the description | raw | `EMBEDDED_FILE` pages |

The meaning of the clauses (BLM specifications):

| Word | Effect on the figure |
|---|---|
| Except / excepting | Cuts land out of the area just described: subtract a parcel |
| Reserving | The grantor keeps a right (for example minerals). The figure does not change |
| Subject to | An existing burden continues. The figure does not change; link the document |
| Augmenting clause, often "together with" [unverified wording] | Adds a right such as an access easement: a second figure of another kind |
| Meaning and intending | Clarifies the intent, usually by naming a source document |

BLM warns that writers have used "excepting and reserving" loosely. The program must therefore show the clause and ask, not decide.

Annotated excerpt, real, from BLM example 1:

```text
Reserving all minerals; except coal. Subject To a 66 foot wide road parcel,
Document No. 652, filed February 01, 1906, in the official records of Sherburne County, Minnesota.
```

`Reserving` = right kept (minerals); `except coal` limits the reservation, **not** the land; `Subject To` = burden with width 66 ft; `Document No. 652` + date + county = document reference.

**5. Lost or ambiguous.** Which exhibit governs; copied errors from older deeds; "more or less"; basis of bearings missing; ground or grid distance unstated; a description that includes land already sold ("less and except" lists).

**6. Neutral model.** Parcel (from the description), metadata (parties, recording data). Does not fit: legal right, exception, chain of title. Add a "document" object with typed links to other documents.

**7. Open readers.** None confirmed for whole deeds.

**8. Public samples.** County recorders publish deeds, but they contain personal data; I link none. Synthetic examples in the BLM specifications are safe for tests.

**9. Sources.** BLM specifications; PRIA schema (entry below).

## Metes-and-bounds description (with strip descriptions)

**Verdict:** specified here (regular forms; text outside the grammar must be shown to the user, never dropped)

**1. Name, maker, versions.** A description of land by courses around its boundary. Written by surveyors and lawyers since colonial times; read by title staff, surveyors and GIS staff. Plain text inside a deed, plat, commitment or exhibit.

**2. Specification and terms.** No binding national grammar. The main source here is [BLM Specifications for Descriptions of Land, revised 2017](https://www.az.blm.gov/surveys/Library/2017%20Specs%20for%20Desc%20of%20Land.pdf), a US government work. Definitions of call, course, bearing: [BLM Glossary](https://www.ntc.blm.gov/krc/uploads/538/BLM_Glossary.pdf). The grammar below is **my own formal version** of those rules and examples. Expired patent: see the scan entry.

**3. Container.** Text, any encoding. The signs vary: `°` or `deg`, `'` or `’` or `′`, `"` or `”` or `″` or two single quotes. Normalise a copy; keep the original. There is no coordinate order, because there are no coordinates. A bearing is always written north/south first, then east/west. The basis of bearings is a sentence, usually after the courses. The datum is mostly absent.

**4. Structure**

| Part | Marker words | Fields | Class |
|---|---|---|---|
| Caption (preamble) | "A portion of land situated in ...", "A parcel in ..." | aliquot part, section, township, range, meridian, county, state, plat | meta |
| Point of commencement | COMMENCING at, POC | tie object, monument | meta |
| Tie courses | THENCE ... to the POINT OF BEGINNING | course; **not** part of the figure | raw |
| Point of beginning | BEGINNING at, POINT OF BEGINNING, POB | object, monument, approximate position | meta |
| Course | THENCE, Thence, or a numbered list "the following four (4) courses" | direction, distance, along-call, to-call | raw |
| Curve course | "with said curve", "on the arc of a curve to the right" | radius, central angle, arc, chord, chord bearing, side | raw |
| Closing call | "to the POINT OF BEGINNING" | closes the figure | meta |
| Area | "containing 17.64 acres" | number, unit, "more or less" | reduced |
| Basis of bearings | "BASIS OF BEARINGS:" | bearing, line used, method, reference meridian | meta |
| Clauses | Reserving, Except, Subject To | see deed entry | meta |

"Raw" here means the value as recorded. Mathematically the courses are already reduced (horizontal, often adjusted) values.

### Grammar

Notation: `[x]` optional, `{x}` repeated, `|` or, letters in any case, white space free. Line breaks and page numbers are removed first.

```text
description  = [caption] , (commencing | beginning) , {tie} , {course} , closing , {area | basis | clause}
commencing   = "COMMENCING at" , object
beginning    = "BEGINNING at" , object
tie          = course , "to the POINT OF BEGINNING"          (* first arrival at the POB, after COMMENCING *)
course       = ("THENCE" | listno) , [along] , (line | curve) , {along} , [to] , [";" | "," | "."]
listno       = digits , ("." | ")")
line         = direction , [","] , {along} , ["a distance of" | "for"] , distance
direction    = quadrant | cardinal | azimuth
quadrant     = ns , degrees , "°" , [minutes , "'"] , [seconds , '"'] , ew
ns           = "North" | "South" | "N" ["."] | "S" ["."]
degrees      = digits | digits , fraction                    (* 24 1/2°, common for bearing trees *)
ew           = "East" | "West" | "E" ["."] | "W" ["."]
cardinal     = ["due"] , ("North" | "South" | "East" | "West" | "N." | "S." | "E." | "W.")
azimuth      = ["azimuth"] , degrees , "°" , [minutes , "'"] , [seconds , '"']
distance     = number , unit , {number , unit} , ["more or less"]
number       = digits , {"," , digits} , ["." , digits] | digits , fraction
fraction     = digits , "/" , digits                          (* 24 1/2 *)
unit         = "feet" | "foot" | "ft." | "chains" | "chs." | "ch." | "links" | "lks." | "lk."
             | "rods" | "poles" | "perches" | "varas" | "miles" | "yards" | "meters"
curve        = "curve" , ["to the" , side] , {curvepart}
side         = "right" | "left" | "concave" , compassword
curvepart    = "radius of" , distance | "central angle of" , dms | "arc distance of" , distance
             | "arc length of" , distance | "chord" ["bears"] , direction , [","] , distance
             | "tangent" , distance | "non-tangent" | "tangent"
along        = ("on" | "along" | "with" | "parallel with" | "crossing") , object
to           = "to" , object
object       = monument | lineobject | cornername | adjoiner | water | freetext
closing      = "to the" , ("POINT OF BEGINNING" | "place of beginning" | "true point of beginning")
area         = ("containing" | "contains" | "aggregate") , number , ("acres" | "square feet" | "hectares") , ["more or less"]
```

`due`, `yards`, `true point of beginning`, `concave` + direction as the only side statement, and azimuth directions are common forms that I add **[unverified]** against BLM text.

Rules for the reader:

1. Degrees 0-90, minutes 0-59, seconds < 60. Otherwise the course is an error, not a value.
2. Azimuth from north, clockwise, for quadrant angle a: NE = a; SE = 180 - a; SW = 180 + a; NW = 360 - a.
3. Mixed units inside one distance add up: `4 chs. 20 lks.` = 420 links.
4. The unit may change from course to course. Never carry the unit forward silently.
5. Everything between two recognised items is kept as free text of that course.
6. "Thence" without a parsed line or curve is a **reported failure**.
7. A second `BEGINNING` or a new "Parcel" / "Tract" heading starts a new figure.
8. Do not reverse, reorder or balance the courses.

### Curves

With radius R, central angle D (radians), arc L, chord C, tangent length T:

`L = R x D`; `C = 2 R sin(D/2)`; `T = R tan(D/2)`; chord azimuth = entry azimuth + D/2 (right) or - D/2 (left); exit azimuth = entry azimuth + D (right) or - D (left).

| Given | Result |
|---|---|
| Two of R, D, L, C, T | The rest follow. R and C give two solutions (D below or above 180°): ask |
| Three or more | Check each against the others; report the difference; never average |
| Tangent curve | Entry azimuth = azimuth of the course before |
| Non-tangent curve | The chord bearing, or the radial bearing, must be given; else not solvable |
| "Curve to the right" missing | Side unknown unless "concave southwesterly" or both tangents decide it |
| Degree of curve | FGDC allows the arc and the chord definition, each on 100 ft. Arc: R = 5729.58 / degrees. Chord: R = 50 / sin(degrees/2). Ask which one |

### Units

| Unit | Definition | Metres | Source |
|---|---|---|---|
| Chain | 100 links = 66 US survey feet = 4 rods | 20.11684023 | BLM specifications |
| Link | 1/100 chain | 0.2011684023 | BLM specifications |
| Rod = pole = perch | 25 links = 16.5 US survey feet | 5.02921006 | BLM specifications, computed |
| US survey foot | 1 m = 39.37 inches exactly | 0.3048006096 | BLM specifications |
| International foot | exact | 0.3048 | BLM specifications |
| Mile | 80 chains | 1609.347 | computed |
| Vara, Texas | 33 1/3 inches; the same section sets 1 m = 39.37 inches | 0.846668 | [Texas Nat. Res. Code 21.077](https://texas.public.law/statutes/tex._nat._resources_code_section_21.077) |
| Vara, California and others | Differs by state; California 33 inches **[unverified]** | unknown | [FGDC v1.4](https://fgdc.gov/standards/projects/cadastral/cadastral-data-standard-v1-4.pdf/@@download/file) lists California, Texas and Louisiana varas as separate units, without values |
| Arpent | An area; the side of a square arpent was also used as a length. Differs by state | unknown | [BLM Manual 1973](https://www.ntc.blm.gov/krc/system/files/legacy/uploads/14408/Manual_of_instructions_1973.pdf) |
| Acre | 10 square chains = 43,560 sq ft | 4046.8726 m2 | BLM specifications |

Use the US survey foot for old records unless the document says otherwise. The difference is 2 parts per million: 0.01 ft in 5,000 ft.

### Calls: what the course runs along and to

| Type of call | Example words | Fields to keep |
|---|---|---|
| Natural monument | "to the left bank of the ... River", "to a spruce, 8 ins. diam." | kind, name, size |
| Artificial monument | "to a 1/2 inch diameter iron pipe with cap marked R.L.S. 1516" | material, size, cap text, set or found, height above ground |
| Record monument, adjoiner | "identical with the west line of the parcel described in Document No. 1718" | document number, date, line named |
| Corner of the public survey | "to the north 1/16 section corner of sections 21 and 22" | corner name, sections |
| Line object | "to the center line of a 66 foot wide road" | line kind, width, document |
| Water | "at the line of ordinary high water", "thence downstream with the meanders" | water line kind; the boundary may move (ambulatory) |
| Passing call | "At 4.20 chs., Windy Creek" | distance along the course, object |
| Adjoiner by name | "to the land of ..." | name, source |

A call is stronger evidence than a number in many cases, but the order of control is state law and a surveyor's judgment. The importer must **store the call next to the numbers** and must not apply an order of priority itself. Along a water boundary, BLM states that meander courses serve closure and area, while the ownership goes to the water line: mark such courses `meander`, not `boundary`.

### Excerpts, checked

**Excerpt A.** Real, shortened at `[...]`; BLM example 1.

```text
COMMENCING at the corner of sections 15, 16, 21, and 22, marked with a 3 inch diameter iron pipe with cap marked R.L.S. 910, [...]
THENCE, South 00° 16' 00" West, on the line between sections 21 and 22, [...] a distance of 867.90 feet to the center line of a 66 foot wide road parcel [...] and the POINT OF BEGINNING [...];
THENCE, South 00° 16' 00" West, continuing on the section line, a distance of 450.78 feet to the north 1/16 section corner [...];
THENCE, South 89° 54' 41" West, [...] a distance of 1325.26 feet to the northeast 1/16 section corner of section 21 [...];
THENCE, North 00° 12' 00" East, [...] a distance of 823.02 feet to the center line [...];
THENCE, along the center line of said road parcel [...] the following four (4) courses and distances:
1. South 78° 48' 00" East, a distance of 462.00 feet to a 1/2 inch diameter iron pipe for a point of curvature to the right, concave southwesterly,
2. With said curve through a central angle of 42° 57' 00", having a radius of 419.43 feet, an arc distance of 314.42 feet to a 1/2 inch diameter iron pipe,
3. South 35° 51' 00" East, a distance of 327.16 feet [...],
4. North 70° 20' 02" East, a distance of 447.26 feet [...] being the POINT OF BEGINNING, containing 17.64 acres of land.
BASIS OF BEARINGS: South 00° 16' 00" West, [...] by solar observation, referenced to the true meridian.
```

| Course | Azimuth | Length ft | Role |
|---|---|---|---|
| tie | 180.2667° | 867.90 | commencement to POB; left out of the figure |
| 1 | 180.2667° | 450.78 | line |
| 2 | 269.9114° | 1325.26 | line |
| 3 | 0.2000° | 823.02 | line |
| 4 | 101.2000° | 462.00 | line, entry tangent |
| 5 | 101.2000° to 144.1500° | arc 314.42 | R x D = 314.41; "concave southwesterly" agrees with right |
| 6 | 144.1500° | 327.16 | equals the exit tangent |
| 7 | 70.3339° | 447.26 | line to POB |

Computed: misclosure under 0.01 ft in 4,150 ft. Area = 17.504 acres (polygon on chords) + 0.138 (segment outside the chord) = 17.642; the text says 17.64. A program that leaves out the curve segment gets 17.50 and would report a false error.

Trap in this text: an early regular expression also has to skip `3 inch`, `66 foot` and `1/2 inch`. A distance counts only if it follows a direction.

**Excerpt B.** BLM example 2 (Seward Meridian, Alaska), courses only: S. 25°43' W. 1900 ft; S. 57°30' W. 3000; S. 32°30' E. 830; N. 57°30' E. 4000; N. 25°43' E. 1650; N. 34°17' W. 550; S. 85°38' W. 871.6 to the POB; 121.66 acres. The text also has "Corner No. 2 of U.S. Survey No. 999 bears N. 26°59' W., a distance of 327.6 feet": a **side tie**, not a course, because it has no THENCE.

Computed: misclosure 2.00 ft (1.99 east, 0.13 north) in 12,802 ft, 1 in 6,400; area 121.68 acres.

Quadrant test: I changed the quadrant of each course in turn. The smallest misclosure was 133 ft (course 7, SW to NW), so in this figure closure finds every single quadrant error. **It cannot find** errors in the tie, in the basis of bearings, or two errors that cancel (same digit wrong in two opposite parallel sides).

**Excerpt C, strip.** BLM example of a 100-foot strip; the centre line is described, the end is a POINT OF TERMINATION: `North 40° 56' West ... 1468 feet`, then `North 65° 06' West ... 395 feet, more or less`. Area = 100 x 1863 / 43,560 = 4.277; the text says 4.28 acres. Do not test a strip for closure. Strip fields: width, position of the described line (centre by default), start, end, and "sidelines lengthened or shortened" to meet the boundaries.

**Excerpt D, mixed units.** Example text that the [MISMO viewer](https://modelviewers.pilotfishtechnology.com/modelviewers/MISMO/model/Format.MESSAGE.DEAL_SETS.DEAL_SET.DEALS.DEAL.ASSETS.ASSET.OWNED_PROPERTY.PROPERTY.LEGAL_DESCRIPTIONS.LEGAL_DESCRIPTION.PARSED_LEGAL_DESCRIPTION.UNPLATTED_LANDS.UNPLATTED_LAND.html) shows for metes and bounds: "... West 105.495 feet; thence South 98 feet; thence West 60 feet; thence South 34 feet; thence East 10.03 rods; thence North 8 rods to the point of beginning." 10.03 rods = 165.495 ft = 105.495 + 60; 8 rods = 132 ft = 98 + 34. It closes exactly, and only if units are read per course.

**5. Lost or ambiguous.** Reference meridian (true, grid, magnetic, assumed; year of a magnetic bearing); ground or grid; horizontal or slope in old surveys; US or international foot; precision ("1900 feet" may be +/- 1 or +/- 50); side and tangency of curves; "more or less"; which value wins when the call and the number differ. BLM states that a PLSS line has a constant bearing (it is not a geodesic) and that a grid bearing equals the true one only at the central meridian.

**6. Neutral model.** Parcel, linework (line, arc), point with code and attributes (called monuments), metadata (basis, source). Record courses can feed "direction/angle set" and distance only as **record** observations with their own status. Does not fit: calls, tie role, clause, ambulatory boundary, record against measured value.

**7. Open readers.** No maintained open parser confirmed. ArcGIS Pro has a closed one (English US deeds). Unknown: others.

**8. Public samples.** The BLM specifications hold many worked descriptions (public). [Colonial Virginia land grants code and data](https://github.com/ryanmio/colonial-virginia-llm-geolocation) (licence not checked).

**9. Sources.** As linked, read 2026-12-24.

## Lot and Block description

**Verdict:** specified here

**1. Name, maker, versions.** Also "platted land" or "subdivision description". Points to a recorded plat instead of giving courses.

**2. Specification and terms.** BLM specifications 2017 (link above) list the needed parts. No fees.

**3. Container.** Text. No units, no coordinates: all geometry is in the plat.

**4. Fields**

| No. | Field | Type | Class | PRIA attribute (`PLATTED_LAND`) | MISMO 3.4 name |
|---|---|---|---|---|---|
| 1 | Lot, parcel or unit | text, may be "11A" or a list or range | meta | `PropertyLotIdentifier`, `_UnitNumberIdentifier` | PlatLotIdentifier, PlatUnitIdentifier |
| 2 | Block, if any | text | meta | `PropertyBlockIdentifier` | PlatBlockIdentifier |
| 3 | Plat name | text | meta | `PlatName`, `PropertySubdivisionIdentifier` | PlatName |
| 4 | Recording: book/file/volume, page, document number, date, office | text, date | meta | `RecordedDocumentBook`, `RecordedDocumentPage`, `_PlatInstrumentIdentifier` | PlatBookIdentifier, PlatPageIdentifier, PlatInstrumentIdentifier |
| 5 | County, state | text | meta | in `_IDENTIFICATION` as FIPS codes | elsewhere |
| 6 | Partial-lot words | "the West 12 1/2 feet of" | raw | `_AdditionalParcelDescription` (use is my reading) | none |

```text
lotblock  = part , {("and" | ",") , part} , [","] , [block ,] platname , {recording} , county , state
part      = [partial , "of"] , ("Lot" | "Lots" | "Parcel" | "Tract" | "Unit" | "Outlot") , idlist
partial   = "the" , (side , distance | fraction , ["interest"] | "part lying" , freetext)
side      = "North" | "South" | "East" | "West" | (two sides, for example "Northeasterly")
idlist    = id , {("," | "and" | "&") , id | ("thru" | "through" | "to" | "-") , id}
block     = "Block" , id
recording = ("Book" | "File" | "Volume" | "Cabinet") , id , "," , "page" , id | "Document No." , id | "recorded" , date
```

Real excerpts:

| Text | Reads as |
|---|---|
| `Lot 2, Block R, Bandy Subdivision in Book 99, page 10 of official records recorded May 9, 1998, Document No. 10225, El Dorado County, Missouri.` (BLM) | lot 2; block R; plat Bandy Subdivision; book 99; page 10; recorded 1998-05-09; document 10225; county; state |
| `Lot 101, Tidelands Subdivision, recorded in File 73, page 23 of County Surveyor Records, dated August 1, 2001, Document No. 555555, Lincoln County, State of California.` (BLM) | lot 101; no block; file 73; page 23; office County Surveyor; dated 2001-08-01 (not "recorded"); document 555555 |
| `Lot 11 and the West 12 1/2 feet of Lot 12, Dougan Brothers Subdivision of Block 14, Potter Highlands, City and County of Denver, State of Colorado` ([Denver title commitment](https://www.denvergov.org/media/denverapps/planreview/2025-ENCROACHMENT-0000164%20-%20Tier%20III%20-%202535%20W%2035th%20Ave%20Garage/c_2025Encroach164_TitleCommitment-001.pdf)) | part 1: lot 11 whole; part 2: strip 12.5 ft on the west side of lot 12; plat "Dougan Brothers Subdivision of Block 14, Potter Highlands": **Block 14 belongs to the plat name**, it is not the block of the lots |

**5. Lost or ambiguous.** Replats with the same name; vacated streets that later belong to the lot; plat amended after the deed; "West 12 1/2 feet" measured at right angles or along the lot line; `Lots 1-3` range or lot number.

**6. Neutral model.** Parcel with a reference to a plat (metadata). Geometry stays empty until the plat is entered.

**7. Open readers.** None confirmed. PRIA and MISMO XML carry the parsed fields.

**8. Public samples.** The three above.

**9. Sources.** As linked, read 2026-12-24.

## PLSS aliquot description (township, range, section)

**Verdict:** specified here

**1. Name, maker, versions.** Public Land Survey System descriptions; rules by BLM (before 1946 the General Land Office [unverified date]). Used in 30 states [unverified number].

**2. Specification and terms.** BLM specifications 2017, US government. Free.

**3. Container.** Text. The reference is a principal meridian and base line, not a datum. Coordinates come from BLM's PLSS data (family 5).

**4. Fields and grammar.** All fields are class meta; the stated acreage is reduced.

| Field | Form | Notes |
|---|---|---|
| Principal meridian | name | Must be stated: the same township numbers exist under several meridians |
| State | name | |
| Township | `T. 4 N.` / plural `Tps. 1 thru 4 S.` | number, half or quarter, N or S |
| Range | `R. 20 E.` / plural `Rs. 6 thru 9 E.` | number, half or quarter, E or W |
| Section | `sec. 15` / `secs. 1, 2 and 3` | 1-36, numbered from the north-east corner, west along the first row, east along the second, and so on |
| Aliquot part | `NE1/4SW1/4` | halves and quarters, no spaces inside |
| Lot | `lots 4 thru 7` | government lots: irregular, area only from the plat |
| Tract | `tract 37` | numbered from 37, so as not to clash with sections |
| Qualifier | unsurveyed, partly unsurveyed, excepting ..., that portion ... | free text |
| Area | "contains" (one piece) / "aggregate" (separate pieces) | acres |

```text
plss      = meridian , "," , state , township , "," , range , "," , sectionlist , {area}
township  = ("T." | "Tps.") , numlist , ("N." | "S.")
range     = ("R." | "Rs.") , numlist , ("E." | "W.")
section   = ("sec." | "secs.") , numlist , ["," , partlist]
partlist  = part , {("," | ", and" | "and") , part}
part      = aliquot | ("lot" | "lots") , numlist | "tract" , number | qualifier
aliquot   = piece , {piece}                    (* at most four; NO separator *)
piece     = ("NE" | "NW" | "SE" | "SW") , "1/4" | ("N" | "S" | "E" | "W") , "1/2"
numlist   = num , {("," | "and") , num | "thru" , num}
num       = digits , [("1/4" | "1/2" | "3/4")]
```

**The comma rule decides the area.** Without a comma, read "of the"; with a comma, read "and the".

| Text | Meaning | Acres in a regular 640-acre section |
|---|---|---|
| `NE1/4SW1/4SE1/4` | NE quarter of the SW quarter of the SE quarter | 10 |
| `NE1/4, SW1/4, SE1/4` | three quarters | 480 |

Evaluate **from right to left**: start with the section as the unit square (0,0)-(1,1), x east, y north; the last piece cuts first.

```text
box = (0,0,1,1)
for piece in reversed(pieces):          # NE = right half and upper half; N = upper half; and so on
    box = sub-rectangle of box for piece
area = 640 * width * height
```

Then map the unit square to the real four section corners. In law, quarter lines run between the actual quarter corners, so a real section is not a square: use the corner positions, and the plat's areas, where they exist.

Excerpt (BLM), checked: `Mount Diablo Meridian, Nevada T. 4 N., R. 20 E., sec. 15, NW1/4, NE1/4SE1/4SW1/4, and NW1/4SE1/4. The areas described aggregate 210 acres.`

| Part | Box | Acres |
|---|---|---|
| `NW1/4` | (0, 0.5)-(0.5, 1) | 160 |
| `NE1/4SE1/4SW1/4` | (0.375, 0.125)-(0.5, 0.25) | 10 |
| `NW1/4SE1/4` | (0.5, 0.25)-(0.75, 0.5) | 40 |
| Sum | | 210, as stated |

More forms from BLM: `Tps. 1 thru 4 S., Rs. 6 thru 9 E.` = 16 townships; `T. 160 N., R. 66 W., sec. 6, lots 4 thru 7, SE1/4NW1/4, and E1/2SW1/4` = a normal section 6, where the north and west edges take the irregular lots.

Traps:

- `R. 101/2 W.` in extracted text is 10 1/2, not 101/2: a superscript or space was lost. A range above about 100 with a fraction is suspect.
- `W1/2W1/2` : BLM calls a half of a half in the same direction ambiguous. It should be written as quarters. Parse and warn.
- Older deeds write `the N 1/2 of the NE 1/4`, `NE/4`, `NENE`, `N2NE`. Accept them and rewrite. FGDC lists `NENE`, `N2NE`, `S2` as designators.
- BLM Oregon codes write 35 1/2 South as `035-2S`, and ranges 32 1/2 and 32 3/4 East as `032-2E` and `032-3E` ([page](https://www.blm.gov/or/landrecords/landsurvey/gSrvy1.php)).
- Lots are not aliquot parts. `lot 4` never has an area by rule.

**5. Lost or ambiguous.** Meridian missing; comma lost by OCR (10 against 480 acres above); fractional and resurveyed sections; duplicate townships.

**6. Neutral model.** Parcel and metadata; the corners become point with code, positions from control data. Does not fit: "aliquot of", a rule that gives geometry only with other data.

**7. Open readers.** [pyTRS](https://github.com/JamesPImes/pyTRS): Python parser. Its "Modified Academic Public License" allows noncommercial use only; commercial use needs a separate licence. **Not usable in a sold product without that.** The grammar above is enough to write an own one.

**8. Public samples.** BLM specifications (many); [Wisconsin SCO](https://www.sco.wisc.edu/glo/) for sections in use.

**9. Sources.** BLM specifications; BLM Oregon page; pyTRS and its [licence](https://raw.githubusercontent.com/JamesPImes/pyTRS/master/LICENSE.txt); read 2026-12-24.

## Recorded plat (subdivision plat, record of survey)

**Verdict:** partly specified (parts and checks are listed; a plat is a drawing without a file layout, and each state and county sets its own rules)

**1. Name, maker, versions.** Subdivision plat, short plat, condominium plat, record of survey, certified survey map. Drawn by a licensed surveyor, approved by local bodies, recorded by the county.

**2. Specification and terms.** State statute and local checklist. Read here: the [Clackamas County, Oregon, subdivision plat checklist](https://dochub.clackamas.us/documents/drupal/ac700f97-0a54-4154-8bf3-c994c83a72ea) (form SU-0031-1, 2017) as a real local example, the [BLM Alaska plat guidelines](https://www.az.blm.gov/surveys/Library/2012_Alaska_Field_Survey_Plat_and_Field_Notes__guidelines_2013_v2.pdf) for federal plats, and the 2026 ALTA/NSPS standards (next entry). Other places differ.

**3. Container.** Mylar or paper, scanned to TIFF or PDF; sometimes the CAD file or LandXML exists at the surveyor (family 3). Distances usually in feet to 0.01 (the Oregon checklist asks for it); on BLM plats in **chains without a unit**, on BLM townsite plats in feet. Coordinate system: in the basis of bearings note; state plane coordinates and a combined factor only on some plats.

**4. Parts and fields**

| Part | Fields | Type, unit | Class |
|---|---|---|---|
| Title block | plat name; replat of; quarter section, township, range; city, county, state; date of survey; sheet n of m; project number | text, date | meta |
| Surveyor | name, licence number, business, address, seal, signature, date | text | meta |
| Scale and north | scale in words, scale bar, north arrow | ratio | meta |
| Basis of bearings | line held, its bearing, source record or projection and zone, monuments held | text, dms | meta |
| Legend | symbol to meaning (found, set, calculated) | table | meta |
| Boundary lines | bearing, distance, record value in brackets with its source | dms, ft | raw (as recorded; often adjusted) |
| Lot lines | as above; often a bearing only once for parallel lines | dms, ft | raw |
| Curve table | id (C1), radius, delta, arc, chord bearing, chord, sometimes tangent | ft, dms | raw + reduced (redundant) |
| Line table | id (L1), bearing, distance | dms, ft | raw |
| Monuments | symbol, material, size, cap text, found/set, date, reference | text | raw |
| Lots | lot number, block, area | text, sq ft or acres | meta + reduced |
| Streets, easements | name, width, purpose, holder, document number | text, ft | meta |
| Ties | initial point, tie to a government or plat corner | bearing, distance | raw |
| Coordinates (where given) | N, E, point number, zone, epoch, factor | ft or m | coordinate |
| Notes, restrictions | text, document numbers | text | meta |
| Certificates | surveyor; owner's declaration and dedication; notary; lender consent; planning; county surveyor; assessor or tax; recorder | text, names, dates | meta |
| Recording data | book, page, document number, time | text | meta |

Checks that the Oregon checklist itself makes, and that a program can repeat: perimeter closes; every lot closes; easements can be placed; each curve has five parts (radius, delta, length, chord length, chord bearing); non-tangent curves carry radial bearings; partial distances add up to the totals; plat boundary equals the certificate text.

Steps for a semi-automatic reader: (1) user sets sheet and scale; (2) read the curve and line tables first, since each curve row checks itself; (3) find labels `C12`, `L5` and direct bearing/distance labels, in any rotation; (4) the **user** connects each label to a line; (5) close each lot; (6) compare areas; (7) show every value that no check has covered.

Excerpt: constructed example of a curve-table row, `C1 | 419.43 | 42°57'00" | 314.42 | S 57°19'30" E | 307.10`, built from BLM example 1. Radius 419.43; delta; arc (computed 314.41); chord bearing = S 78°48' E turned right by half the delta; chord = 2 x 419.43 x sin(21°28'30").

BLM plat rules that change the reading (Alaska guidelines):

| Rule | Effect on a reader |
|---|---|
| Distances are in chains unless stated | A bare `40.00` is 2,640 ft |
| Bearing stands before (or above) the distance | Pairs the labels |
| NORTH, SOUTH, EAST, WEST spelled in capitals for cardinal lines | Must parse as a bearing |
| Townsite: `N. 36°47' W., 478.33 (7.2474 chs.)` | Feet first, chains in brackets: 478.33 / 66 = 7.2474, a built-in check |
| Distances in brackets may also be record or protracted-lot distances | Needs the legend |
| Solid line surveyed, dashed line protracted | Different status |
| A witness corner does not stop the measurement | The line runs on to the true corner |

**5. Lost or ambiguous.** Which end a bearing starts from (N..E or S..W of the same line); "same as opposite line" left to the reader; exaggerated details not to scale; record and measured values mixed; ditto marks; ground/grid; later correction affidavits are separate documents.

**6. Neutral model.** Parcel, linework, point with code and attributes, control coordinate (without uncertainty in most cases), metadata, image. Does not fit: easement rights, certificates, record/measured pairs (need two values per line).

**7. Open readers.** None found that reads a plat drawing whole.

**8. Public samples.** [Becker County, Minnesota](https://www.beckercountymn.gov/dept/recorder/plats_online.aspx); [Jackson County, Oregon, survey index map](https://jacksoncountyor.gov/departments/surveyor/surveyor_index_map.php). Terms not stated on these pages.

**9. Sources.** As linked, read 2026-12-24. [US 5,761,328](https://patents.google.com/patent/US5761328A/en): Google Patents lists it as expired.

## ALTA/NSPS Land Title Survey (2026 standards)

**Verdict:** partly specified (what the plat must contain; no file layout exists)

**1. Name, maker, versions.** "Minimum Standard Detail Requirements for ALTA/NSPS Land Title Surveys", by the American Land Title Association and the National Society of Professional Surveyors. In force: **2026 edition, effective 23 February 2026**; it replaces the 2021 edition. Surveys contracted earlier may follow the 2021 text (I could not open that text).

**2. Specification and terms.** Free PDF, for example [at the Oklahoma licensing board](https://oklahoma.gov/content/dam/ok/en/pes/documents/publications/2026_OFFICIAL_FINAL_PDF_ALTA.pdf). Copyright of the associations; the certification wording must be used as given.

**3. Container.** PDF or paper, sheet at least 8 1/2 x 11 inches. Dimensions are **horizontal ground distances** unless noted.

**4. Parts and fields**

| Section | Content | Class |
|---|---|---|
| 3.E | Relative Positional Precision (RPP): the semi-major axis, at 95%, of the error ellipse of the line between adjacent corners. Allowed: 2 cm (0.07 ft) + 50 ppm | reduced (quality) |
| 4 | Records to be given to the surveyor: record description, title commitment, easements, adjoiner deeds | meta |
| 5 | Fieldwork: monuments (place, size, character, type), access, lines of possession, buildings, utilities, cemeteries, water features | raw |
| 6.B | Record description; a new one with a note why; POB/POC; all directions and distances of the record description; record against measured; curve data for closure; basis of bearings and its difference from the record; gaps and overlaps with adjoiners; title commitment source and date | raw, reduced, meta |
| 6.C | Easements and other title matters: listed with record document and whether they lie on the land, touch it, can be placed, and so on | meta |
| 6.D | Scale, north arrow, legend, vicinity map, project number, surveyor's name, licence, seal, contacts, revisions, sheet numbers, caption | meta |
| 7 | Certification: parties, Table A items used, date of fieldwork, date of plat, signature | meta |

Table A (optional items), short names: 1 monuments, 2 address, 3 flood zone, 4 area, 5 vertical relief, 6 zoning, 7 building size and height, 8 features, 9 parking, 10 party walls, 11 underground utilities, 12 government requirements, 13 adjoiner names, 14 distance to nearest intersecting street, 15 imagery, 16 earth moving, 17 right-of-way changes, 18 off-site easements, 19 liability insurance, 20 **new in 2026:** table of possible encroachments and conditions, 21 negotiated.

Test for the tool: for a line of length S metres, limit = 0.02 + 0.00005 x S. For 1,000 ft (304.8 m): 0.0352 m = 0.116 ft. It applies to *measured* lines and needs the covariance of both corners from the adjustment; a CSV of coordinates cannot prove it.

**5. Lost or ambiguous.** RPP values themselves are seldom printed. Which edition a survey follows: read the certification.

**6. Neutral model.** As for the plat; RPP fits "control coordinate with uncertainty" only if the covariance **between** the points is kept. Does not fit: title-exception table (link to Schedule B-II numbers).

**7. Open readers.** None found.

**8. Public samples.** Not collected; two opened title commitments below show the other half. Unknown count.

**9. Sources.** As linked; [ALTA news of the changes](https://alta.org/news-and-publications/news/20251125-Key-Updates-to-the-2026-ALTANSPS-Land-Title-Survey-Standards); read 2026-12-24.

## BLM/GLO survey plats and field notes

**Verdict:** partly specified (modern BLM field-note text can be parsed with the tables below; the old handwritten notes need people)

**1. Name, maker, versions.** Official records of the US rectangular and special surveys: General Land Office, later the Bureau of Land Management. Rules: Manual of Surveying Instructions, editions of 1890, 1894, 1973 and others; the 2009 edition is the current one ([errata](https://muleapi.blm.gov/sites/default/files/Errata.pdf)). I read the [1973 Manual](https://www.ntc.blm.gov/krc/system/files/legacy/uploads/14408/Manual_of_instructions_1973.pdf); the 2009 file is too large for my limits and was not read.

**2. Specification and terms.** US government. The [BLM land records page](https://www.blm.gov/services/land-records/glo) says that a new system started on 13 July 2026, with more than five million title records, and with plats and field notes back to 1810; no account is needed. The [2026 privacy assessment](https://www.doi.gov/sites/default/files/documents/2026-08/gloras-piasanitized-publication.pdf) gives more than 12 million records. Download file format and any API of the new system: **unknown** (the site is a JavaScript application, and I could not read its help).

**3. Container.** Images of bound books and plats; modern notes are typed text in PDF. Units: chains and links, **true horizontal distance** (slope reduced); feet in townsite and mineral surveys. Bearings: from the true meridian; earlier ones by compass. The 1973 Manual reports that the 1890 edition banned the needle, except for subdividing and meandering, and that the 1894 edition required the true meridian. Magnetic declination is written in the notes and on the plat. No coordinates in old notes.

**4. Structure of a field-note page (modern form)**

| Part | Content | Class |
|---|---|---|
| Page title | survey name, township, or lot | meta |
| Introductory statement | history, instruments, how direction was found, who and when | meta |
| Left column "Chains" | distance **from the start of the current line**, cumulative, 0.01 chain | raw (reduced to horizontal) |
| Right column | narrative at that distance | raw |
| Line heading | bearing and the corners, "N. 89°55' E., on line 2-3, Lot 2" | raw |
| Corner description | monument set or found, marks, accessories | raw |
| Meander list | bearing and distance pairs along the water | raw |
| Certificates | surveyor, approval, transcript | meta |

```text
line      = direction , "," , ["on line" , id , "-" , id] , narrative
entry     = [chains] , text
meander   = direction , "," , number , "chs." , ["At" , ("end of course" | number , "chs.") , "," , text]
arc       = "on the arc of a circular curve to the" , side , ", having a radius of" , number , "chs., long chord bears" ,
            direction , "," , number , "chs. dist."
tree      = "A" , species , "," , number , "ins. diam., bears" , direction , "," , number , "lks. dist." , [", mkd." , marks]
monument  = ("Set" | "Drive") , "a" , kind , {"," , size} , ", with brass cap mkd." , capmarks
refmon    = "A" , kind , {"," , size} , "for a reference monument, bears" , direction , "," , number , "lks. dist."
```

Real lines (BLM Alaska guidelines, sample notes of U.S. Survey No. 8689), read with the grammar:

| Text | Reads as |
|---|---|
| `N. 81°08' E., 4.04 chs.` | meander course; azimuth 81.1333°; 4.04 ch = 266.64 ft |
| `East, 5.50 chs. At 4.20 chs., Windy Creek, 25 lks. wide, 2 ft. deep, course N. 15° E.` | course due east, 5.50 ch; passing call at 4.20 ch; width 16.5 ft; the depth is in **feet**; "course" is the direction of the stream, not a boundary course |
| `on the arc of a circular curve to the right, having a radius of 16.50 chs., long chord bears N. 44°45' E., 9.832 chs. dist.` | R and C given: D = 34.668°, arc = 9.984 ch. The next course in the sample is N. 62°05' E. = 44°45' + 17°20': the exit tangent agrees with half of D |
| `A spruce, 8 ins. diam., bears N. 50° E., 27 lks. dist., mkd. C2 L2 S8689 BT.` | bearing tree: diameter 8 in, azimuth 50°, 17.82 ft from the corner; marks: corner 2, lot 2, survey 8689, BT |
| `bears S. 24 1/2° E., 15 lks. dist., mkd. X BO on the NW face` | bearing object; fraction of a degree |

Meander example (Lot 3): five courses, N80°05'W 5.30, S32°18'W 4.22, S75°20'E 4.85, N85°45'E 10.50, N68°01'W 8.29 chs., around an island. Computed misclosure: 0.001 chain in 33.16 chains, so the five courses close.

Abbreviations needed (1973 Manual, section 8-11, and the Alaska guide): A. acres; bdy. boundary; ch., chs. chain(s); lk., lks. link(s); cor. corner; decl. declination; diam. diameter; dist. distance; ins. inches; lat. latitude; mer. meridian; mkd. marked; sec. section; T., Tps., R., Rs.; Bl. or Blk. block; L lot; MS mineral survey; USLM location monument; USMM mineral monument. On caps and trees: BT bearing tree, BO bearing object, WC witness corner, MC meander corner, AMC auxiliary meander corner, RM reference monument.

Terms that change the geometry ([glossary](https://www.ntc.blm.gov/krc/uploads/538/BLM_Glossary.pdf)): *random line* and *falling* (a trial line and its miss: the true line is then computed back); *witness corner* (monument **not** at the corner; use its bearing and distance); *closing corner*; *mean bearing*; *true line*.

Traps: the Chains column starts again at 0 for each line; a corner at 40.00 or 80.00 is a count of chains, not feet; in PDF text the column is pulled away from its narrative; early southern notes use "perches"; the pole is 25 links.

**5. Lost or ambiguous.** The page's column link; the instrument's true error; whether a tie is to the witness or the true corner; copies ("transcripts") differ from the originals.

**6. Neutral model.** Direction and distance as record observations; point with code and attributes (corner, accessories, trees); linework (meanders); image. Does not fit: passing calls on a line, accessories as ties of a corner, random/true line pairs.

**7. Open readers.** None found for the text.

**8. Public samples.** [WIGLOSR, Wisconsin](https://www.sco.wisc.edu/glo/): 180,000 survey points and 450,000 trees typed from the notes, geodatabase and GeoPackage, 196 MB (licence not stated on the page). Its bearings are cut to whole degrees, so it is not a truth set for minutes. [BLM Oregon/Washington plats and notes by township](https://www.blm.gov/or/landrecords/landsurvey/gSrvy1.php). [BLM GLO records](https://www.blm.gov/services/land-records/glo). [Minnesota field notes](https://mngeo.mn.gov/chouse/GLO/fieldnotes/index.html) (not opened).

**9. Sources.** As linked, read 2026-12-24. Published accuracy for reading GLO handwriting by machine: **none found**.

## Title commitment (ALTA form)

**Verdict:** partly specified (the 2021 form's parts are complete here; issuers change numbering and layout, and I tested against two issued documents only by reading)

**1. Name, maker, versions.** ALTA Commitment for Title Insurance, 2021 v. 01.00 (07-01-2021), by the American Land Title Association; still the listed active form on the [ALTA forms page](https://www.alta.org/policy-forms/). A 2016 form and a short form exist. Issued by title insurers and agents; read by lenders, lawyers and the land surveyor. PDF.

**2. Specification and terms.** Form text: [Florida regulator's copy](https://floir.gov/docs-sf/property-casualty-libraries/title-insurance-2021-forms/alta-commitment-2021.pdf). Copyright ALTA; use of the **form** is limited to ALTA licensees and members. Reading data out of an issued commitment is a different act, but the tool must not produce the form. Counsel should confirm.

**3. Container.** PDF from the title company's system, mostly with real text; sometimes scanned. No units or coordinates outside the legal description. A copyright and "This page is only a part of a 2021 ALTA Commitment" footer stands on **every page** and cuts lists in two: delete it first.

**4. Parts and fields**

| Part | Item | Fields | Class |
|---|---|---|---|
| Transaction Identification Data | | issuing agent, issuing office, ALTA registry ID, loan ID number, commitment number, issuing office file number, property address, revision number | meta |
| Schedule A | 1 | Commitment Date (with time): title is searched up to this moment | meta |
| | 2 | Policies to be issued, a, b, c...: policy form, Proposed Insured, Proposed Amount of Insurance, estate or interest | meta |
| | 3 | Estate or interest in the land (for example fee simple) | meta |
| | 4 | Title vested in, and since when | meta |
| | 5 | **Land description**, or a pointer to an exhibit | raw (record evidence) |
| Schedule B, Part I | Requirements | numbered: standard ones (notify parties, pay amount, pay premiums, documents to be signed and recorded), then special ones | meta |
| Schedule B, Part II | Exceptions | numbered: "gap" exception, standard ones, then recorded matters: easements, covenants, plats, agreements | meta |
| Also | | Notice, Commitment to Issue Policy, Conditions (fixed text), signature | meta |

Split of one Schedule B-II exception:

| Field | Example form |
|---|---|
| Number | `9.` ; the number the surveyor must quote |
| Kind | easement, right of way, covenant, plat matter, lease, agreement |
| Recording reference | `Book 17 at Page 8B` ; `Reception No. 2020201273` ; `Document No.` ; `Instrument No.` |
| Date | recorded date |
| Text | keep in full |
| Survey result (added by the surveyor) | on the land / not on the land / touches / blanket / cannot be placed |

Reader steps: (1) take out repeated headers and footers; (2) split at the lines `SCHEDULE A`, `SCHEDULE B, PART I`, `SCHEDULE B, PART II` (accept a colon, dash or "Section 1/2"; "(Continued)" does not start a new part); (3) split items at the start of a line with `number.`, and check that numbers rise; (4) read item 5 or the named exhibit with the three description grammars; (5) report numbers that are missing.

Real deviations: the [Denver commitment](https://www.denvergov.org/media/denverapps/planreview/2025-ENCROACHMENT-0000164%20-%20Tier%20III%20-%202535%20W%2035th%20Ave%20Garage/c_2025Encroach164_TitleCommitment-001.pdf) has the land in Exhibit "A" and numbers its requirements unlike the form. The [Saint Paul commitment](https://www.stpaul.gov/sites/default/files/planning-economic-development/attachment-j-title-commitment-310-maria-ave-remediated.pdf) puts the land in a "Schedule C", which the form does not have, and has a doubled text layer.

Excerpt (real, Denver, land description only; names left out): see entry "Lot and Block", third example.

**5. Lost or ambiguous.** A later revision replaces the earlier one: store revision and date. An exception may cover land outside the parcel. A plat easement may appear only as "matters shown on the plat of".

**6. Neutral model.** Metadata and parcel. Does not fit: list of title matters with the surveyor's finding; needed for the ALTA/NSPS survey (sections 6.C and Table A 20).

**7. Open readers.** None found.

**8. Public samples.** The two above. They are public records on city sites, but hold **personal names**: do not copy them into test data; replace the names.

**9. Sources.** As linked, read 2026-12-24.

## PRIA eRecording XML (request 2.4.2, document 2.4.1)

**Verdict:** specified here (request and document; the *response* schema was not in the open package)

**1. Name, maker, versions.** Property Records Industry Association. `PRIA_REQUEST_v2_4_2` (2007) wraps `PRIA_DOCUMENT_v2_4_1` (2006). A 3.0 is mentioned on [PRIA's pages](https://pria.us/?p=5288) (not read). Extension `.xml`. Written by eRecording vendors, read by county recorders.

**2. Specification and terms.** Open download, no login: [PRIA_REQUEST_v2_4_2.zip](https://pria.us/wp-content/uploads/PRIA_REQUEST_v2_4_2.zip) (DTD and XSD), from the [PRIA standards page](https://pria.us/?p=697). PRIA License 1.1 (2003): free of royalty, allows use and derived works; the PRIA notice must stand in the code and the user documentation of software based on the work; no patent warranty. A product that ships code made from the schema needs that notice.

**3. Container.** XML text, all values in **attributes**. No target namespace in the XSD. Two traps: element names start with `_`, and the same name (`_ALIAS`, `_TYPE`-like attributes) has a meaning only by its parent. Data types in the XSD: date values may be a year, year-month, date or date-time; money and numeric are decimals; most others are strings. `LatitudeNumber` / `LongitudeNumber`: the DTD says nothing on the datum, the XSD text for latitude names the North American Datum of 1983 (no realization, no epoch). Images: base64 text in `DOCUMENT` under `EMBEDDED_FILE`.

**4. Elements.** Notation: `?` none or one, `*` any number, `+` one or more, no sign exactly one. Attributes are text and optional unless noted; a list in brackets gives the allowed values. Everything is class **meta**, with two exceptions: `_TextDescription` and `_MetesAndBoundsRemainingDescription` are **raw** record evidence, and latitude/longitude are **coordinate**. The tables were generated by a script from the two DTD files in the package above.

Elements of `PRIA_REQUEST_v2_4_2.dtd`:

| Element | Children | Attributes |
|---|---|---|
| `REQUEST_GROUP` | `REQUESTING_PARTY*, RECEIVING_PARTY*, SUBMITTING_PARTY*, REQUEST*, ELECTRONIC_SIGNATURE?` | `xmlns`; `PRIAVersionIdentifier` |
| `REQUESTING_PARTY` | `CONTACT_DETAIL*, PREFERRED_RESPONSE*` | `_Name`; `_StreetAddress`; `_StreetAddress2`; `_City`; `_State`; `_Country`; `_PostalCode` |
| `RECEIVING_PARTY` | `CONTACT_DETAIL*` | `_Name`; `_StreetAddress`; `_StreetAddress2`; `_City`; `_State`; `_PostalCode`; `_Identifier` |
| `SUBMITTING_PARTY` | `CONTACT_DETAIL*, PREFERRED_RESPONSE*` | `_Name`; `_StreetAddress`; `_StreetAddress2`; `_City`; `_State`; `_PostalCode`; `LoginAccountIdentifier`; `LoginAccountPassword`; `_Identifier` |
| `REQUEST` | `KEY*, PRIA_REQUEST+` | `InternalAccountIdentifier`; `RequestDateTime` |
| `KEY` | empty | `_Name`; `_Value` |
| `PACKAGE` | `PRIA_DOCUMENT*, PAYMENT*` | `_Identifier`; `_SequenceIdentifier` |
| `PAYMENT` | `SERVICE_PAYMENT?` | `_MethodType (ACH\|OnAccount\|CreditCard\|DebitCard\|Other\|Voucher\|Wire)`; `_MethodTypeOtherDescription`; `_Amount`; `_RecorderOnAccountIdentifier`; `_RecorderOnAccountMaximumDebitAmount`; `_RecorderOnAccountMinimumBalanceAmount`; `_AccountIdentifier`; `_ReferenceIdentifier`; `_SequenceIdentifier` |
| `SERVICE_PAYMENT` | empty | `_AccountIdentifier`; `_AccountHolderName`; `_AccountHolderStreetAddress`; `_AccountHolderStreetAddress2`; `_AccountHolderCity`; `_AccountHolderState`; `_AccountHolderPostalCode`; `_AccountHolderTelephoneNumber`; `_AccountExpirationDate`; `_SecondaryAccountIdentifier`; `_MethodType (AmericanExpress\|DinersClub\|Discover\|MasterCard\|MasterCardDebit\|Other\|Visa\|VisaDebit)`; `_MethodTypeOtherDescription` |
| `RECORDING_TRANSACTION_IDENTIFIER` | empty | `_Type (CourtCase\|Recorder\|TitleEscrow\|Other)`; `_TypeOtherDescription`; `_Value` |
| `PRIA_REQUEST` | `PACKAGE*, RECORDING_TRANSACTION_IDENTIFIER?` | `_NonRelatedDocumentsIndicator`; `_Type (RecordDocuments\|Status\|FeeQuote\|Other)`; `_TypeOtherDescription`; `_SequenceIdentifier` |

Elements of `PRIA_DOCUMENT_v2_4_1.DTD`:

| Element | Children | Attributes |
|---|---|---|
| `PRIA_DOCUMENT` | `GRANTOR+, GRANTEE+, PROPERTY*, PARTIES, EXECUTION, MORTGAGE_CONSIDERATION?, CONSIDERATION*, RECORDABLE_DOCUMENT*, SIGNATORY*, NOTARY*, RECORDING_ENDORSEMENT?, EMBEDDED_FILE*` | `_ID ID`; `_Code`; `DocumentNonRecordableIndicator (Y\|N)`; `PRIAVersionIdentifier`; `_UniqueIdentifier`; `RecordableDocumentSequenceIdentifier`; `RecordableDocumentType (AbstractOfJudgment\|AffadavitOfDeath\|Assignment\|AssignmentOfMortgage\|AssignmentOfDeedOfTrust\|BargainAndSaleDeed\|BlanketAssignment\|Deed\|DeedOfTrust\|FederalTaxLien\|Judgment\|ModificationAgreementOrConsolidationAgreement\|Mortgage\|Other\|PartialSatisfactionOfLien\|PowerOfAttorney\|QuitClaimDeed\|Reconveyance\|ReleaseOfLien\|ReleaseOfFederalTaxLien\|ReleaseOfStateTaxLien\|ReleaseOfTreasurersTaxLien\|SatisfactionOfLien\|SatisfactionOfMortgage\|SecurityInstrument\|SignatureAffidavit\|StateTaxLien\|SubordinateLienAgreement\|SubstitutionOfTrustee\|TreasurersTaxLien\|WarrantyDeed)`; `RecordableDocumentTypeOtherDescription` |
| `GRANTOR` | `_ALIAS*` | `_ID ID`; `_StreetAddress`; `_StreetAddress2`; `_City`; `_State`; `_PostalCode`; `_County`; `_Country`; `_FirstName`; `_MiddleName`; `_LastName`; `_NameSuffix`; `_UnparsedName`; `_CapacityDescription`; `MaritalStatusType (Married\|NotProvided\|Divorced\|Separated\|Unknown\|Unmarried)`; `NonPersonEntityIndicator (Y\|N)`; `_SequenceIdentifier` |
| `_ALIAS` | empty | `_ID ID`; `_FirstName`; `_MiddleName`; `_LastName`; `_NameSuffix`; `_UnparsedName`; `_SequenceIdentifier`; `AliasType (FormerlyKnownAs\|NowKnownAs\|AlsoKnownAs)`; `AliasTypeOtherDescription` |
| `GRANTEE` | `_ALIAS*` | `_ID ID`; `_StreetAddress`; `_StreetAddress2`; `_City`; `_State`; `_PostalCode`; `_County`; `_Country`; `_FirstName`; `_MiddleName`; `_LastName`; `_NameSuffix`; `_UnparsedName`; `_CapacityDescription`; `MaritalStatusType (Married\|NotProvided\|Divorced\|Separated\|Unknown\|Unmarried)`; `NonPersonEntityIndicator (Y\|N)`; `_SequenceIdentifier` |
| `PROPERTY` | `_IDENTIFICATION?, PARSED_STREET_ADDRESS?, _LEGAL_DESCRIPTION*` | `_ID ID`; `MISMOVersionId`; `_StreetAddress`; `_StreetAddress2`; `_City`; `_State`; `_PostalCode`; `_County`; `_Country`; `BuildingStatusType (Complete\|Existing\|Other\|Proposed\|SubjectToAlteration\|SubjectToAlterationImprovementRepairAndRehabilitation\|SubstantiallyRehabilitated\|UnderConstruction\|Incomplete)`; `LandUseType (Residential\|Income\|Commercial\|Industrial\|Vacant\|Agricultural\|PublicAndSemipublic\|Recreational\|TransportationAndUtility\|Other)`; `LandUseTypeOtherDescription`; `LandUseComment`; `_CurrentOccupancyType (Abandoned\|AdverseOccupied\|OwnerOccupied\|RemovedOrDestroyed\|TennantOccupied\|Unknown\|Vacant)`; `_CurrentOccupantUnparsedName`; `_GatedCommunityIndicator (Y\|N)`; `_RightsType (CommunityProperty\|FeeSimple\|JointTenants\|Leasehold\|Other\|TenantsInCommon\|Unassigned)`; `_TaxDelinquentIndicator (Y\|N)`; `_TitleCategoryType (Church\|CommercialNonResidential\|Condominium\|CondominiumOverFourStories\|Cooperative\|Farm\|HomeAndBusinessCombined\|ManufacturedMobileHome\|MixedUseResidential\|MultifamilyMoreThanFourUnits\|Other\|SingleFamily\|Townhouse\|TwoToFourUnitProperty\|VacantLand)`; `_TitleCategoryTypeOtherDescription` |
| `_IDENTIFICATION` | empty | `_ID ID`; `CountyFIPSCode`; `StateFIPSCode`; `CensusTractIdentifier`; `MSAIdentifier`; `MunicipalityName`; `SchoolDistrictName`; `LongitudeNumber`; `LatitudeNumber`; `MapReferenceIdentifier`; `MapReferenceSecondIdentifier`; `AssessorsParcelIdentifier`; `AssessorsSecondParcelIdentifier`; `AssessorsParcelIdentiferSequenceIdentifier` |
| `PARSED_STREET_ADDRESS` | empty | `_ID ID`; `_StreetName`; `_DirectionPrefix`; `_DirectionSuffix`; `_StreetSuffix`; `_HouseNumber`; `_BuildingNumber`; `_PostOfficeBox`; `_MilitaryAPO_FPO`; `_ApartmentOrUnit`; `_RuralRoute`; `PlusFourPostalCode`; `SitusCarrierRouteIdentifier` |
| `_LEGAL_DESCRIPTION` | `PARCEL_IDENTIFICATION, PLATTED_LAND?, UNPLATTED_LAND?` | `_ID ID`; `_TextDescription`; `_Type (LongLegal\|MetesAndBounds\|Other\|ShortLegal)`; `_TypeOtherDescription` |
| `PARCEL_IDENTIFICATION` | empty | `_ID ID`; `_Type (ParcelIdentificationNumber\|TaxMapIdentifier\|TaxParcelIdentifier\|AssessorUnformattedIdentifier\|TorrensCertificateIdentifier\|Other)`; `_TypeOtherDescription`; `_Identifier` |
| `PLATTED_LAND` | empty | `_ID ID`; `_AdditionalParcelIdentifier`; `_AdditionalParcelDescription`; `_AppurtenanceDescription`; `_AppurtenanceIdentifier`; `_BuildingIdentifier`; `_PlatCodeIdentifier`; `_PlatInstrumentIdentifier`; `_SequenceIdentifier`; `_Type (Subdivision\|Condominium\|Timeshare\|Other)`; `_TypeOtherDescription`; `_UnitNumberIdentifier`; `PropertyLotIdentifier`; `PropertyBlockIdentifier`; `PropertySectionIdentifier`; `PropertySubdivisionIdentifier`; `PropertyTractIdentifier`; `PlatName`; `RecordedDocumentBook`; `RecordedDocumentPage` |
| `UNPLATTED_LAND` | empty | `_ID ID`; `_AbstractNumberIdentifier`; `_BaseIdentifier`; `_LandGrantIdentifier`; `_MeridianIdentifier`; `_MetesAndBoundsRemainingDescription`; `_QuarterSectionIdentifier`; `_SequenceIdentifier`; `_DescriptionType (GovernmentSurvey\|LandGrant\|MetesAndBounds\|NativeAmericanLandIdentifier\|RancheroIdentifier\|TownshipIdentifier\|Other)`; `_DescriptionTypeOtherDescription`; `PropertyRangeIdentifier`; `PropertySectionIdentifier`; `PropertyTownshipIdentifier` |
| `PARTIES` | `_RETURN_TO_PARTY+, _PREPARED_BY_PARTY*, TAXABLE_PARTY*, BILL_TO_PARTY*, WITNESS*` | `_ID ID` |
| `_RETURN_TO_PARTY` | `PREFERRED_RESPONSE*, NON_PERSON_ENTITY_DETAIL, CONTACT_DETAIL` | `_ID ID`; `_UnparsedName`; `_StreetAddress`; `_StreetAddress2`; `_City`; `_State`; `_PostalCode`; `_County`; `_Country`; `_CountryCode`; `NonPersonEntityIndicator (Y\|N)`; `_SequenceIdentifier`; `_TitleDescription` |
| `PREFERRED_RESPONSE` | empty | `_ID ID`; `_Format (Other\|PCL\|PDF\|Text\|TIFF\|XML)`; `_Method (Fax\|File\|FTP\|HTTP\|HTTPS\|Mail\|MessageQueue\|Other\|SMTP\|VAN)`; `_Destination`; `_FormatOtherDescription`; `_MethodOther`; `_UseEmbeddedFileIndicator (Y\|N)`; `MIMEType`; `_VersionIdentifier` |
| `NON_PERSON_ENTITY_DETAIL` | `AUTHORIZED_REPRESENTATIVE*` | `_ID ID`; `_OrganizationType (Corporation\|JointVenture\|LimitedLiabilityCompany\|LimitedPartnership\|NonProfitCorporation\|Other\|Partnership\|SoleProprietorship\|Trust)`; `_OrganizationTypeOtherDescription`; `_OrganizedUnderTheLawsOfJurisdictionName`; `_SuccessorClauseTextDescription`; `_TaxIdentificationNumberIdentifier` |
| `AUTHORIZED_REPRESENTATIVE` | `CONTACT_DETAIL?` | `_ID ID`; `_UnparsedName`; `_TitleDescription`; `AuthorizedToSignIndicator (Y\|N)` |
| `CONTACT_DETAIL` | `CONTACT_POINT*` | `_ID ID`; `_Name` |
| `CONTACT_POINT` | empty | `_ID ID`; `_PreferenceIndicator (Y\|N)`; `_RoleType (Home\|Mobile\|Other\|Work)`; `_Type (Email\|Fax\|Other\|Phone)`; `_TypeOtherDescription`; `_Value` |
| `_PREPARED_BY_PARTY` | `PREFERRED_RESPONSE*, NON_PERSON_ENTITY_DETAIL, CONTACT_DETAIL` | `_ID ID`; `_UnparsedName`; `_StreetAddress`; `_StreetAddress2`; `_City`; `_State`; `_PostalCode`; `_County`; `_Country`; `_CountryCode`; `NonPersonEntityIndicator (Y\|N)`; `_SequenceIdentifier`; `_TitleDescription` |
| `TAXABLE_PARTY` | `PREFERRED_RESPONSE*, NON_PERSON_ENTITY_DETAIL, CONTACT_DETAIL` | `_ID ID`; `_UnparsedName`; `_StreetAddress`; `_StreetAddress2`; `_City`; `_State`; `_PostalCode`; `_County`; `_Country`; `_CountryCode`; `NonPersonEntityIndicator (Y\|N)`; `_SequenceIdentifier`; `_TitleDescription` |
| `BILL_TO_PARTY` | `PREFERRED_RESPONSE*, NON_PERSON_ENTITY_DETAIL, CONTACT_DETAIL` | `_ID ID`; `_UnparsedName`; `_StreetAddress`; `_StreetAddress2`; `_City`; `_State`; `_PostalCode`; `_County`; `_Country`; `_CountryCode`; `NonPersonEntityIndicator (Y\|N)`; `_SequenceIdentifier`; `_TitleDescription` |
| `WITNESS` | empty | `_ID ID`; `_UnparsedName`; `_SequenceIdentifier` |
| `EXECUTION` | empty | `_ID ID`; `_Date`; `_City`; `_County`; `_State` |
| `MORTGAGE_CONSIDERATION` | empty | `_ID ID`; `HELOCInitialAdvanceAmount`; `OriginalLoanAmount` |
| `CONSIDERATION` | empty | `_ID ID`; `_Amount`; `_SequenceIdentifier`; `_Type (SalePrice\|Judgment\|Lien\|AttorneysFee\|Other)`; `_TypeOtherDescription` |
| `RECORDABLE_DOCUMENT` | `_ASSOCIATED_DOCUMENT*` | `_ID ID` |
| `_ASSOCIATED_DOCUMENT` | empty | `_ID ID`; `_BookNumber`; `_BookType (Plat\|Deed\|Mortgage\|Maps\|Other)`; `_BookTypeOtherDescription`; `_Code`; `_CountyOfRecordationName`; `_Title`; `_InstrumentNumber`; `_Number`; `_OfficeOfRecordationName`; `_PageNumber`; `_RecordingDate`; `_RecordingJurisdictionName`; `_SequenceIdentifier`; `_StateOfRecordationName`; `_Type (AbstractofJudgment\|AffidavitofDeath\|Assignment\|AssignmentofDeedofTrust\|AssignmentOfMortgage\|BargainAndSaleDeed\|BlanketAssignment\|Deed\|DeedOfTrust\|FederalTaxLien\|Judgment\|ModificationAgreementOrConsolidationAgreements\|Mortgage\|Other\|PartialSatisfactionOfLien\|PowerofAttorney\|QuitClaimDeed\|Reconveyance\|ReleaseofFederalTaxLien\|ReleaseOfLien\|ReleaseofStateTaxLien\|SatisfactionOfLien\|SatisfactionofMortgage\|StateTaxLien\|SecurityInstrument\|SignatureAffidavit\|SubordinateLienAgreement\|SubstitutionofTrustee\|TreasurersTaxLien\|WarrantyDeed)`; `_TypeOtherDescription`; `_VolumeNumber` |
| `SIGNATORY` | `ELECTRONIC_SIGNATURE` | `_ID ID`; `_FirstName`; `_MiddleName`; `_LastName`; `_NameSuffix`; `_UnparsedName`; `_SigningCapacityDescription`; `_OrganizationName`; `_OrganizationPositionDescription`; `_SignatureDate`; `_SequenceIdentifier`; `_SignatureTimeStamp` |
| `ELECTRONIC_SIGNATURE` | `TEXT_SIGNATURE?, EMBEDDED_SIGNATURE_FILE?, EXTERNAL_SIGNATURE_FILE?, Signature*, OTHER_SIGNATURE*` | `ID ID`; `ElectronicSignatureType (Digital\|EncodedEmbedded\|EncodedExternal\|Other)`; `ElectronicSignatureTypeOtherDescription` |
| `TEXT_SIGNATURE` | empty | `ID ID` |
| `EMBEDDED_SIGNATURE_FILE` | `DOCUMENT?` | `ID`; `EmbeddedFileType`; `EmbeddedFileVersion`; `EmbeddedFileName`; `FileEncodingType`; `FileDescription`; `MIMEType`; `PageCount`; `_SequenceIdentifier` |
| `EMBEDDED_FILE` | `DOCUMENT?` | `ID`; `EmbeddedFileType`; `EmbeddedFileVersion`; `EmbeddedFileName`; `FileEncodingType`; `FileDescription`; `MIMEType` |
| `DOCUMENT` | `ANY` | none |
| `EXTERNAL_SIGNATURE_FILE` | empty | `ID`; `FileEncodingType`; `FileDescription`; `MIMEType`; `URI`; `PageCount`; `SignatureSequenceIdentifier` |
| `OTHER_SIGNATURE` | `ANY` | `ID` |
| `NOTARY` | `_CERTIFICATE*, SIGNATORY+` | `_ID ID`; `_CommissionBondNumberIdentifier`; `_CommissionNumberIdentifier`; `_CommissionExpirationDate`; `_CommissionState`; `_CommissionCounty`; `_CommissionCity`; `_PRIAVersionIdentifier`; `_SequenceIdentifier`; `_TitleDescription`; `_UnparsedName` |
| `_CERTIFICATE` | `_SIGNER_IDENTIFICATION+` | `_ID ID`; `_SequenceIdentifier`; `_SignerFirstName`; `_SignerMiddleName`; `_SignerLastName`; `_SignerNameSuffix`; `_SignerUnparsedName`; `_SignerCompanyName`; `_SignerTitleDescription`; `_SigningDate`; `_SigningCounty`; `_SigningState` |
| `_SIGNER_IDENTIFICATION` | empty | `_ID ID`; `_Description`; `_SequenceIdentifier`; `_Type (ProvidedIdentification\|PersonallyKnown)` |
| `RECORDING_ENDORSEMENT` | `_VOLUME_PAGE*, _FEES?, _EXEMPTIONS*, SIGNATORY?` | `_ID ID`; `_Identifier`; `_OfficersName`; `_InstrumentNumberIdentifier`; `_PagesCount`; `_Volume`; `_VolumeType (Plat\|Deed\|Mortgage\|Maps\|Other)`; `_VolumeTypeOtherDescription`; `_RecordedDateTime`; `_RecordedCounty`; `_RecordedState`; `_SequenceIdentifier` |
| `_VOLUME_PAGE` | empty | `_ID ID`; `_NumberIdentifier`; `_SequenceIdentifier` |
| `_FEES` | `_RECORDING_FEE*` | `_ID ID`; `_TotalAmount` |
| `_RECORDING_FEE` | empty | `_ID ID`; `RecordingEndorsementFeeAmount`; `RecordingEndorsementFeeDescription`; `RecordingEndorsementFeeSequenceIdentifier` |
| `_EXEMPTIONS` | empty | `_ID ID`; `_Amount`; `_Description`; `_SequenceIdentifier` |

Differences between DTD and XSD to allow for: in the XSD, `DOCUMENT` inside `EMBEDDED_FILE` has the type of a whole PRIA document; `SIGNATORY` in `NOTARY` is optional; the recording endorsement carries `_SIGNATURE` in place of `SIGNATORY`. The DTD's list of recordable document types has no "Plat", but Georgia accepts one in its own dialect ([filer guide](https://efile.gsccca.org/downloads/RE_FilerGuide.pdf)). Treat all lists as open; for `Other`, read the `...OtherDescription` attribute.

How to get the land description: for each `PROPERTY/_LEGAL_DESCRIPTION`: if `PLATTED_LAND` exists, use the Lot/Block fields; if `UNPLATTED_LAND` exists, read township, range, section, quarter section, meridian; always keep `_TextDescription` and run the description grammars on it. **Bearings and distances have no elements of their own.**

Excerpt 1, real (Georgia guide, base64 replaced there by a note):

```xml
<EMBEDDED_FILE ID="d35db555-34d1-412e-ba63-b62c08c5d407" FileEncodingType="base64" MIMEType="image/tiff">
  <DOCUMENT RecordableDocumentSequenceIdentifier="2" RecordableDocumentType="Deed">[[Deed Base 64 Data Here]]</DOCUMENT>
</EMBEDDED_FILE>
```

`ID` groups the pages: in Georgia a multi-page document may be sent as several `EMBEDDED_FILE` with the same `ID`, one TIFF page each, ordered by `RecordableDocumentSequenceIdentifier`. The attributes on `DOCUMENT` fit the XSD, not the DTD.

Excerpt 2, **constructed example** from the table and a BLM description:

```xml
<PROPERTY>
  <_IDENTIFICATION CountyFIPSCode="000" StateFIPSCode="29"/>
  <_LEGAL_DESCRIPTION _Type="ShortLegal" _TextDescription="Lot 2, Block R, Bandy Subdivision in Book 99, page 10">
    <PARCEL_IDENTIFICATION _Type="ParcelIdentificationNumber" _Identifier="unknown"/>
    <PLATTED_LAND _Type="Subdivision" PropertyLotIdentifier="2" PropertyBlockIdentifier="R" PlatName="Bandy Subdivision"
                  RecordedDocumentBook="99" RecordedDocumentPage="10"/>
  </_LEGAL_DESCRIPTION>
</PROPERTY>
```

Security: `SUBMITTING_PARTY` can hold a login password and `SERVICE_PAYMENT` account data. On import, drop these attributes and never log them. Parse with external entities switched off.

**5. Lost or ambiguous.** Geometry; which of text and parsed fields governs (treat the text and the image as governing); vendor dialects; a recorder may return the stamped image without XML.

**6. Neutral model.** Metadata, parcel (identifiers only), image. Does not fit: parties, rights, fees.

**7. Open readers.** No PRIA library found; any XML parser works.

**8. Public samples.** One: the fragments in the Georgia guide. No full public file found.

**9. Sources.** PRIA package and pages, Georgia guide; [2.4.1 schema copy at the Minnesota legislature](https://www.commissions.leg.state.mn.us/inactive/erer/report/PRIA_DOCUMENT_v2_4_1.pdf); read 2026-12-24.

## MISMO reference model XML (property and legal description part)

**Verdict:** partly specified (the land part of 3.4 only, read from a public viewer; the schema needs a licence acceptance, which I did not give)

**1. Name, maker, versions.** Mortgage Industry Standards Maintenance Organization. Version 3.6.3, published 2 June 2026, is current ([MISMO page](https://www.mismo.org/standards-resources/residential-specifications/reference-model/xml-schema)). `.xml`. Mortgage lenders, title and closing systems.

**2. Specification and terms.** Non-members get the schema after accepting a licence; MISMO's 2018 intellectual property policy applies. **Owner or counsel should read that licence before use.**

**3. Container.** XML; values in elements (unlike PRIA). Repeated elements stand in plural containers with a `SequenceNumber`.

**4. Structure read** (3.4.0 build 324)

`MESSAGE/DEAL_SETS/DEAL_SET/DEALS/DEAL/ASSETS/ASSET/OWNED_PROPERTY/PROPERTY/LEGAL_DESCRIPTIONS/LEGAL_DESCRIPTION`, and below it:

| Container | Elements | Class |
|---|---|---|
| `PARCEL_IDENTIFICATIONS` | parcel identifiers | meta |
| `PARSED_LEGAL_DESCRIPTION/PLATTED_LANDS/PLATTED_LAND` | AppurtenanceDescription, AppurtenanceIdentifier, AppurtenanceType, PlatBlockIdentifier, PlatBookIdentifier, PlatBuildingIdentifier, PlatIdentifier, PlatInstrumentIdentifier, PlatLotIdentifier, PlatName, PlatPageIdentifier, PlatType, PlatUnitIdentifier | meta |
| `PARSED_LEGAL_DESCRIPTION/UNPLATTED_LANDS/UNPLATTED_LAND` | AbstractIdentifier, BaseIdentifier, LegalTractIdentifier, MeridianIdentifier, QuarterSectionIdentifier, RangeIdentifier, SectionIdentifier, TownshipIdentifier, UnplattedLandType | meta |
| same | MetesAndBoundsRemainingDescription (text, at most 16,383 characters in the viewer) | raw |
| `UNPARSED_LEGAL_DESCRIPTIONS/UNPARSED_LEGAL_DESCRIPTION` | UnparsedLegalDescription (raw), UnparsedLegalDescriptionType (long, short) | raw, meta |

Changes from 3.4 to 3.6.3 in this part: unknown. Namespace string: unknown here.

Excerpt: the mixed-unit description in the metes-and-bounds entry (Excerpt D) is the viewer's example for this field. No full XML excerpt could be taken.

**5. Lost or ambiguous.** Same as PRIA: courses are text only.

**6. Neutral model.** Parcel identifiers, metadata.

**7. Open readers.** None checked.

**8. Public samples.** None opened.

**9. Sources.** MISMO page above; public PilotFish viewer of the 3.4 model (not an official copy): [legal description](https://modelviewers.pilotfishtechnology.com/modelviewers/MISMO/model/Format.MESSAGE.DEAL_SETS.DEAL_SET.DEALS.DEAL.ASSETS.ASSET.OWNED_PROPERTY.PROPERTY.LEGAL_DESCRIPTIONS.LEGAL_DESCRIPTION.html), [platted land](https://modelviewers.pilotfishtechnology.com/modelviewers/MISMO/model/Format.MESSAGE.DEAL_SETS.DEAL_SET.DEALS.DEAL.ASSETS.ASSET.OWNED_PROPERTY.PROPERTY.LEGAL_DESCRIPTIONS.LEGAL_DESCRIPTION.PARSED_LEGAL_DESCRIPTION.PLATTED_LANDS.PLATTED_LAND.html), [unparsed description](https://modelviewers.pilotfishtechnology.com/modelviewers/MISMO/model/Format.MESSAGE.DEAL_SETS.DEAL_SET.DEALS.DEAL.ASSETS.ASSET.OWNED_PROPERTY.PROPERTY.LEGAL_DESCRIPTIONS.LEGAL_DESCRIPTION.UNPARSED_LEGAL_DESCRIPTIONS.UNPARSED_LEGAL_DESCRIPTION.html); read 2026-12-24.

## FGDC Cadastral Data Content Standard, version 1.4

**Verdict:** partly specified (a content model without a file encoding: there is nothing to parse, but it is the best public vocabulary for record boundaries)

**1. Name, maker, versions.** Federal Geographic Data Committee, version 1.4, May 2008. Used as vocabulary in US cadastral data.

**2. Specification and terms.** [Free PDF](https://fgdc.gov/standards/projects/cadastral/cadastral-data-standard-v1-4.pdf/@@download/file), US government. It says itself that it is not an implementation design.

**3. Container.** None. Units and datum are attributes.

**4. Entities that matter to a surveying tool**

| Entity | Attributes (allowed values) | Class |
|---|---|---|
| Record Boundary | ID; Record Bounds (the text of the call); Legal Status (Ambulatory, Tidal, Disputed, Adjudicated, Connecting Line, Computed, Duplicate, Archived); Direction Type (Assumed, Astronomic, Geodetic, Grid, Magnetic, each from north or south as listed); Direction Unit (decimal degrees, DMS); Distance Unit (Chains, US Survey Feet, International Feet, Meters, Vara, Pole, Arpent, Perch, Rod, Stick, state varas); Distance Type (Ground, Sea Level, Grid); Direction and Distance Reliability; Measurement Method (record document, digitized, computed, adjusted, field observation); Source | raw + meta |
| Straight Line | Direction Value; Direction Quadrant (Azimuth, NE, SE, SW, NW); Distance Value | raw |
| Angle | from and to boundary; reference direction; value; reliability | raw |
| Circular Curve | Radius; Central Angle; Direction of Curve (Left, Right, North, East, South, West); Degree of Curve and its type (Arc, Chord); Long Chord Length; Length of Curve | raw |
| Other Curve | type, parameters | raw |
| Record Boundary Corner Point | sequence (Beginning, Ending, 1-999); curve point type | meta |
| Corner Point | Monument Type (Aluminum Cap, Brass Cap, Iron Pipe, Iron Post, Marked Stone, Nail, Rebar, Tree and others); date set; status | raw + meta |
| Coordinate Value | X, Y, Z; Status (Record, Informational, Active, Archived); X/Y/Z accuracy; reliability; method; procedure | coordinate |
| Coordinate Reference | horizontal datum, system, units, vertical datum | meta |
| Legal Area Corner | Controlling (distance, direction, both); Qualifier (Closing, Witness, Auxiliary, Amended); number | meta |
| Parcel, Parcel Area | name, type; area quantity, type (Official, Computed, From Deed, Surveyed), unit | meta, reduced |
| PLSS Township and Divisions | number, direction, fraction (1/4, 1/2, 3/4) for township and range; duplicate status; first division (Section, Lot, Tract...); second division designator (`NENE`, `N2NE`, `S2`) | meta |
| Survey System and Divisions | plat type and name; Block, Lot, Tract, Unit, Outlot | meta |
| Transaction Document, Agent; Source; Right; Restriction | dates, roles (Grantor, Grantee...), type | meta |

Excerpt: constructed example, curve 2 of BLM example 1 as attributes: `Radius=419.43; Central Angle=42-57-00; Direction of Curve=Right; Length of Curve=314.42; Distance Unit=U.S. Survey Feet` (the unit is an assumption: the text says only "feet").

**5. Lost or ambiguous.** No field for tangent or non-tangent curve and none for chord bearing in version 1.4: a non-tangent curve cannot be stored fully. Add both in the tool.

**6. Neutral model.** Parcel, linework, control coordinate with uncertainty, metadata. **Take from it for our model:** direction type, distance type, reliability, measurement method, legal status, controlling flag, coordinate status.

**7. Open readers.** Not applicable.

**8. Public samples.** None, as there is no file form.

**9. Sources.** The PDF above, read 2026-12-24.

## ISO 19152 Land Administration Domain Model (LADM)

**Verdict:** closed: use an implementing exchange format such as LandInfra/InfraGML or a national profile (the ISO text must be bought, and it is a model without a file encoding)

**1. Name, maker, versions.** ISO/TC 211. The second edition is in parts and replaces ISO 19152:2012. Dates from the [TC 211 project pages](https://committee.iso.org/sites/tc211/home/projects/projects---complete-list/iso-19152-1.html):

| Part | Title | Published |
|---|---|---|
| 1 | Generic conceptual model | 2024-01-09 |
| 2 | Land registration | 2025-05-29 |
| 3 | Marine georegulation | 2024-07-08 |
| 4 | Valuation information | 2025-07-08 |
| 5 | Spatial plan information | 2025-08-12 |
| 6 | Implementation aspects | work expected to start, not published |

**2. Specification and terms.** For sale by ISO; not bought. Read instead: a [FIG 2025 paper by the editors](https://ojs.sites.ufsc.br/index.php/fig/article/download/8753/7293/33065), a [FIG 2013 paper on evidence from the field](https://fig.net/resources/monthly_articles/2013/march_2013/oosterom_et_al.pdf), and the public [table of contents of Part 2 at DIN](https://www.din.de/de/mitwirken/normenausschuesse/nabau/veroeffentlichungen/wdc-beuth:din21:392879945/toc-3627844/download).

**3. Container.** None (UML model). Coordinates use ISO 19107 geometry with a stated reference system.

**4. Classes (from the papers)**

| Package | Classes | Class |
|---|---|---|
| Party | LA_Party, LA_GroupParty, LA_PartyMember | meta |
| Administrative | LA_BAUnit, LA_RRR with LA_Right, LA_Restriction (LA_Mortgage), LA_Responsibility; LA_AdministrativeSource | meta |
| Spatial unit | LA_SpatialUnit, LA_SpatialUnitGroup, LA_Level, legal space of buildings and utilities | meta |
| Surveying and representation | LA_Point, LA_BoundaryFaceString, LA_BoundaryFace, LA_SpatialSource | coordinate |
| Survey additions of Part 2 (names only) | LA_SurveySource, LA_DesignSource, LA_SurveyRelation, LA_DistanceObservation, LA_LevelObservation, LA_AngularObservation, LA_ImageObservation, LA_TPSObservation, LA_PointCloudObservation, LA_GNSSObservation, LA_GNSSCorrection, LA_GPRObservation, LA_MBESObservation | raw |

Attributes known from the 2013 paper (first edition):

| Class | Attributes |
|---|---|
| LA_Point | pID; pointType; estimatedAccuracy (a length); interpolationRole (end, isolated, mid, mid_arc, start); monumentation 0..1 (beacon, cornerstone, marker, not_marked); originalLocation; productionMethod 0..1; transAndResult 0..* (transformation and its result) |
| LA_BoundaryFaceString | bfsID; geometry 0..1; locationByText 0..1: either two or more points, or text |
| LA_SpatialSource | type; measurements 0..* (ISO 19156 observations); procedure 0..1 |

Attributes of the Part 2 observation classes: **unknown** (paywalled). Excerpt: none, as no file form exists.

**5. Lost or ambiguous.** `estimatedAccuracy` is one length: no covariance in the first edition.

**6. Neutral model.** Good match to raw observations and parcels. Two ideas worth copying: `originalLocation` with a list of later transformed locations, so an adjustment never overwrites the first result; and a boundary given **by text** when no geometry exists.

**7. Open readers.** No official encoding; none checked.

**8. Public samples.** None found.

**9. Sources.** As linked, read 2026-12-24.

## Index rows

| Format | Family | Maker | Text/binary | Specification status | Raw observations | Covariance/quality | Coordinate system | Open reader (licence) | Public samples (count) | Verdict |
|---|---|---|---|---|---|---|---|---|---|---|
| Scanned documents (TIFF, PDF) | 6 | county recorders, BLM | binary | published (TIFF 6.0, PDF 1.7) | as images only | OCR confidence only | none | libtiff, Tesseract and others (licences unverified) | 4 | partly specified |
| Deed | 6 | lawyers, title companies | text or scan | none; state law | record courses | none | none, or in words | none confirmed | 0 linked (personal data) | partly specified |
| Metes-and-bounds and strip description | 6 | surveyors; rules by BLM | text | BLM rules public; no national grammar | record courses | closure and area | basis of bearings in words | none confirmed | 2 | specified here |
| Lot and Block description | 6 | subdividers | text | BLM rules public | no | none | none (points to plat) | none confirmed | 3 | specified here |
| PLSS aliquot description | 6 | BLM | text | public | no | none | principal meridian | pyTRS (noncommercial only) | 2 | specified here |
| Recorded plat | 6 | surveyors, counties | scan or CAD | local rules | record courses, monuments | closure, five-part curves | basis of bearings, at times state plane | none found | 2 | partly specified |
| ALTA/NSPS Land Title Survey 2026 | 6 | ALTA, NSPS | PDF | public, copyright | measured and record courses | RPP limit 2 cm + 50 ppm | ground distances | none found | 0 | partly specified |
| BLM/GLO plats and field notes | 6 | GLO, BLM | scan or PDF text | public manuals | yes: bearings, chains, ties | none | true meridian | none found | 4 | partly specified |
| Title commitment (ALTA 2021) | 6 | ALTA | PDF | form text public, use licensed | no | none | none | none found | 2 | partly specified |
| PRIA eRecording XML 2.4.x | 6 | PRIA | text (XML) | open, royalty-free licence with notice | no | none | latitude/longitude, NAD 83 in XSD text | any XML parser | 1 (fragment) | specified here |
| MISMO 3.x (legal description) | 6 | MISMO | text (XML) | licence acceptance needed | no | none | not read | none checked | 0 | partly specified |
| FGDC Cadastral Content Standard 1.4 | 6 | FGDC | no file form | public | model has record courses | reliability, accuracy fields | datum attributes | not applicable | 0 | partly specified |
| ISO 19152 LADM (parts 1-5) | 6 | ISO/TC 211 | no file form | paywalled | model has observations (Part 2) | estimatedAccuracy (length) | ISO 19107 geometry | none checked | 0 | closed: use an implementing format |

## Weak spots

1. **No published machine error rate for bearings and distances** was found, nor one for GLO handwriting. The nearest figures are general character rates for deed books and number fields, and one human typing rate (about 1%). The tool needs its own test set.
2. The WIGLOSR percentages for bearings and distances come from a table that the PDF text extraction pulls apart. I matched rows to field names by order and by equal counts, and the result agrees with the statement in the text (all fields under 2%, ecosystem under 3%). Look at the PDF page before quoting them elsewhere.
3. The metes-and-bounds grammar was tested on three BLM examples, by a script that implements only bearings, distances and one curve form. The Lot/Block, PLSS and field-note excerpts and the PRIA examples were checked by short scripts; the commitment steps by reading only. Old or careless deeds will break all of them. A corpus of real, anonymised deeds is needed.
4. The 2009 BLM Manual (the current one) was not read; field-note rules come from the 1973 edition and an Alaska guide. Pre-1909 note forms are thin.
5. BLM's new land records system (July 2026): download formats, API and terms are unknown.
6. Plat rules are shown from one county and from BLM. Each state differs.
7. The 2021 ALTA/NSPS text could not be opened, so I give no full comparison of 2021 and 2026.
8. PRIA: response schema, 3.0 and vendor dialects not read. DTD and XSD differ; real files may follow either.
9. MISMO: element names come from a third-party viewer of 3.4, not from the current 3.6.3.
10. ISO 19152 was not read; attributes come from papers, those of the first edition.
11. Values for the arpent and the varas outside Texas are not given from a checked source.
12. Copyright of recorded plats, use of the ALTA form text and the MISMO licence are questions for counsel.
13. Licences of the OCR engines named were not checked.
