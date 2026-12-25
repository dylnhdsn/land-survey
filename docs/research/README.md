# Research for the land surveying library

State of 2026-12-25. This page says what each document holds, what is still open, and what needs a person. The documents were compared with one another; where two differed, the wrong one was corrected from its source.

**Where to start.** For a calculation: `math/`. For a file: [the format index](formats/00-index.md), then the entry it names. For rules and the way surveyors work: [01](01-land-surveying.md). For licences of open source parts: [02](02-market.md), section 6.

## Documents

| Document | What it covers | Words | How far checked, by its own account |
|---|---|---|---|
| [01-land-surveying.md](01-land-surveying.md) | How land surveying works in the United States: jobs, instruments, methods, datums, boundary law, the ALTA/NSPS standard, state rules, other countries | 35,435 | linked statements against the opened passage; long texts only in part. Section 9 is a conclusion; state rules need confirmation by a licensed surveyor. |
| [02-market.md](02-market.md) | The market: programs, prices, wishes and complaints of users, open source parts and their licences | 31,698 | public pages, read on one day; it holds market facts, not formulas or layouts. |
| [formats/00-index.md](formats/00-index.md) | Index of all data formats, one row each, with verdict and traps | 7,208 | A summary of the six format files; the rows were compared with their entries and the verdicts counted by script. |
| [formats/01-total-station-and-field-jobs.md](formats/01-total-station-and-field-jobs.md) | Files of total stations, levels, data collectors and adjustment programs | 28,663 | real files parsed by script for the formats under "Tests on real files"; others only on printed or constructed excerpts. Fresh readers checked JobXML, KOF and DynAdjust. |
| [formats/02-gnss.md](formats/02-gnss.md) | GNSS: receiver files, orbits, corrections, vectors, processing reports | 30,538 | parsers written from the entries ran on some 70 real files; excerpts are marked real, invented or constructed. RTCM 3, SBF, UBX, GREIS and BINEX come from open decoders. |
| [formats/03-exchange-and-cad.md](formats/03-exchange-and-cad.md) | LandXML, DXF, DWG, DGN, IFC, GIS exchange, terrain models | 24,267 | every entry against its sources; sample files parsed by script (LandXML 19, DXF 7 and others). Most samples are small test files, not survey office files. |
| [formats/04-point-clouds-and-imagery.md](formats/04-point-clouds-and-imagery.md) | Point clouds, scanner files, drone images and rasters | 18,629 | scripts written from the entries read real files (LAS 18, E57 8, PTX 4, PTS 4, MRK 2 and others), all small. E57 rests on the open implementation. |
| [formats/05-gis-and-control.md](formats/05-gis-and-control.md) | NGS datasheets, geoid and shift grids, coordinate system texts, site calibration, BLM and other services | 19,628 | datasheet columns measured on 1 837 marks; all grid kinds read on real files, NADCON 5 against NCAT; WKT, PROJJSON, BLM and services tested. |
| [formats/06-legal-and-records.md](formats/06-legal-and-records.md) | Deeds, plats, land descriptions, title commitments, recording files, with two grammars | 19,304 | entries against sources, some in parts; grammars run on 14 Federal Register notices and 30 land orders; PRIA tables compared with the DTDs. |
| [math/01-geodesy.md](math/01-geodesy.md) | Ellipsoid, projections, state plane, datums, geoid, heights, time, tides, units, magnetic field | 32,635 | examples recomputed by the author with small scripts and second routes; some published examples reproduced. No other person and no public calculator checked them. |
| [math/02-observations.md](math/02-observations.md) | Reduction of angles, distances and levelling; variances; staking; old bearings and chains | 27,435 | 11 published examples recomputed; all others derived here with a second route, except the refraction value in D.1. |
| [math/03-adjustment.md](math/03-adjustment.md) | Least squares, tests, reliability, accuracy measures, traverses, robust and large nets, calibration to a site | 34,629 | derived examples by two routes; several published ones reproduced. No published whole combined net of GNSS, total station and levelling was found. |
| [math/04-cogo.md](math/04-cogo.md) | Coordinate geometry, curves, spirals, areas, BLM corners, descriptions, plat tables, volumes, LandXML and DXF geometry | 22,418 | worked examples in every entry, part of them published; the rest derived. LandXML and DXF rules come from formats/03. |
| [math/05-gnss.md](math/05-gnss.md) | GNSS from the raw signal to the vector: orbits, clocks, delays, tides, ambiguities, PPP, frames, RTK checks | 36,310 | 69 worked examples, 20 published; I.14 recomputed by a second script. No other person or program has checked the derived ones. |
| [math/06-imaging-lidar-surfaces.md](math/06-imaging-lidar-surfaces.md) | Photogrammetry, laser scanning, point clouds, terrain models, volumes, building outlines | 24,231 | 72 worked examples, 10 published, others with a second route. Bundle, self-calibration and boresight examples are simulations, each with an exact test. |
| [data/01-public-data.md](data/01-public-data.md) | Public data: grids, frames, control, CORS, orbits, antenna files, magnetic models, elevation; address, login, age, terms, what the program may fetch by itself; the same as records in [catalogue.json](data/catalogue.json) | 26,928 | addresses asked on one day, mostly by header or listing, few files opened. Six fresh readers, 36 data sets; the last six passed in full. Terms are our reading, not legal advice, and were not read for every source. |

