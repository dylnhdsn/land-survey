# Data formats for land surveying: index

Written 2026-12-24. Six files hold the details: [1 total station and field jobs](01-total-station-and-field-jobs.md), [2 GNSS](02-gnss.md), [3 exchange and CAD](03-exchange-and-cad.md), [4 point clouds and imagery](04-point-clouds-and-imagery.md), [5 GIS and control](05-gis-and-control.md), [6 legal and records](06-legal-and-records.md).

## In plain words

**What matters most.** To run calculations we need what the instrument measured, not only the finished coordinates. Many files carry only coordinates. Ranked by how many surveyors in the United States are likely to meet them (our judgement; no public count was found):

1. **Plain point files** (point, north, east, elevation, description). Everybody has them. They carry no measurements, and do not say their unit or zone.
2. **DXF and DWG** drawings, and **LandXML** between office programs.
3. **Field files with real measurements:** Trimble JobXML, Carlson RW5, Leica GSI, Topcon GTS-7, Sokkia SDR, Nikon raw.
4. **GNSS:** RINEX files, and the OPUS report that comes back from NGS.
5. **NGS datasheets**, geoid and datum grids. They tie a job to the national system.
6. **Point clouds:** LAS, LAZ and E57.
7. **STAR*NET** files, digital level files, deeds, plats and BLM land descriptions.

**Open.** These can be read from public descriptions: JobXML, GSI, RW5, SDR, GTS-7, Nikon raw, STAR*NET, RINEX, SP3, ANTEX, LandXML, DXF, LAS, E57, NTv2, GTX, WKT, NGS files and most GIS formats.

**Closed, and the lawful way in.** The user exports from the maker's own program. We never copy a closed format.

| Closed file | Export this | From | Keeps the measurements? |
|---|---|---|---|
| Trimble `.job` | JobXML | Trimble Access or Trimble Business Center | yes, with quality |
| Leica DBX | HeXML/LandXML with observations, or GSI-16 | Captivate or Infinity | yes |
| Topcon `.tsj`, `.mjf` | GTS-7 | MAGNET Field, MAGNET Office or Topcon Link | angles and distances yes, GNSS vectors no |
| Survey Pro `.job`, `.survey` | RAW/RW5 | Survey Pro | yes, with GNSS covariance |
| Trimble T01/T02/T04, Leica MDB, CHC HCN | RINEX 3 | the maker's free converter or office program | yes |
| Carlson `.crd` | ASCII points; use the RW5 for measurements | Carlson Survey | no; the RW5 does |
| Civil 3D objects in DWG | LandXML | Civil 3D | survey data only if chosen in the export |
| ReCap, Cyclone, SCENE, LaserControl, RiSCAN, RealWorks | E57 with separate setups | the same program | scan positions yes |
| DGN V8; ECW | DXF; GeoTIFF | MicroStation; any licensed reader | not applicable |

Exact menu names change with the version, and some are marked **[unverified]** in the entries.

**Traps that move points without any error message**
- International foot or US survey foot: many files do not say which. Ask.
- `DDD.MMSS` looks like a decimal degree.
- North first or east first cannot be seen in a plain file. In GTS-7 files the order must be tested: Topcon's manual describes easting first, but its own sample writes northing first.
- West longitude is positive in NTv2, HTDP and GCDB `.LX` files. In the old NADCON `.los` files and the GTX files `nclo` and `hpgnlo` only the **shift** is positive west; the longitudes in the header are positive east (in `.los` negative in America). In NADCON 5 `.b` files both are positive east.
- Distances may or may not already hold the prism constant and the ppm correction.
- LandXML files use three different zero directions and senses for line directions; test them against the coordinates.
- The accuracies of OPUS-S (static) are ranges, CSRS-PPP sigmas are at 95 %: neither is one sigma. Those of OPUS-RS (rapid static) are standard deviations.

**Proposed order for building importers**

1. Plain points and CSV with a guided dialog for order, unit and zone; WKT/EPSG; GTX, NGS `.bin` and NTv2 grids. Everything later needs these.
2. JobXML, RW5 (with the TDS and FieldGenius dialects), GSI. They cover most US field crews and carry raw data.
3. STAR*NET `.dat`/`.gps`, first as the test bed for the adjustment: input with known results.
4. LandXML and DXF.
5. RINEX 2 and 3 with SP3, ANTEX and CRINEX; OPUS report; NGS datasheet.
6. SDR33, GTS-7, Nikon raw, FBK.
7. Digital levels: Leica GSI, DiNi M5, then Topcon DL.
8. LAS/LAZ and E57; shapefile, GeoPackage, GeoTIFF.
9. NGS G- and B-file, DynaML, Gama; deeds and PLSS descriptions; PRIA XML.
10. The rest on demand, each only after a real file from a user.

Before any importer is released it needs **real files**. Many entries were tested here on public sample files, most of them small; each file's "Weak spots" name the formats without one.

## How far this was checked

