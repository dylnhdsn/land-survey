# Data 01: public data the tool can use

Where the data lie that the libraries compute with, how to fetch them, how fresh they are, what they may be used for, and how to tell a right file.
How the files are laid out stands in [formats](../formats/00-index.md), what is computed from them in [math 01](../math/01-geodesy.md) and [math 05](../math/05-gnss.md).
The same records are in [catalogue.json](catalogue.json), with the same keys, for the data layer.

**Reading rules**

- All addresses were checked on 2026-12-24, by a header request, a listing or a small download. What was opened stands in each entry under "Example" and "Opened, and not opened".
- `<...>` in an address is a part to fill in. GPS week = whole weeks since 1980-01-06; DDD = day of the year, three digits.
- *May ship* answers: may a product sold for profit contain the file? It is our reading of the quoted sentence, not legal advice.
- "Our inference" marks US agency data without a sentence on the page. "Not stated" means that no sentence was found; it does not mean yes.

**The six findings that matter most**

1. **The NOAA bucket `noaa-cors-pds` holds all but the antenna file for a US baseline**: station data, coordinates, logs, broadcast files and IGS orbits, over HTTPS, without a login, with clear terms for NOAA's own data.
2. **No mirror can be trusted alone.** BKG had no IGS final orbits from about week 2432 on; Wuhan and ESA had them. The old NGS address `corsdata/`, the ITRF FTP server and BKG's FTP were all shut in 2026.
3. **The IGS states a duty to cite but no licence.** Nothing was found that allows or forbids selling a product that contains IGS files. Fetch them at the user's computer, and ask.
4. **PROJ's CDN gives nearly every national grid without a login and with a licence per file.** This includes the Canadian grids, which their maker puts behind an account.
5. **Antenna file and frame change several times a year** (IGc20 now, IGd20 proposed). The orbit file names both: read them there.
6. **Several open servers forbid automatic visits in their robots.txt**, among them BKG, the EPN and Canada's CACS. Ask before the tool fetches there; see the table near the end.

## Worked example: one station, one day

Station 1LSU, 27 October 2026. Day of year 300; GPS week 2442 (Tuesday, day 2).

| Need | Address |
|---|---|
| Observations | `https://noaa-cors-pds.s3.amazonaws.com/rinex/2026/300/1lsu/1lsu3000.26d.gz` |
| Position and velocity | `https://noaa-cors-pds.s3.amazonaws.com/coord/coord_20/1lsu_20.coord.txt` |
| Final orbit | `https://noaa-cors-pds.s3.amazonaws.com/rinex/2026/300/IGS0OPSFIN_20263000000_01D_15M_ORB.SP3.gz` |
| Broadcast, GPS | `https://noaa-cors-pds.s3.amazonaws.com/rinex/2026/300/brdc3000.26n.gz` |
| Antennas | `https://files.igs.org/pub/station/general/igs20.atx.gz` |


## Contents at a glance

| Record | Data | Login | Use for profit | May ship |
|---|---|---|---|---|
| epsg | EPSG Geodetic Parameter Dataset | API | yes, on conditions | yes, on conditions |
| proj-data | PROJ-data grids and the PROJ CDN | none | yes | yes, with a notice file that lists each grid's owner and licence |
| ngs-geoid18 | NGS GEOID18 | none | yes | yes |
| ngs-geoid-old | NGS GEOID12B and earlier hybrid geoids | none | yes | yes |
| ngs-napgd2022 | NAPGD2022: GEOID2022, DEFLEC2022, GRAV2022, DEM2022 (beta) | none | yes | yes by our inference, if it is marked as beta and not used as final |
| ngs-deflec | NGS deflections of the vertical (DEFLEC18, DEFLEC12B) | none | yes | yes |
| ngs-nadcon5 | NADCON 5.0 | none | yes | yes |
| ngs-vertcon3 | VERTCON 3.0 | none | yes | yes |
| ngs-nsrs2022 | 2022 frames: Euler pole parameters, IFDM2022, NADCON 6 | none | yes | yes as clearly marked beta values |
| ngs-htdp | HTDP velocity and earthquake model | none | yes in the United States | yes in the United States |
| ngs-spcs | State plane definitions of 1983 and 2022 | none | yes | yes |
| nrcan-grids | NRCan: CGG2013a, HT2, NTv2, velocity grids | original | yes, with attribution | yes, with the attribution statement of the licence |
| itrf | ITRF2020 and earlier: solutions, parameters, post-seismic models | none | not stated | not stated |
| igs-frame | IGS20, IGb20, IGc20, IGd20 | none | not stated | not stated |
| egm | EGM2008 and EGM96 | none | yes | yes, public domain by the project's licence list |
| isg | ISG geoid repository | none for public models by the page | not stated, per model | not without checking the model's own terms |
| etrs89 | ETRS89 / EUREF parameters | none | not stated | numbers yes |
| ausgeoid | GDA2020, AUSGeoid2020 | none | yes, with attribution | yes, with attribution |
| igld-tides | Tidal datums, IGLD 85 and water levels | none | yes | yes |
| vdatum | VDatum | none seen | yes | yes |
| ngs-datasheets | NGS datasheets and mark services | none | yes | yes |
| cors-coord | NOAA CORS Network: coordinates and velocities | none | yes | yes, with attribution to NOAA |
| cors-rinex | NOAA CORS Network: observation data | none | yes | yes, with attribution to NOAA, no hint of endorsement, changed data not called original |
| cors-logs | NOAA CORS Network: station logs and equipment list | none | yes | yes, without the contact persons |
| opus-share | OPUS shared solutions, GPS on bench marks, MYCS | none to read | yes | yes |
| ngs-cbl | NGS calibration base lines | none | yes | yes |
| igs-stations | IGS stations: list, site logs, SINEX | none here | not stated | fetch at the user's computer |
| cacs | Canada: CACS stations and CSRS-PPP | none for CACS files | yes, with attribution | yes, with attribution |
| epn | Europe: EUREF Permanent Network (EPN) | "Access is provided without user registration whenever possible | yes by default | yes by default, with credit |
| ga-gnss | Australia: GNSS archive of Geoscience Australia | none | yes, with attribution | yes, with attribution |
| state-rtn | Real-time networks of the US states | yes in every network looked at | per network | not applicable |
| plss | PLSS corners and county control | none | yes | national set as above |
| igs-orbits | IGS combined orbits and clocks (GPS) | none on the mirrors | not stated | fetch at the user's computer |
| ac-orbits | Orbits and clocks of single analysis centres, multi-GNSS | none | not stated | fetch at the user's computer |
| realtime | Real-time orbit and clock streams (IGS RTS, HAS) | account needed | not stated | not applicable |
| brdc | Broadcast ephemerides, merged daily | none | NOAA copy | NOAA copy |
| antex | Antenna calibrations | none | not stated | NGS file yes |
| sat-meta | IGS satellite metadata | none | not stated | fetch at the user's computer |
| biases | Code and phase biases (DCB, OSB) | none | not stated | fetch at the user's computer |
| ionex | Ionosphere maps | none | not stated | fetch at the user's computer |
| vmf | Troposphere: VMF3, VMF1, GPT3 | none for OP products | yes for OP and past data | yes for OP, with attribution to VMF Data Server |
| otl | Ocean tide loading | none | not stated | not stated |
| eop | Earth orientation: Bulletins A and B, finals, C04 | none | not stated | USNO files yes by inference |
| leap | Leap seconds (IERS Bulletin C) | none | not stated | yes as facts |
| jpl-de | Planetary ephemerides (JPL DE440) | none | not stated | not stated |
| spaceweather | Solar flux and geomagnetic activity | none | yes | yes |
| constellation | Constellation status, NANU, almanacs | none | US files | US almanac |
| wmm | World Magnetic Model 2025 | none | yes | yes, with the notice |
| igrf | IGRF-14 | none | yes for the code | yes by inference |
| gufm1 | Historic field model gufm1 | none seen | not stated | no, not before the author agrees |
| 3dep | USGS 3DEP elevation and lidar | none | yes | yes, with the acknowledgment |
| naip | NAIP imagery | AWS buckets are "Requester Pays" | yes | yes, with attribution |
| land-records | BLM land records, parcels, flood zones | none | yes | fetch per job |
| weather | Weather for reductions | none | yes | yes |

# A. Datums, frames and grids

## EPSG Geodetic Parameter Dataset

Record `epsg`, checked 2026-12-24.

- **What:** Registry of coordinate systems, datums, ellipsoids and transformations.
- **Needed for:** math 01 D.5, C.8; formats 05 'EPSG codes and the registry', WKT 2
- **Issuer:** IOGP Geomatics Committee
- **Original or mirror:** original
- **Address:** `https://apps.epsg.org/api/v1/CoordRefSystem/<code>/export/?format=wkt`
- **File names:** <code> is the EPSG number, for example 6318 = NAD83(2011) geographic 2D.
- **Example:** `https://apps.epsg.org/api/v1/CoordRefSystem/6318/export/?format=wkt` : 200, 391 bytes, WKT of NAD83(2011) (a header request gets 405: use GET)
- **How to get it:** HTTPS API, GET
- **Login:** API: none seen. Whole-dataset download and remarks: the site says "Please login or register to include deprecated (invalid) items, search remarks and export results."
- **Mirrors:** PROJ's proj.db (MIT code, EPSG content) carries the dataset without a login; `https://cdn.proj.org/` carries the grids
- **Format:** WKT 2, GML, SQL scripts; formats 05
- **Size:** one CRS: a few KB; whole set not measured (login)
- **Renewal and delay:** Several releases a year; the site showed v13.112 on the check date.
- **Old files:** Old releases: archive behind the site's login; not checked.
- **Terms:** "The EPSG Facilities are published by IOGP at no charge. Distribution for profit is forbidden." and "The data may be included in any commercial package provided that any commerciality is based on value added by the provider and not on a value ascribed to the EPSG Dataset which is made available at no charge." Ownership by IOGP must be acknowledged and the terms passed on to every recipient.
- **Terms at:** `https://epsg.org/terms-of-use.html`
- **Use for profit:** yes, on conditions
- **May ship:** yes, on conditions: acknowledge IOGP, pass on the terms, do not sell the data as such, do not call changed data EPSG
- **Right file?:** Store the dataset version (v13.112) with every definition. No checksum seen.
- **Changes:** Codes are deprecated, not deleted; a code keeps its meaning.
- **Frame, epoch, units:** Each record names its unit and rotation convention.
- **Traps:** Parameter sign convention (position vector or coordinate frame) is part of the method code. Modified data may not be attributed to EPSG.
- **Opened, and not opened:** Terms page read in full; dataset download not tried (needs registration).

## PROJ-data grids and the PROJ CDN

Record `proj-data`, checked 2026-12-24.

- **What:** 394 transformation and geoid grids of about 40 agencies, converted to one format. The easiest login-free source for most grids in this group.
- **Needed for:** math 01 D.7, E.5; formats 05 GTG
- **Issuer:** OSGeo PROJ project
- **Original or mirror:** mirror (converted copies); the agencies are the originals
- **Address:** `https://cdn.proj.org/<cc>_<agency>_<name>.tif`
- **File names:** cc = country, agency = short name, name = original file name, for example us_noaa_g2018u0.tif. The list with areas is files.geojson.
- **Example:** `https://cdn.proj.org/us_noaa_g2018u0.tif` : 200, 16 742 155 bytes, 2020-01-28
- **How to get it:** plain HTTPS with byte ranges; also the bucket `s3://cdn.proj.org`
- **Login:** none
- **Mirrors:** `https://github.com/OSGeo/PROJ-data/`
- **Format:** Geodetic TIFF (GTG), internally compressed; formats 05
- **Size:** 394 files, roughly 0.9 GB together (sum of the sizes on the index page; small files estimated); all US NOAA grids about 280 MB
- **Renewal and delay:** Several releases a year; index of 2026-12-09.
- **Old files:** Files stay under the same name; replaced grids get a new name or a new date.
- **Terms:** Per file, in copyright_and_licenses.csv. "All grids in the package are released under permissive licenses." By count: CC BY 4.0 for most countries, public domain (us), Open Government Licence Canada (ca_nrc), Licence Ouverte (fr, nc), BSD 2-clause (uk), CC0 (ch, se), dl-de/by-2-0 (3 German files), and **CC BY-SA 4.0 for Brazil (4) and Hungary (2)**.
- **Terms at:** `https://raw.githubusercontent.com/OSGeo/PROJ-data/master/copyright_and_licenses.csv` ; `https://cdn.proj.org/README.DATA`
- **Use for profit:** yes
- **May ship:** yes, with a notice file that lists each grid's owner and licence; keep the CC BY-SA grids apart or leave them out until counsel has looked
- **Right file?:** files.geojson lists every file; No checksum file seen; compare the byte size with the server and keep your own SHA-256.
- **Changes:** PROJ before 7 used .gsb/.gtx names; since PROJ 7 .tif.
- **Frame, epoch, units:** In the TIFF metadata: source and target CRS, unit, type.
- **Traps:** Values are copies, usually exact, but the interpolation rule of the maker is not always stored (math 01 E.5). NADCON grids here are both the old .las/.los set and NADCON 5: take the names with nadcon5.
- **Opened, and not opened:** Index, README, licence list and 14 agency README files read; no grid downloaded.

## NGS GEOID18

Record `ngs-geoid18`, checked 2026-12-24.

- **What:** Hybrid geoid from NAD 83(2011) to NAVD 88 (PRVD02, VIVD09 in the islands); the official one today.
- **Needed for:** math 01 E.4, E.5; formats 05 NGS geoid grids
- **Issuer:** NOAA National Geodetic Survey (NGS)
- **Original or mirror:** original
- **Address:** `https://geodesy.noaa.gov/PC_PROD/GEOID18/<Format>/g2018<area>.<ext>`
- **File names:** Format = Format_pc (little-endian .bin), Format_unix (big-endian .bin) or Format_ascii (.asc.zip). area = u0 whole CONUS, u1 to u8 parts, p0 Puerto Rico and Virgin Islands.
- **Example:** `https://geodesy.noaa.gov/PC_PROD/GEOID18/Format_pc/g2018u0.bin` : 200, 34 297 008 bytes, 2019-11-25
- **How to get it:** plain HTTPS; single values also by `https://geodesy.noaa.gov/api/geoid/ght?lat=30.4&lon=-91.2&model=14` (answered -27.079 m, error 0.063)
- **Login:** none
- **Mirrors:** `https://cdn.proj.org/us_noaa_g2018u0.tif` (GeoTIFF, 16.7 MB)
- **Format:** .bin or ASCII, uncompressed or zip; formats 05
- **Size:** CONUS 34.3 MB; one part 4.9 MB; islands 0.43 MB
- **Renewal and delay:** Static since 2019; will be followed by GEOID2022.
- **Old files:** Older models stay online.
- **Terms:** No licence sentence was found on the NGS pages read. These are works of a US agency; NGS says of its own code: "Software code created by U.S. Government employees is not subject to copyright in the United States (17 U.S.C. §105)." PROJ-data labels the NOAA grids "Public Domain".
- **Terms at:** `https://github.com/noaa-ngs/htdp` ; `https://cdn.proj.org/us_noaa_README.txt`
- **Use for profit:** yes (our inference from US government authorship; no sentence on the data page itself)
- **May ship:** yes (our inference from US government authorship; no sentence on the data page itself)
- **Right file?:** Size must equal 44 + 4·rows·columns. Files fetched before 2019-11-26 had wrong cells: the date must be 2019-11-25 or later.
- **Changes:** Replaced files in November 2019 (see the download page `https://geodesy.noaa.gov/GEOID/GEOID18/downloads.shtml`).
- **Frame, epoch, units:** NAD 83(2011) epoch 2010.0; metres; longitude 0 to 360 east.
- **Traps:** CONUS and the two islands only: no GEOID18 for Alaska, Hawaii, Guam or Samoa; use GEOID12B there.
- **Opened, and not opened:** Headers and download page read; the island file was tested by unit F2c; CONUS file not downloaded.

## NGS GEOID12B and earlier hybrid geoids

Record `ngs-geoid-old`, checked 2026-12-24.

- **What:** GEOID12B for Alaska, Hawaii, Guam, Samoa, and all older models to repeat old work.
- **Needed for:** math 01 E.5; formats 05 datasheet (geoid model names)
- **Issuer:** NGS
- **Original or mirror:** original
- **Address:** `https://geodesy.noaa.gov/PC_PROD/GEOID12B/<Format>/g2012b<area>.bin`
- **File names:** area = u0 CONUS, a0 Alaska, h0 Hawaii, g0 Guam, s0 Samoa, p0 Puerto Rico (area letters as in the PROJ names). GEOID09, 06, 03, 99: own folders, reached from the geoid page.
- **Example:** `https://geodesy.noaa.gov/PC_PROD/GEOID12B/Format_pc/g2012bu0.bin` : 200, 34 297 008 bytes, 2014-11-03
- **How to get it:** plain HTTPS; service model numbers 1 to 13 (formats 05)
- **Login:** none
- **Mirrors:** `https://cdn.proj.org/` (us_noaa_g2012ba0.tif Alaska 10.8 MB, us_noaa_g2012bu0.tif, us_noaa_geoid09_conus.tif, us_noaa_g2003*, us_noaa_g1999*)
- **Format:** as GEOID18
- **Size:** CONUS 34.3 MB; Alaska 10.8 MB as GeoTIFF
- **Renewal and delay:** static
- **Old files:** online since 1999
- **Terms:** No licence sentence was found on the NGS pages read. These are works of a US agency; NGS says of its own code: "Software code created by U.S. Government employees is not subject to copyright in the United States (17 U.S.C. §105)." PROJ-data labels the NOAA grids "Public Domain".
- **Terms at:** `https://github.com/noaa-ngs/htdp` ; `https://cdn.proj.org/us_noaa_README.txt`
- **Use for profit:** yes (our inference from US government authorship; no sentence on the data page itself)
- **May ship:** yes (our inference from US government authorship; no sentence on the data page itself)
- **Right file?:** Size rule of the format.
- **Changes:** GEOID12A was replaced by GEOID12B; keep the letter.
- **Frame, epoch, units:** GEOID12B: NAD 83(2011/PA11/MA11); older ones NAD 83 of their time; metres.
- **Traps:** Each model belongs to one realisation of NAD 83 and one vertical datum. Never mix.
- **Opened, and not opened:** One header each for page and CONUS file; the folder addresses of models before 2012 were not opened.

## NAPGD2022: GEOID2022, DEFLEC2022, GRAV2022, DEM2022 (beta)

Record `ngs-napgd2022`, checked 2026-12-24.