Words are counted between blanks, tables and links included.

**Corrections and states.** [CORRECTIONS.md](CORRECTIONS.md) lists what the build of the crates found wrong in these documents and what was changed; [states/](states/README.md) holds the rules of single states, so far California.

**Copies.** Some sources could only be read in a copy that is not the publisher's or issuer's, for example a course page or a state agency. Statements that rest on such a copy are marked "not checked against the publisher's copy". Not marked: copies by the author, arXiv and university repositories, archived captures of the issuer's own page, and library scans of books out of copyright.

## Open points

Only points that matter for code: unknown, unverified or not tested. Test them or ask before programming them. The names are those of the entries.

### 01-land-surveying.md

- Section 4.4: the transformation equation on the NGS beta page does not match its table; whether NGS corrects it is unknown.
- Summary: the switch date to the new datums (September 2027) rests on one outside report; do not hard-code it.
- Summary: the final text of Arizona's boundary survey standards (R4-30-305) was not read.
- Summary: New York's state plane law was not read; the US survey foot there comes from the NGS list.
- Section 2: statements marked † or [GK] were not checked; use the format files instead.

### 02-market.md

- Section 6: the right to redistribute Trimble's `runpkr00` is unknown; do not bundle it.
- Section 6: the quality of the open legal description writer was not tested; it is GPL.

### formats/01-total-station-and-field-jobs.md

- JobXML: curvature and refraction, `ScaleFactor` other than 1, resections, rounds, offsets and levels were not tested; time zone of `TimeStamp` not stated.
- JobXML: whether `ErrorScale` or `UnitVariance` must still be applied to a covariance; seen only with `UnitVariance` 1.
- Leica GSI: whether the prism constant is already in the distance (words 51, 58, 59) is not proven.
- Leica IDEX, DBX, Trimble `.job` and DC v10: no layout; use the maker's export.
- Topcon GTS-7: northing first is proven only for files of Topcon Link; whether ppm and prism are applied is unknown.
- Topcon GTS-6: two groups of signed digits, foot marks and other lead characters are unknown.
- Topcon `.mjf`, `.tsj`, Topcon XML: units and other tables unknown; other values of the XML unit indicators unknown.
- Topcon DL: only unit code `8` is proven; first character of the code and some fields unknown.
- Sokkia SDR: the checksum rule is not proven (the one real file disagrees); do not reject a file for it.
- Sokkia SDL: two fields and the unit are unknown; SDR2X level records 60 to 65 not confirmed on a file.
- RW5 GNSS records: degree test proven on two files, vectors on one; units of `G1` to `G3` and of the TDS `CV` record, and whether its scale `SC` is already applied, are not stated.
- GNU Gama: unit of `cov-mat` not stated; mm² is likely.
- Nikon raw: whether SD includes prism constant and weather is unknown; angles of the printed job do not fit its declared unit.
- Leica digital level GSI: method digits other than 1 (BF) in the line-start word are unknown.
- STAR*NET `.dat`: tested on printed files only; the option list may not be complete.
- DynaML: the entry does not say what `XAxis` and `YAxis` hold; the DNA text form has easting or latitude first.
- DynaML and DNA: `.ren` not worked out; `GPSCovariance` order from program code only; units of XML `LLH` covariances unknown.
- FBK: no real file; the comment sign is unknown.
- Geodimeter: labels 11 and 46, the foot used, and whether label 9 holds prism constant and ppm are unknown.
- KOF: decimal or packed degrees unknown; only blocks `01` and `05` tested on real files; coordinate system codes unknown.
- SDMS: full tag list and the foot used are unknown; `HD`, `CS`, `ZN`, `VD` not confirmed; no real file.
- SMI raw: which coordinate is north, the distance unit, and OC and OS lines are unknown.
- Survey Pro, CR5: byte layout of CR5 unknown; export ASCII points.
- Field codes: layouts of Carlson `.fld` and Trimble feature library files unknown.
- JAG3D, ADJUST output: file encoding not confirmed; ADJUST output not read.