| File | Written by | Checked by the lane |
|---|---|---|
| 01 | the lane | excerpts of RW5, Leica level GSI, NGS G-file, SDR33 parsed by script from the entry's tables; GTS-7 and Topcon DL proven by arithmetic (the first scale of Topcon DL was ten times too large, corrected); GeoLab, Columbus, DNA, DiNi M5 and Rec 500 checked against the makers' documents, by F2a. F2a parsed real files of JobXML, GSI-8/16, RW5, SDR2x/SDR33, Nikon, GTS-6, Geodimeter, KOF, Gama, DNA, M5 and Rec 500, and proved the JobXML correction rules, by recomputing coordinates. Printed files only: GTS-7, STAR*NET, SMI, KOF observations, level formats. No real file: GeoLab, Columbus, FBK, SDMS, B-file. Hashes and results in 01 |
| 02 | a subagent; checked and completed field by field by lane F2e | parsers written from the entries were run on some 70 real files; excerpts are marked real, invented or constructed; no "unverified" mark left. Holes are listed under "Weak spots" |
| 03 | a subagent; InfraGML survey elements by the lane; LandXML, DXF, DWG, GeoPackage, Shapefile, GeoJSON, KML, GML and all other entries completed by unit F2b | LandXML: all tables compared with the 1.2 schema by script, 19 real files parsed. DXF: code table, bulge and SOLID order tested on 7 real files, entity table compared with the 2014 reference, OCS rule recomputed. DWG: file start checked on 3 real files. GeoPackage, Shapefile, GeoJSON, KML, GML: parsed 15 real files. DGN V7: one 2D file recomputed. IFC, PDF georegistration, File Geodatabase, CSV, Esri grid, GeoTIFF: 15 more files read, clothoid and map registration recomputed. **No sample file: Carlson GRD and TIN, 12da, GENIO, REB, SVG, InfraGML** |
| 04 | a subagent; checked and completed by unit F2c | Read by scripts written from the entries: LAS 18 files, LAZ, COPC 2, E57 8, PTX 4, PTS 4, PLY 5, PCD 7, drone images 6, MRK 2, PPKRAW, control point lists 7, world files 3, GeoTIFF 3, JPEG 2000 3, ECW headers 2, DNG 1. LAS waveform sign, MRK time (GPS) and pixel origin settled. **No sample: RCS, LGS, FLS, ZFS, RXP, TZF; LAS formats 5, 8, 9; E57 spherical points** |
| 05 | a subagent; checked and completed by unit F2c | Grids of every kind read, NADCON 5 compared with NCAT; datasheet columns on 1 837 marks; CORS lists, site logs, GeodesyML; WKT and PROJJSON parsed; BLM layers and GCDB files recomputed; VDatum, HTDP, parcels, 3DEP and flood services answered. **No sample: a file with a site calibration, GLO images** |
| 06 | a subagent; checked and completed by F2d | Every entry checked against its sources, long sources by search and in parts; paywalled ISO and licence-bound MISMO text not read. PRIA tables equal the DTDs (54 elements, by script). Both description grammars were run as printed: 878 of 916 calls in 14 real Federal Register notices read, 50 of 87 figures closed, the other 37 sorted by cause; in 30 real land orders 9 of 54 lists give the printed acres, the rest hold lots, exceptions or misprints. Lots read by hand on 1 notice. One plat PDF opened for its image data. **Not tested: whole PRIA file, TIFF, reading of a plat image, old field notes; Saint Paul title file not reopened (size).** Points for counsel are listed in 06 |

The subagents ran their own checks; each file lists them under "Weak spots". All 478 web links were requested on 2026-12-24: 467 answered, 8 refused or were down, 2 are dead (the KOF description, of which [file 01](01-total-station-and-field-jobs.md) names an archive copy that works, and one BLM data page) and 1 server did not answer. Statements marked **[unverified]** need a source before they are used in code.

**Verdicts.** *Specified here*: an importer can be written from the entry. *Partly specified*: some layout is missing, or the entry is short; it says what. *Closed*: no public layout; use the export.

## All formats