- **What:** Gravimetric geoid of the coming system, its time change, deflections, gravity and terrain.
- **Needed for:** math 01 E.5, A.7; formats 05 .b and GGXF
- **Issuer:** NGS
- **Original or mirror:** original, beta
- **Address:** `https://beta.ngs.noaa.gov/NAPGD2022/data/<product>/<FILE>.beta_v0a.<ext>`
- **File names:** product = geoid2022, deflec2022, grav2022, dem2022. FILE = SGEOID2022 (static part) or DGEOID2022 (change per year), SDEFLEC2022 and so on, then region, then quantity. Region: NA = North America, AS = American Samoa, GC = Guam and Mariana Islands, GL = global. Quantity: N geoid height, Nsigma its error, Ndot rate, eta and xi deflections. ext = b or bin. Whole products in one file: <PRODUCT>.beta_v0a.ggxf, for example GEOID2022.beta_v0a.ggxf.
- **Example:** `https://beta.ngs.noaa.gov/NAPGD2022/data/geoid2022/SGEOID2022.NA.N.beta_v0a.b` : geoid of North America: 200, 233 388 064 bytes, 2026-05-11
- **How to get it:** plain HTTPS, byte ranges work one at a time
- **Login:** none
- **Mirrors:** none found
- **Format:** .b, .bin, GGXF (NetCDF-4)
- **Size:** geoid North America .b 233 MB; GEOID2022.ggxf 758 MB; DEFLEC2022.ggxf 1.01 GB; DEM2022.ggxf 250 MB; GRAV2022.ggxf 4.5 GB
- **Renewal and delay:** beta_v0a of 2026-05-11; final names will differ
- **Old files:** unknown for beta
- **Terms:** No licence sentence was found on the NGS pages read. These are works of a US agency; NGS says of its own code: "Software code created by U.S. Government employees is not subject to copyright in the United States (17 U.S.C. §105)." PROJ-data labels the NOAA grids "Public Domain". The beta site calls its content preliminary and without authoritative data (formats 05).
- **Terms at:** `https://beta.ngs.noaa.gov/` ; `https://github.com/noaa-ngs/htdp`
- **Use for profit:** yes (our inference from US government authorship; no sentence on the data page itself); not for authoritative work
- **May ship:** yes by our inference, if it is marked as beta and not used as final; better wait for the final files
- **Right file?:** Version is in the file name (beta_v0a). Test values: math 01 E.5.
- **Changes:** Name of the deformation model changed from IFVM2022 to IFDM2022.
- **Frame, epoch, units:** ITRF2020, GRS 80, tide-free, static epoch 2020.00; metres and metres per year.
- **Traps:** The download page links the Samoa Nsigma .bin entry to the .b file. Longitudes 0 to 360.
- **Opened, and not opened:** Download page and six headers read; no file fetched.

## NGS deflections of the vertical (DEFLEC18, DEFLEC12B)

Record `ngs-deflec`, checked 2026-12-24.

- **What:** North-south (xi) and east-west (eta) deflection grids.
- **Needed for:** math 01 A.7; math 02
- **Issuer:** NGS
- **Original or mirror:** original
- **Address:** `https://geodesy.noaa.gov/GEOID/DEFLEC18/`
- **File names:** Grid names not found: the DEFLEC18 page links only pictures and the GEOID18 page. xi = north-south, eta = east-west.
- **Example:** `https://geodesy.noaa.gov/GEOID/DEFLEC18/` : 200, page only. Two guessed file addresses answered 404. DEFLEC12B page also 200
- **How to get it:** HTTPS page; files not located
- **Login:** none
- **Mirrors:** none found; not in PROJ-data. DEFLEC2022 beta (record ngs-napgd2022) is downloadable
- **Format:** as the NGS geoid .bin, by formats 05
- **Size:** not found
- **Renewal and delay:** static
- **Old files:** online
- **Terms:** No licence sentence was found on the NGS pages read. These are works of a US agency; NGS says of its own code: "Software code created by U.S. Government employees is not subject to copyright in the United States (17 U.S.C. §105)." PROJ-data labels the NOAA grids "Public Domain".
- **Terms at:** `https://github.com/noaa-ngs/htdp` ; `https://cdn.proj.org/us_noaa_README.txt`
- **Use for profit:** yes (our inference from US government authorship; no sentence on the data page itself)
- **May ship:** yes (our inference from US government authorship; no sentence on the data page itself)
- **Right file?:** none known
- **Changes:** DEFLEC18 follows GEOID18, DEFLEC12B follows GEOID12B.
- **Frame, epoch, units:** arc-seconds; NAD 83 ellipsoid normal
- **Traps:** Sign of eta: check against one datasheet before use.
- **Opened, and not opened:** Pages `https://geodesy.noaa.gov/GEOID/DEFLEC18/` and `https://geodesy.noaa.gov/GEOID/DEFLEC12B/` opened; the file address stays open.

## NADCON 5.0

Record `ngs-nadcon5`, checked 2026-12-24.

- **What:** Official shifts between all older US horizontal datums and NAD 83 realisations, with error grids.
- **Needed for:** math 01 D.7, D.8; formats 05 .b
- **Issuer:** NGS
- **Original or mirror:** original
- **Address:** `https://geodesy.noaa.gov/pub/nadcon5/20160901release/Builds/<old>.<new>.<region>/nadcon5.<old>.<new>.<region>.<lat|lon|eht>.<trn|err>.20160901.b`
- **File names:** old and new = datum names of the directory list (ussd, nad27, nad83_1986, nad83_harn, nad83_fbn, nad83_2007, nad83_2011, pa11, ma11 ...); region conus, alaska, hawaii, prvi, as, guamcnmi and the islands. trn = shift, err = its error.
- **Example:** `https://geodesy.noaa.gov/pub/nadcon5/20160901release/Builds/nad27.nad83_1986.conus/nadcon5.nad27.nad83_1986.conus.lat.trn.20160901.b` : 200, 100 432 bytes, 2017-04-06
- **How to get it:** plain HTTPS directory listing
- **Login:** none
- **Mirrors:** `https://cdn.proj.org/us_noaa_nadcon5_nad27_nad83_1986_conus.tif` and its sisters (HARN 3.4 MB, FBN 8.7 MB, 2007 40.7 MB, 2011 38.1 MB)
- **Format:** .b, big-endian; formats 05
- **Size:** NAD 27 to NAD 83(1986) 0.1 MB per component; the 1-arc-minute steps tens of MB; the build folders also hold much working material that is not needed
- **Renewal and delay:** static, release 2016-09-01; NADCON 6 is in the beta NCAT
- **Old files:** permanent so far
- **Terms:** No licence sentence was found on the NGS pages read. These are works of a US agency; NGS says of its own code: "Software code created by U.S. Government employees is not subject to copyright in the United States (17 U.S.C. §105)." PROJ-data labels the NOAA grids "Public Domain".
- **Terms at:** `https://github.com/noaa-ngs/htdp` ; `https://cdn.proj.org/us_noaa_README.txt`
- **Use for profit:** yes (our inference from US government authorship; no sentence on the data page itself)
- **May ship:** yes (our inference from US government authorship; no sentence on the data page itself)
- **Right file?:** Release date in the file name; file size rule of the .b format.
- **Changes:** The .las/.los files of the old NADCON have the opposite longitude sign.
- **Frame, epoch, units:** arc-seconds, north and east positive; height shifts eht: unit not tested
- **Traps:** NAD 27 to 2011 is a chain of five grids; errors add up. HTDP must not be used between NAD 83 realisations: "It will not give correct results" (NGS).
- **Opened, and not opened:** Directory of all 30 pairs read, one file header; values tested by unit F2c.

## VERTCON 3.0

Record `ngs-vertcon3`, checked 2026-12-24.

- **What:** NGVD 29 to NAVD 88 and the island local tide datums to their vertical datums.
- **Needed for:** math 01 E.6; formats 05 .b
- **Issuer:** NGS
- **Original or mirror:** original
- **Address:** `https://geodesy.noaa.gov/pub/vertcon3/20190601release/Builds/<old>.<new>.<region>/vertcon_3.0_20190601.<old>.<new>.<region>.oht.<trn|err>.b`
- **File names:** Pairs: ngvd29.navd88 (conus, alaska), lt.asvd02.as, lt.nmvd03.cnmi, lt.prvd02.pr, lt.vivd09.vi, guvd63.guvd04.guam.
- **Example:** `https://geodesy.noaa.gov/pub/vertcon3/20190601release/Builds/ngvd29.navd88.conus/vertcon_3.0_20190601.ngvd29.navd88.conus.oht.trn.b` : 200, 2 465 424 bytes, 2019-06-06
- **How to get it:** plain HTTPS
- **Login:** none
- **Mirrors:** PROJ CDN holds older VERTCON grids; whether version 3 is there was not established
- **Format:** .b, little-endian
- **Size:** CONUS 2.4 MB per file
- **Renewal and delay:** static, 2019-06-01; VERTCON 4 is in the beta NCAT
- **Old files:** permanent so far
- **Terms:** No licence sentence was found on the NGS pages read. These are works of a US agency; NGS says of its own code: "Software code created by U.S. Government employees is not subject to copyright in the United States (17 U.S.C. §105)." PROJ-data labels the NOAA grids "Public Domain".
- **Terms at:** `https://github.com/noaa-ngs/htdp` ; `https://cdn.proj.org/us_noaa_README.txt`
- **Use for profit:** yes (our inference from US government authorship; no sentence on the data page itself)
- **May ship:** yes (our inference from US government authorship; no sentence on the data page itself)
- **Right file?:** Version and date in the name.
- **Changes:** VERTCON 2 (three CONUS tiles) differs by centimetres.
- **Frame, epoch, units:** metres, add to the old height
- **Traps:** -999 marks nodes without data.
- **Opened, and not opened:** Directories read; the full file not downloaded.

## 2022 frames: Euler pole parameters, IFDM2022, NADCON 6

Record `ngs-nsrs2022`, checked 2026-12-24.

- **What:** Parameters of NATRF2022, PATRF2022, CATRF2022, MATRF2022 and the model for motion inside a frame.
- **Needed for:** math 01 D.1, D.6, D.8
- **Issuer:** NGS
- **Original or mirror:** original, beta
- **Address:** `https://beta.ngs.noaa.gov/NATRF2022/epp2022-beta-values.csv`
- **File names:** One file for four plates. IFDM2022, NADCON 6 and VERTCON 4 grids are offered by download buttons inside `https://beta.ngs.noaa.gov/NCAT/` ; no plain file address was found in the page.
- **Example:** `https://beta.ngs.noaa.gov/NATRF2022/epp2022-beta-values.csv` : 200, 181 bytes, 2025-06-16; read: NATRF2022 0.046, -0.704, -0.047 mas/yr
- **How to get it:** plain HTTPS (csv); web form (grids)
- **Login:** none
- **Mirrors:** none found
- **Format:** csv; IFDM2022 NetCDF
- **Size:** 181 bytes; grids not found
- **Renewal and delay:** beta; test period until at least March 2027 (formats 05)
- **Old files:** unknown
- **Terms:** No licence sentence was found on the NGS pages read. These are works of a US agency; NGS says of its own code: "Software code created by U.S. Government employees is not subject to copyright in the United States (17 U.S.C. §105)." PROJ-data labels the NOAA grids "Public Domain".
- **Terms at:** `https://beta.ngs.noaa.gov/` ; `https://github.com/noaa-ngs/htdp`
- **Use for profit:** yes (our inference from US government authorship; no sentence on the data page itself); beta, not authoritative
- **May ship:** yes as clearly marked beta values
- **Right file?:** Compare the four rows with math 01 D.1.
- **Changes:** IFVM2022 renamed IFDM2022.
- **Frame, epoch, units:** mas per year, counterclockwise positive; equals ITRF2020 at 2020.0
- **Traps:** Printed equation has the sign problem described in math 01 D.1.
- **Opened, and not opened:** CSV read in full; IFDM2022 file not opened.

## HTDP velocity and earthquake model

Record `ngs-htdp`, checked 2026-12-24.

- **What:** Program with built-in velocity grids and 14-parameter sets between ITRF, WGS 84 and NAD 83.
- **Needed for:** math 01 D.5, D.6
- **Issuer:** NGS
- **Original or mirror:** original (source on GitHub)
- **Address:** `https://raw.githubusercontent.com/noaa-ngs/htdp/master/htdp.f`
- **File names:** Repository noaa-ngs/htdp, branch master; data are in the source and beside it.
- **Example:** `https://raw.githubusercontent.com/noaa-ngs/htdp/master/htdp.f` : 200, 311 026 bytes; repository last pushed 2025-06-12
- **How to get it:** plain HTTPS, git
- **Login:** none
- **Mirrors:** `https://geodesy.noaa.gov/TOOLS/Htdp/Htdp.shtml` (page of the tool)
- **Format:** Fortran source; user guide PDF
- **Size:** about 0.3 MB for the main file
- **Renewal and delay:** irregular, about yearly at most
- **Old files:** git history
- **Terms:** "Software code created by U.S. Government employees is not subject to copyright in the United States (17 U.S.C. §105). The United States/Department of Commerce reserve all rights to seek and obtain copyright protection in countries other than the United States"
- **Terms at:** `https://github.com/noaa-ngs/htdp`
- **Use for profit:** yes in the United States
- **May ship:** yes in the United States; for sales abroad ask counsel about the reserved rights
- **Right file?:** Git commit hash.
- **Changes:** Parameters change with each ITRF; keep the version printed by the program.
- **Frame, epoch, units:** metres, decimal years; NAD 83(2011) epoch 2010.0
- **Traps:** Not between NAD 83 realisations. Nearly no vertical motion.
- **Opened, and not opened:** README read; the code was read by the math unit.

## State plane definitions of 1983 and 2022

Record `ngs-spcs`, checked 2026-12-24.

- **What:** Zone parameters.
- **Needed for:** math 01 C.8
- **Issuer:** NGS; the EPSG registry carries the 1983 zones
- **Original or mirror:** original
- **Address:** `https://beta.ngs.noaa.gov/SPCS/zone-definitions.shtml`
- **File names:** 1983: take the zones from the EPSG set (EPSG:6355 and following for 2011) and compare with NOAA Manual NOS NGS 5. 2022: table on the beta page.
- **Example:** `https://beta.ngs.noaa.gov/SPCS/zone-definitions.shtml` : 200, 16 180 bytes
- **How to get it:** HTTPS page
- **Login:** none
- **Mirrors:** PROJ's proj.db for 1983
- **Format:** HTML; WKT from EPSG
- **Size:** small
- **Renewal and delay:** 1983 fixed by state laws; 2022 beta
- **Old files:** n/a
- **Terms:** No licence sentence was found on the NGS pages read. These are works of a US agency; NGS says of its own code: "Software code created by U.S. Government employees is not subject to copyright in the United States (17 U.S.C. §105)." PROJ-data labels the NOAA grids "Public Domain". For the EPSG copy the EPSG terms apply.
- **Terms at:** `https://github.com/noaa-ngs/htdp` ; `https://epsg.org/terms-of-use.html`
- **Use for profit:** yes (our inference from US government authorship; no sentence on the data page itself)
- **May ship:** yes (our inference from US government authorship; no sentence on the data page itself)
- **Right file?:** Compare zone constants between two sources.
- **Changes:** Foot definition by state; math 01 G.1.
- **Frame, epoch, units:** metres in the definition; output foot by state
- **Traps:** Never infer the zone set from the state name.
- **Opened, and not opened:** Page header only; math 01 C.8 read it. `https://geodesy.noaa.gov/pub/SPCS/` holds only model legislation.

## NRCan: CGG2013a, HT2, NTv2, velocity grids

Record `nrcan-grids`, checked 2026-12-24.

- **What:** Canadian geoid, CGVD28 conversion, NAD 27 shifts and NAD83(CSRS) velocities.
- **Needed for:** math 01 D.7, E.5; formats 05 BYN, NTv2
- **Issuer:** Natural Resources Canada, Canadian Geodetic Survey
- **Original or mirror:** original (login) and mirror
- **Address:** `https://cdn.proj.org/ca_nrc_<name>.tif`
- **File names:** name = CGG2013an83 (from NAD83(CSRS)), CGG2013ai08 (from ITRF2008), HT2_2010v70, HT2_1997, HT2_2002v70, ntv2_0, NAD83v6VG, NAD83v70VG, ON27CSv1 and other provincial files.
- **Example:** `https://cdn.proj.org/ca_nrc_CGG2013an83.tif` : 200, 11 031 336 bytes; on the index also 2.7 MB (HT2_2010v70), 7.4 MB (ntv2_0), 1.1 MB (NAD83v70VG)
- **How to get it:** HTTPS from the mirror
- **Login:** original: yes. `https://webapp.csrs-scrs.nrcan-rncan.gc.ca/geod/data-donnees/geoid.php` shows "Sign in to access this page"; mirror: none
- **Mirrors:** `https://cdn.proj.org/` (converted to GeoTIFF; original .byn and .gsb are not there)
- **Format:** original BYN and NTv2; mirror GTG
- **Size:** 35 files, about 106 MB
- **Renewal and delay:** static; the v8 velocity grid is not on the mirror
- **Old files:** permanent on the mirror
- **Terms:** "Use of Canadian Geodetic Survey products and data is subject to the Open Government Licence - Canada"
- **Terms at:** `https://cacsa.nrcan.gc.ca/` ; `http://open.canada.ca/en/open-government-licence-canada`
- **Use for profit:** yes, with attribution
- **May ship:** yes, with the attribution statement of the licence
- **Right file?:** No checksum file seen; compare the byte size with the server and keep your own SHA-256.
- **Changes:** CGG2013 was replaced by CGG2013a; take the a.
- **Frame, epoch, units:** metres; epoch by name (1997, 2002, 2010)
- **Traps:** CGG2013an83 and CGG2013ai08 differ by the frame of the input height, over a metre.
- **Opened, and not opened:** Page, mirror README and index read. Licence text itself was not opened.

## ITRF2020 and earlier: solutions, parameters, post-seismic models

Record `itrf`, checked 2026-12-24.

- **What:** Station coordinates and velocities, transformation tables, discontinuities, post-seismic deformation.
- **Needed for:** math 01 D.2, D.5; formats 02 SINEX
- **Issuer:** IERS ITRS Centre, IGN France
- **Original or mirror:** original
- **Address:** `https://itrf.ign.fr/pub/<release>/<FILE>` and `https://itrf.ign.fr/pub/transfo/Transfo-<ITRF>_ITRFs.txt`
- **File names:** release = itrf94 ... itrf2014, itrf2020, itrf2020-u2023, -u2024, -u2025. FILE = ITRF2020[-u202x]-IGS-TRF.SSC, _GNSS.SSC.txt, -soln-gnss.snx, -psd-gnss.snx.
- **Example:** `https://itrf.ign.fr/pub/transfo/Transfo-ITRF2020_ITRFs.txt` : 200, 3 969 bytes, 2026-12-10; read
- **How to get it:** plain HTTPS
- **Login:** none
- **Mirrors:** IGS extracts: record igs-frame
- **Format:** SINEX, SSC text, gzip
- **Size:** parameters 4 KB; GNSS SSC text 1.0 MB; full SINEX with covariance 3.8 to 4.1 GB
- **Renewal and delay:** Annual updates of ITRF2020 (u2023, u2024, u2025 of December 2026).
- **Old files:** all releases since ITRF94 are listed
- **Terms:** No licence sentence found: the rest of the ITRF site was offline on the check date (IGSMAIL-8795).
- **Terms at:** `https://itrf.ign.fr/pub/README`
- **Use for profit:** not stated
- **May ship:** not stated; the transformation numbers themselves are facts, the files need a question to IGN
- **Right file?:** No checksum seen. Release name in every file.
- **Changes:** The FTP server itrf-ftp.ign.fr is closed for good (IGSMAIL-8795, 2026-12-15). Annual updates keep origin, scale and orientation of ITRF2020.
- **Frame, epoch, units:** metres; positions at epoch 2015.0; table in mm, ppb, mas at epoch 2015.0, position vector signs
- **Traps:** Add the post-seismic model where a station has one. Table epoch is 2015.0, HTDP's is 2010.0.
- **Opened, and not opened:** README, parameter file and three listings read; no solution fetched. The plate motion file was not found on the server; values are in math 01 D.6.