### formats/02-gnss.md

- RINEX 3.05 and clock 3.04: not tested on a real file; nor CRINEX clock and escape lines.
- SP3: the text does not define an exponent or base of 0; treat the sigma as unknown.
- SP3 and RINEX clock: whether `GLO` as time system means UTC or UTC + 3 h; ask the user.
- RINEX clock 3.04: columns of file type and system in the first line; columns of the epochs of `# OF CLK REF`.
- ANTEX: time scale of `VALID FROM` and `VALID UNTIL` not named.
- CRINEX: whether the picosecond digits of RINEX 4.02 are kept.
- Septentrio SBF: sign and counting of clock jumps unknown; rule for signal 31 not settled; direction and frame of the base vector not stated.
- Septentrio SBF: marker or ARP position is not certain from the blocks; one receiver-setup layout untested.
- RTCM MSM: observation cells are not laid out; RTCM 2 not tested.
- Javad and Topcon GREIS: message bodies are incomplete; differences of Topcon's dialect unknown.
- NovAtel `RANGE`, BINEX, Trimble RT17: not tested on a real file.
- GVX: files with `SESSION` not tested; the vector frame must be checked.
- Leica SKI ASCII: `@:`, `@;`, `@E`, `@*` and the integer in `@#` unknown; no real file.
- Trimble TDEF: order and units of vector and covariance not checked.
- OPUS: extended text report, OPUS-RS and the XML of OPUS-Projects not seen or not tested.
- RTKLIB `.stat` and the baseline form of `.pos`: not tested.
- SINEX: `CORR`, `INFO` and upper triangle matrices not tested; Bias-SINEX `DSB`, `ISB` and phase biases not tested.
- Emlid `.LLH`: no column list. ComNav raw: no layout.
- RTCM, NMEA, `.pos`, CSRS-PPP, SINEX, GVX: the frame may be missing or incomplete; ask the user.

### formats/03-exchange-and-cad.md

- LandXML `GPSVector` (4.4): the frame is not stated; no sample holds one.
- LandXML `GPSQCInfoLevel2` (4.4): covariance unit not stated, and whether `referenceVariance` is already applied.
- LandXML `orientationAzimuth`, `circleAzimuth` and the instrument precisions: meaning or units not defined by the schema.
- LandXML dialects of Topcon, Trimble and Carlson with raw observations were not seen; HeXML namespace unverified.
- DXF `$INSUNITS` (3): often wrong for survey feet; unverified, so ask before converting.
- DXF GEODATA (4.8), 8-byte integers and MTEXT rotation: not tested; GEODATA version 3 unverified.
- DXF TEXT and MTEXT: `%%d` and most format codes are not described. Layer 0 in blocks (4.7) is unverified.
- DWG: only the file start was checked; use a library or DXF.
- DGN V7: 3D files, arcs and cells not tested.
- GML: zero and sense of `startAngle` and `endAngle`, and the meaning of `bulge`, are unverified.
- GeoPackage: M values, big-endian blobs and curves not tested. KMZ, `Track`, `ExtendedData` not tested.
- GeoTIFF: vertical keys, compression and tiles not tested.
- Carlson TIN: header words and other tags unknown; layout not tested on a file.
- Carlson GRD: row before column order unverified; no Carlson file.
- 12da: arc angle sense unverified; some radius signs and the trailing cubic parabola offset side not stated; no real file.
- GENIO: meaning of `n=`, `*001`, `7=6` and the angle unit unknown or unverified; no sample.
- REB: columns of types 40, 49 and 66 not found; radius sign and straight in type 50 not stated.
- TTM, TN3: no layout found. SVG, InfraGML, parcel fabric: not tested.