| Format | Family | Maker | Text/binary | Specification | Raw observations | Covariance/quality | Coordinate system | Open reader (licence) | Public samples | Verdict |
|---|---|---|---|---|---|---|---|---|---|---|
| Trimble JobXML | [1](01-total-station-and-field-jobs.md) | Trimble | text (XML) | public schema | yes | yes | yes | none confirmed | 3 | specified here |
| Trimble .job, DC v10 | [1](01-total-station-and-field-jobs.md) | Trimble | binary / text | unpublished | yes | yes | yes | none | 0 | closed: export JobXML from Trimble Access or TBC |
| Leica GSI-8/16 | [1](01-total-station-and-field-jobs.md) | Leica | text | public manual | yes | partly | no | Total Open Station (GPL) | see entry | specified here |
| Leica DBX | [1](01-total-station-and-field-jobs.md) | Leica | binary | unpublished | yes | yes | yes | none | 0 | closed: export HeXML or GSI-16 |
| Leica HeXML | [1](01-total-station-and-field-jobs.md) | Leica | text (XML) | base public, extension not | yes | partly | partly | as LandXML | 0 | partly specified |
| Leica format file output, IDEX | [1](01-total-station-and-field-jobs.md) | Leica | text | user defined / old manual | varies | varies | no | none | 0 | partly specified |
| Topcon GTS-7 | [1](01-total-station-and-field-jobs.md) | Topcon | text | public manual | yes | no | no | none confirmed | 1 printed | specified here |
| Topcon GTS-6, FC-5 | [1](01-total-station-and-field-jobs.md) | Topcon | text | sample only | yes | no | no | none | 1 | partly specified |
| Topcon TopSURV .tsj | [1](01-total-station-and-field-jobs.md) | Topcon | binary | unpublished | yes | unknown | unknown | none | 0 | closed: export GTS-7 or LandXML |
| Topcon MAGNET .mjf | [1](01-total-station-and-field-jobs.md) | Topcon | binary (SQLite) | unpublished | yes | unknown | unknown | mjf2gsi8 (licence not checked) | 0 | partly specified; export GTS-7 or LandXML |
| Topcon XML | [1](01-total-station-and-field-jobs.md) | Topcon | text (XML) | sample only | yes | no | no | none | 1 printed | partly specified |
| Sokkia SDR20/SDR2x, SDR33 | [1](01-total-station-and-field-jobs.md) | Sokkia | text | public manual | yes | no | no | Total Open Station (GPL) | see entry | specified here |
| Carlson RW5 | [1](01-total-station-and-field-jobs.md) | Carlson | text | public | yes | GNSS only | comments | Total Open Station (GPL) | see entry | specified here |
| TDS / Survey Pro RAW, RW5 | [1](01-total-station-and-field-jobs.md) | TDS, Trimble | text | public copy | yes | GNSS only | yes | none complete | printed | specified here |
| FieldGenius RAW | [1](01-total-station-and-field-jobs.md) | MicroSurvey | text | public | yes | GNSS only | yes | none | printed | specified here |
| Survey Pro .job/.survey | [1](01-total-station-and-field-jobs.md) | Trimble/Spectra | binary | unpublished | yes | yes | yes | none | 0 | closed: export RAW/RW5 |
| Carlson .crd/.cgc, TDS .cr5 | [1](01-total-station-and-field-jobs.md) | Carlson, TDS | binary | unpublished | no | no | no | none | 0 | closed: export ASCII points |
| SMI raw | [1](01-total-station-and-field-jobs.md) | SMI | text | not found | yes | no | no | none | 2 printed | partly specified |
| Nikon raw V2.00 | [1](01-total-station-and-field-jobs.md) | Nikon | text | public manual | yes | no | no | Total Open Station (GPL) | 4 | specified here |
| Geodimeter .job/.are | [1](01-total-station-and-field-jobs.md) | Geodimeter, Trimble | text | public stylesheet | yes | no | no | none | 1 | partly specified |
| Stonex, CHC, South, ComNav, GeoMax | [1](01-total-station-and-field-jobs.md) | various | varies | none found | varies | partly | partly | none | 0 | closed: export RW5 or CSV, and RINEX |
| Emlid Flow CSV | [1](01-total-station-and-field-jobs.md) | Emlid | text | header public | no | RMS | name | any CSV | 1 header | partly specified |
| Leica level GSI | [1](01-total-station-and-field-jobs.md) | Leica | text | public | yes | repeats | no | Total Open Station (GPL) | 1 printed | specified here |
| DiNi M5 | [1](01-total-station-and-field-jobs.md) | Zeiss, Trimble | text | public guide | yes | sR | no | JAG3D (GPL) | 1 tested (total station), 1 printed | specified here |
| DiNi REC-500, Rec E | [1](01-total-station-and-field-jobs.md) | Zeiss, Trimble | text | public guide | yes | sR | no | none confirmed | 1 tested (total station) | specified here |
| Topcon DL | [1](01-total-station-and-field-jobs.md) | Topcon | text | sample only | yes | no | no | JAG3D (GPL) | 1 printed | partly specified |
| Sokkia SDL | [1](01-total-station-and-field-jobs.md) | Sokkia | text | not found | yes | no | no | none | 0 | partly specified |
| STAR*NET .dat, .gps | [1](01-total-station-and-field-jobs.md) | MicroSurvey | text | public summary | yes | yes | project file | none confirmed | printed | specified here |
| STAR*NET .lst | [1](01-total-station-and-field-jobs.md) | MicroSurvey | text | none | no | yes | yes | none | 0 | partly specified; use .dat |
| GNU Gama XML | [1](01-total-station-and-field-jobs.md) | GNU | text (XML) | public | yes | yes | no | GNU Gama (GPL) | 3, more in its source | specified here |
| DynAdjust DynaML | [1](01-total-station-and-field-jobs.md) | Geoscience Australia | text (XML) | public schema | yes | yes | frame, epoch | DynAdjust (Apache 2.0) | in its source | specified here |
| DynAdjust DNA text | [1](01-total-station-and-field-jobs.md) | Geoscience Australia | text | public guide | yes | yes | frame, epoch | DynAdjust (Apache 2.0) | 7 tested | specified here |
| NGS G-file | [1](01-total-station-and-field-jobs.md) | NOAA NGS | text | public | vectors | yes | frame code | none confirmed | printed | specified here |
| NGS B-file | [1](01-total-station-and-field-jobs.md) | NOAA NGS | text | public | yes (means) | sigmas | yes | none confirmed | 1, not tested | partly specified |
| GeoLab .iob, Columbus, JAG3D | [1](01-total-station-and-field-jobs.md) | various | text | public (GeoLab, Columbus), source (JAG3D) | yes | yes | ellipsoid only | JAG3D (GPL) | printed (Columbus) | GeoLab, Columbus specified here; JAG3D partly specified |
| ADJUST output | [1](01-total-station-and-field-jobs.md) | NOAA NGS | text | not read | no | yes | yes | none | 0 | partly specified |
| Autodesk FBK | [1](01-total-station-and-field-jobs.md) | Autodesk | text | public help | yes | no | no | none | 0 | specified here |
| KOF | [1](01-total-station-and-field-jobs.md) | Norkart | text | public (archive copy) | yes | yes | yes | kof-parser (MIT) | 3 | specified here |
| AASHTO SDMS | [1](01-total-station-and-field-jobs.md) | AASHTO | text | sold | yes | no | partly | none | 0 | partly specified |
| Plain ASCII points (PNEZD) | [1](01-total-station-and-field-jobs.md) | none | text | none exists | no | no | no | any | printed | specified here |
| Field codes and linework | [1](01-total-station-and-field-jobs.md) | various | text | public help | - | - | - | none | printed | specified here |
| Code tables .fld, .fcl, .fxl, .fdb_xdef, .f2f_xdef, AutoMAP | [1](01-total-station-and-field-jobs.md) | Carlson, Trimble, Autodesk, MicroSurvey | mixed | unpublished | - | - | - | none | 0 | partly specified |
| RINEX 2.10/2.11 | [2](02-gnss.md) | IGS/RTCM | text | public | yes | signal strength, LLI | approximate XYZ, no epoch | RTKLIB (BSD-2), georinex (MIT) | 3+ | specified here |
| RINEX 3.00-3.05 | [2](02-gnss.md) | IGS/RTCM | text | public | yes | signal strength, LLI | approximate XYZ, no epoch | RTKLIB (BSD-2), georinex (MIT) | 3+ | specified here |
| RINEX 4.00-4.02 | [2](02-gnss.md) | IGS/RTCM | text | public | yes | signal strength, LLI | approximate XYZ, no epoch | georinex (MIT), nav-solutions/rinex (MPL-2.0) | 1 | specified here |
| RINEX met | [2](02-gnss.md) | IGS/RTCM | text | public | weather | sensor accuracy | sensor position | none confirmed | 1 | specified here |
| CRINEX 1/3 | [2](02-gnss.md) | GSI | text | public (source) | yes | as RINEX | as RINEX | hatanaka, georinex (MIT) | 3 | specified here |
| Trimble T01/T02/T04 | [2](02-gnss.md) | Trimble | binary | closed | yes | unknown | unknown | none | 0 | closed: use export RINEX |
| Trimble RT17/RT27 | [2](02-gnss.md) | Trimble | binary | not public | yes | unknown | unknown | RTKLIB, RT17 (BSD-2) | 0 | partly specified |
| Leica MDB, LB2 | [2](02-gnss.md) | Leica | binary | closed | yes | unknown | unknown | none | 0 | closed: use export RINEX |
| GREIS (JPS, TPS) | [2](02-gnss.md) | Javad, Topcon | binary | public manual | yes | C/N0, flags | not checked | RTKLIB (BSD-2) | 1 | partly specified |
| SBF | [2](02-gnss.md) | Septentrio | binary | public manual | yes | full covariance blocks | datum code | RTKLIB (BSD-2), pysbf2 (BSD-3) | 3 | specified here (5 blocks) |
| UBX | [2](02-gnss.md) | u-blox | binary | public manual | yes | sigmas, NED covariance | not checked | pyubx2 (BSD-3), RTKLIB | 2 | specified here (RXM-RAWX) |
| NovAtel OEM | [2](02-gnss.md) | NovAtel | binary | public manual | yes | sigmas | not checked | RTKLIB (BSD-2) | 2 | partly specified |
| CHC HCN | [2](02-gnss.md) | CHC | binary | closed | yes | unknown | unknown | none | 0 | closed: use export RINEX |
| BINEX | [2](02-gnss.md) | EarthScope | binary | public | yes | C/N0 | site metadata | RTKLIB (BSD-2) | 0 | partly specified |
| RTCM 2/3, NTRIP | [2](02-gnss.md) | RTCM | binary | sold | yes | MSM | reference ARP, no datum | RTKLIB, pyrtcm (BSD-3) | 5 | partly specified (frame, station messages, MSM header, NTRIP 1) |
| NMEA 0183 GGA/GST | [2](02-gnss.md) | NMEA | text | sold; openly documented | no | GST sigmas, ellipse | not recorded | pynmeagps (BSD-3), pynmea2 (MIT) | 3 | specified here |
| SP3-c/d | [2](02-gnss.md) | IGS | text | public | no | per satellite | frame named | RTKLIB, georinex | 4 | specified here |
| ANTEX 1.4 | [2](02-gnss.md) | IGS | text | public | no | RMS blocks | n/a | RTKLIB (BSD-2) | 2+ | specified here |
| ANTEX 2.0 | [2](02-gnss.md) | IGS | text | public (CC BY 4.0) | no | not stated here | frame named | none found | 2 | specified here |
| RTKLIB .pos/.stat | [2](02-gnss.md) | RTKLIB | text | open source | no | sigmas and cross terms | that of the base, not recorded | RTKLIB (BSD-2), JOSM (GPL) | 2 | specified here |
| GNSS Vector Exchange | [2](02-gnss.md) | NGS; written by Trimble | text (XML) | public (1.0, schema) | no | sigmas, correlations (ECEF) | geocentric deltas; frame named, see trap | none | 1 | specified here |
| OPUS report | [2](02-gnss.md) | NGS | text | public page | no | ranges (OPUS-S) or standard deviations (OPUS-RS), no covariance | NAD 83 and ITRF, epoch | none confirmed | 1 printed | specified here |
| OPUS extended, XML | [2](02-gnss.md) | NGS | text, XML | schema through opusxml | no | ranges (OPUS-S) or standard deviations (OPUS-RS); formal covariance; G-file records | NAD 83 and IGS, epoch | opusxml (BSD-3) | 2 | specified here (XML); extended text not seen |
| CSRS-PPP .sum | [2](02-gnss.md) | NRCan | text | public | no | 95 % sigmas, correlations | frame, epoch | none confirmed | 1 | specified here |
| CSRS-PPP .pos, .csv | [2](02-gnss.md) | NRCan | text | public | no | 95 % sigmas (.pos only) | frame, epoch (.pos only) | none | 3 | specified here |
| AUSPOS | [2](02-gnss.md) | Geoscience Australia | PDF, SINEX | PDF not a data format; SINEX public | no | 95 % in the PDF; SINEX full | ITRF, GDA2020, GDA94 | none | 0 | partly specified; use SINEX |
| PTNL,PJK | [2](02-gnss.md) | Trimble | text | public | no | quality, DOP | not recorded | none confirmed | 2 printed | specified here |
| Leica SKI ASCII | [2](02-gnss.md) | Leica | text | not found; read from an example | vectors | cofactors and m0, not covariances | WGS 84 | none | 1 printed | partly specified |
| Other NMEA (GSA, GSV, RMC, ZDA), PTNL,GGK | [2](02-gnss.md) | NMEA, Trimble | text | sold / public help | no | DOP, quality | not recorded | pynmeagps (BSD-3), pynmea2 (MIT) | 3 | specified here |
| Emlid logs (UBX, RTCM3, RINEX; `.LLH`) | [2](02-gnss.md) | Emlid | mixed | not found | yes | `.LLH`: no column list found | not recorded | RTKLIB (BSD-2) | 0 | partly specified: read the logs as UBX, RTCM3 or RINEX |
| ComNav raw | [2](02-gnss.md) | ComNav | binary | no public description found | yes | unknown | unknown | none | 0 | partly specified; use RINEX |
| Leica M00 | [2](02-gnss.md) | Leica | binary | not found | yes | unknown | WGS 84 | none | 0 | closed: use export RINEX |
| Trimble `.asc`, TDEF, TBC vector export | [2](02-gnss.md) | Trimble | text | stylesheet, not laid out here | vectors | yes, layout not read | WGS 84 | none | 0 | partly specified; prefer GNSS Vector Exchange or JobXML |
| LandXML GPS observations | [2](02-gnss.md) | LandXML.org | text (XML) | public schema, see 03 | vectors | covariance in GPSQCInfoLevel2, unit not stated | frame not stated | none confirmed | 0 | specified here (in 03), not tested |
| OPUS-Projects output | [2](02-gnss.md) | NGS | text | G-file, SINEX, GVX public; XML report not | vectors | yes | frame code | none | 0 | partly specified: read as G-file or SINEX |
| YUMA, SEM | [2](02-gnss.md) | US Coast Guard | text | field lists public | no | no | n/a | none confirmed | 2 | specified here |
| SINEX 2.x | [2](02-gnss.md) | IERS | text | public (2.02) | no | full matrix | geocentric, epoch | none confirmed | 2 | specified here |
| BLQ | [2](02-gnss.md) | Onsala | text | public | no | none | n/a | RTKLIB (BSD-2) | 2 | specified here |
| CLK, IONEX, ERP, Bias-SINEX | [2](02-gnss.md) | IGS | text | public | no | sigmas | n/a | RTKLIB (part) | 1 or more each | specified here |
| LandXML 1.2 (1.0, 1.1, 2.0 draft) | [3](03-exchange-and-cad.md) | LandXML.org | text (XML) | public schema | yes | partly (GNSS vectors, standard errors) | yes, free text and EPSG | Total Open Station (GPL-3.0), partial | 60+, 19 tested | specified here |
| DXF | [3](03-exchange-and-cad.md) | Autodesk | both | public | no | no | rarely (GEODATA) | ezdxf (MIT), GDAL (MIT) | 2 folders, 7 tested | specified here (survey subset) |
| DWG | [3](03-exchange-and-cad.md) | Autodesk | binary | reverse-engineered (ODA PDF) | no | no | rarely | LibreDWG (GPL) | 1 folder, headers of 3 read | partly specified; export DXF |
| Civil 3D objects in DWG | [3](03-exchange-and-cad.md) | Autodesk | binary | closed | no | no | drawing setting | none | 0 | closed: use export LandXML |
| Carlson drawing conventions | [3](03-exchange-and-cad.md) | Carlson | both | public in part | no | no | no | as DXF | 0 | partly specified |
| DGN V7 | [3](03-exchange-and-cad.md) | Intergraph/Bentley | binary | public | no | no | no | GDAL (MIT) | 1 tested | partly specified (2D importer possible) |
| DGN V8 | [3](03-exchange-and-cad.md) | Bentley | binary | closed | no | no | possible | none without ODA | 0 | closed: use export DXF |
| IFC 4.3 | [3](03-exchange-and-cad.md) | buildingSMART | text | public | no | no | yes | IfcOpenShell (LGPL-3.0) | 10 tested | partly specified (alignment and georeferencing complete) |
| InfraGML / LandInfra | [3](03-exchange-and-cad.md) | OGC | text (XML) | public | yes | yes, model | yes | none for survey | 0 | partly specified |
| CityGML | [3](03-exchange-and-cad.md) | OGC | text (XML) | public | no | no | yes | GDAL, generic (MIT) | 0 | partly specified |
| GeoJSON | [3](03-exchange-and-cad.md) | IETF | text | public | no | no | WGS 84 only | GDAL (MIT) | RFC and 2 tested | specified here |
| KML/KMZ | [3](03-exchange-and-cad.md) | OGC/Google | text, zipped | public | no | no | WGS 84 only | GDAL (MIT) | 2 tested | specified here (geometry, attributes) |
| GML | [3](03-exchange-and-cad.md) | OGC | text (XML) | public | no | no | yes | GDAL (MIT) | 1 tested | partly specified |
| Shapefile and .prj | [3](03-exchange-and-cad.md) | Esri | binary | public | no | no | yes (.prj) | GDAL (MIT) | many, 6 tested | specified here |
| File Geodatabase | [3](03-exchange-and-cad.md) | Esri | binary | reverse-engineered; API Apache 2.0 | no | no | yes | GDAL (MIT) | 1 tested | partly specified |
| Esri parcel fabric export | [3](03-exchange-and-cad.md) | Esri | binary | public in part | no | partly | yes | GDAL (MIT) | 0 | partly specified |
| GeoPackage | [3](03-exchange-and-cad.md) | OGC | binary (SQLite) | public | no | no | yes | GDAL (MIT) | 4 tested | specified here (vector) |
| SVG | [3](03-exchange-and-cad.md) | W3C | text | public | no | no | no | many | 0 | partly specified |
| PDF, georegistered PDF | [3](03-exchange-and-cad.md) | ISO/Adobe, OGC/TerraGo | binary | public in part | no | no | if georegistered | GDAL (MIT) | 3 tested | partly specified |
| CSV/TXT with headers | [3](03-exchange-and-cad.md) | none | text | none exists | no | partly | rarely | GDAL (MIT) | 2 tested | specified here |
| Trimble TTM, Topcon TN3/TP3 | [3](03-exchange-and-cad.md) | Trimble, Topcon | binary | closed | no | no | unknown | none found | 0 | closed: use export LandXML |
| Carlson TIN / FLT | [3](03-exchange-and-cad.md) | Carlson | binary | reverse-engineered in part | no | no | no | PerfectTIN, writer (LGPL) | 0 | partly specified |
| Trimble `.tin` | [3](03-exchange-and-cad.md) | Trimble | binary | not found | no | no | no | none | 0 | closed: use export LandXML |
| Carlson GRD | [3](03-exchange-and-cad.md) | Carlson | text | public | no | no | no | none found | 0 | specified here, not tested |
| Esri ASCII grid | [3](03-exchange-and-cad.md) | Esri | text | public | no | no | .prj only | GDAL (MIT) | 2 tested | specified here |
| GeoTIFF / COG grids | [3](03-exchange-and-cad.md) | OGC | binary | public | no | no | yes | GDAL (MIT) | 1 tested | partly specified |
| 12da, GENIO, REB | [3](03-exchange-and-cad.md) | 12d, Bentley, Germany | text | public (12da); by third parties (GENIO, REB) | no | no | no | 12da_to_agent (MIT) | 1 invented | partly specified (12da: survey subset from the maker's document, not tested on a real file) |
| LAS 1.0-1.5 | [4](04-point-clouds-and-imagery.md) | ASPRS | binary | public | no (time, intensity only) | no | yes (GeoTIFF keys or WKT) | PDAL (BSD), las-rs (MIT) | 18 tested | specified here, tested |
| LAZ | [4](04-point-clouds-and-imagery.md) | rapidlasso | binary | public specification and open source, Apache 2.0 | no | no | as LAS | LASzip, laz-perf, laz-rs (Apache 2.0) | tested | partly specified (container here, tested; decoder by library) |
| COPC | [4](04-point-clouds-and-imagery.md) | Hobu | binary | public | no | no | WKT | PDAL (BSD) | 2 tested | specified here, tested (points need LAZ library) |
| E57 | [4](04-point-clouds-and-imagery.md) | ASTM | XML + binary | standard sold; open reference code | partly (spherical points, pose) | no | optional string | libE57Format (BSL-1.0), pye57 (MIT) | 8 tested | specified here, tested |
| PTX | [4](04-point-clouds-and-imagery.md) | Leica | text | not published; described openly | no (pose, grid) | no | no | PDAL (BSD) | 4 tested | specified here, tested (point order from one sample) |
| PTS | [4](04-point-clouds-and-imagery.md) | Leica | text | not published; described openly | no | no | no | PDAL (BSD) | 4 tested | specified here, tested |
| XYZ/TXT/CSV cloud | [4](04-point-clouds-and-imagery.md) | none | text | convention | no | no | no | PDAL (BSD) | 4+ | specified here |
| PLY | [4](04-point-clouds-and-imagery.md) | Stanford | text or binary | public | no | no | no | PDAL (BSD), trimesh (MIT) | 5 tested | specified here, tested |
| PCD | [4](04-point-clouds-and-imagery.md) | PCL | text or binary | public | no | no | no | PCL (BSD) | 7 tested | specified here, tested |
| RCP/RCS | [4](04-point-clouds-and-imagery.md) | Autodesk | binary | closed | no | unknown | unknown | PclIO (MIT), experimental, not run | 0 | closed: use export structured E57 from ReCap Pro |
| LGS/LGSx | [4](04-point-clouds-and-imagery.md) | Leica | binary | closed | unknown | unknown | unknown | PclIO (MIT), experimental, not run | 0 | closed: use export E57 (separate setups) or PTX |
| FLS/FWS | [4](04-point-clouds-and-imagery.md) | FARO | binary | closed; SDK ended 2022 | yes, not readable | unknown | unknown | PclIO (MIT), experimental, not run | 0 | closed: use export E57 from SCENE |
| ZFS/ZFPRJ | [4](04-point-clouds-and-imagery.md) | Zoller + Froehlich | binary | closed | yes, not readable | unknown | unknown | none | 0 | closed: use export E57 from LaserControl |
| RXP/RDBX | [4](04-point-clouds-and-imagery.md) | RIEGL | binary | closed; library for customers | yes, via library | unknown | unknown | PDAL plugin (BSD) + RIEGL library | 0 | closed: use export E57 or LAS |
| TZF/RWP/TDX | [4](04-point-clouds-and-imagery.md) | Trimble | binary | closed; X9 `.tzf` described by a third party | `.tzf`: range, two angles, tilt (third party) | unknown | unknown | trimble-tzf (Apache-2.0), X9 `.tzf` only, not run | 0 | closed: use export gridded E57 |
| Drone EXIF/XMP | [4](04-point-clouds-and-imagery.md) | DJI and others | XML in JPEG/TIFF | public in part | partly (position, attitude) | yes (RtkStd, RtkFlag) | no; Pix4D tags may name it | ExifTool (GPL-3.0) | 6 tested | specified here, tested (DJI, Autel); partly (others) |
| DJI .MRK | [4](04-point-clouds-and-imagery.md) | DJI | text | public | partly (time, offset) | yes (3 sigmas, flag) | no | ph4rtk_ppk | 2 tested | specified here, tested |
| DJI PPK .bin/.obs | [4](04-point-clouds-and-imagery.md) | DJI | RTCM / RINEX | public in part | yes | as RINEX | no | RTKLIB, see family 2 | 1 of each tested | partly specified (RTCM and RINEX as in family 2, tested) |
| DJI flight log | [4](04-point-clouds-and-imagery.md) | DJI | binary | closed; reverse-engineered | no | no | no | dji-log-parser (MIT) | 0 | partly specified |
| World file | [4](04-point-clouds-and-imagery.md) | Esri | text | public convention | no | no | no | GDAL (MIT) | 3 tested | specified here, tested |
| GeoTIFF tags | [4](04-point-clouds-and-imagery.md) | OGC | binary | public | no | no | yes | GDAL (MIT) | 3 tested | partly specified (georeference here, tested; full in family 3) |
| DNG | [4](04-point-clouds-and-imagery.md) | Adobe | binary | published, page refused access | no | no | no | ExifTool (GPL-3.0) | 1 tested (metadata) | partly specified |
| ECW | [4](04-point-clouds-and-imagery.md) | Hexagon | binary | closed; SDK | no | no | yes | GDAL + SDK | 2 tested (header) | closed: use export GeoTIFF (georeference of version 2 laid out) |
| JPEG 2000 | [4](04-point-clouds-and-imagery.md) | ISO/IEC | binary | standard sold | no | no | yes | OpenJPEG (BSD) | 3 tested (georeference) | partly specified (georeference here, tested) |
| Pix4D/Metashape/ODM files | [4](04-point-clouds-and-imagery.md) | several | text, XML, JSON | user help; OPF public (CC BY 4.0) | no | partly (accuracies) | partly | ODM (AGPL-3.0) | 1 collection; OPF examples | partly specified (OPF, geolocation, ODM here) |
| GCP files | [4](04-point-clouds-and-imagery.md) | several | text | public (ODM, Pix4D OPF) | image marks only | OPF: sigmas | yes (ODM) | ODM (AGPL-3.0) | 7 tested | specified here, tested (ODM) |
| NGS datasheet | [5](05-gis-and-control.md) | NGS | text | public PDF, 2026-12-03; columns measured | no | σ N, E, h, correlation; orders | datum, realization, epoch | none alive found | 1 837 marks tested | specified here, tested |
| NGS web services | [5](05-gis-and-control.md) | NGS | JSON | public pages | no | as datasheet; geoid error | datum, epoch in fields | any JSON library | live answers tested | specified here, tested |
| CORS coordinate files | [5](05-gis-and-control.md) | NGS | text | by example | no | none | frame and epoch in text | none found | 2 460 stations tested | specified here, tested |
| IGS site log | [5](05-gis-and-control.md) | IGS | text | public v2.0 | no | tie accuracy | ITRF, approximate | none examined | 2 tested | specified here, tested |
| GeodesyML | [5](05-gis-and-control.md) | Geoscience Australia | XML | public XSD, read | no | unknown | GML | GeodesyML Java bindings (not checked) | 1 tested | partly specified (site log part here, tested) |
| NCAT / VDatum / HTDP files | [5](05-gis-and-control.md) | NGS, NOAA | text | public guides, source | HTDP through Bluebook | VDatum vertical uncertainty | outside the file | HTDP source (U.S. government work) | 5 files, 2 services tested | specified here, tested |
| NGS geoid `.bin` | [5](05-gis-and-control.md) | NGS | binary | public readme | no | no | file name only | GDAL/PROJ through conversion | tested | specified here, tested |
| NGS `.b` | [5](05-gis-and-control.md) | NGS | binary | public report 63 | no | separate error grids | file name only | GDAL (MIT) | tested | specified here, tested |
| NADCON `.las/.los` | [5](05-gis-and-control.md) | NGS | binary | public report 63 | no | no | none | GDAL (MIT) | tested | specified here, tested |
| NADCON 5, VERTCON 3 grids (NGS `.b`) | [5](05-gis-and-control.md) | NGS | binary | public | no | error grids | per product | PROJ, as GTG (MIT) | tested, agrees with NCAT | specified here, tested (entry NGS `.b`) |
| GTX | [5](05-gis-and-control.md) | NOAA | binary or text | public page | no | no | file name only | PROJ, GDAL (MIT) | tested | specified here, tested |
| NTv2 | [5](05-gis-and-control.md) | NRCan | binary or text | maker's guide (archived copy); 3 open readers | no | per node | 8-character names | PROJ, GDAL (MIT) | tested | specified here, tested |
| BYN | [5](05-gis-and-control.md) | NRCan | binary | public PDF (2023) | no | `.err` file | codes in header | GDAL (MIT) | 1 tested (reduced) | specified here, tested on a reduced file |
| ISG | [5](05-gis-and-control.md) | ISG | text | public PDF 2.0 | no | no | names, EPSG code | GDAL (MIT) | headers tested | specified here, headers tested |
| GTG | [5](05-gis-and-control.md) | PROJ | TIFF | public v0.3 | no | optional samples | codes or WKT | PROJ, GDAL (MIT) | tested | specified here, tested |
| WKT 2:2019 | [5](05-gis-and-control.md) | OGC/ISO | text | public 18-010r7 | no | ensemble, operation accuracy | is one | PROJ (MIT) | 52 examples parsed | specified here, tested |
| WKT 1, Esri `.prj` | [5](05-gis-and-control.md) | OGC, Esri | text | public, dialects | no | no | is one | PROJ, GDAL (MIT) | tested | specified here, tested |
| PROJ string, PROJJSON | [5](05-gis-and-control.md) | PROJ | text, JSON | public, schema 0.7 | no | accuracy members | is one | PROJ (MIT) | documentation examples | specified here |
| EPSG registry | [5](05-gis-and-control.md) | IOGP | database | public, terms | no | accuracy of operations | is one | PROJ (MIT) | not applicable | specified here |
| Calibration files (.dc, .cal, TRFSET, .gc3, ...) | [5](05-gis-and-control.md) | Trimble, Leica, Carlson, Topcon, MicroSurvey | mixed | JobXML schema and TDS records public; others unpublished | no | residuals in some | maker's own | none found | 0 | partly specified (JobXML, TDS records, not tested); others closed: use JobXML or the report |
| CadNSDI / GCDB | [5](05-gis-and-control.md) | BLM | geodatabase, SHP, REST | fields from the service; GCDB guide of BLM Oregon | no | in the point layer | NAD 83 | GDAL (MIT) | layers and GCDB files tested | specified here, tested |
| GLO records | [5](05-gis-and-control.md) | BLM | images | web site only; TIFF and JPEG 2000 by BLM rule | as pictures | no | none | image libraries | 0 | partly specified |
| County parcels | [5](05-gis-and-control.md) | counties | mixed | none common | no | no | state plane mostly | GDAL (MIT) | 1 service tested | partly specified |
| 3DEP | [5](05-gis-and-control.md) | USGS | LAZ, GeoTIFF, EPT | public specification 1.2 read, newest not | point clouds | in reports | per project | GDAL (MIT), PDAL (BSD) | 2 services tested | partly specified |
| FEMA NFHL | [5](05-gis-and-control.md) | FEMA | geodatabase, SHP, REST | public PDF, refused access; field list from a university copy | no | no | NAD 83 [unverified]; services give Web Mercator | GDAL (MIT) | 2 services tested | partly specified |
| Scanned documents (TIFF, PDF) | [6](06-legal-and-records.md) | county recorders, BLM | binary | published (TIFF 6.0, PDF 1.7) | as images only | OCR confidence only | none | Tesseract, olmOCR (Apache 2.0) and others | 4 | partly specified |
| Deed | [6](06-legal-and-records.md) | lawyers, title companies | text or scan | none; state law | record courses | none | none, or in words | none found | 0 linked (personal data) | partly specified |
| Metes-and-bounds and strip description | [6](06-legal-and-records.md) | surveyors; rules by BLM | text | BLM rules public; no national grammar | record courses | closure and area | basis of bearings in words | MetesParser (AGPL-3.0) | 14 tested | specified here |
| Lot and Block description | [6](06-legal-and-records.md) | subdividers | text | BLM rules public | no | none | none (points to plat) | none found | 1 tested, 3 quoted | specified here |
| PLSS aliquot description | [6](06-legal-and-records.md) | BLM | text | public | no | none | principal meridian | pyTRS (noncommercial only) | 30 tested | specified here |
| Recorded plat | [6](06-legal-and-records.md) | surveyors, counties | scan or CAD | local rules | record courses, monuments | closure, five-part curves | basis of bearings, at times state plane | none found | 2 | partly specified |
| ALTA/NSPS Land Title Survey 2026 | [6](06-legal-and-records.md) | ALTA, NSPS | PDF | public, copyright | measured and record courses | RPP limit 2 cm + 50 ppm | ground distances | none found | 0 | partly specified |
| BLM/GLO plats and field notes | [6](06-legal-and-records.md) | GLO, BLM | scan or PDF text | public manuals | yes: bearings, chains, ties | none | true meridian | none found | 4 | partly specified |
| Title commitment (ALTA 2021) | [6](06-legal-and-records.md) | ALTA | PDF | form text public, use licensed | no | none | none | none found | 2 | partly specified |
| PRIA eRecording XML 2.4.x | [6](06-legal-and-records.md) | PRIA | text (XML) | open, royalty-free licence with notice | no | none | latitude/longitude, NAD 83 in XSD text | any XML parser | 2 fragments, no whole file | partly specified, not tested on a whole file |
| MISMO 3.x (legal description) | [6](06-legal-and-records.md) | MISMO | text (XML) | licence acceptance needed | no | none | not read | none found | 0 | partly specified |
| FGDC Cadastral Content Standard 1.4 | [6](06-legal-and-records.md) | FGDC | no file form | public | model has record courses | reliability, accuracy fields | datum attributes | not applicable | 0 | partly specified |
| ISO 19152 LADM (parts 1-5) | [6](06-legal-and-records.md) | ISO/TC 211 | no file form | paywalled | model has observations (Part 2) | estimatedAccuracy (length) | ISO 19107 geometry | none | 0 | closed: use an implementing format |

172 rows: 87 specified here, 62 partly specified, 22 closed, and 1 mixed (GeoLab and Columbus specified here, JAG3D partly). Counted from the verdict column by script.