## IGS20, IGb20, IGc20, IGd20

Record `igs-frame`, checked 2026-12-24.

- **What:** The IGS copy of ITRF2020 that orbits refer to.
- **Needed for:** math 05 H.1; formats 02 SINEX, SP3
- **Issuer:** IGS Reference Frame Coordinator (IGN) and Central Bureau
- **Original or mirror:** original
- **Address:** `https://files.igs.org/pub/station/coord/<frame>/<frame>.ssc`
- **File names:** frame = IGb08, IGS14, IGb14, IGS20, IGb20, IGc20; also psd_<frame>.snx, soln_<frame>.snx, <frame>_core.txt, <frame>.snx.gz. IGd20 lay only on `ftp://igs-rf.ign.fr/pub/IGd20/` .
- **Example:** `https://files.igs.org/pub/station/coord/IGc20/` : 200, listing: IGc20.ssc 1.3 MB, IGc20.snx.gz 405 MB, psd 39 KB, soln 133 KB
- **How to get it:** plain HTTPS; FTP anonymous for IGd20 (listing opened)
- **Login:** none
- **Mirrors:** `ftp://igs-rf.ign.fr/pub/`
- **Format:** SINEX, SSC, gzip
- **Size:** use the .ssc: 1.3 MB
- **Renewal and delay:** Yearly since 2025. IGd20 (346 stations) was proposed on 2026-12-16.
- **Old files:** all frames since ITRF92 are listed
- **Terms:** "By accessing data, products, and any other information from the IGS, users agree to appropriately cite and attribute these resources to providers and their sponsors"
- **Terms at:** `https://igs.org/documents-posters/`
- **Use for profit:** not stated; citation required
- **May ship:** not stated; citation required
- **Right file?:** Frame name in the file; no checksum in the listing.
- **Changes:** IGS14 from 2017-01-29, IGb14 2020-05-17, IGS20 2022-11-27, IGb20 2025-02-02 (math 05 H.1), IGc20 in final products since about January 2026 (IGSMAIL-8634, 8657), IGd20 next.
- **Frame, epoch, units:** metres, epoch 2015.0; same origin, scale and orientation as ITRF2020
- **Traps:** A new letter is not a new datum: treat IGS20, IGb20, IGc20, IGd20 as ITRF2020, but stop on an unknown name.
- **Opened, and not opened:** Listings and mails read; no solution fetched. The exact switch date to IGc20 was not read.

## EGM2008 and EGM96

Record `egm`, checked 2026-12-24.

- **What:** World geoid grids and coefficients.
- **Needed for:** math 01 E.5, E.7
- **Issuer:** US National Geospatial-Intelligence Agency (NGA)
- **Original or mirror:** original unreachable; mirror used
- **Address:** `https://cdn.proj.org/us_nga_<name>.tif`
- **File names:** name = egm08_25 (EGM2008, 2.5 arc-minutes), egm96_15 (EGM96, 15 arc-minutes).
- **Example:** `https://cdn.proj.org/us_nga_egm96_15.tif` : 200, 2 710 815 bytes; EGM2008 is on the index with 76.9 MB
- **How to get it:** HTTPS from the mirror
- **Login:** none; the original `https://earth-info.nga.mil/` failed in the TLS handshake (curl error 35) on the check date
- **Mirrors:** `https://cdn.proj.org/` ; coefficients: `https://icgem.gfz.de/tom_longtime` ; interpolated tables: `https://geographiclib.sourceforge.io/C++/doc/geoid.html`
- **Format:** GTG; ICGEM text
- **Size:** 76.9 MB; 2.6 MB
- **Renewal and delay:** static (2008, 1996); a successor EGM2020 was announced, not looked for
- **Old files:** permanent
- **Terms:** The PROJ-data README for this agency says "License: Public Domain".
- **Terms at:** `https://cdn.proj.org/us_nga_README.txt`
- **Use for profit:** yes
- **May ship:** yes, public domain by the project's licence list; name the source in the notice file
- **Right file?:** Test values in math 01 E.5.
- **Changes:** NGA moved its address several times.
- **Frame, epoch, units:** WGS 84 ellipsoid, metres, tide-free, EGM2008 grid includes the -0.41 m zero-degree term (math 01 E.5; for EGM96 not checked)
- **Traps:** Not for NAVD 88 work. The 1-minute grid is not on the CDN.
- **Opened, and not opened:** Mirror README and index; ICGEM and GeographicLib headers only.

## ISG geoid repository

Record `isg`, checked 2026-12-24.

- **What:** National and regional geoid models of more than 100 countries.
- **Needed for:** formats 05 ISG format
- **Issuer:** International Service for the Geoid, Politecnico di Milano
- **Original or mirror:** mirror and archive of the authors' models
- **Address:** `https://www.isgeoid.polimi.it/Geoid/geoid_rep.html`
- **File names:** One page per country, then per model; file names follow the model name (.isg). No general rule.
- **Example:** `https://www.isgeoid.polimi.it/Geoid/geoid_rep.html` : 200; one guessed file address answered 404
- **How to get it:** HTTPS pages
- **Login:** none for public models by the page; some models are private (not checked)
- **Mirrors:** PROJ-data for many of the same models
- **Format:** ISG text
- **Size:** varies
- **Renewal and delay:** as authors submit
- **Old files:** archive
- **Terms:** No common licence sentence on the page read; terms depend on each model.
- **Terms at:** `https://www.isgeoid.polimi.it/Geoid/geoid_rep.html`
- **Use for profit:** not stated, per model
- **May ship:** not without checking the model's own terms
- **Right file?:** Header fields of the ISG format.
- **Changes:** n/a
- **Frame, epoch, units:** in the file header
- **Traps:** Research models and official ones stand side by side.
- **Opened, and not opened:** Repository page only.

## ETRS89 / EUREF parameters

Record `etrs89`, checked 2026-12-24.

- **What:** Transformation between ITRF and ETRF.
- **Needed for:** math 01 D.5
- **Issuer:** EUREF / IGN
- **Original or mirror:** original
- **Address:** `https://etrs89.ign.fr/pub/EUREF-TN-1.pdf`
- **File names:** one technical note; station solutions: record epn
- **Example:** `https://etrs89.ign.fr/pub/EUREF-TN-1.pdf` : 200, 82 390 bytes, 2026-09-22
- **How to get it:** plain HTTPS
- **Login:** none
- **Mirrors:** EPSG registry
- **Format:** PDF
- **Size:** 82 KB
- **Renewal and delay:** with each ITRF; this copy is dated 2026-09-22, later than the text used in math 01
- **Old files:** current version only seen
- **Terms:** none found in the header check
- **Terms at:** `https://etrs89.ign.fr/pub/EUREF-TN-1.pdf`
- **Use for profit:** not stated; numbers are facts
- **May ship:** numbers yes; the document: not stated
- **Right file?:** Version inside the note.
- **Changes:** ETRF2000, ETRF2014, ETRF2020.
- **Frame, epoch, units:** mm, mas per year, epoch 1989.0
- **Traps:** Countries froze different ETRF versions and epochs.
- **Opened, and not opened:** Header only; whether the September 2026 issue changes math 01 D.5 is open.

## GDA2020, AUSGeoid2020

Record `ausgeoid`, checked 2026-12-24.

- **What:** Australian geoid (ellipsoid to AHD) and datum grids.
- **Needed for:** math 01 D.5; formats 05 NTv2
- **Issuer:** Geoscience Australia, ICSM
- **Original or mirror:** original
- **Address:** `https://s3-ap-southeast-2.amazonaws.com/geoid/AUSGeoid/AUSGeoid2020_20180201.gsb`
- **File names:** model and date in the name; smaller GeoTIFF copies: au_ga_*, au_icsm_* on the CDN
- **Example:** `https://s3-ap-southeast-2.amazonaws.com/geoid/AUSGeoid/AUSGeoid2020_20180201.gsb` : 200, 247 277 168 bytes
- **How to get it:** HTTPS bucket
- **Login:** none
- **Mirrors:** `https://cdn.proj.org/` (au_ga 80 MB, au_icsm 39 MB together)
- **Format:** NTv2 .gsb; GTG
- **Size:** 247 MB
- **Renewal and delay:** static
- **Old files:** permanent so far
- **Terms:** "All material on this website is licensed under the Creative Commons Attribution 4.0 International Licence", with listed exceptions; the PROJ README files for both agencies also say CC BY 4.0.
- **Terms at:** `https://www.ga.gov.au/copyright`
- **Use for profit:** yes, with attribution
- **May ship:** yes, with attribution
- **Right file?:** Date in the name.
- **Changes:** AUSGeoid09 belongs to GDA94.
- **Frame, epoch, units:** GDA2020 = ITRF2014 at 2020.0; metres stored in NTv2 shift fields
- **Traps:** The geoid is stored in a horizontal shift format: the first field is the height, not a latitude shift.
- **Opened, and not opened:** Header; the ICSM site refused (403).

## Tidal datums, IGLD 85 and water levels

Record `igld-tides`, checked 2026-12-24.

- **What:** Datum heights at gauges (MLLW, MHW, NAVD 88) and the Great Lakes datum.
- **Needed for:** math 01 E.6
- **Issuer:** NOAA CO-OPS
- **Original or mirror:** original
- **Address:** `https://api.tidesandcurrents.noaa.gov/mdapi/prod/webapi/stations/<station>/datums.json?units=metric`
- **File names:** station = 7 digits, for example 8443970 Boston.
- **Example:** `https://api.tidesandcurrents.noaa.gov/mdapi/prod/webapi/stations/8443970/datums.json?units=metric` : 200, 2 225 bytes
- **How to get it:** HTTPS API
- **Login:** none
- **Mirrors:** none needed
- **Format:** JSON
- **Size:** 2 KB per station
- **Renewal and delay:** With each tidal epoch; IGLD 2020 is in preparation: `https://tidesandcurrents.noaa.gov/datum-updates/igld/`
- **Old files:** current epoch
- **Terms:** none found on the pages read; US agency
- **Terms at:** `https://api.tidesandcurrents.noaa.gov/api/prod/`
- **Use for profit:** yes (our inference from US government authorship; no sentence on the data page itself)
- **May ship:** yes (our inference from US government authorship; no sentence on the data page itself)
- **Right file?:** Response names station and epoch; math 01 E.6 lists the fields.
- **Changes:** National Tidal Datum Epoch 1983-2001 is being replaced (math 01 E.6).
- **Frame, epoch, units:** metres above station datum
- **Traps:** Values are relative to the station datum, not to NAVD 88.
- **Opened, and not opened:** One station header.

## VDatum

Record `vdatum`, checked 2026-12-24.

- **What:** Grids and program between tidal, orthometric and ellipsoidal datums on the coast.
- **Needed for:** math 01 E.6; formats 05 GTX
- **Issuer:** NOAA NOS (NGS, OCS, CO-OPS)
- **Original or mirror:** original
- **Address:** `https://vdatum.noaa.gov/vdatumweb/api/convert?<parameters>`
- **File names:** Parameters: see `https://vdatum.noaa.gov/docs/services.html` .
- **Example:** `https://vdatum.noaa.gov/docs/services.html` : 200; the download page `https://vdatum.noaa.gov/download.php` refused (403)
- **How to get it:** HTTPS API; regional grid files only from the download page, by hand
- **Login:** none seen
- **Mirrors:** PROJ-data carries no VDatum tidal grids (index searched by name: none with vdatum)
- **Format:** JSON; GTX grids
- **Size:** not found (page refused)
- **Renewal and delay:** irregular
- **Old files:** unknown
- **Terms:** none found on the pages read; US agency
- **Terms at:** `https://vdatum.noaa.gov/docs/services.html`
- **Use for profit:** yes (our inference from US government authorship; no sentence on the data page itself)
- **May ship:** yes (our inference from US government authorship; no sentence on the data page itself); the grid files must first be fetched by a person
- **Right file?:** API answers with its version.
- **Changes:** Regions are replaced one by one.
- **Frame, epoch, units:** metres or feet by parameter
- **Traps:** Uncertainty up to a decimetre or more in some regions.
- **Opened, and not opened:** Service page header. The refusal ends that address for our lanes.

# B. Reference positions

## NGS datasheets and mark services

Record `ngs-datasheets`, checked 2026-12-24.

- **What:** Published control: coordinates, heights, accuracies, descriptions.
- **Needed for:** formats 05 datasheet, web services
- **Issuer:** NGS
- **Original or mirror:** original
- **Address:** `https://geodesy.noaa.gov/pub/DS_ARCHIVE/DataSheets/<ST>.ZIP` ; `https://geodesy.noaa.gov/api/nde/pid?pid=<PID>`
- **File names:** ST = two-letter state code in capitals; PID = 6 characters, comma list allowed. One text sheet: `https://www.ngs.noaa.gov/cgi-bin/ds_mark.prl?PidBox=<PID>` .
- **Example:** `https://geodesy.noaa.gov/pub/DS_ARCHIVE/DataSheets/` : 200, listing: LA.ZIP 15 MB, CA.ZIP 45 MB, dated 2026-12-19/20
- **How to get it:** plain HTTPS; JSON API
- **Login:** none
- **Mirrors:** none needed
- **Format:** datasheet text in zip; shapefile in `https://geodesy.noaa.gov/pub/DS_ARCHIVE/ShapeFiles/` ; JSON
- **Size:** 3 KB to 45 MB per state; `https://geodesy.noaa.gov/pub/DS_ARCHIVE/BETA_PRODUCTS/` has ALL_DATASHEETS.zip with 102 MB
- **Renewal and delay:** Archive monthly by its readme; the files seen were 4 to 5 days old. The API is live.
- **Old files:** current state only; `https://geodesy.noaa.gov/pub/DS_ARCHIVE/ARCHIVE/` exists, not opened
- **Terms:** No terms on the pages read; US agency.
- **Terms at:** `https://geodesy.noaa.gov/pub/DS_ARCHIVE/readme.txt`
- **Use for profit:** yes (our inference from US government authorship; no sentence on the data page itself)
- **May ship:** yes (our inference from US government authorship; no sentence on the data page itself); better fetched live, because values change
- **Right file?:** Last line '***retrieval complete.'; retrieval date on line 1.
- **Changes:** New mark pages will replace the text sheet; last submissions to the present system 2027-01-13 (formats 05).
- **Frame, epoch, units:** named per mark: NAD 83(2011) epoch 2010.00, NAVD 88; metres and feet
- **Traps:** Sheets can name private persons (recovery notes): do not store them without need. API limit 500 marks. robots.txt of www.ngs.noaa.gov forbids the ds_mark.prl address to programs: use the API or the state archive.
- **Opened, and not opened:** Listings; layout tested by unit F2c.

## NOAA CORS Network: coordinates and velocities

Record `cors-coord`, checked 2026-12-24.

- **What:** Official positions of the reference stations, ITRF2020 and NAD 83.
- **Needed for:** math 05 I.1, H.2; formats 05 CORS files
- **Issuer:** NGS
- **Original or mirror:** original, on NOAA's public bucket
- **Address:** `https://noaa-cors-pds.s3.amazonaws.com/coord/coord_20/<ssss>_20.coord.txt` and `https://noaa-cors-pds.s3.amazonaws.com/coord/coord_20/<frame>_<xyz|geo>.<comp|htdp>.txt`
- **File names:** ssss = 4-character station in lower case. frame = itrf2020, nad83_2011, nad83_pa11, nad83_ma11. comp = computed velocity, htdp = modelled velocity. coord_14, coord_08 ... are older generations.
- **Example:** `https://noaa-cors-pds.s3.amazonaws.com/coord/coord_20/nad83_2011_xyz.comp.txt` : 200, 273 585 bytes, 2026-12-23; first lines read
- **How to get it:** plain HTTPS, S3 without credentials
- **Login:** none
- **Mirrors:** the bucket is the main place; `https://geodesy.noaa.gov/corsdata/` answers 410 since November 2026
- **Format:** text; formats 05
- **Size:** lists 0.3 MB each; one sheet a few KB
- **Renewal and delay:** The lists carry the date of the day; coordinates change when NGS revises a station.
- **Old files:** older generations kept
- **Terms:** "NOAA data disseminated through NODD are open to the public and can be used as desired." ... "NOAA requests attribution for the use or dissemination of unaltered NOAA data. However, it is not permissible to state or imply endorsement by or affiliation with NOAA. If you modify NOAA data, you may not state or imply that it is original, unaltered NOAA data."
- **Terms at:** `https://registry.opendata.aws/noaa-ncn/`
- **Use for profit:** yes
- **May ship:** yes, with attribution to NOAA; do not call changed data original
- **Right file?:** Date on line 1; S3 ETag (MD5 for simple uploads); No checksum file seen; compare the byte size with the server and keep your own SHA-256.
- **Changes:** MYCS2 (2019, ITRF2014) was replaced by MYCS3 on 2025-06-10 (ITRF2020).
- **Frame, epoch, units:** metres, mm per year; ITRF2020 epoch 2020.00, NAD 83 epoch 2010.00; antenna reference point
- **Traps:** Position is the ARP, not L1. Status column: use only Operational stations. A header in RINEX or a site log is approximate only.
- **Opened, and not opened:** nad83 list opened in part; other names from the listing and the NGS page. pa11 and ma11 lists named by formats 05.

## NOAA CORS Network: observation data

Record `cors-rinex`, checked 2026-12-24.

- **What:** Daily and hourly receiver files of about 3 000 stations.
- **Needed for:** math 05 I; formats 02 RINEX 2, CRINEX
- **Issuer:** NGS and station owners
- **Original or mirror:** original, public bucket
- **Address:** `https://noaa-cors-pds.s3.amazonaws.com/rinex/<YYYY>/<DDD>/<ssss>/<ssss><DDD>0.<YY><d|o>.gz`
- **File names:** ssss = 4-character station in lower case. DDD = day of year with 3 digits, YY = year. d = Hatanaka, o = plain. Hourly: letter a to x instead of the 0. S = quality summary.
- **Example:** `https://noaa-cors-pds.s3.amazonaws.com/rinex/2026/300/1lsu/1lsu3000.26d.gz` : 200, 1 290 340 bytes, 2026-10-28
- **How to get it:** plain HTTPS, S3 without credentials
- **Login:** none
- **Mirrors:** EarthScope and SOPAC hold many of the same stations (EarthScope needs an account)
- **Format:** RINEX 2.11, Hatanaka, gzip
- **Size:** 1.3 MB (d) to 3 MB (o) per station and day; about 0.5 GB per station and year
- **Renewal and delay:** "Most data are available within 1 hour"; a few sites 24 hours
- **Old files:** Hourly 2 days. Daily for ever; after 30 days reduced to 30 s; after 6 months only the d file.
- **Terms:** "NOAA data disseminated through NODD are open to the public and can be used as desired." ... "NOAA requests attribution for the use or dissemination of unaltered NOAA data. However, it is not permissible to state or imply endorsement by or affiliation with NOAA. If you modify NOAA data, you may not state or imply that it is original, unaltered NOAA data."
- **Terms at:** `https://registry.opendata.aws/noaa-ncn/`
- **Use for profit:** yes
- **May ship:** yes, with attribution to NOAA, no hint of endorsement, changed data not called original
- **Right file?:** ETag; list per day: `https://noaa-cors-pds.s3.amazonaws.com/rinex/2026/300/2026.300.files.list`
- **Changes:** Since 2026-11-01 only the bucket. High-rate originals: NCEI CLASS, 30 days late.
- **Frame, epoch, units:** GPS time; approximate header position
- **Traps:** Fetch before 30 days when 1, 5 or 15 s data are needed. The o files vanish after 6 months. Antenna height is to the ARP.
- **Opened, and not opened:** One station day listed and one header; content not read here. The number of stations is not verified.