### formats/04-point-clouds-and-imagery.md

- LAS: point formats 5, 8, 9 and version 1.5 not tested on a file.
- LAS 1.3 (4.2): that global encoding bits 2 and 3 began with 1.3 is unverified; the document was not available.
- LAZ: the arithmetic coder is not laid out; use a library.
- E57 (4): rotated pose, spherical fields, row and column index, and image projections not tested.
- E57 (4): the meaning of invalid state values 1 and 2 is unverified.
- PTX: point order (column by column, bottom to top) rests on four points of one file.
- PLY `obj_info` and big-endian files, PCD padding fields `_`: unverified or not met.
- RCS, LGS, FLS, ZFS, RXP: layouts unknown. TZF: only a third-party description, not run.
- DJI fields: exact NTRIP tag names and sign of roll unknown; no P1, senseFly or Parrot image tested.
- MRK: the datum is that of the RTK service and is not stated.
- Pix4D `.cam` and Metashape XML: layouts not given. OPF not tested on a project.
- ECW: the header is an observation on two files of version 2.

### formats/05-gis-and-control.md

- NGS datasheet (4): columns are measured, not published; `(E)`, `iFT` and tidal sheets were not seen.
- NGS `.b` grids: the unit of `eht` files was not tested.
- NADCON `.las`, `.los`: the sign was not tested by a point.
- NTv2: rests on an archived copy of the guide; see the points its entry marks as open.
- GTX: VDatum's own grids not tested. BYN: tested on a reduced file, not one of NRCan. ISG: headers only.
- WKT 2: combination rules incomplete; the parser read 52 of 93 examples, most others were not examined.
- WKT 1: Esri `VERTCS` layout unverified. EPSG: SPCS2022 codes not checked.
- Site calibration: JobXML and TDS records not tested on a real file; the meaning of some records is inferred.
- Site calibration: `.cal`, `.cfg`, `TRFSET.DAT`, Carlson `.loc`, Topcon `.gc3` have no known layout.
- GCDB: `.SD`, `.LSA`, `.CON`, `.PGC` not described; `ERRORX` 0 and empty reliability mean unknown.
- FEMA NFHL: "no value" of `STATIC_BFE` (-9999) and the NAD 83 datum are unverified.
- NCAT and VDatum: columns of result files not captured.
- County parcels: the unit of `STArea` is not stated.

### formats/06-legal-and-records.md

- Weak spots 1: no published machine error rate for bearings and distances; the tool needs its own test set.
- Metes-and-bounds grammar: 37 of 87 figures do not close, 4 of them unexplained; no old or OCR-read description tested.
- Lot and Block: parcels were read by hand; no parser was tested.
- Scanned plats: the steps of a semi-automatic reader are a proposal; old handwritten notes not tested.
- PRIA: no whole file tested; response attribute lists and version 3.0 unknown.
- MISMO: names come from a viewer of 3.4; changes to 3.6.3 and the namespace are unknown.
- ISO 19152: standard not read; attributes come from papers, those of the observation classes are unknown.
- BLM/GLO: download formats, API and terms of the new land records system are unknown.

### math/01-geodesy.md

- A.5 Fukushima: from library source only; agrees with three other methods.
- A.1: WGS 84 (G2296) broadcast date rests on a trade journal; the two G1674 dates may be interchanged.
- B.5 Bowring: no published text read; tested numerically only.
- C.8: SPCS2022 zone tables are final beta and may change; size of SPCS 27 rounding differences not found.
- D.5: ITRF and GDA2020 parameters read through NGS and EPSG, not at the issuer.
- D.6: content, fields and interpolation of the IFDM2022 grids unknown.
- E.5: whether the limits of the 6×6 window in NGS's INTG count from 0 or 1; layout of the xGEOID binary files.
- E.5: interpolation rules for xGEOID and CGVD2013v1 unknown.
- E.6: sign of the IGLD 85 corrector is derived; no published example; reason for three sets of VDatum constants unknown.
- F.1: current GLONASS interface document not read; edition 4.0 was used.
- F.3, F.4: outline only, and no published test case for tides.
- G.1: French arpent and arpents outside the two BLM regions not settled; state foot list is that of 2018.
- G.4: linear interpolation between IGRF sets has no published statement or past-date test values here.

### math/02-observations.md

- A.5: vertical angle part of ISO 17123-3 not seen.
- A.9: gyro torque, period and turning-point mean are textbook knowledge without a source read.
- A.10: diurnal aberration has no source read; its value follows from the rotation of the Earth.
- B.2: ppm constants of current Trimble S, SX, R not published; read them from the instrument. Topcon's fraction layout assumed.
- B.3: second velocity correction is derived; 0.25 for microwaves has no source.
- B.4: glass index 1.53 and the -34.4 mm constant have no maker source read.
- B.5: no published calibration with cyclic coefficients to test against.
- C.2: planning values of the standard deviation of k are a choice.
- D.6: FGCS columns for second order class II and third order are partly unreadable.
- E.2: default factor in STAR*NET and "Sigma a priori (GNSS)" in Infinity unknown, also whether the latter is squared.
- E.6: NGS 92 table 4 cells for local RTK not readable.
- G.1: elastic modulus of steel has no source. G.3: no published test value for gufm1.
- G.4: 1894 Manual limits not read; reading a limit as a 95 % bound is an assumption.
- H.1: values for hand-held pole and instrument heights have no source.

### math/03-adjustment.md

- D.3: elimination of the orientation with a negative weight has no source; shown by algebra and example.
- D.7: combined 3D adjustment has only a derived test net.
- E.1, E.2: typical centring errors have no source.
- F.2: class limits of redundancy numbers (0.1, 0.3, 0.7) are practice, not a standard.
- F.9: IGG III middle branch differs between two papers; the original was not read. Huber constants have no primary source.
- G.5: the CEP approximation 0.5887(a+b) has no primary source; prefer the exact integral.
- G.7: the standard states neither multiplier (2.4477 or F) nor use of the a posteriori variance factor.
- G.9: Arizona's new rule not read; states without a confidence level do not say if 95 % is meant.
- H.8: the Gauss-Markov time (263 s) is quoted second hand.
- I.11: what Captivate, MAGNET and Carlson really estimate in one-step and two-step calibration was not read.
- J.6: pivot limits 1e-8 to 1e-10 are a proposal to be tuned.

### math/04-cogo.md

- C.1, C.2: highway spirals are assumed to be clothoids along the curve; no state example opened.
- C.3: current AREMA text not read; deflection and chord formulas left out.
- C.6: no agency superelevation table read.
- D.2: balancing of Manual table 9-2 not repeated. D.10, D.12: Manual figures not fully recomputed.
- E.3: how BLM's CMM and GCDB compute internally was not read.
- E.10: tangent and secant methods, the choice of miles 1 and 5 has no source read.
- F.1: completeness of the description grammar is not shown. The tested grammar is in formats/06.
- G.3, G.6, G.8, G.9: sheet sizes from general knowledge; the others derived, without published numbers.
- H.1: `Parcel` `dirClosure` direction not tested; compute the misclosure by D.1.
- H: GEODATA and the z = -1 case not tested on a real survey drawing.

### math/05-gnss.md

- A.1: NavIC values from RINEX tables only.
- A.5: RTCM 3 contents outline only; HAS, CLAS, MADOCA and B2b only named.
- B.4: QZSS group delay formulas not confirmed.
- B.7: yaw models for noon and midnight turns are not given.
- C.6, C.7: Hopfield constants not confirmed; GPT3, VMF1, VMF3 and GMF coefficients from the authors' code.
- D.2: one Moon coefficient read as 297.85027 (digits swapped in the code); tested on one date.
- D.3: nodal factors and arguments of ocean loading are not given.
- F.5: no table for the fixed failure rate ratio test; the ADOP limit 0.12 is not confirmed.
- F.6: SRIF and RTS formulas not read in a source. F.8: FKP formulas not confirmed.
- F.9: PPP-AR and PPP-RTK in outline only.
- G.3: SIGMA-epsilon constant (0.224) depends on the receiver and is not confirmed.
- G.4: factors of 3 to 10 on formal sigmas have no source.
- H.1: IGb20 to IGc20 change date and NGS code unknown; current PZ-90, GTRF and BDCS realisations not confirmed.
- I.2: no official GLONASS code-phase bias list; values depend on receiver and firmware.
- I.4, I.7: limits of 50 km and 100 m height are our choice; the NGS 30 km limit was seen only in an extract.
- I.12: tolerances are a proposal; no open comparison of programs on the same lines.
- I.14: no published line with all intermediate values; the full chain is tested only by simulation.