## NOAA CORS Network: station logs and equipment list

Record `cors-logs`, checked 2026-12-24.

- **What:** Receiver, antenna and firmware history.
- **Needed for:** math 05 D.4; formats 05 IGS site log
- **Issuer:** NGS
- **Original or mirror:** original
- **Address:** `https://noaa-cors-pds.s3.amazonaws.com/station_log/<ssss>.log.txt`
- **File names:** lower-case station; all stations in one table: `https://noaa-cors-pds.s3.amazonaws.com/station_log/cumulative.station.info.cors`
- **Example:** `https://noaa-cors-pds.s3.amazonaws.com/station_log/cumulative.station.info.cors` : 200, 5 063 139 bytes, 2026-12-24
- **How to get it:** plain HTTPS
- **Login:** none
- **Mirrors:** none needed
- **Format:** IGS site log text; GAMIT station.info style table
- **Size:** about 30 KB per station; 5.1 MB for all
- **Renewal and delay:** table: daily; logs: on change
- **Old files:** current version
- **Terms:** "NOAA data disseminated through NODD are open to the public and can be used as desired." ... "NOAA requests attribution for the use or dissemination of unaltered NOAA data. However, it is not permissible to state or imply endorsement by or affiliation with NOAA. If you modify NOAA data, you may not state or imply that it is original, unaltered NOAA data."
- **Terms at:** `https://registry.opendata.aws/noaa-ncn/`
- **Use for profit:** yes
- **May ship:** yes, without the contact persons
- **Right file?:** modification date
- **Changes:** IGS stations are not in the table: take them from the IGS.
- **Frame, epoch, units:** metres; antenna height to ARP
- **Traps:** Logs hold names and e-mail addresses: strip sections 11 and 12.
- **Opened, and not opened:** Header only.

## OPUS shared solutions, GPS on bench marks, MYCS

Record `opus-share`, checked 2026-12-24.

- **What:** Positions of marks from users' OPUS runs; the bench mark list behind GEOID18.
- **Needed for:** math 01 E.4; formats 02 OPUS
- **Issuer:** NGS
- **Original or mirror:** original
- **Address:** `https://geodesy.noaa.gov/api/opus/pid?pid=<PID>`
- **File names:** PID as on the datasheet. Field list: `https://geodesy.noaa.gov/api/opus/meta` . GEOID18 bench marks: `https://geodesy.noaa.gov/GEOID/GEOID18/files/geoid18_gpsonbm_shape.zip` .
- **Example:** `https://geodesy.noaa.gov/api/opus/pid?pid=AB1234` : 200 (JSON; content of this PID not read)
- **How to get it:** HTTPS API; shapefile
- **Login:** none to read; OPUS itself asks for an e-mail address to send results
- **Mirrors:** none
- **Format:** JSON; shapefile zip 2.5 MB
- **Size:** small
- **Renewal and delay:** live; GEOID18 set fixed 2019-09-09
- **Old files:** FAQ and progress page of NGS disagree whether sharing continues (formats 05)
- **Terms:** No terms on the pages read; US agency.
- **Terms at:** `https://geodesy.noaa.gov/OPUS/`
- **Use for profit:** yes (our inference from US government authorship; no sentence on the data page itself)
- **May ship:** yes (our inference from US government authorship; no sentence on the data page itself); user entries may hold names and photos: leave them out
- **Right file?:** peak-to-peak values as quality
- **Changes:** see formats 05
- **Frame, epoch, units:** NAD 83(2011) 2010.0 and ITRF at epoch of observation; metres
- **Traps:** Not published control: a user's single result.
- **Opened, and not opened:** Field list opened; the GPS on bench marks page `https://geodesy.noaa.gov/GPSonBM/` is reachable, its current data table was not found.

## NGS calibration base lines

Record `ngs-cbl`, checked 2026-12-24.

- **What:** Lengths of EDM test lines by state.
- **Needed for:** math 02
- **Issuer:** NGS
- **Original or mirror:** original
- **Address:** `https://geodesy.noaa.gov/pub/BASELINES/<st>`
- **File names:** st = two-letter state in lower case, no extension; .his = history
- **Example:** `https://geodesy.noaa.gov/pub/BASELINES/` : 200, listing: al 68 KB (2016), ak 26 KB (2010)
- **How to get it:** plain HTTPS
- **Login:** none
- **Mirrors:** none
- **Format:** text
- **Size:** 6 to 70 KB
- **Renewal and delay:** irregular; many files are 10 to 20 years old
- **Old files:** history files
- **Terms:** No terms on the pages read; US agency.
- **Terms at:** `https://geodesy.noaa.gov/CBLINES/calibration.shtml`
- **Use for profit:** yes (our inference from US government authorship; no sentence on the data page itself)
- **May ship:** yes (our inference from US government authorship; no sentence on the data page itself)
- **Right file?:** date in the listing
- **Changes:** .his files
- **Frame, epoch, units:** metres, mark to mark
- **Traps:** Ask the state whether the monuments still stand.
- **Opened, and not opened:** Listing only; found beyond the brief's list.

## IGS stations: list, site logs, SINEX

Record `igs-stations`, checked 2026-12-24.

- **What:** World reference stations, their equipment and weekly positions.
- **Needed for:** math 05; formats 02 SINEX, 05 site log
- **Issuer:** IGS Central Bureau; combination by IGN
- **Original or mirror:** original
- **Address:** `https://files.igs.org/pub/station/log/<ssssmrccc>_<yyyymmdd>.log` ; `https://files.igs.org/pub/station/general/IGSNetwork.json` ; `ftp://igs.gnsswhu.cn/pub/gps/products/<WWWW>/IGS0OPSSNX_<YYYYDDD>0000_<07D_07D|01D_01D>_CRD.SNX.gz`
- **File names:** ssssmrccc = 9-character station; WWWW = GPS week; YYYYDDD = first day of the week. SOL = with covariance, CRD = coordinates only.
- **Example:** `https://files.igs.org/pub/station/log/ac2300usa_20260624.log` : 200, 13 104 bytes
- **How to get it:** HTTPS (logs, list); FTP anonymous (SINEX)
- **Login:** none here; CDDIS needs NASA Earthdata
- **Mirrors:** WHU (opened: week 2447), ESA GSSC, IGN
- **Format:** site log, JSON, SINEX gzip
- **Size:** list 0.9 MB; daily CRD 0.1 MB, SOL 13 MB; weekly SOL 14 MB
- **Renewal and delay:** Daily positions: latency "11 - 17 days", every Thursday; list daily; cumulative solution every 8 weeks
- **Old files:** for ever
- **Terms:** "By accessing data, products, and any other information from the IGS, users agree to appropriately cite and attribute these resources to providers and their sponsors". No sentence on commercial use or redistribution was found.
- **Terms at:** `https://igs.org/documents-posters/`
- **Use for profit:** not stated; citation required
- **May ship:** fetch at the user's computer; do not bundle until IGS has confirmed (citation is required in any case)
- **Right file?:** WHU keeps MD5SUMS and SHA512SUMS in some folders (seen for ionosphere and bias files).
- **Changes:** 4-character names became 9-character names; long file names since week 2238.
- **Frame, epoch, units:** metres, mean epoch of the day or week, frame named in the file
- **Traps:** Weekly file epoch is mid-week. Site logs hold personal contacts.
- **Opened, and not opened:** Listing of week 2447, one log header. Accuracy stated by IGS: 2 mm horizontal, 5 mm vertical.

## Canada: CACS stations and CSRS-PPP

Record `cacs`, checked 2026-12-24.

- **What:** Canadian reference station data; PPP as a service.
- **Needed for:** formats 02 CSRS-PPP
- **Issuer:** Natural Resources Canada
- **Original or mirror:** original
- **Address:** `https://cacsa.nrcan.gc.ca/gps/data/gpsdata/<YYDDD>/`
- **File names:** YYDDD = year and day of year; file names below not read
- **Example:** `https://cacsa.nrcan.gc.ca/gps/data/gpsdata/26300/` : 200 (header)
- **How to get it:** HTTPS and anonymous FTP. **The site's robots.txt says "User-Agent: * Disallow: /"** **robots.txt of igs.bkg.bund.de forbids /root_ftp/ to all programs: ask BKG before the tool fetches there by itself.**
- **Login:** none for CACS files; CSRS-PPP needs a free account and sends results by e-mail
- **Mirrors:** IGS stations of Canada: `https://igs.bkg.bund.de/root_ftp/IGS/obs/2026/300/ALBH00CAN_R_20263000000_01D_30S_MO.crx.gz` (200, 2.9 MB)
- **Format:** RINEX
- **Size:** about 3 MB per station and day
- **Renewal and delay:** nrtdata folder is live
- **Old files:** archive back at least to 2013 by the folder count
- **Terms:** "Use of Canadian Geodetic Survey products and data is subject to the Open Government Licence - Canada"
- **Terms at:** `https://cacsa.nrcan.gc.ca/`
- **Use for profit:** yes, with attribution
- **May ship:** yes, with attribution
- **Right file?:** none seen
- **Changes:** old FTP names moved to cacsa
- **Frame, epoch, units:** NAD83(CSRS) and ITRF by product
- **Traps:** Ask NRCan before a program fetches in bulk, because of robots.txt.
- **Opened, and not opened:** Two listings and one header were opened before robots.txt was read; no further request was made after.

## Europe: EUREF Permanent Network (EPN)

Record `epn`, checked 2026-12-24.

- **What:** European reference stations: positions, logs, data.
- **Needed for:** math 01 D.5
- **Issuer:** EPN Central Bureau, Royal Observatory of Belgium
- **Original or mirror:** original
- **Address:** `https://epncb.oma.be/pub/product/referenceframe/C<WWWW>/EUR0OPSSNX_1996001_<YYYYDDD>_00U_SOL[_<ETRF>].SSC`
- **File names:** C2430 = cumulative solution up to GPS week 2430; ETRF = ETRF2000, ETRF2014, ETRF2020; without it = ITRF/IGS frame. Data: `https://igs.bkg.bund.de/root_ftp/EUREF/obs/<YYYY>/<DDD>/<ssssmrccc>_R_<YYYYDDD>0000_01D_30S_MO.crx.gz`
- **Example:** `https://epncb.oma.be/pub/product/referenceframe/C2430/EUR0OPSSNX_1996001_2026220_00U_SOL_ETRF2020.SSC` : 200, 374 714 bytes; and BKG ACOR00ESP day 300: 200, 2 893 360 bytes
- **How to get it:** plain HTTPS **robots.txt of epncb.oma.be and of igs.bkg.bund.de forbids programs in the folders named here: ask both before the tool fetches by itself.**
- **Login:** "Access is provided without user registration whenever possible."
- **Mirrors:** `https://igs.bkg.bund.de/root_ftp/EUREF/obs/2026/300/ACOR00ESP_R_20263000000_01D_30S_MO.crx.gz`
- **Format:** SINEX, SSC, RINEX 3 Hatanaka gzip
- **Size:** 0.4 MB positions; 3 MB per station and day
- **Renewal and delay:** cumulative solution irregular, about every 15 weeks (not verified)
- **Old files:** archive
- **Terms:** "CC BY (Attribution): Anyone may use, copy, modify, and distribute the data, including for commercial purposes, provided that appropriate credit is given"; "EPN assets for which no explicit licence has been declared are considered to be distributed under CC BY 4.0." Single stations may carry another CC licence.
- **Terms at:** `https://epncb.oma.be/_documentation/EPNDataAccessandUsePolicy_2026.pdf`
- **Use for profit:** yes by default; read the station's licence
- **May ship:** yes by default, with credit; read the station's licence
- **Right file?:** DOI per data set; No checksum file seen; compare the byte size with the server and keep your own SHA-256.
- **Changes:** policy of 2026; long names in RINEX 3
- **Frame, epoch, units:** metres, named frame and epoch
- **Traps:** A station licence can forbid commercial use: the policy lets operators choose.
- **Opened, and not opened:** Policy searched for its licence rules, page and two headers read.

## Australia: GNSS archive of Geoscience Australia

Record `ga-gnss`, checked 2026-12-24.

- **What:** Observation data of the Australian and Pacific stations.
- **Needed for:** formats 02 RINEX 3
- **Issuer:** Geoscience Australia
- **Original or mirror:** original, public bucket
- **Address:** `https://ga-gnss-data-rinex-v1.s3.amazonaws.com/public/daily/<YYYY>/<DDD>/<ssssmrccc>_<R|S>_<YYYYDDD>0000_01D_30S_MO.crx.gz`
- **File names:** IGS long names
- **Example:** `https://ga-gnss-data-rinex-v1.s3.amazonaws.com/index.html` : 200; listing of 2026/300 shows 3WKB00AUS_R_20263000000_01D_30S_MO.crx.gz
- **How to get it:** HTTPS, S3 without credentials
- **Login:** none
- **Mirrors:** IGS stations at BKG
- **Format:** RINEX 3 Hatanaka gzip
- **Size:** about 3 MB per station and day
- **Renewal and delay:** same day by the listing
- **Old files:** archive
- **Terms:** "All material on this website is licensed under the Creative Commons Attribution 4.0 International Licence" (GA site; whether it covers the bucket was not confirmed).
- **Terms at:** `https://www.ga.gov.au/copyright`
- **Use for profit:** yes, with attribution
- **May ship:** yes, with attribution (confirm for the bucket)
- **Right file?:** ETag
- **Changes:** n/a
- **Frame, epoch, units:** GPS time
- **Traps:** R and S in the name tell the source (receiver, stream).
- **Opened, and not opened:** Listing of three files. `https://data.gnss.ga.gov.au/` is the portal.

## Real-time networks of the US states

Record `state-rtn`, checked 2026-12-24.

- **What:** RTK corrections from state networks.
- **Needed for:** math 05 F.8, H.1; formats 02 NTRIP
- **Issuer:** state transport departments and partners
- **Original or mirror:** original
- **Address:** no common address; see the table 'State real-time networks'
- **File names:** NTRIP host, port and mount points are given after registration
- **Example:** `https://www.dot.state.mn.us/surveying/cors/mncors_faq.html` : 200; fee question answered "No."
- **How to get it:** NTRIP
- **Login:** yes in every network looked at; no account was opened
- **Mirrors:** static data of many of these stations: record cors-rinex, no login
- **Format:** RTCM 3 over NTRIP
- **Size:** stream
- **Renewal and delay:** real time
- **Old files:** none
- **Terms:** Per network; Oregon: "At this time ODOT is authorizing rover accounts for ORGN rover users at no direct charge to the user."
- **Terms at:** `https://www.oregon.gov/odot/ORGN/Pages/Account-Requests.aspx`
- **Use for profit:** per network
- **May ship:** not applicable: accounts are personal
- **Right file?:** ask the operator for frame and epoch
- **Changes:** Networks change frame when they adopt new CORS coordinates.
- **Frame, epoch, units:** frame of the base coordinates, usually NAD 83(2011) 2010.0
- **Traps:** RTCM does not carry the datum.
- **Opened, and not opened:** Six states looked at, not all fifty.

## PLSS corners and county control

Record `plss`, checked 2026-12-24.

- **What:** Township, section and corner points of the public land survey.
- **Needed for:** formats 05 CadNSDI and GCDB; math 04
- **Issuer:** US Bureau of Land Management (BLM); states; counties
- **Original or mirror:** original
- **Address:** `https://gis.blm.gov/arcgis/rest/services/Cadastral/BLM_Natl_PLSS_CadNSDI/MapServer?f=pjson`
- **File names:** layers by number, query per ArcGIS REST; states by their own sites, for example Utah
- **Example:** `https://gis.blm.gov/arcgis/rest/services/Cadastral/BLM_Natl_PLSS_CadNSDI/MapServer?f=pjson` : 200, JSON
- **How to get it:** HTTPS REST; state downloads
- **Login:** none
- **Mirrors:** `https://gis.utah.gov/products/sgid/cadastre/cadnsdi/` (200)
- **Format:** ArcGIS JSON, file geodatabase
- **Size:** per query
- **Renewal and delay:** irregular, by state
- **Old files:** current
- **Terms:** none read here; US agency for the national set; states and counties have their own
- **Terms at:** `https://gis.blm.gov/arcgis/rest/services/Cadastral/BLM_Natl_PLSS_CadNSDI/MapServer?f=pjson`
- **Use for profit:** yes (our inference from US government authorship; no sentence on the data page itself); state data: check
- **May ship:** national set as above; state and county data not without their terms
- **Right file?:** accuracy fields of the points (formats 05)
- **Changes:** GCDB was merged into CadNSDI
- **Frame, epoch, units:** NAD 83, degrees
- **Traps:** A GCDB coordinate is a computed position, not the corner. Never use it as control.
- **Opened, and not opened:** Service header. No national list of county control data bases was found.

# C. Satellite data

## IGS combined orbits and clocks (GPS)

Record `igs-orbits`, checked 2026-12-24.