### math/06-imaging-lidar-surfaces.md

- A.5: Metashape angle conventions rest on a community manual.
- A.8: Brown's papers not read; change of distortion with focus distance not treated.
- A.9: axis signs of the Pix4D fisheye model not settled; test with one image.
- A.8, Pix4D: sign of the tangential term T2 against OpenCV is derived, not tested on real data.
- A.10: rolling shutter paper read in parts only.
- A.12, C.1: image and matching accuracies are experience values.
- B.1: two misprints in the P3P paper corrected by derivation.
- B.4: Sampson error has no source opened. B.5: five-point method in outline only.
- B.14: "at least five" control points is derived, not from a study.
- D.4: scanner axis error signs follow one paper; makers may differ.
- D.6: limits for rejecting point pairs are usual choices.
- D.9: cloth simulation taken from library source only.
- E.1: order of edge flips for a constraint is derived.
- E.9: constants are of 2000 to 2006, untested on newer instruments.
- F.3, F.4: steps and limits are common practice; kerb heights not tested.

## For the owner or counsel

### Legal questions

Open questions, not legal advice. The facts for 1 to 11 are in [formats/06](formats/06-legal-and-records.md), "Points for counsel".

1. **EPSG data.** May the coordinate system data ship in a paid product, and which notice is enough?
2. **MISMO schema.** May someone who is not a member build and sell a reader?
3. **ALTA commitment form.** Is reading an issued commitment into data a "use" of the form? May its item titles be shown?
4. **ALTA/NSPS 2026 standard.** May the certification and the Table A wording be printed on a plat? The checklist in [01](01-land-surveying.md), section 5, follows the standard item by item in our own words: is that allowed in a product?
5. **PRIA.** Does a reader written from the documented table need the PRIA notice?
6. **Plats.** May users store, trace and share recorded plats? May we keep them as test data?
7. **County records.** Which duties follow from storing deeds, which name private persons?
8. **pyTRS, MetesParser.** Buy a licence, or write our own without looking at their code?
9. **Patents** on turning scanned survey text into drawings: one has expired; later ones were not searched.
10. **Trimble TZF.** The only description comes from an open project whose authors also looked at Trimble's software. May a reader be built on it?
11. **gufm1**, the old magnetic field model: no licence is stated. May its coefficients be shipped?
12. **Open source licences.** The points marked `[LEGAL]` in [02](02-market.md), section 6: LGPL and our terms of use, GPL helper programs kept separate, AGPL when hosting a service, some datum grids, QuestPDF.
13. **JobXML schema.** It carries no licence text. May a reader be generated from it?
14. **Trimble `runpkr00` and VDatum.** The right to pass them on is unclear.
15. **Boundary law tables** in [01](01-land-surveying.md): a lawyer in each state must review them before the product relies on them.

### Things only a person can supply

1. Real field files from survey offices, with permission to use them: total station jobs, levels, GNSS vectors, LandXML with raw observations, large drawings. Most samples so far are small test files.
2. A real site calibration: the report and the matching file from the same job (Trimble, Leica, Topcon or Carlson).
3. A Leica SKI ASCII file with known antenna heights.
4. An extended OPUS report.
5. The paper on the number and place of control points at `dspace.lboro.ac.uk/2134/35995`. It is free to read, but the site refused our scripts; a person can open it in a browser. It is needed for math 06, B.14.
6. The current AREMA text on spirals and one state's superelevation table (math 04, C.3 and C.6), if the library is to give design values.
7. A licensed surveyor to confirm the state rules and the tolerances that we propose.

## Contradictions not settled

1. **Interpolation of older NGS geoids.** Settled for GEOID18: published heights in the mountains of California fit the spline of INTG and not the biquadratic rule (math 01, E.5). For older models it is still open. NGS's program INTG uses a cubic spline on 6×6 nodes; the page of NGS's VDatum says biquadratic for geoids. See [formats 05](formats/05-gis-and-control.md), start of the grid part, and the rule itself in [math 01](math/01-geodesy.md), E.5. Our documents use the rule of INTG for GEOID18. In the two mountain cases of math 01 a spline (on 4×4 nodes) and the biquadratic rule were 2 to 4 mm apart.