- **What:** Precise satellite positions and clocks: final, rapid, ultra-rapid.
- **Needed for:** math 05 B.5, I.1; formats 02 SP3, RINEX clock
- **Issuer:** IGS Analysis Center Coordinator (NASA GSFC since 2026)
- **Original or mirror:** original at CDDIS (login); full mirrors without
- **Address:** `ftp://igs.gnsswhu.cn/pub/gps/products/<WWWW>/IGS0OPS<FIN|RAP|ULT>_<YYYYDDDHHMM>_<01D|02D>_<15M|05M|30S>_<ORB.SP3|CLK.CLK>.gz` ; orbits only: `https://noaa-cors-pds.s3.amazonaws.com/rinex/<YYYY>/<DDD>/IGS0OPS<FIN|RAP|ULT>_<YYYYDDDHHMM>_<01D|02D>_15M_ORB.SP3.gz`
- **File names:** WWWW = GPS week = whole weeks since 1980-01-06. HHMM = 0000 for FIN and RAP, 0000, 0600, 1200, 1800 for ULT (02D: 24 h observed, 24 h predicted). Orbits are always 15M. Clocks 05M all, 30S final satellites. Before week 2238: igsWWWWD.sp3.Z, igrWWWWD, iguWWWWD_HH (D = day of week, 0 = Sunday).
- **Example:** `https://noaa-cors-pds.s3.amazonaws.com/rinex/2026/300/IGS0OPSFIN_20263000000_01D_15M_ORB.SP3.gz` : in the listing: 97 375 bytes, stored 2026-12-02
- **How to get it:** HTTPS: NOAA bucket (orbits, all three kinds), BKG (rapid and ultra-rapid only at present). Anonymous FTP: WHU and ESA GSSC (all). The IGN folder of week 2440 showed no combined final. **robots.txt of igs.bkg.bund.de forbids /root_ftp/ to all programs: ask BKG before the tool fetches there by itself.**
- **Login:** none on the mirrors; `https://cddis.nasa.gov/archive/gnss/products/2447/` needs NASA Earthdata and did not answer us
- **Mirrors:** see the table of mirrors
- **Format:** SP3-c, RINEX clock, gzip
- **Size:** orbit 0.1 MB per day (36 MB a year); clocks 1.6 MB (5 min), 3.3 MB (30 s)
- **Renewal and delay:** IGS table: ultra-rapid at 03, 09, 15, 21 UTC (predicted half ~5 cm orbit, ~3 ns clock; observed half ~3 cm, ~150 ps, 3-9 h late); rapid at 17 UTC daily (~2.5 cm, ~75 ps, 17-41 h late); final every Friday (~2.5 cm, ~75 ps, 12-19 days late). These are the times of the IGS; mirrors add to them: the final of 2026-12-01 was at WHU on 18 December and on the NOAA bucket on 24 December.
- **Old files:** for ever; ultra-rapid too on the mirrors seen
- **Terms:** "By accessing data, products, and any other information from the IGS, users agree to appropriately cite and attribute these resources to providers and their sponsors". No sentence on commercial use or redistribution was found.
- **Terms at:** `https://igs.org/documents-posters/`
- **Use for profit:** not stated; citation required; copies on the NOAA bucket fall under NOAA's sentence for its data, which may not cover IGS work
- **May ship:** fetch at the user's computer; do not bundle until IGS has confirmed (citation is required in any case)
- **Right file?:** Same size on two mirrors: week 2440 day 284 final orbit 97 459 bytes at WHU and at ESA. gzip carries a CRC.
- **Changes:** Long names since week 2238 (2022-11-27). Frame of orbits changes: record igs-frame. GLONASS combined products ended with week 2418. The coordinator moved from GA/MIT to NASA in 2026.
- **Frame, epoch, units:** km and microseconds, GPS time, satellite centre of mass; frame named in the header (IGc20 in October 2026)
- **Traps:** **BKG has had no final products since about week 2432** (week 2431 complete; 2434, 2438, 2440 and 2447 none), while WHU had week 2447 on 2026-12-18. On the NOAA bucket the final of day 300 appeared 2026-12-02, five weeks after the day; that of day 335 on 2026-12-24, 23 days after. Never wait on one mirror. Delays happen (IGSMAIL-8775).
- **Opened, and not opened:** Listings of BKG, WHU, ESA, NOAA; the contents of the mirrors were compared by name and size only.

## Orbits and clocks of single analysis centres, multi-GNSS

Record `ac-orbits`, checked 2026-12-24.

- **What:** Products with Galileo, GLONASS, BeiDou, QZSS; bias files that belong to them.
- **Needed for:** math 05 B.5, F.9
- **Issuer:** CODE (Bern), GFZ, ESA, JPL, CNES/GRGS, NRCan (EMR), Wuhan University (WUM)
- **Original or mirror:** original at each centre
- **Address:** `https://zhw-b.s3.cloud.switch.ch/aiub/CODE/<YYYY>/COD0OPSFIN_<YYYYDDD>0000_01D_05M_ORB.SP3.gz` ; `http://navigation-office.esa.int/products/gnss-products/<WWWW>/ESA0OPSFIN_<YYYYDDD>0000_01D_05M_ORB.SP3.gz` ; `https://isdc-data.gfz.de/gnss/products/rapid/` ; `https://sideshow.jpl.nasa.gov/pub/JPL_GNSS_Products/Final/<YYYY>/` ; `ftp://igs.gnsswhu.cn/pub/gps/products/mgex/<WWWW>/`
- **File names:** AAA0<OPS|MGX><FIN|RAP|ULT|NRT>, AAA = COD, GFZ, ESA, JPL, GRG, EMR, WUM. MGX = all systems.
- **Example:** `https://zhw-b.s3.cloud.switch.ch/aiub/CODE/2026/COD0OPSFIN_20263350000_01D_05M_ORB.SP3.gz` : 200, 665 107 bytes, 2026-12-10; ESA0OPSFIN same day: 200, 964 388 bytes
- **How to get it:** HTTPS; FTP for WHU
- **Login:** none
- **Mirrors:** WHU holds all centres in one folder; `http://www.aiub.unibe.ch/download/` redirects to the CODE bucket
- **Format:** SP3, CLK, ERP, OSB.BIA, ORBEX; JPL uses its own GipsyX formats
- **Size:** orbit 0.7 to 1 MB per day; 30 s clocks 3 to 12 MB
- **Renewal and delay:** CODE final: 5 to 11 days after the day in week 2447; ESA final 4 days; ultra-rapid hours
- **Old files:** archives
- **Terms:** CODE: cite DOI 10.48350/197025 and the like (IAR_README.TXT). ESA, GFZ, JPL, WHU: no licence sentence found in the listings read. As IGS contributions also: "By accessing data, products, and any other information from the IGS, users agree to appropriately cite and attribute these resources to providers and their sponsors". No sentence on commercial use or redistribution was found.
- **Terms at:** `https://www.aiub.unibe.ch/download/CODE/IAR_README.TXT` ; `https://igs.org/documents-posters/`
- **Use for profit:** not stated; citation required
- **May ship:** fetch at the user's computer; do not bundle until IGS has confirmed (citation is required in any case)
- **Right file?:** WHU: MD5SUMS, SHA512SUMS in some folders.
- **Changes:** ftp.aiub.unibe.ch no longer resolves; use the web address.
- **Frame, epoch, units:** as IGS
- **Traps:** Never mix the clocks of one centre with the orbits or biases of another.
- **Opened, and not opened:** Headers of CODE and ESA, listings of the others. GFZ and JPL file names below the folders not read. JPL's formats: `https://sideshow.jpl.nasa.gov/pub/JPL_GNSS_Products/` .

## Real-time orbit and clock streams (IGS RTS, HAS)

Record `realtime`, checked 2026-12-24.

- **What:** Corrections to broadcast orbits for PPP in real time.
- **Needed for:** math 05 F.9; formats 02 RTCM, NTRIP
- **Issuer:** IGS Real-Time Service; BKG caster
- **Original or mirror:** original
- **Address:** NTRIP mount points SSRA/SSRC...; page `https://www.igs.org/rts/`
- **File names:** mount point names in the caster's source table
- **Example:** `https://www.igs.org/rts/` : 200, page
- **How to get it:** NTRIP
- **Login:** account needed (free registration by the service's pages; none opened)
- **Mirrors:** Files after the event: rapid and ultra-rapid orbits without login
- **Format:** RTCM SSR
- **Size:** stream
- **Renewal and delay:** seconds
- **Old files:** WHU archives streams (IGSMAIL-8724, title only)
- **Terms:** "By accessing data, products, and any other information from the IGS, users agree to appropriately cite and attribute these resources to providers and their sponsors". No sentence on commercial use or redistribution was found.
- **Terms at:** `https://igs.org/documents-posters/`
- **Use for profit:** not stated; citation required
- **May ship:** not applicable (stream)
- **Right file?:** IOD fields
- **Changes:** temporary contact address since autumn 2026 (IGSMAIL-8782, title)
- **Frame, epoch, units:** ITRF-like, named by the stream
- **Traps:** Antenna reference: some streams give the phase centre, others the centre of mass.
- **Opened, and not opened:** Page header only. Galileo HAS by internet also needs registration; not opened.

## Broadcast ephemerides, merged daily

Record `brdc`, checked 2026-12-24.

- **What:** Navigation messages of all satellites.
- **Needed for:** math 05 B.1 to B.4; formats 02 RINEX navigation
- **Issuer:** BKG (BRDC00WRD), DLR (BRDM00DLR, BRD400DLR), IGS (BRDC00IGS); NGS for GPS and GLONASS
- **Original or mirror:** original (merged) products
- **Address:** `https://igs.bkg.bund.de/root_ftp/IGS/BRDC/<YYYY>/<DDD>/<NAME>_<R|S>_<YYYYDDD>0000_01D_MN.rnx.gz` ; `https://noaa-cors-pds.s3.amazonaws.com/rinex/<YYYY>/<DDD>/brdc<DDD>0.<YY><n|g>.gz`
- **File names:** NAME = BRDC00WRD, BRDC00IGS or BRDM00DLR (RINEX 3) or BRD400DLR (RINEX 4). R in the name = made from receiver files, S = from real-time streams. n = GPS, g = GLONASS (RINEX 2).
- **Example:** `https://igs.bkg.bund.de/root_ftp/IGS/BRDC/2026/300/BRDC00WRD_S_20263000000_01D_MN.rnx.gz` : 200, 1 321 316 bytes; NOAA brdc3000.26n.gz 200, 71 635 bytes
- **How to get it:** plain HTTPS **robots.txt of igs.bkg.bund.de forbids /root_ftp/ to all programs: ask BKG before the tool fetches there by itself.**
- **Login:** none
- **Mirrors:** WHU, listing of day 335 opened: `ftp://igs.gnsswhu.cn/pub/gps/data/daily/<YYYY>/<DDD>/<YY>p/` holds BRDC00IGS_R, BRDM00DLR_S and BRD400DLR_S (BRDC00WRD not seen there); NOAA bucket for GPS and GLONASS
- **Format:** RINEX 2, 3, 4, gzip
- **Size:** 1.3 to 1.8 MB per day all systems; 0.07 MB GPS only
- **Renewal and delay:** WRD_S at the end of the day itself; others next day. ~100 cm orbit, ~5 ns clock by the IGS table
- **Old files:** for ever; NOAA's GPS file of day 300 was rewritten four days later
- **Terms:** No licence line in the files or the BKG listing. "By accessing data, products, and any other information from the IGS, users agree to appropriately cite and attribute these resources to providers and their sponsors". No sentence on commercial use or redistribution was found. NOAA copy: NOAA's sentence.
- **Terms at:** `https://igs.org/documents-posters/` ; `https://registry.opendata.aws/noaa-ncn/`
- **Use for profit:** NOAA copy: yes; the others: not stated, citation required
- **May ship:** NOAA copy: yes, with attribution to NOAA, no hint of endorsement, changed data not called original; the others: fetch at the user's computer; do not bundle until IGS has confirmed (citation is required in any case)
- **Right file?:** Check record counts and orbit size (formats 02).
- **Changes:** BKG closed FTP in October 2026.
- **Frame, epoch, units:** WGS 84(G2296) for GPS; own frames of the others; antenna phase centre
- **Traps:** The file of the current day is incomplete. Do not mix with centre-of-mass orbits.
- **Opened, and not opened:** Listing and headers; content tested by unit F2e.

## Antenna calibrations

Record `antex`, checked 2026-12-24.

- **What:** Phase centre models of satellites and receiver antennas.
- **Needed for:** math 05 B.7, D.4; formats 02 ANTEX
- **Issuer:** IGS Antenna Committee; NGS
- **Original or mirror:** original
- **Address:** `https://files.igs.org/pub/station/general/igs20.atx.gz` ; fixed release `https://files.igs.org/pub/station/general/igs20_<WWWW>.atx.gz` ; `https://geodesy.noaa.gov/ANTCAL/LoadFile?file=ngs20.atx`
- **File names:** WWWW = GPS week of release. ANTEX 2: igs20_<WWWW>_rcv.atx2.gz and _sat.atx2.gz. Old releases: folder pcv_archive.
- **Example:** `https://files.igs.org/pub/station/general/igs20.atx.gz` : 200, 7 795 721 bytes, 2026-11-30 (week 2447)
- **How to get it:** plain HTTPS
- **Login:** none
- **Mirrors:** NGS for its own calibrations
- **Format:** ANTEX 1.4, 2.0; gzip
- **Size:** 7.4 MB packed, 59 MB unpacked; the ANTEX 2 satellite part 0.7 MB
- **Renewal and delay:** every few weeks (2405, 2408, 2415, 2417, 2423, 2437, 2444, 2447 in 2026)
- **Old files:** pcv_archive
- **Terms:** "By accessing data, products, and any other information from the IGS, users agree to appropriately cite and attribute these resources to providers and their sponsors". No sentence on commercial use or redistribution was found. The ANTEX 2.0 format text is CC BY 4.0 (formats 02); no licence for the data was found. NGS file: US agency.
- **Terms at:** `https://igs.org/documents-posters/` ; `https://geodesy.noaa.gov/ANTCAL/`
- **Use for profit:** not stated; citation required; NGS file: yes (our inference from US government authorship; no sentence on the data page itself)
- **May ship:** NGS file yes (inference); IGS file: fetch at the user's computer; do not bundle until IGS has confirmed (citation is required in any case)
- **Right file?:** Release name in the header must equal the PCV comment of the SP3 file.
- **Changes:** igs05, igs08, igs14, igs20: one per frame. IGSMAIL-8787 names the November release 'IGS20_2467' in its text; the files say 2447.
- **Frame, epoch, units:** mm; north, east, up
- **Traps:** Week 2444 changed GPS, BeiDou and QZSS satellite offsets: use the release named in the orbit file. Antenna names are 20 characters with radome.
- **Opened, and not opened:** Headers, listing and mails.

## IGS satellite metadata

Record `sat-meta`, checked 2026-12-24.

- **What:** PRN to satellite number, block, mass, power, dates.
- **Needed for:** math 05 B.7
- **Issuer:** IGS
- **Original or mirror:** original
- **Address:** `https://files.igs.org/pub/station/general/igs_satellite_metadata.snx`
- **File names:** fixed release: igs_satellite_metadata_<WWWW>.snx; old ones in old_sat_meta/
- **Example:** `https://files.igs.org/pub/station/general/igs_satellite_metadata.snx` : 200, 280 153 bytes, 2026-12-11
- **How to get it:** plain HTTPS
- **Login:** none
- **Mirrors:** none needed
- **Format:** SINEX blocks
- **Size:** 0.3 MB
- **Renewal and delay:** on each constellation change
- **Old files:** old_sat_meta
- **Terms:** "By accessing data, products, and any other information from the IGS, users agree to appropriately cite and attribute these resources to providers and their sponsors". No sentence on commercial use or redistribution was found.
- **Terms at:** `https://igs.org/documents-posters/`
- **Use for profit:** not stated; citation required
- **May ship:** fetch at the user's computer; do not bundle until IGS has confirmed (citation is required in any case)
- **Right file?:** week in the name
- **Changes:** PRNs are reused: R01, R10, R26, R28 changed satellites in November 2026.
- **Frame, epoch, units:** SI units
- **Traps:** Always look up PRN with a date.
- **Opened, and not opened:** Header and mails.

## Code and phase biases (DCB, OSB)

Record `biases`, checked 2026-12-24.

- **What:** Differential and observable-specific signal biases.
- **Needed for:** math 05 B.4, F.9; formats 02 Bias-SINEX
- **Issuer:** CODE, GFZ, CAS and others
- **Original or mirror:** original
- **Address:** `https://zhw-b.s3.cloud.switch.ch/aiub/CODE/<YYYY>/COD0OPSFIN_<YYYYDDD>0000_01D_01D_OSB.BIA.gz` ; `https://zhw-b.s3.cloud.switch.ch/aiub/CODE/CODE.BIA` ; `ftp://igs.gnsswhu.cn/pub/gps/products/mgex/dcb/<YYYY>/<AAA>0<OPS|MGX>RAP_<YYYYDDD>0000_01D_01D_DCB.BIA.gz`
- **File names:** AAA = GFZ, CAS. Monthly P1P2 of CODE at BKG: p1p2YYMM.dcb.Z
- **Example:** `https://zhw-b.s3.cloud.switch.ch/aiub/CODE/2026/COD0OPSFIN_20263350000_01D_01D_OSB.BIA.gz` : 200, 135 221 bytes; CODE.BIA 200, 42 363 bytes, updated the same day
- **How to get it:** HTTPS; FTP at WHU **robots.txt of igs.bkg.bund.de forbids /root_ftp/ to all programs: ask BKG before the tool fetches there by itself.**
- **Login:** none
- **Mirrors:** `https://igs.bkg.bund.de/root_ftp/IGS/products/dcb/`
- **Format:** Bias-SINEX, Bernese DCB; gzip or .Z
- **Size:** 0.01 to 0.14 MB per day
- **Renewal and delay:** daily; final with the orbits
- **Old files:** archive
- **Terms:** CODE: cite its DOI. Others: "By accessing data, products, and any other information from the IGS, users agree to appropriately cite and attribute these resources to providers and their sponsors". No sentence on commercial use or redistribution was found.
- **Terms at:** `https://www.aiub.unibe.ch/download/CODE/IAR_README.TXT` ; `https://igs.org/documents-posters/`
- **Use for profit:** not stated; citation required
- **May ship:** fetch at the user's computer; do not bundle until IGS has confirmed (citation is required in any case)
- **Right file?:** MD5SUMS, SHA512SUMS in WHU's dcb folder
- **Changes:** DCB gave way to OSB
- **Frame, epoch, units:** nanoseconds
- **Traps:** Sign and reference signals belong to the clock product used.
- **Opened, and not opened:** Headers and listings.

## Ionosphere maps

Record `ionex`, checked 2026-12-24.

- **What:** Global maps of electron content.
- **Needed for:** math 05 C.4; formats 02 IONEX
- **Issuer:** IGS and centres (CODE, ESA, JPL, UPC, NRCan)
- **Original or mirror:** original at centres; WHU mirror has all
- **Address:** `ftp://igs.gnsswhu.cn/pub/gps/products/ionex/<YYYY>/<DDD>/<AAA>0OPS<FIN|RAP>_<YYYYDDD>0000_01D_<01H|02H>_GIM.INX.gz` ; `https://zhw-b.s3.cloud.switch.ch/aiub/CODE/<YYYY>/COD0OPSFIN_<YYYYDDD>0000_01D_01H_GIM.INX.gz`
- **File names:** AAA = IGS (02H), COD, ESA, JPL, EMR, UPC; P0D, P1D = predictions. Old: igsgDDD0.YYi.Z
- **Example:** `https://zhw-b.s3.cloud.switch.ch/aiub/CODE/2026/COD0OPSFIN_20263350000_01D_01H_GIM.INX.gz` : 200, 305 648 bytes; the same size at WHU
- **How to get it:** HTTPS; FTP
- **Login:** none; CDDIS needs one
- **Mirrors:** WHU, CODE, `https://isdc-data.gfz.de/gnss/products/iono/`
- **Format:** IONEX 1.0, gzip
- **Size:** 0.1 to 0.3 MB per day
- **Renewal and delay:** rapid < 24 h (2-9 TECU), final ~11 days (2-8 TECU) by the IGS table
- **Old files:** archive
- **Terms:** "By accessing data, products, and any other information from the IGS, users agree to appropriately cite and attribute these resources to providers and their sponsors". No sentence on commercial use or redistribution was found.
- **Terms at:** `https://igs.org/documents-posters/`
- **Use for profit:** not stated; citation required
- **May ship:** fetch at the user's computer; do not bundle until IGS has confirmed (citation is required in any case)
- **Right file?:** MD5SUMS and SHA512SUMS in the WHU day folder; CODE file has equal size on two servers
- **Changes:** long names; the switch for CODE's predictions was in 2026 (IGSMAIL-8739, title)
- **Frame, epoch, units:** 0.1 TECU by exponent, shell 450 km
- **Traps:** Grid 2.5° x 5°; read the exponent.
- **Opened, and not opened:** Listing of day 335 and one header.

## Troposphere: VMF3, VMF1, GPT3

Record `vmf`, checked 2026-12-24.

- **What:** Mapping functions and zenith delays from weather models; the empirical GPT3 grid.
- **Needed for:** math 05 C.6, C.7
- **Issuer:** TU Wien
- **Original or mirror:** original
- **Address:** `https://vmf.geo.tuwien.ac.at/trop_products/GRID/1x1/VMF3/VMF3_OP/<YYYY>/VMF3_<YYYYMMDD>.H<00|06|12|18>` ; `https://vmf.geo.tuwien.ac.at/trop_products/GNSS/VMF3/VMF3_OP/daily/<YYYY>/<YYYYDDD>.vmf3_g` ; `https://vmf.geo.tuwien.ac.at/codes/gpt3_1.grd`
- **File names:** four epochs a day; station files one per day
- **Example:** `https://vmf.geo.tuwien.ac.at/trop_products/GRID/1x1/VMF3/VMF3_OP/2026/VMF3_20261027.H00` : 200, 3 434 750 bytes; station file 2026300.vmf3_g 200, 217 136 bytes
- **How to get it:** plain HTTPS
- **Login:** none for OP products; forecast products of the present are password protected
- **Mirrors:** GFZ publishes its own VMF1 (folder on its FTP server, not opened)
- **Format:** text, not compressed
- **Size:** 3.4 MB per epoch (5 GB a year); station file 0.2 MB per day; gpt3_1.grd 28.6 MB (5° grid is smaller)
- **Renewal and delay:** next day about 17:30 UTC
- **Old files:** archive
- **Terms:** "The use of all products provided on this server is free of charge." Operational data older than 24 hours are CC BY 4.0: "These products may be used commercially, subject to attribution." Forecast-based models are "password protected and for non-commercial, scientific use only".
- **Terms at:** `https://vmf.geo.tuwien.ac.at/terms.html`
- **Use for profit:** yes for OP and past data; **no for current forecast products**
- **May ship:** yes for OP, with attribution to VMF Data Server (doi 10.17616/R3RD2H) and ECMWF; the licence of the code and GPT3 grid is not named apart
- **Right file?:** No checksum file seen; compare the byte size with the server and keep your own SHA-256.
- **Changes:** VMF1 and VMF3 differ in coefficients and grid
- **Frame, epoch, units:** metres; ellipsoidal grid heights in a separate file
- **Traps:** Grid values belong to the grid's own height.
- **Opened, and not opened:** Terms read; three headers.

## Ocean tide loading

Record `otl`, checked 2026-12-24.

- **What:** Amplitudes and phases of 11 tides per station.
- **Needed for:** math 05 D.3; formats 02 BLQ
- **Issuer:** Onsala Space Observatory (Chalmers); CODE for a ready station list
- **Original or mirror:** original (service)
- **Address:** `http://holt.oso.chalmers.se/loading/` ; `https://www.aiub.unibe.ch/download/BSWUSER54/REF/FES2014b.BLQ`
- **File names:** web form per station; the CODE file holds its stations
- **Example:** `https://www.aiub.unibe.ch/download/BSWUSER54/REF/FES2014b.BLQ` : 200 after a redirect to `https://zhw-b.s3.cloud.switch.ch/aiub/BSWUSER54/REF/FES2014b.BLQ` , 827 424 bytes
- **How to get it:** HTTPS file; web form that sends results by e-mail
- **Login:** none; the form asks for an e-mail address (none was given)
- **Mirrors:** no gridded coefficient set was found that may be fetched freely
- **Format:** BLQ text
- **Size:** 0.8 MB
- **Renewal and delay:** file of 2026-08-20; static by nature
- **Old files:** n/a
- **Terms:** No licence sentence found at either place.
- **Terms at:** `http://holt.oso.chalmers.se/loading/`
- **Use for profit:** not stated
- **May ship:** not stated: ask Onsala
- **Right file?:** Model name in the file (FES2014b).
- **Changes:** models FES2004, FES2014b; a corrected FES2014b was announced by the IGS coordinator's page
- **Frame, epoch, units:** metres, degrees; order up, west, south
- **Traps:** Centre-of-mass correction must match the orbits.
- **Opened, and not opened:** Headers. Needed only for long lines and coasts (math 05 D.3).

## Earth orientation: Bulletins A and B, finals, C04

Record `eop`, checked 2026-12-24.

- **What:** Pole position, UT1-UTC, predictions.
- **Needed for:** math 01 F.3; math 05 D.3
- **Issuer:** IERS (USNO for A, Paris Observatory for B and C04)
- **Original or mirror:** original
- **Address:** `https://maia.usno.navy.mil/ser7/finals2000A.daily` ; `https://datacenter.iers.org/data/9/finals2000A.all` ; `https://hpiers.obspm.fr/iers/eop/eopc04/eopc04.1962-now` ; `https://hpiers.obspm.fr/iers/bul/bulb_new/bulletinb.dat` ; `https://datacenter.iers.org/data/latestVersion/bulletinA.txt`
- **File names:** fixed names, content changes
- **Example:** `https://maia.usno.navy.mil/ser7/finals2000A.daily` : 200, 34 028 bytes, 2026-12-23
- **How to get it:** plain HTTPS
- **Login:** none
- **Mirrors:** the IERS data centre and USNO carry the same series; IGS ERP files with the orbits
- **Format:** fixed-column text (record layout: IERS)
- **Size:** daily 34 KB; finals2000A.all 3.8 MB; C04 5.2 MB
- **Renewal and delay:** daily (USNO), weekly on Thursday (Bulletin A), monthly (B), C04 daily to weekly
- **Old files:** complete series since 1962 or 1973 in one file
- **Terms:** No licence sentence found; the IERS legal page tried answered 404.
- **Terms at:** `https://maia.usno.navy.mil/ser7/ser7.dat`
- **Use for profit:** not stated; USNO part: US agency
- **May ship:** USNO files yes by inference; Paris files not stated
- **Right file?:** flags I (observed) and P (predicted) in each line
- **Changes:** C04 series 14 became 20 with ITRF2020
- **Frame, epoch, units:** arc-seconds, seconds of time; ITRF pole
- **Traps:** A name with 'latestVersion' once answered 404 for finals2000A.all: use the numbered path.
- **Opened, and not opened:** Headers. IGS products contain what a baseline needs, so this set is optional for survey work.

## Leap seconds (IERS Bulletin C)

Record `leap`, checked 2026-12-24.

- **What:** UTC minus TAI table and announcements.
- **Needed for:** math 01 F.1
- **Issuer:** IERS Earth Orientation Centre, Paris Observatory
- **Original or mirror:** original
- **Address:** `https://hpiers.obspm.fr/iers/bul/bulc/Leap_Second.dat`
- **File names:** fixed name; `https://datacenter.iers.org/data/latestVersion/bulletinC.txt` for the text
- **Example:** `https://hpiers.obspm.fr/iers/bul/bulc/Leap_Second.dat` : 200, 1 352 bytes, 2026-07-06; line "File expires on 28 June 2027"
- **How to get it:** plain HTTPS
- **Login:** none
- **Mirrors:** `https://data.iana.org/time-zones/data/leap-seconds.list`
- **Format:** text
- **Size:** 1.4 KB
- **Renewal and delay:** twice a year, January and July
- **Old files:** whole history in the file
- **Terms:** none found
- **Terms at:** `https://hpiers.obspm.fr/iers/bul/bulc/Leap_Second.dat`
- **Use for profit:** not stated; facts
- **May ship:** yes as facts (a table of dates)
- **Right file?:** Expiry date in the file.
- **Changes:** 37 s since 2017-01-01
- **Frame, epoch, units:** seconds, MJD
- **Traps:** Refuse a table past its expiry date, or warn.
- **Opened, and not opened:** Expiry line read.

## Planetary ephemerides (JPL DE440)

Record `jpl-de`, checked 2026-12-24.

- **What:** Sun and Moon for solid tides.
- **Needed for:** math 05 D.1, D.2
- **Issuer:** NASA JPL
- **Original or mirror:** original
- **Address:** `https://ssd.jpl.nasa.gov/ftp/eph/planets/bsp/de440s.bsp` ; `https://ssd.jpl.nasa.gov/ftp/eph/planets/ascii/de440/`
- **File names:** deNNN; s = short span (1849 to 2150)
- **Example:** `https://ssd.jpl.nasa.gov/ftp/eph/planets/bsp/de440s.bsp` : 200, 32 726 016 bytes, 2020-12-22
- **How to get it:** plain HTTPS
- **Login:** none
- **Mirrors:** `https://naif.jpl.nasa.gov/pub/naif/generic_kernels/spk/planets/de440s.bsp` (same size)
- **Format:** SPK binary; ASCII
- **Size:** 32.7 MB
- **Renewal and delay:** static
- **Old files:** permanent
- **Terms:** No licence sentence on the export page `https://ssd.jpl.nasa.gov/planets/eph_export.html` .
- **Terms at:** `https://ssd.jpl.nasa.gov/planets/eph_export.html`
- **Use for profit:** not stated
- **May ship:** not stated; not needed
- **Right file?:** two servers, equal size
- **Changes:** DE405, DE421, DE430, DE440
- **Frame, epoch, units:** km, TDB, ICRF
- **Traps:** none for survey work
- **Opened, and not opened:** Headers. The low-precision series of math 05 D.2 is enough (under 0.01 mm in 100 km), so do not ship it.

## Solar flux and geomagnetic activity

Record `spaceweather`, checked 2026-12-24.

- **What:** F10.7 and Kp, for planning and for models that need them.
- **Needed for:** math 05 C.3, H.4
- **Issuer:** NOAA Space Weather Prediction Center
- **Original or mirror:** original
- **Address:** `https://services.swpc.noaa.gov/json/solar-cycle/observed-solar-cycle-indices.json`
- **File names:** fixed names
- **Example:** `https://services.swpc.noaa.gov/json/solar-cycle/observed-solar-cycle-indices.json` : 200, 512 758 bytes, 2026-12-24
- **How to get it:** plain HTTPS
- **Login:** none
- **Mirrors:** none needed
- **Format:** JSON
- **Size:** 0.5 MB
- **Renewal and delay:** monthly values; page touched daily
- **Old files:** whole series
- **Terms:** No terms on the pages read; US agency.
- **Terms at:** `https://www.swpc.noaa.gov/products/27-day-outlook-107-cm-radio-flux-and-geomagnetic-indices`
- **Use for profit:** yes (our inference from US government authorship; no sentence on the data page itself)
- **May ship:** yes (our inference from US government authorship; no sentence on the data page itself)
- **Right file?:** none
- **Changes:** n/a
- **Frame, epoch, units:** solar flux units
- **Traps:** No processing step of the baseline processor needs it.
- **Opened, and not opened:** Header only.

## Constellation status, NANU, almanacs

Record `constellation`, checked 2026-12-24.

- **What:** Outages, health, planned manoeuvres.
- **Needed for:** math 05 H.4; formats 02 YUMA, SEM
- **Issuer:** US Coast Guard NAVCEN; EUSPA; Roscosmos IAC; Cabinet Office Japan
- **Original or mirror:** original
- **Address:** `https://www.navcen.uscg.gov/sites/default/files/gps/almanac/current_yuma.alm` ; past almanacs `https://celestrak.org/GPS/almanac/Yuma/2026/` ; `https://www.navcen.uscg.gov/gps-constellation` ; `https://www.gsc-europa.eu/system-service-status/constellation-information` ; `https://glonass-iac.ru/en/sostavOG/` ; `https://qzss.go.jp/en/`
- **File names:** The Coast Guard file is always the newest. Past days: the year page at CelesTrak links files named almanac.yuma.week<WWWW>.<SSSSSS>.txt (WWWW = GPS week modulo 1024, SSSSSS = time of applicability in seconds of the week); 2026-12-01 is in week 0399 (2447 - 2048), take the name from the page. Notices: `https://celestrak.org/GPS/NANU/2026/` , files nanu.<YYYYNNN>.txt with a running number NNN.
- **Example:** `https://www.navcen.uscg.gov/sites/default/files/gps/almanac/current_yuma.alm` : 200, 19 008 bytes, 2026-12-24
- **How to get it:** HTTPS
- **Login:** none
- **Mirrors:** `https://celestrak.org/GPS/NANU/` (copy)
- **Format:** YUMA text, HTML
- **Size:** 19 KB
- **Renewal and delay:** almanac daily; NANU on event
- **Old files:** CelesTrak has a page per year for almanacs and NANU; the Coast Guard page links its own archive (not opened)
- **Terms:** none read
- **Terms at:** `https://www.navcen.uscg.gov/gps-nanus-almanacs-opsadvisories-sof`
- **Use for profit:** US files: yes (our inference from US government authorship; no sentence on the data page itself); European, Russian and Japanese pages: not stated
- **May ship:** US almanac: yes by our inference, but it is out of date in days, so fetch it live; other pages: not stated, do not ship
- **Right file?:** none
- **Changes:** Coast Guard pages answered 403 to an earlier unit, 200 to header requests in this one
- **Frame, epoch, units:** almanac units: formats 02
- **Traps:** Week number rolls over at 1024. A satellite marked unhealthy in the navigation file must be left out whatever these pages say. celestrak.org bars the crawler ClaudeBot by name in robots.txt.
- **Opened, and not opened:** Headers of all pages. BeiDou status: no page tried.

# D. Other data

## World Magnetic Model 2025

Record `wmm`, checked 2026-12-24.

- **What:** Declination today.
- **Needed for:** math 01 G.4
- **Issuer:** NOAA NCEI and BGS for NGA and UK DGC
- **Original or mirror:** original
- **Address:** `https://www.ncei.noaa.gov/sites/default/files/2024-12/WMM2025COF.zip`
- **File names:** fixed for this edition
- **Example:** `https://www.ncei.noaa.gov/sites/default/files/2024-12/WMM2025COF.zip` : 200, 42 887 bytes, 2024-12-16
- **How to get it:** plain HTTPS
- **Login:** none
- **Mirrors:** none needed
- **Format:** text .COF in zip
- **Size:** 43 KB
- **Renewal and delay:** every 5 years; "the current model expires on December 31, 2029"
- **Old files:** old editions at NCEI
- **Terms:** "The WMM source code is in the public domain and not licensed or under copyright. The information and software may be used freely by the public." A notice of the government material is asked for (17 U.S.C. 403).
- **Terms at:** `https://www.ncei.noaa.gov/products/world-magnetic-model`
- **Use for profit:** yes
- **May ship:** yes, with the notice
- **Right file?:** published test values, math 01 G.4
- **Changes:** WMM2020 had an out-of-cycle predecessor (WMM2015v2)
- **Frame, epoch, units:** nT, nT per year; epoch 2025.0; WGS 84
- **Traps:** Refuse dates outside 2025.0 to 2030.0.
- **Opened, and not opened:** Header and page.

## IGRF-14

Record `igrf`, checked 2026-12-24.

- **What:** Main field 1900 to 2030.
- **Needed for:** math 01 G.4 (old bearings)
- **Issuer:** IAGA; served by NOAA NCEI
- **Original or mirror:** original server of the working group
- **Address:** `https://www.ngdc.noaa.gov/IAGA/vmod/coeffs/igrf14coeffs.txt`
- **File names:** igrfNNcoeffs.txt
- **Example:** `https://www.ngdc.noaa.gov/IAGA/vmod/coeffs/igrf14coeffs.txt` : 200, 42 411 bytes, 2024-11-18
- **How to get it:** plain HTTPS
- **Login:** none
- **Mirrors:** none needed
- **Format:** text table
- **Size:** 42 KB
- **Renewal and delay:** every 5 years
- **Old files:** old generations: `https://ngdc.noaa.gov/IAGA/vmod/igrf_old_models.html` (from a search, not opened)
- **Terms:** For the Geomag program: "The software code is in the public domain and not licensed or under copyright." For the coefficients no separate sentence was found.
- **Terms at:** `https://www.ncei.noaa.gov/products/international-geomagnetic-reference-field`
- **Use for profit:** yes for the code; coefficients not stated apart
- **May ship:** yes by inference; cite IAGA
- **Right file?:** generation number
- **Changes:** definitive (DGRF) values change only for the last epochs
- **Frame, epoch, units:** nT; linear between 5-year epochs
- **Traps:** Before 1900 use gufm1.
- **Opened, and not opened:** Header and page.

## Historic field model gufm1

Record `gufm1`, checked 2026-12-24.

- **What:** Declination 1590 to 1990 for old deeds.
- **Needed for:** math 01 G.4
- **Issuer:** Jackson, Jonkers and Walker (2000)
- **Original or mirror:** copy by the University of Colorado with the author's permission
- **Address:** `https://geomag.colorado.edu/node/669`
- **File names:** download link on the page; the page's own link `https://geomag.colorado.edu/gufm1.html` answers 404
- **Example:** `https://geomag.colorado.edu/node/669` : 200, page read; file 0.73 MB by a search extract, not fetched
- **How to get it:** HTTPS page
- **Login:** none seen
- **Mirrors:** NOAA's calculator uses it: `https://www.ngdc.noaa.gov/geomag/calculators/magcalc.shtml`
- **Format:** spline coefficients, text; layout not read
- **Size:** 0.73 MB
- **Renewal and delay:** static
- **Old files:** unknown
- **Terms:** "we have the model available for download and use on this page ... with permission from the model owner, Prof. Dr. Andrew Jackson". No licence.
- **Terms at:** `https://geomag.colorado.edu/node/669`
- **Use for profit:** not stated: ask the author
- **May ship:** no, not before the author agrees
- **Right file?:** compare with NOAA's calculator
- **Changes:** NOAA blends gufm1 into IGRF between 1890 and 1900
- **Frame, epoch, units:** nT at the core or Earth radius: read the paper
- **Traps:** Declination before 1900 is uncertain by a degree and more in the interior; a local record is better.
- **Opened, and not opened:** Page only. Two guessed other places failed. Other model COV-OBS: server did not answer.

## USGS 3DEP elevation and lidar

Record `3dep`, checked 2026-12-24.

- **What:** Terrain grids and point clouds of the US.
- **Needed for:** math 06; formats 05 3DEP, 04 LAS
- **Issuer:** US Geological Survey
- **Original or mirror:** original on public buckets
- **Address:** `https://prd-tnm.s3.amazonaws.com/StagedProducts/Elevation/13/TIFF/current/<nYYwXXX>/USGS_13_<nYYwXXX>.tif` ; `https://prd-tnm.s3.amazonaws.com/StagedProducts/Elevation/1m/Projects/<project>/` ; `https://s3-us-west-2.amazonaws.com/usgs-lidar-public/<project>/ept.json`
- **File names:** nYYwXXX = north-west corner of the 1° tile; folder 13 = 1/3 arc-second, 1 = 1 arc-second, 1m, LPC = lidar
- **Example:** `https://prd-tnm.s3.amazonaws.com/StagedProducts/Elevation/13/TIFF/current/n31w092/USGS_13_n31w092.tif` : 200, 523 223 970 bytes, 2026-03-18; IA_FullState/ept.json 200, 2 507 bytes
- **How to get it:** HTTPS with ranges, S3
- **Login:** none; the search API `https://tnmaccess.nationalmap.gov/api/v1/products` refused a header request (403)
- **Mirrors:** NOAA coastal lidar: `https://noaa-nos-coastal-lidar-pds.s3.amazonaws.com/laz/index.html`
- **Format:** Cloud optimised GeoTIFF, LAZ, EPT
- **Size:** 0.5 GB per 1° tile; lidar GB per project: read by range
- **Renewal and delay:** by project
- **Old files:** 'historical' versions exist for the grids (not checked)
- **Terms:** "Map services and data downloaded from The National Map are free and in the public domain. There are no restrictions; however, we request that the following acknowledgment statement of the originating agency be included": "Data available from U.S. Geological Survey, National Geospatial Program."
- **Terms at:** `https://www.usgs.gov/faqs/what-are-terms-uselicensing-map-services-and-data-national-map`
- **Use for profit:** yes
- **May ship:** yes, with the acknowledgment
- **Right file?:** ETag, date
- **Changes:** bare 'NED' names became USGS_13_
- **Frame, epoch, units:** NAD 83, NAVD 88 metres; lidar in EPT often in Web Mercator
- **Traps:** EPT coordinates may be EPSG:3857: heights in metres, plane distances scaled. Not survey control.
- **Opened, and not opened:** Listings and headers. The API answered GET requests of unit F2c; we did not try again.

## NAIP imagery

Record `naip`, checked 2026-12-24.

- **What:** Aerial images 0.3 to 1 m as a check.
- **Needed for:** formats 04
- **Issuer:** USDA; copies by Esri and Microsoft
- **Original or mirror:** mirror
- **Address:** `s3://naip-analytic/` and `s3://naip-source/` ; `https://planetarycomputer.microsoft.com/api/stac/v1/collections/naip`
- **File names:** state, year, resolution, quarter quad; exact rule not opened
- **Example:** `https://registry.opendata.aws/naip/` : 200, page read; the STAC collection answered GET with 200; the USDA image service did not answer
- **How to get it:** S3 requester pays; STAC API
- **Login:** **AWS buckets are "Requester Pays": an AWS account that is billed.** Planetary Computer: not tested
- **Mirrors:** none tested without an account
- **Format:** GeoTIFF, MRF
- **Size:** hundreds of MB per quarter quad
- **Renewal and delay:** each state every 2 to 3 years
- **Old files:** archive
- **Terms:** "Public Domain with Attribution"
- **Terms at:** `https://registry.opendata.aws/naip/`
- **Use for profit:** yes
- **May ship:** yes, with attribution
- **Right file?:** none seen
- **Changes:** n/a
- **Frame, epoch, units:** NAD 83 UTM
- **Traps:** Position accuracy of metres: a check of blunders only.
- **Opened, and not opened:** Page only.

## BLM land records, parcels, flood zones

Record `land-records`, checked 2026-12-24.

- **What:** Patents, survey plats, field notes; parcels of counties; FEMA flood layer.
- **Needed for:** formats 05, 06
- **Issuer:** BLM General Land Office records; counties; FEMA
- **Original or mirror:** original
- **Address:** `https://glorecords.blm.gov/default.aspx` ; `https://www.fema.gov/flood-maps/national-flood-hazard-layer`
- **File names:** web search by state, township, range; documents by accession number
- **Example:** `https://glorecords.blm.gov/default.aspx` : 200, now redirected to `https://glorecords.blm.gov/s/`
- **How to get it:** web pages; FEMA also map service
- **Login:** none
- **Mirrors:** none
- **Format:** PDF, images; ArcGIS REST
- **Size:** 0.1 to some MB per plat
- **Renewal and delay:** scans added
- **Old files:** permanent
- **Terms:** No terms on the pages read; US agency. No national parcel data set without a fee was found; counties set own terms.
- **Terms at:** `https://glorecords.blm.gov/default.aspx`
- **Use for profit:** yes (our inference from US government authorship; no sentence on the data page itself); county data: check
- **May ship:** fetch per job; county data not without their terms
- **Right file?:** signed copies come from BLM offices
- **Changes:** The site's address scheme has changed to /s/ : old deep links may be broken (not tested)
- **Frame, epoch, units:** chains and links in notes
- **Traps:** A web page is not a certified copy.
- **Opened, and not opened:** Headers. FEMA's map service address gave no answer.

## Weather for reductions

Record `weather`, checked 2026-12-24.

- **What:** Pressure, temperature, humidity for EDM and troposphere.
- **Needed for:** math 02; math 05 C.6
- **Issuer:** NOAA National Weather Service, NCEI, CO-OPS
- **Original or mirror:** original
- **Address:** `https://api.weather.gov/stations/<ICAO>/observations/latest` ; `https://aviationweather.gov/api/data/metar?ids=<ICAO>`
- **File names:** ICAO = 4 letters, for example KBTR. History: NCEI bucket `https://noaa-global-hourly-pds.s3.amazonaws.com/index.html` ; also CORS met files.
- **Example:** `https://api.weather.gov/stations/KBTR/observations/latest` : 200, geo+json, 2026-12-24
- **How to get it:** HTTPS API The robots.txt of api.weather.gov forbids all programs, although it is an API made for programs; for a user's own request this is probably not meant, but ask.
- **Login:** none; api.weather.gov asks for a User-Agent that names the program
- **Mirrors:** CO-OPS air pressure: `https://api.tidesandcurrents.noaa.gov/api/prod/`
- **Format:** GeoJSON, METAR text
- **Size:** some KB
- **Renewal and delay:** hourly
- **Old files:** API days; NCEI decades
- **Terms:** No terms on the pages read; US agency.
- **Terms at:** `https://registry.opendata.aws/noaa-ncn/`
- **Use for profit:** yes (our inference from US government authorship; no sentence on the data page itself)
- **May ship:** yes (our inference from US government authorship; no sentence on the data page itself)
- **Right file?:** quality flags
- **Changes:** n/a
- **Frame, epoch, units:** Pa, °C by the unit code in the answer
- **Traps:** METAR pressure is reduced to sea level (altimeter setting): convert it to station pressure before use. 1 hPa is 0.3 ppm in EDM.
- **Opened, and not opened:** Headers only.

# Tables

## What a first version should fetch by itself (survey in the United States)

| Data | Record | Size on disk | How old it may be | Where the limit comes from |
|---|---|---|---|---|
| GEOID18, CONUS (or GEOID12B for Alaska and the islands) | ngs-geoid18, ngs-geoid-old | 34 MB (17 MB as GeoTIFF) | no limit until NAPGD2022 becomes official | static model; file date 2019-11-25 or later |
| NADCON 5 grids, NAD 27 to 2011 | ngs-nadcon5 | about 90 MB as GeoTIFF; NAD 27 step alone 0.14 MB | no limit | static release 2016-09-01 |
| VERTCON 3 | ngs-vertcon3 | 5 MB (shift and error) | no limit | static release 2019-06-01 |
| CRS definitions (EPSG through PROJ) | epsg | under 10 MB (estimate) | one year | own rule; new systems for 2022 frames are coming |
| WMM2025 | wmm | 0.04 MB | until 2029-12-31 | NCEI: "expires on December 31, 2029" |
| IGRF-14 | igrf | 0.04 MB | until 2030 | five-year generations |
| Leap seconds | leap | 1.4 KB | until the expiry line in the file (now 2027-06-28) | IERS |
| CORS coordinate lists | cors-coord | 0.6 MB | one day when a job starts; fix the copy to the job | lists carry the date of the day; NGS revises stations as needed |
| CORS observations | cors-rinex | 1.3 MB per station and day | does not age; fetch within 30 days when an interval shorter than 30 s is needed (1, 5, 15 s); take the `d` file, the `o` file is gone after 6 months | NGS decimation after 30 days |
| Orbits | igs-orbits | 0.1 MB per day | ultra-rapid observed half: 3-9 h; rapid after 17-41 h; final after 12-19 days, on the NOAA bucket after 3 to 5 weeks in two cases seen. Predicted half: only while no other exists, one day ahead | IGS product table. IGS terms open: fetch, do not bundle |
| Broadcast file | brdc | 0.07 MB (GPS) to 1.8 MB (all systems) per day | use only the file of the survey day, fetched after that day has ended | elements are valid for hours (math 05 B.1); the file of a running day is incomplete |
| Antenna file | antex | 7.4 MB packed | must be the release named in the orbit file, or newer without a changed satellite | SP3 `PCV:` comment (formats 02) |

Without observations this is about 150 MB; with the NAD 27 step only, about 65 MB. A static baseline of one day with three CORS adds about 5 MB.
How wrong an old orbit is: the error in a baseline is about (orbit error / 20 000 km) x length. The predicted half (~5 cm) gives 0.25 mm on 100 km, the broadcast orbit (~1 m) 5 mm. This is a rule of thumb, derived here.

## Mirrors without a login

| Product | Original with login | Mirrors opened without one | Same files? |
|---|---|---|---|
| IGS orbits, clocks | CDDIS `https://cddis.nasa.gov/archive/gnss/products/2447/` (did not answer us) | `ftp://igs.gnsswhu.cn/pub/gps/products/2447/` ; `ftp://gssc.esa.int/gnss/products/2447/` ; `https://noaa-cors-pds.s3.amazonaws.com/rinex/2026/300/` (orbits only) ; `https://igs.bkg.bund.de/root_ftp/IGS/products/2440/` (no finals from about week 2432 on) ; `ftp://igs.ign.fr/pub/igs/products/2440/` | names and sizes equal at WHU and ESA for week 2440; CDDIS could not be compared. ESA had no final yet for week 2447 when WHU had it. The IGN folder of week 2440 showed no IGS0OPSFIN file |
| Same, older or partial | | `ftp://garner.ucsd.edu/pub/products/2447/` (SOPAC: centre products and own orbits; no IGS final seen) ; `ftp://nfs.kasi.re.kr/gps/products/2447/` (KASI) | not compared |
| Daily RINEX of IGS stations | CDDIS | `https://igs.bkg.bund.de/root_ftp/IGS/obs/2026/300/` ; WHU | not compared |
| Broadcast, merged | CDDIS also has copies; the makers' own files at BKG are open | `https://igs.bkg.bund.de/root_ftp/IGS/BRDC/2026/300/` ; NOAA bucket ; WHU | different merges by different makers |
| Ionosphere | CDDIS | `ftp://igs.gnsswhu.cn/pub/gps/products/ionex/2026/335/` ; CODE bucket | CODE file has the same size on both |
| Biases | CDDIS | `ftp://igs.gnsswhu.cn/pub/gps/products/mgex/dcb/2026/` ; CODE bucket | not compared |
| Station SINEX | CDDIS | WHU ; `ftp://igs-rf.ign.fr/pub/` | not compared |
| Canadian grids | NRCan account | `https://cdn.proj.org/` | same values in another format; original files not compared |
| EGM2008, EGM96 | NGA (TLS failure here, no login known) | `https://cdn.proj.org/us_nga_egm08_25.tif` ; ICGEM | converted |
| EarthScope (US west) | account | NOAA bucket for stations that are also CORS | not compared |

BKG has HTTPS only since October 2026. FTP is unencrypted: verify such files (size on a second mirror, gzip test, header).

## Grids of other national agencies

All on `https://cdn.proj.org/`, licence by the project's own list. Sizes are sums from the index.

| Country, agency | Prefix | Grids | MB | Licence |
|---|---|---|---|---|
| Argentina IGN | ar_ign | 1 | 6 | CC BY 4.0 |
| Australia GA, ICSM | au_ga, au_icsm | 10 | 119 | CC BY 4.0 |
| Austria BEV | at_bev | 6 | 16 | CC BY 4.0 |
| Belgium IGN | be_ign | 2 | 1 | CC BY 4.0 |
| Brazil IBGE | br_ibge | 4 | 2 | **CC BY-SA 4.0** |
| Canada NRCan; Quebec | ca_nrc; ca_que_mern | 35; 2 | 107 | OGL Canada 2.0; CC BY 4.0 |
| Denmark | dk_* | 25 | 108 | CC BY 4.0 |
| France IGN; New Caledonia | fr_ign; nc_dittt | 51; 6 | 30 | Licence Ouverte |
| Germany, federal and states | de_* | 7 | 75 | mixed: CC BY 4.0, dl-de/by-2-0, one "Free redistribution is allowed and welcome" |
| Hungary BME | hu_bme | 2 | 1 | **CC BY-SA 4.0** |
| Iceland LMI | is_lmi | 6 | 6 | CC BY 4.0 |
| Japan GSI | jp_gsi | 2 | 8 | CC BY 4.0 |
| Mexico INEGI | mx_inegi | 1 | 1 | CC BY 4.0 |
| Netherlands NSGI | nl_nsgi | 5 | 2 | CC BY 4.0; one public domain |
| New Zealand LINZ | nz_linz | 51 | 34 | CC BY 4.0 |
| Norway Kartverket | no_kv | 10 | 12 | CC BY 4.0 |
| Poland GUGiK | pl_gugik | 3 | 2 | CC BY 4.0 |
| Spain IGN, ICGC | es_ign, es_cat_icgc | 4 | 2 | CC BY 4.0 |
| Sweden | se_lantmateriet | 1 | 2 | CC0 |
| Switzerland swisstopo | ch_swisstopo | 4 | 2 | CC0 |
| United Kingdom OS | uk_os | 4 | 5 | BSD 2-clause |

Also there: Colombia, Cyprus, Czechia, Finland, Latvia, Nordic commission, Portugal, Slovakia, Slovenia, South Africa, all CC BY 4.0.

The next two tables were made by a helper of this lane. The number after an address is its HTTP status on 2026-12-24; quotes are verbatim in the language of the page. Canada, Europe and Australia have their own records (cacs, epn, ga-gnss). The author did not open these pages a second time.

## Other large national GNSS networks

| Country and network | Operator | What is public | Address opened | Login or fee | Licence, short quote with its address |
|---|---|---|---|---|---|
| Japan, GEONET (over 1,300 stations) | Geospatial Information Authority of Japan (GSI) | RINEX at 30 s; daily coordinates. The English page says RINEX from 1 April 2010 and daily coordinates from 1996 are online | `https://terras.gsi.go.jp/` 200; `https://terras.gsi.go.jp/data_service.php` 200; `https://terras.gsi.go.jp/data_service_help.html` 200; `https://www.gsi.go.jp/ENGLISH/geonet_english.html` 200 | Login needed: "本サービスを利用するためには 国土地理院共通ログイン管理システム の利用登録が必要です" (help page). Foreign users are told to send an application form with their IP address. No fee: "you can download the GNSS CORSs data free of charge" (English page) | Public Data License 1.0 unless noted otherwise: "公共データ利用規約（第1.0 版） （PDL1.0）が適用されています", `https://www.gsi.go.jp/kikakuchousei/kikakuchousei40182.html` 200. The GEONET start page points to these terms |
| New Zealand, PositioNZ | Toitū Te Whenua Land Information New Zealand (LINZ) | RINEX 3.05 at 30 s, 1-hour and 24-hour files. Station positions: not found (see "Not settled") | `https://www.linz.govt.nz/products-services/geodetic/positionz` 200; `https://www.linz.govt.nz/products-services/geodetic/positionz/data-archive-positionz-rinex` 200 | None for the archive: "There is no subscription, no per-download fee and no login paywall." The real-time service needs a free registration | CC BY 4.0: "The data is free to download and free to reuse under CC-BY 4.0." (archive page). Terms: `https://www.linz.govt.nz/products-services/geodetic/positionz/about-positionz/positionz-costs-and-licensing` 200. GeoNet stations carry their own CC BY licence |
| Brazil, RBMC | Instituto Brasileiro de Geografia e Estatística (IBGE) | The file server lists folders `dados/`, `dados_RINEX3/`, `dados_RINEX3_1s/` and `relatorio/`; contents not opened. Positions: not found | `https://geoftp.ibge.gov.br/informacoes_sobre_posicionamento_geodesico/rbmc/` 200. Refused: `https://www.ibge.gov.br/en/geosciences/geodetic-positioning/geodetic-networks/20079-brazilian-network-for-continuous-monitoring-gnss-systems.html` 403; `https://servicodados.ibge.gov.br/api/docs/rbmc?versao=1` 403 | The folder list opened without login; no fee statement read | Licence not found. Only: "Todos os arquivos aqui disponíveis são públicos." on the folder page. That is not a licence |
| Mexico, RGNA | Instituto Nacional de Estadística y Geografía (INEGI) | RINEX 2.11 and 3.04 by station and time; a link to a file with the GPS calendar and ITRF2008 coordinates (not opened) | `https://inegi.org.mx/app/geo2/rgna/` 200; `https://www.inegi.org.mx/temas/geodesia_activa/` 200 (script page, almost no text) | The web form shows no login. For SFTP the page prints a shared user name and password; not used. No fee statement read | INEGI free-use terms: "Puede explotar comercialmente la información, utilizándola como insumo para generar otros productos o servicios." Credit to INEGI required. `https://www.inegi.org.mx/inegi/terminos.html` 200. General INEGI terms; the RGNA page itself names no licence |
| United Kingdom, OS Net (Great Britain, about 120 stations) | Ordnance Survey | RINEX 3, hourly files at 30 s; a text file with all station coordinates | `https://www.ordnancesurvey.co.uk/geodesy-positioning/os-net` 200; `https://www.ordnancesurvey.co.uk/products/os-net-rinex` 200; `https://www.ordnancesurvey.co.uk/geodesy-positioning/os-net/faq` 200; `https://www.ordnancesurvey.co.uk/documents/resources/osnet-coordinates-file.txt` 200 (HEAD) | Free registration for RINEX: "To access OS Net RINEX data, register for the free 'OS OpenData Plan' via the OS Data Hub." The coordinates file answered without login | Licence text not found. Only: "Free to use for everyone", `https://www.ordnancesurvey.co.uk/products/os-net-rinex` 200 |
| France, RGP | Institut national de l'information géographique et forestière (IGN) | Station coordinates on the page and as TXT, KML and CSV; RINEX by HTTPS and FTP | `https://rgp.ign.fr/` 200; `https://rgp.ign.fr/STATIONS/coordonnees.php` 200; `https://rgp.ign.fr/DONNEES/serveurs.php` 200; `https://rgpdata.ign.fr/` 200 (top folder only) | No login or fee mentioned on the pages read. Today's notice: "site en mode restreint ; services de calcul en ligne et interface de diffusion des données actuellement indisponibles" | Licence Ouverte: "sont diffusés sous Licence Ouverte", `https://rgp.ign.fr/DONNEES/serveurs.php` 200. The page does not give the version |
| Germany, GREF (federal, 25 stations) | Bundesamt für Kartographie und Geodäsie (BKG) | A station map. The BKG GNSS data centre describes RINEX observation and navigation files; that GREF is among them was not confirmed on a page read. Positions: not found | `https://gref.bkg.bund.de/` 200; `https://igs.bkg.bund.de/` 200; `https://igs.bkg.bund.de/holdings` 200 | Not found | Not found. Tried `https://gref.bkg.bund.de/downloads` 200, `https://gref.bkg.bund.de/impressum` 200, `https://www.bkg.bund.de/DE/Service/AGB/agb.html` 404 |
| Germany, SAPOS (states, over 270 stations) | Survey offices of the 16 states, with a central office | RINEX 3.03 as the post-processing service GPPS, for registered users. Positions: not found | `https://sapos.de/` 200; `https://lvermgeo.rlp.de/ueber-uns/unsere-aufgaben/vermessungstechnischer-raumbezug/saposr` 200; `https://zentrale-stelle-sapos.de/wp-content/uploads/2026/04/20260326_Annex-on-Geospatial-Data_Fees.pdf` 200 | Registration and, for the nationwide service, a fee: "the fee for GPPS data is EUR 10 per month for each reference station used" (fee annex, 26 March 2026). State rules can differ | No open licence found for SAPOS as a whole. States set their own terms; North Rhine-Westphalia could not be reached |
| Spain, ERGNSS (more than 120 stations) | Instituto Geográfico Nacional (IGN) | RINEX daily at 30 s, hourly at 30 s and 1 s; a PDF with the ETRS89 coordinates of all stations (named on the page, not opened) | `https://www.ign.es/web/ign/portal/gds-gnss-estaciones-permanentes` 200; `https://www.ign.es/web/ign/portal/gds-gnss-datos-rinex` 200; `https://datos-geodesia.ign.es/ERGNSS/` 200 | The folder list opened without login; no fee mentioned | CC BY 4.0: "conlleva la aceptación por el usuario de una licencia CC-BY 4.0", `https://www.ign.es/resources/licencia/Condiciones_licenciaUso_IGN.pdf` 200. General IGN licence; it does not name ERGNSS |

## National elevation models outside the US

| Country, agency | Model and grid step | Address opened | Login or fee | Licence, short quote with its address |
|---|---|---|---|---|
| Canada, Natural Resources Canada | HRDEM: 1 m or 2 m in the south, from airborne lidar (terrain and surface models); the north is made from satellite images | `https://open.canada.ca/data/en/dataset/957782bf-847c-4644-a757-e383c0057995` 200 | The record lists direct download folders; no login or fee mentioned | Open Government Licence - Canada: "a worldwide, royalty-free, perpetual, non-exclusive licence to use the Information, including for commercial purposes", `https://open.canada.ca/en/open-government-licence-canada` 200 |
| Canada, Natural Resources Canada | CDEM: grid step not found; the record says it varies with latitude and extent. "This collection is a legacy product that is no longer supported." | `https://open.canada.ca/data/en/dataset/7f245e4d-76c2-4caa-951a-45d1d2051333` 200 | No login or fee mentioned | Same licence and address as HRDEM |
| United Kingdom, Ordnance Survey | OS Terrain 50: 50 m, plus 10 m contours | `https://www.ordnancesurvey.co.uk/products/os-terrain-50` 200; `https://docs.os.uk/os-downloads/products/land-and-terrain-portfolio/os-terrain-50` 200; `https://api.os.uk/downloads/v1/products/Terrain50` 200 | Free; the product record opened without a key. Download not tried | Licence text not found. Only: "Access to this OS OpenData product is free through the OS Data Hub", second address |
| United Kingdom, Environment Agency (England only) | National LIDAR Programme: 1 m | `https://www.data.gov.uk/dataset/f0db0249-f17b-4036-9e65-309148c97ce4/national-lidar-programme` 200 | "There are no public access constraints to this data." No fee mentioned | The record names the Open Government Licence: "exploit the Information commercially and non-commercially", `https://www.nationalarchives.gov.uk/doc/open-government-licence/version/3/` 200 |
| Australia, Geoscience Australia with the states (ELVIS) | A portal, not one model; steps vary. Catchment models at "5-metre resolution or finer" | `https://elevation.fsdf.org.au/` 200 (script page, no readable text); `https://www.ga.gov.au/scientific-topics/national-location-information/elvis-elevation-information-system` 200 | Free for most data. Whether an order asks for an e-mail address or login: not found | "Most of the data available in ELVIS is licensed under Creative Commons Attribution", second address. Check each dataset |
| New Zealand, LINZ | National lidar terrain and surface models: 1 m | `https://www.linz.govt.nz/products-services/data/types-linz-data/elevation-data/access-elevation-data` 200; `https://registry.opendata.aws/nz-elevation/` 200 | "free to download or stream as Open Data" (first address). Login on the LINZ Data Service: not checked, its page is a script page | CC BY 4.0, licensor differs by survey: "Licensors are contained in the STAC Collection file accompanying each elevation data survey.", `https://registry.opendata.aws/nz-elevation/` 200 |
| France, IGN | RGE ALTI: 1 m and 5 m. Updates stopped in 2024: "La mise à jour a été arrêtée en 2024" | `https://www.data.gouv.fr/datasets/rge-alti-r` 200 | No login or fee mentioned | "Licence Ouverte / Open Licence version 2.0" on the same page. Licence text: "l’exploiter à titre commercial", `https://github.com/etalab/licence-ouverte/blob/master/LO.md` 200 |
| France, IGN | LiDAR HD: point clouds with at least 10 points per square metre on average, and terrain, surface and height models; whole of France except Guiana. Terrain model grid step: 50 cm ("disponible au pas de 50 centimètres", catalogue record of the terrain model) | `https://www.ign.fr/institut/programme-lidar-hd-vers-une-nouvelle-cartographie-3d-du-territoire` 200 | "Toutes ces données sont téléchargeables en open data" | "Licence Ouverte / Open License (compatible ODC-BY, CC-BY 2.0)", catalogue records `https://data.geopf.fr/csw?SERVICE=CSW&VERSION=2.0.2&REQUEST=GetRecordById&ID=IGNF_NUAGES-DE-POINTS-LIDAR-HD&ELEMENTSETNAME=full&OUTPUTSCHEMA=http://www.isotc211.org/2005/gmd` 200 and the same address with `ID=IGNF_MNT-LIDAR-HD` 200 |
| Germany, BKG | DGM200: 200 m | `https://gdz.bkg.bund.de/index.php/default/digitales-gelandemodell-gitterweite-200-m-dgm200.html` 200 | "Preis: kostenfrei"; direct download link on the page | Datenlizenz Deutschland Namensnennung 2.0: "für die kommerzielle und nicht kommerzielle Nutzung", `https://www.govdata.de/dl-de/by-2-0` 200 |
| Germany, the states (one example: Brandenburg, LGB) | DGM1, DGM2, DGM5: 1 m, 2 m, 5 m | `https://geobasis-bb.de/lgb/de/geodaten/3d-produkte/gelaendemodell/` 200; `https://data.geobasis-bb.de/geobasis/daten/dgm/` 200 | Free: "Alle digitalen Geobasisdaten des Landes Brandenburg sind Open Data – und damit für Sie kostenfrei nutzbar.", `https://geobasis-bb.de/lgb/de/geodaten/kosten-lizenzen/` 200 | "Diese Daten stehen unter der Datenlizenz Deutschland Namensnennung 2.0", second address. Each state has its own terms: Bavaria uses CC BY 4.0 for some sets and CC BY-ND 4.0 for others, `https://www.geodaten.bayern.de/odd/m/3/html/nutzungsbedingungen.html` 200. The other 14 were not checked |
| Netherlands, AHN | Terrain and surface models: 0.5 m and 5 m | `https://www.ahn.nl/dataroom` 200; `https://www.pdok.nl/introductie/-/article/actueel-hoogtebestand-nederland-ahn` 200 | None: "door iedereen gratis en zonder beperkingen te gebruiken" (second address) | CC0 1.0: the feed's rights line is "https://creativecommons.org/publicdomain/zero/1.0/deed.nl", `https://service.pdok.nl/rws/ahn/atom/index.xml` 200 |
| Switzerland, swisstopo | swissALTI3D: 0.5 m or 2 m | `https://www.swisstopo.admin.ch/en/height-model-swissalti3d` 200 | No login mentioned; the page links to the terms for free geodata | "may be used, distributed and made accessible. Furthermore, they may be enriched and processed and also used commercially." Source reference mandatory. `https://www.swisstopo.admin.ch/en/terms-of-use-free-geodata-and-geoservices` 200 |
| Japan, GSI | Digital elevation model of the Fundamental Geospatial Data: 1 m, 5 m and 10 m mesh | `https://service.gsi.go.jp/kiban/` 200; `https://service.gsi.go.jp/kiban/app/help/` 200 | Login needed, no fee: "利用者登録 の上、基盤地図情報を無償でダウンロードできます" (first address) | Use may need an application under the Survey Act: "測量法に基づき、測量成果の複製又は使用の申請が必要となる場合があります", `https://service.gsi.go.jp/kiban/` 200 |
| Global, Copernicus (European Union, ESA) | Copernicus DEM GLO-30: 30 m. A surface model: it includes buildings and vegetation | `https://dataspace.copernicus.eu/explore-data/data-collections/copernicus-contributing-missions/collections-description/COP-DEM` 200; `https://registry.opendata.aws/copernicus-dem/` 200 | Free. The Copernicus site needs registration: "All registered users". The second address lists a public copy, "GLO-30 Public", with some countries' tiles missing | "The GLO-30 and GLO-90 datasets are available worldwide with a free license.", first address. A fixed source notice is required when distributing. The full licence PDF was not read |

### Not settled in these two tables

- **Brazil, RBMC:** licence and station positions. The IBGE page and the API page both answered 403 and were not tried again. The separate file server has no `robots.txt` (404), so its folder list was opened once.
- **Germany, GREF:** licence, login, station positions and the data path. The data centre's `robots.txt` (`https://igs.bkg.bund.de/robots.txt` 200) forbids `/root_ftp/`, so the folders were not listed.
- **Germany, SAPOS:** open-data terms by state. `https://www.bezreg-koeln.nrw.de/geobasis-nrw/produkte-und-dienste/raumbezug/satellitenpositionierungsdienst-sapos` and `https://www.opengeodata.nrw.de/produkte/geobasis/hm/dgm1_tiff/` gave no connection (time-out, no status).
- **Ordnance Survey:** the licence that applies to OS Net RINEX and OS Terrain 50. The pages say free, but name no licence in the text read. `https://www.ordnancesurvey.co.uk/licensing/opendata-licence` 404; `https://osdatahub.os.uk/legal/overview` 200 is a script page without text.
- **New Zealand, PositioNZ:** station positions. `https://www.linz.govt.nz/node/14604/` and `https://www.linz.govt.nz/products-services/geodetic/positionz/about-positionz` answered 202 with an empty body; not tried again.
- **Canada, CDEM:** grid step. `https://natural-resources.canada.ca/science-data/science-research/geomatics/elevation-data` answered 202 with an empty body.
- **Australia, ELVIS:** what an order asks for, and the licence of each dataset. `https://www.icsm.gov.au/elvis` led to `https://www.anzlic.gov.au/ICSM`, 403.
- **Mexico and Spain:** the licences quoted are the agencies' general terms; no page read ties them by name to the station data.
- **France, RGP:** `https://rgpdata.ign.fr/robots.txt` 200 shuts out several named AI crawlers, Anthropic's among them. The top folder was opened once, in the same run as `robots.txt` and before its text was read; nothing below it was opened. Ask IGN before any automated use.

## State real-time networks

| State | Network | Public? | Without an account | Page |
|---|---|---|---|---|
| Iowa | IaRTN | free, registration, renewed every two years | static data through the CORS bucket if the station is in it | `https://iowadot.gov/consultants-contractors/design/iowa-real-time-network` |
| Minnesota | MnCORS | no fee, registration | same | `https://www.dot.state.mn.us/surveying/cors/mncors_faq.html` |
| New York | NYSNet | no fee, registration | same | `https://cors.dot.ny.gov/FAQ.htm` |
| Oregon | ORGN | account, "at no direct charge" in a test period; may change | same | `https://www.oregon.gov/odot/ORGN/Pages/Account-Requests.aspx` |
| Montana | MTSRN | subscription; fee not read | same | `https://www.msl.mt.gov/mtsrn/` |
| Massachusetts | MaCORS | registration (search extract; the page refused us, 403) | same | not opened |
| Washington | WSRN | cooperative: contribute a station or pay (search extract) | same | not opened |

The other states were not looked up. No complete national list was found. No account was opened.

## Servers whose robots.txt restricts programs

The robots.txt of 68 of the 72 web servers in the catalogue was asked for on 2026-12-24 (not: CDDIS, NGA, VDatum, the National Map API). These bar addresses named in this report:

| Server | Barred | What to do |
|---|---|---|
| igs.bkg.bund.de | `/root_ftp/`, that is all data | ask BKG; until then NOAA bucket and WHU |
| cacsa.nrcan.gc.ca | everything | ask NRCan |
| epncb.oma.be | the product folder of record epn | ask the EPN Central Bureau |
| api.weather.gov | everything, though it is a public API | ask, or use aviationweather.gov |
| www.ngs.noaa.gov | the datasheet script `ds_mark.prl` | use the API or the state archive |
| geographiclib.sourceforge.io | the page named in record egm | read by a person |

Some servers also bar crawlers of AI companies by name, Anthropic's among them: files.igs.org and igs.org (`anthropic-ai`), celestrak.org (`ClaudeBot`), rgpdata.ign.fr. This does not touch the surveyor's program, but it does touch research by this team. FTP servers have no such file. A robots.txt is a wish of the operator about automatic visits, not a licence; what it means for a fetch that a user starts is a question for the operator.

# For the owner or counsel

1. **IGS products** (orbits, clocks, antenna file, SINEX, ionosphere). Only a duty to cite was found. Question to the IGS Central Bureau: may a commercial program download them for its user, and may it contain them? This touches the core of the baseline processor. The IGS "Terms of Use" page itself was not found (two guessed addresses answered 404).
2. **EPSG**: "Distribution for profit is forbidden", but inclusion in a commercial package is allowed when the price is not for the data. Needs an acknowledgment, and the terms must reach every customer.
3. **CC BY-SA 4.0** grids of Brazil and Hungary: share-alike. Leave out until decided.
4. **CC BY 4.0, Licence Ouverte, dl-de/by, OGL Canada**: allowed for profit, with a notice per source. The product needs a data notice page.
5. **VMF forecast products**: "for non-commercial, scientific use only". Do not use. Operational products older than 24 hours are CC BY 4.0.
6. **CACS (Canada), BKG and EPN (Europe), api.weather.gov**: robots.txt forbids automatic visits to the data. Ask the operators before the tool fetches there.
7. **EPN stations**: CC BY by default, but one operator may choose a licence that excludes commercial use.
8. **NOAA**: no hint of endorsement; changed data must not be called original.
9. **HTDP**: the US government reserves copyright outside the United States. Matters for sales abroad.
10. **gufm1, Onsala loading, ITRF files, JPL DE, Paris Observatory files**: no licence found. Do not ship without an answer.
11. **NAIP on AWS**: the reader pays, with an account.
12. **PROJ's CDN as a live server for a sold product**: it is a public data programme; the project invites others to use it. For many customers an own copy is fairer. That costs money: owner's decision.

# Not confirmed

- The IGS terms of use beyond the citation sentence; the licence of ITRF files (their site was partly offline).
- The exact week in which BKG's final products stop (2431 complete, 2434 without; 2432 and 2433 not opened), and why.
- Whether CDDIS files equal those of the mirrors: CDDIS did not answer.
- Address of the DEFLEC18 and DEFLEC12B grid files; address and layout of the IFDM2022, NADCON 6 and VERTCON 4 files.
- Whether the September 2026 issue of the EUREF note changes [math 01](../math/01-geodesy.md) D.5.
- Whether the Geoscience Australia licence covers its bucket.
- Layout and terms of the gufm1 file; BeiDou status pages.
- Statements from general knowledge, not checked: the number of CORS stations, NAIP cycles, EarthScope's account, mission history of EGM2020, the antenna reference of real-time streams, METAR pressure and EDM factor (the factor stands in math 02).
- Most files were seen as header or listing only. "200" proves that the file is there, not that its content is right.

# How this was checked

About 300 requests by the author, those of the helper not counted, one listing per level, pauses between requests to one server in sequence; client name `research-fetch/1.0` or curl's own. No login, key, account or e-mail address. FTP was used as anonymous with an empty password.
Data kept under `research-samples/` (ignored by git), data files all under 1 MB each; about 24 MB in all, mostly web pages.

| File fetched for its content | Bytes | Address |
|---|---|---|
| IGS mail 2026 | 350 367 | `https://lists.igs.org/pipermail/igsmail/2026.txt` |
| EPN policy | 338 087 | `https://epncb.oma.be/_documentation/EPNDataAccessandUsePolicy_2026.pdf` |
| PROJ licence list | 39 349 | `https://raw.githubusercontent.com/OSGeo/PROJ-data/master/copyright_and_licenses.csv` |
| Bulletin A | 34 669 | `https://maia.usno.navy.mil/ser7/ser7.dat` |
| PROJ README | 5 326 | `https://cdn.proj.org/README.DATA` |
| ITRF README | 4 084 | `https://itrf.ign.fr/pub/README` |
| Euler poles 2022 | 181 | `https://beta.ngs.noaa.gov/NATRF2022/epp2022-beta-values.csv` |

**Fresh reader.** A reader with this text only took five records drawn at random (igs-orbits, ngs-napgd2022, brdc, egm, constellation), and cors-rinex for station ab02, for 2026-12-01. First pass: login was clear for all six; the address was clear for four, a guess for ngs-napgd2022 and missing for constellation (past almanac); the right to ship was unclear for constellation, brdc and ngs-napgd2022. Several statements in the tables contradicted the entries. These places were corrected; the corrected text was not given to a second reader. Afterwards the orbit, the GPS broadcast file and the ab02 file of that day answered 200 at the addresses the reader had built.

**Refusals and breaches, for the record.** Refused (403): VDatum's download page, the National Map search API, the ICSM site, MaCORS. These addresses are closed for our lanes. The VDatum page was requested a second time, by a script that had both requests in one chain; the rule allows one. The CACS server was visited (two listings, two headers, one FTP listing) before its robots.txt was read, which forbids it. The same mistake was made at a larger scale: robots.txt of all servers was read only at the end, after the listings and headers. So folders at BKG, one file at EPN, the weather API and pages at files.igs.org, igs.org and CelesTrak were requested although their robots.txt bars all programs or AI crawlers by name. The helper opened the top folder of rgpdata.ign.fr in the same way, asked again for the ICSM site that had already refused this lane, and opened IBGE's separate file server after two other IBGE addresses had refused. No request was made to a barred address after it was known. Six web pages of the IGS and of Ordnance Survey were a little over 1 MB each (up to 1.15 MB); they are pages, not data files.
