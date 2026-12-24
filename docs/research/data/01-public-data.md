# Data 01: public data the tool can use

Where the data lie that the libraries compute with, how to fetch them, how fresh they are, what they may be used for, and how to tell a right file.
How the files are laid out stands in [formats](../formats/00-index.md), what is computed from them in [math 01](../math/01-geodesy.md) and [math 05](../math/05-gnss.md).
The same records are in [catalogue.json](catalogue.json), with the same keys, for the data layer.

**Reading rules**

- Every entry has at least one address that was opened on 2026-12-24, by a header request, a listing or a small download; others follow the rule of the entry or are marked as not opened. What was opened stands in each entry under "Example" and "Opened, and not opened".
- `<...>` in an address is a part to fill in. GPS week = whole weeks since 1980-01-06; DDD = day of the year, three digits.
- Every entry begins with three answers: the file for one day, the login, the right to ship. The day is 2026-12-01: day of the year 335, GPS week 2447, a Tuesday. "No day" means that one file serves all days. These addresses are built by the rule of the entry; "Example" names the one that was opened.
- *May a product ship it* asks: may a product sold for profit contain the file? It is our reading of the quoted terms, not legal advice. It has one of these answers:

| Answer | Meaning |
|---|---|
| Yes | the issuer, or the mirror's licence list, says public domain; a credit line may be requested, but is not required |
| Yes, with conditions | a licence or a sentence of the issuer allows it; the conditions follow |
| Yes, by inference | a US agency made it, so we take it as free of copyright in the United States; no sentence of the issuer says so. The line "Terms" tells whether its terms were read |
| Not stated by the issuer | no sentence was found. Do not bundle; let the user's computer fetch it, and ask the issuer |
| No | not without permission |
| Not known | the terms were not read |
| Depends on the file | the entry gives one of the answers above for each kind of file |
| Does not apply | a live stream, there is no file |

- "Read before its robots.txt was seen" marks statements from servers that bar programs or AI agents. The statements stay; nothing more was fetched there afterwards. "Bar" always means a bar in robots.txt.

**Parts of a file name**

| Part | Meaning |
|---|---|
| `<YYYY>` | year, four digits: 2026 |
| `<YY>` | year, last two digits: 26 |
| `<DDD>` | day of the year, three digits: 335 |
| `<YYYYDDD>` | year and day of the year: 2026335 = 2026-12-01 |
| `<YYYYMMDD>` | year, month, day: 20261201 |
| `<YYYYDDDHHMM>` | year, day of the year, hour, minute of the first epoch: 20263350000 |
| `<WWWW>` | GPS week, whole weeks since 1980-01-06: 2447 |
| `<ssss>` | station, four characters, lower case at NOAA: ab02 |
| `<ssssmrccc>` | station, nine characters, capitals in names of data files, lower case in site logs: four of the station, one digit for the monument, one for the receiver, three letters for the country: ALBH00CAN. It cannot be guessed from the four characters; take it from the folder list of the day |
| `R` or `S` | source of a file: R = from the receiver, S = from a real-time stream. The folder list of the day shows which one exists; prefer R |
| `<AAA>` | analysis centre: COD = CODE Bern, GFZ, ESA, JPL, GRG = CNES/GRGS, EMR = NRCan, WUM = Wuhan, CAS = Chinese Academy of Sciences, UPC = Barcelona, IGS = combined |
| `OPS` or `MGX` | OPS = operational, MGX = multi-GNSS series |
| `FIN` or `RAP` or `ULT` | final, rapid, ultra-rapid |
| `01D` or `02D` or `07D` or `01H` or `02H` or `15M` or `05M` or `30S` | length of the file, then step of its values: day, hour, minute, second |

`<A|B>` in an address means: write A or B, without the brackets.

**The six findings that matter most**

1. **The NOAA bucket `noaa-cors-pds` holds all but the antenna file for a US baseline** (that one is open at CODE): station data, coordinates, logs, broadcast files and IGS orbits, over HTTPS, without a login, with clear terms for NOAA's own data.
2. **No mirror can be trusted alone.** BKG had no IGS final orbits from about week 2432 on; Wuhan and ESA had them. The old NGS address `corsdata/`, the ITRF FTP server and BKG's FTP were all shut in 2026.
3. **The IGS states a duty to cite but no licence.** Nothing was found that allows or forbids selling a product that contains IGS files. Fetch them at the user's computer, and ask.
4. **PROJ's CDN gives nearly every national grid without a login and with a licence per file.** This includes the Canadian grids, which their maker puts behind an account.
5. **The antenna file changes several times a year, the frame about once a year** (IGc20 now, IGd20 proposed). The orbit file names both: read them there.
6. **Several open servers forbid automatic visits in their robots.txt**, among them BKG, the EPN and Canada's CACS. Ask before the tool fetches there; see "What the program may fetch by itself".

## Worked example: one station, one day

Station 1LSU, 27 October 2026. Day of year 300; GPS week 2442 (Tuesday, day 2).

| Need | Address |
|---|---|
| Observations | `https://noaa-cors-pds.s3.amazonaws.com/rinex/2026/300/1lsu/1lsu3000.26d.gz` |
| Position and velocity | `https://noaa-cors-pds.s3.amazonaws.com/coord/coord_20/1lsu_20.coord.txt` |
| Final orbit | `https://noaa-cors-pds.s3.amazonaws.com/rinex/2026/300/IGS0OPSFIN_20263000000_01D_15M_ORB.SP3.gz` |
| Broadcast, GPS | `https://noaa-cors-pds.s3.amazonaws.com/rinex/2026/300/brdc3000.26n.gz` |
| Antennas | `https://zhw-b.s3.cloud.switch.ch/aiub/BSWUSER54/REF/I20_2437.ATX` (the newest release before that week; the comment `PCV:` in the orbit file decides) |


## Contents at a glance

| Record | Data | Login needed | May a product ship it |
|---|---|---|---|
| epsg | EPSG Geodetic Parameter Dataset | No for single definitions; yes (free registration) for the whole dataset | Yes, with conditions |
| proj-data | PROJ-data grids and the PROJ CDN | No | Yes, with conditions |
| ngs-geoid18 | NGS GEOID18 | No | Yes |
| ngs-geoid-old | NGS GEOID12B and earlier hybrid geoids | No | Yes |
| ngs-napgd2022 | NAPGD2022: GEOID2022, DEFLEC2022, GRAV2022, DEM2022 (beta) | No | Yes, by inference |
| ngs-deflec | NGS deflections of the vertical (DEFLEC18, DEFLEC12B) | Not known for the grid files; no for the page | Yes, by inference |
| ngs-nadcon5 | NADCON 5.0 | No | Yes |
| ngs-vertcon3 | VERTCON 3.0 | No | Yes, by inference |
| ngs-nsrs2022 | 2022 frames: Euler pole parameters, IFDM2022, NADCON 6, VERTCON 4 | No | Yes, by inference |
| ngs-htdp | HTDP velocity and earthquake model | No | Yes, with conditions |
| ngs-spcs | State plane definitions of 1983 and 2022 | No | Yes, by inference |
| nrcan-grids | NRCan: CGG2013a, HT2, NTv2, velocity grids | No at the mirror given here; yes at the original (NRCan account) | Yes, with conditions |
| itrf | ITRF2020 and earlier: solutions, parameters, post-seismic models | No | Not stated by the issuer |
| igs-frame | IGS20, IGb20, IGc20, IGd20 | No | Not stated by the issuer |
| egm | EGM2008 and EGM96 | No | Yes |
| isg | ISG geoid repository | No for public models; not known for private ones | Not stated by the issuer |
| etrs89 | ETRS89 / EUREF parameters | No | Not known |
| ausgeoid | GDA2020, AUSGeoid2020 | No | Yes, with conditions |
| igld-tides | Tidal datums, IGLD 85 and water levels | No | Yes, by inference |
| vdatum | VDatum | No for the service; not known for the grid files | Yes, by inference |
| ngs-datasheets | NGS datasheets and mark services | No | Yes, by inference |
| cors-coord | NOAA CORS Network: coordinates and velocities | No | Yes, with conditions |
| cors-rinex | NOAA CORS Network: observation data | No | Yes, with conditions |
| cors-logs | NOAA CORS Network: station logs and equipment list | No | Yes, with conditions |
| opus-share | OPUS shared solutions, GPS on bench marks, MYCS | No to read shared solutions | Yes, by inference |
| ngs-cbl | NGS calibration base lines | No | Yes, by inference |
| igs-stations | IGS stations: list, site logs, SINEX | No at the servers given here; yes at the original for SINEX (CDDIS, NASA Earthdata) | Not stated by the issuer |
| cacs | Canada: CACS stations and CSRS-PPP | No for station files; yes for CSRS-PPP (free account) | Yes, with conditions |
| epn | Europe: EUREF Permanent Network (EPN) | No for the files named here. The policy: "Access is provided without user registration whenever possible." | Yes, with conditions |
| ga-gnss | Australia: GNSS archive of Geoscience Australia | No | Yes, with conditions |
| state-rtn | Real-time networks of the US states | Yes, in every network looked at | Does not apply |
| plss | PLSS corners and county control | No. That is for the national service; state and county servers were not looked at, except one page of Utah | Depends on the file |
| igs-orbits | IGS combined orbits and clocks (GPS) | No at the mirrors given here; yes at the original (CDDIS, NASA Earthdata) | Not stated by the issuer |
| ac-orbits | Orbits and clocks of single analysis centres, multi-GNSS | No | Not stated by the issuer |
| realtime | Real-time orbit and clock streams (IGS RTS, HAS) | Yes, a free registration | Does not apply |
| brdc | Broadcast ephemerides, merged daily | No | Depends on the file |
| antex | Antenna calibrations | No | Depends on the file |
| sat-meta | IGS satellite metadata | No | Not stated by the issuer |
| biases | Code and phase biases (DCB, OSB) | No at the servers given here; yes at CDDIS | Not stated by the issuer |
| ionex | Ionosphere maps | No at the servers given here; yes at CDDIS | Not stated by the issuer |
| vmf | Troposphere: VMF3, VMF1, GPT3 | No for operational products; yes for current forecasts | Depends on the file |
| otl | Ocean tide loading | No; the form sends its result to an e-mail address | Not stated by the issuer |
| eop | Earth orientation: Bulletins A and B, finals, C04 | No | Depends on the file |
| leap | Leap seconds (IERS Bulletin C) | No | Not stated by the issuer |
| jpl-de | Planetary ephemerides (JPL DE440) | No | Not stated by the issuer |
| spaceweather | Solar flux and geomagnetic activity | No | Yes, by inference |
| constellation | Constellation status, NANU, almanacs | No | Depends on the file |
| wmm | World Magnetic Model 2025 | No | Yes |
| igrf | IGRF-14 | No | Not stated by the issuer |
| gufm1 | Historic field model gufm1 | Not known: the page shows no login, but the file was not fetched | No |
| 3dep | USGS 3DEP elevation and lidar | No | Yes |
| naip | NAIP imagery | Yes for the AWS buckets (an account that is billed); not known for images at Planetary Computer | Yes, with conditions |
| land-records | BLM land records, parcels, flood zones | No. That is for BLM and FEMA; county servers were not looked at | Depends on the file |
| weather | Weather for reductions | No | Yes, by inference |

# A. Datums, frames and grids

## EPSG Geodetic Parameter Dataset

Record `epsg`, checked 2026-12-24.

- **File for 2026-12-01:** No day. NAD83(2011): `https://apps.epsg.org/api/v1/CoordRefSystem/6318/export/?format=wkt`
- **Login needed:** No for single definitions; yes (free registration) for the whole dataset.
- **May a product ship it:** **Yes, with conditions.** Acknowledge IOGP, pass its terms on to every customer, do not sell the data as such, do not call changed data EPSG.
- **What:** Registry of coordinate systems, datums, ellipsoids and transformations.
- **Needed for:** math 01 D.5, C.8; formats 05 'EPSG codes and the registry', WKT 2
- **Issuer:** IOGP Geomatics Committee
- **Original or mirror:** original
- **Address:** `https://apps.epsg.org/api/v1/CoordRefSystem/<code>/export/?format=wkt`
- **File names:** <code> is the EPSG number, for example 6318 = NAD83(2011) geographic 2D.
- **Example:** `https://apps.epsg.org/api/v1/CoordRefSystem/6318/export/?format=wkt` : 200, 391 bytes, WKT of NAD83(2011) (a header request gets 405: use GET)
- **How to get it:** HTTPS API, GET
- **Mirrors:** PROJ's proj.db (MIT code, EPSG content) carries the dataset without a login; `https://cdn.proj.org/` carries the grids
- **Format:** WKT 2, GML, SQL scripts; formats 05
- **Size:** one CRS: a few KB; whole set not measured (login)
- **Renewal and delay:** Several releases a year; the site showed v13.112 on the check date.
- **Old files:** Old releases: archive behind the site's login; not checked.
- **Terms:** "The EPSG Facilities are published by IOGP at no charge. Distribution for profit is forbidden." and "The data may be included in any commercial package provided that any commerciality is based on value added by the provider and not on a value ascribed to the EPSG Dataset which is made available at no charge." Ownership by IOGP must be acknowledged and the terms passed on to every recipient.
- **Terms at:** `https://epsg.org/terms-of-use.html`
- **Use for profit:** yes, with the conditions given above
- **Right file?:** Store the dataset version (v13.112) with every definition. No checksum seen.
- **Changes:** Codes are deprecated, not deleted; a code keeps its meaning.
- **Frame, epoch, units:** Each record names its unit and rotation convention.
- **Traps:** Parameter sign convention (position vector or coordinate frame) is part of the method code. Modified data may not be attributed to EPSG.
- **Opened, and not opened:** Terms page read in full; dataset download not tried (needs registration).

## PROJ-data grids and the PROJ CDN

Record `proj-data`, checked 2026-12-24.

- **File for 2026-12-01:** No day. GEOID18: `https://cdn.proj.org/us_noaa_g2018u0.tif`
- **Login needed:** No.
- **May a product ship it:** **Yes, with conditions.** A notice that lists each grid's owner and licence; both stand per file in `https://raw.githubusercontent.com/OSGeo/PROJ-data/master/copyright_and_licenses.csv` . Leave out the CC BY-SA grids (Brazil, Hungary) until counsel has looked.
- **What:** 394 transformation and geoid grids of about 40 agencies, converted to one format. The easiest login-free source for most grids in this group.
- **Needed for:** math 01 D.7, E.5; formats 05 GTG
- **Issuer:** OSGeo PROJ project
- **Original or mirror:** mirror (converted copies); the agencies are the originals
- **Address:** `https://cdn.proj.org/<cc>_<agency>_<name>.tif`
- **File names:** cc = country, agency = short name, name = original file name, for example us_noaa_g2018u0.tif. The list with areas is files.geojson.
- **Example:** `https://cdn.proj.org/us_noaa_g2018u0.tif` : 200, 16 742 155 bytes, 2020-01-28
- **How to get it:** plain HTTPS with byte ranges; also the bucket `s3://cdn.proj.org`
- **Mirrors:** `https://github.com/OSGeo/PROJ-data/`
- **Format:** Geodetic TIFF (GTG), internally compressed; formats 05
- **Size:** 394 files, roughly 0.9 GB together (sum of the sizes on the index page; small files estimated); all US NOAA grids about 280 MB
- **Renewal and delay:** Several releases a year; index of 2026-12-09.
- **Old files:** Files stay under the same name; replaced grids get a new name or a new date.
- **Terms:** Per file, in copyright_and_licenses.csv. "All grids in the package are released under permissive licenses." By count: CC BY 4.0 for most countries, public domain (us), Open Government Licence Canada (ca_nrc), Licence Ouverte (fr, nc), BSD 2-clause (uk), CC0 (ch, se), dl-de/by-2-0 (3 German files), and **CC BY-SA 4.0 for Brazil (4) and Hungary (2)**.
- **Terms at:** `https://raw.githubusercontent.com/OSGeo/PROJ-data/master/copyright_and_licenses.csv` ; `https://cdn.proj.org/README.DATA`
- **Use for profit:** yes, with the conditions given above
- **Right file?:** files.geojson lists every file; No checksum file seen; compare the byte size with the server and keep your own SHA-256.
- **Changes:** PROJ before 7 used .gsb/.gtx names; since PROJ 7 .tif.
- **Frame, epoch, units:** In the TIFF metadata: source and target CRS, unit, type.
- **Traps:** Values are copies, usually exact, but the interpolation rule of the maker is not always stored (math 01 E.5). NADCON grids here are both the old .las/.los set and NADCON 5: take the names with nadcon5.
- **Opened, and not opened:** Index, README, licence list and 14 agency README files read; no grid downloaded.

## NGS GEOID18

Record `ngs-geoid18`, checked 2026-12-24.

- **File for 2026-12-01:** No day. Whole CONUS: `https://geodesy.noaa.gov/PC_PROD/GEOID18/Format_pc/g2018u0.bin`
- **Login needed:** No.
- **May a product ship it:** **Yes.** Public domain by the licence list of the mirror cdn.proj.org, which holds these grids; the NGS page itself has no sentence on it. No condition; name NGS as the source.
- **What:** Hybrid geoid from NAD 83(2011) to NAVD 88 (PRVD02, VIVD09 in the islands); the official one today.
- **Needed for:** math 01 E.4, E.5; formats 05 NGS geoid grids
- **Issuer:** NOAA National Geodetic Survey (NGS)
- **Original or mirror:** original
- **Address:** `https://geodesy.noaa.gov/PC_PROD/GEOID18/<Format>/g2018<area>.<ext>`
- **File names:** ext = bin or asc.zip. Format = Format_pc (little-endian .bin), Format_unix (big-endian .bin) or Format_ascii (.asc.zip). area = u0 whole CONUS, u1 to u8 parts, p0 Puerto Rico and Virgin Islands.
- **Example:** `https://geodesy.noaa.gov/PC_PROD/GEOID18/Format_pc/g2018u0.bin` : 200, 34 297 008 bytes, 2019-11-25
- **How to get it:** plain HTTPS; single values also by `https://geodesy.noaa.gov/api/geoid/ght?lat=30.4&lon=-91.2&model=14` (answered -27.079 m, error 0.063)
- **Mirrors:** `https://cdn.proj.org/us_noaa_g2018u0.tif` (GeoTIFF, 16.7 MB)
- **Format:** .bin or ASCII, uncompressed or zip; formats 05
- **Size:** CONUS 34.3 MB; one part 4.9 MB; islands 0.43 MB
- **Renewal and delay:** Static since 2019; will be followed by GEOID2022.
- **Old files:** Older models stay online.
- **Terms:** No licence sentence was found on the NGS pages read. These are works of a US agency; NGS says of its own code: "Software code created by U.S. Government employees is not subject to copyright in the United States (17 U.S.C. §105)." PROJ-data labels the NOAA grids "Public Domain".
- **Terms at:** `https://github.com/noaa-ngs/htdp` ; `https://cdn.proj.org/us_noaa_README.txt`
- **Use for profit:** yes, public domain by the licence list of the mirror
- **Right file?:** Size must equal 44 + 4·rows·columns. Files fetched before 2019-11-26 had wrong cells: the date must be 2019-11-25 or later.
- **Changes:** Replaced files in November 2019 (see the download page `https://geodesy.noaa.gov/GEOID/GEOID18/downloads.shtml`).
- **Frame, epoch, units:** NAD 83(2011) epoch 2010.0; metres; longitude 0 to 360 east.
- **Traps:** CONUS and the two islands only: no GEOID18 for Alaska, Hawaii, Guam or Samoa; use GEOID12B there.
- **Opened, and not opened:** Headers and download page read; the island file was tested by unit F2c; CONUS file not downloaded.

## NGS GEOID12B and earlier hybrid geoids

Record `ngs-geoid-old`, checked 2026-12-24.

- **File for 2026-12-01:** No day. CONUS: `https://geodesy.noaa.gov/PC_PROD/GEOID12B/Format_pc/g2012bu0.bin` . Alaska: `https://cdn.proj.org/us_noaa_g2012ba0.tif` (GeoTIFF, on the mirror's index); the .bin of Alaska follows the rule, but was not opened, so take the GeoTIFF
- **Login needed:** No.
- **May a product ship it:** **Yes.** Public domain by the licence list of the mirror cdn.proj.org, which holds these grids; the NGS page itself has no sentence on it. No condition; name NGS as the source.
- **What:** GEOID12B for Alaska, Hawaii, Guam, Samoa, and all older models to repeat old work.
- **Needed for:** math 01 E.5; formats 05 datasheet (geoid model names)
- **Issuer:** NGS
- **Original or mirror:** original
- **Address:** `https://geodesy.noaa.gov/PC_PROD/GEOID12B/<Format>/g2012b<area>.bin` ; as GeoTIFF `https://cdn.proj.org/us_noaa_g2012b<area>.tif`
- **File names:** Format = Format_pc (little-endian .bin), Format_unix (big-endian .bin). area = u0 CONUS, a0 Alaska, h0 Hawaii, g0 Guam, s0 Samoa, p0 Puerto Rico (area letters as in the PROJ names). GEOID09, 06, 03, 99: own folders, reached from the geoid page.
- **Example:** `https://geodesy.noaa.gov/PC_PROD/GEOID12B/Format_pc/g2012bu0.bin` : 200, 34 297 008 bytes, 2014-11-03
- **How to get it:** plain HTTPS; service model numbers 1 to 13 (formats 05)
- **Mirrors:** `https://cdn.proj.org/` (us_noaa_g2012ba0.tif Alaska 10.8 MB, us_noaa_g2012bu0.tif, us_noaa_geoid09_conus.tif, us_noaa_g2003*, us_noaa_g1999*)
- **Format:** .bin or ASCII, layout in formats 05; GeoTIFF (GTG) at the mirror
- **Size:** CONUS 34.3 MB; Alaska 10.8 MB as GeoTIFF
- **Renewal and delay:** static
- **Old files:** online since 1999
- **Terms:** No licence sentence was found on the NGS pages read. These are works of a US agency; NGS says of its own code: "Software code created by U.S. Government employees is not subject to copyright in the United States (17 U.S.C. §105)." PROJ-data labels the NOAA grids "Public Domain".
- **Terms at:** `https://github.com/noaa-ngs/htdp` ; `https://cdn.proj.org/us_noaa_README.txt`
- **Use for profit:** yes, public domain by the licence list of the mirror
- **Right file?:** Size rule of the format.
- **Changes:** GEOID12A was replaced by GEOID12B; keep the letter.
- **Frame, epoch, units:** GEOID12B: NAD 83(2011/PA11/MA11); older ones NAD 83 of their time; metres.
- **Traps:** Each model belongs to one realisation of NAD 83 and one vertical datum. Never mix.
- **Opened, and not opened:** One header each for page and CONUS file; the folder addresses of models before 2012 were not opened.

## NAPGD2022: GEOID2022, DEFLEC2022, GRAV2022, DEM2022 (beta)

Record `ngs-napgd2022`, checked 2026-12-24.

- **File for 2026-12-01:** No day. Geoid of North America: `https://beta.ngs.noaa.gov/NAPGD2022/data/geoid2022/SGEOID2022.NA.N.beta_v0a.b`
- **Login needed:** No.
- **May a product ship it:** **Yes, by inference.** Work of a US agency; no condition known. Mark it as beta and do not use it as final; better wait for the final files.
- **What:** Gravimetric geoid of the coming system, its time change, deflections, gravity and terrain.
- **Needed for:** math 01 E.5, A.7; formats 05 .b and GGXF
- **Issuer:** NGS
- **Original or mirror:** original, beta
- **Address:** `https://beta.ngs.noaa.gov/NAPGD2022/data/<product>/<FILE>.beta_v0a.<ext>`
- **File names:** product = geoid2022, deflec2022, grav2022, dem2022. FILE = SGEOID2022 (static part) or DGEOID2022 (change per year), SDEFLEC2022 and so on, then region, then quantity. Region: NA = North America, AS = American Samoa, GC = Guam and Mariana Islands, GL = global. Quantity: N geoid height, Nsigma its error, Ndot rate, eta and xi deflections. ext = b or bin. Whole products in one file: <PRODUCT>.beta_v0a.ggxf, for example GEOID2022.beta_v0a.ggxf.
- **Example:** `https://beta.ngs.noaa.gov/NAPGD2022/data/geoid2022/SGEOID2022.NA.N.beta_v0a.b` : geoid of North America: 200, 233 388 064 bytes, 2026-05-11
- **How to get it:** plain HTTPS, byte ranges work one at a time
- **Mirrors:** none found
- **Format:** .b, .bin, GGXF (NetCDF-4)
- **Size:** geoid North America .b 233 MB; GEOID2022.ggxf 758 MB; DEFLEC2022.ggxf 1.01 GB; DEM2022.ggxf 250 MB; GRAV2022.ggxf 4.5 GB
- **Renewal and delay:** beta_v0a of 2026-05-11; final names will differ
- **Old files:** unknown for beta
- **Terms:** No licence sentence was found on the NGS pages read. These are works of a US agency; NGS says of its own code: "Software code created by U.S. Government employees is not subject to copyright in the United States (17 U.S.C. §105)." PROJ-data labels the NOAA grids it holds "Public Domain", but this one is not among them. The beta site calls its content preliminary and without authoritative data (formats 05).
- **Terms at:** `https://beta.ngs.noaa.gov/` ; `https://github.com/noaa-ngs/htdp`
- **Use for profit:** yes, by inference; not for authoritative work
- **Right file?:** Version is in the file name (beta_v0a). Test values: math 01 E.5.
- **Changes:** Name of the deformation model changed from IFVM2022 to IFDM2022.
- **Frame, epoch, units:** ITRF2020, GRS 80, tide-free, static epoch 2020.00; metres and metres per year.
- **Traps:** The download page links the Samoa Nsigma .bin entry to the .b file. Longitudes 0 to 360.
- **Opened, and not opened:** Download page and six headers read; no file fetched.

## NGS deflections of the vertical (DEFLEC18, DEFLEC12B)

Record `ngs-deflec`, checked 2026-12-24.

- **File for 2026-12-01:** No day. **No file address is known to us.** Only the page is known: `https://geodesy.noaa.gov/GEOID/DEFLEC18/` . For the beta successor DEFLEC2022 see record ngs-napgd2022
- **Login needed:** Not known for the grid files; no for the page.
- **May a product ship it:** **Yes, by inference.** Work of a US agency; no condition known.
- **What:** North-south (xi) and east-west (eta) deflection grids.
- **Needed for:** math 01 A.7; math 02
- **Issuer:** NGS
- **Original or mirror:** original
- **Address:** `https://geodesy.noaa.gov/GEOID/DEFLEC18/`
- **File names:** Grid names not found: the DEFLEC18 page links only pictures and the GEOID18 page. xi = north-south, eta = east-west.
- **Example:** `https://geodesy.noaa.gov/GEOID/DEFLEC18/` : 200, page only. Two guessed file addresses answered 404. DEFLEC12B page also 200
- **How to get it:** HTTPS page; files not located
- **Mirrors:** none found; not in PROJ-data. DEFLEC2022 beta (record ngs-napgd2022) is downloadable
- **Format:** as the NGS geoid .bin, by formats 05
- **Size:** not found
- **Renewal and delay:** static
- **Old files:** the pages are online; whether the grids still are is not known
- **Terms:** No licence sentence was found on the NGS pages read. These are works of a US agency; NGS says of its own code: "Software code created by U.S. Government employees is not subject to copyright in the United States (17 U.S.C. §105)." PROJ-data labels the NOAA grids it holds "Public Domain", but this one is not among them.
- **Terms at:** `https://github.com/noaa-ngs/htdp` ; `https://cdn.proj.org/us_noaa_README.txt`
- **Use for profit:** yes, by inference
- **Right file?:** none known
- **Changes:** DEFLEC18 follows GEOID18, DEFLEC12B follows GEOID12B.
- **Frame, epoch, units:** arc-seconds; NAD 83 ellipsoid normal
- **Traps:** Sign of eta: check against one datasheet before use.
- **Opened, and not opened:** Pages `https://geodesy.noaa.gov/GEOID/DEFLEC18/` and `https://geodesy.noaa.gov/GEOID/DEFLEC12B/` opened; the file address stays open.

## NADCON 5.0

Record `ngs-nadcon5`, checked 2026-12-24.

- **File for 2026-12-01:** No day. NAD 27 to NAD 83(1986), CONUS, latitude: `https://geodesy.noaa.gov/pub/nadcon5/20160901release/Builds/nad27.nad83_1986.conus/nadcon5.nad27.nad83_1986.conus.lat.trn.20160901.b` ; longitude: the same with lon for lat
- **Login needed:** No.
- **May a product ship it:** **Yes.** Public domain by the licence list of the mirror cdn.proj.org, which holds these grids; the NGS page itself has no sentence on it. No condition; name NGS as the source.
- **What:** Official shifts between all older US horizontal datums and NAD 83 realisations, with error grids.
- **Needed for:** math 01 D.7, D.8; formats 05 .b
- **Issuer:** NGS
- **Original or mirror:** original
- **Address:** `https://geodesy.noaa.gov/pub/nadcon5/20160901release/Builds/<old>.<new>.<region>/nadcon5.<old>.<new>.<region>.<lat|lon|eht>.<trn|err>.20160901.b`
- **File names:** <old>.<new>.<region> is one of these folders: ussd.nad27, nad27.nad83_1986, nad83_1986.nad83_harn, nad83_harn.nad83_fbn, nad83_fbn.nad83_2007, nad83_2007.nad83_2011, all .conus ; nad27.nad83_1986, nad83_1986.nad83_1992, nad83_1992.nad83_2007, nad83_2007.nad83_2011, all .alaska ; ohd.nad83_1986, nad83_1986.nad83_1993, nad83_1993.nad83_pa11, all .hawaii ; pr40.nad83_1986, nad83_1986.nad83_1993, nad83_1993.nad83_1997, nad83_1997.nad83_2002, nad83_2002.nad83_2007, nad83_2007.nad83_2011, all .prvi ; as62.nad83_1993, nad83_1993.nad83_2002, nad83_2002.nad83_pa11, all .as ; gu63.nad83_1993, nad83_1993.nad83_2002, nad83_2002.nad83_ma11, all .guamcnmi ; the islands St. George, St. Lawrence and St. Paul with sg1897, sg1952, sl1952, sp1897, sp1952. trn = shift, err = its error. lat, lon = latitude, longitude; eht = ellipsoid height, only for the newer pairs.
- **Example:** `https://geodesy.noaa.gov/pub/nadcon5/20160901release/Builds/nad27.nad83_1986.conus/nadcon5.nad27.nad83_1986.conus.lat.trn.20160901.b` : 200, 100 432 bytes, 2017-04-06
- **How to get it:** plain HTTPS directory listing
- **Mirrors:** `https://cdn.proj.org/us_noaa_nadcon5_nad27_nad83_1986_conus.tif` and its sisters (HARN 3.4 MB, FBN 8.7 MB, 2007 40.7 MB, 2011 38.1 MB)
- **Format:** .b, big-endian; formats 05
- **Size:** NAD 27 to NAD 83(1986) 0.1 MB per component; the 1-arc-minute steps tens of MB; the build folders also hold much working material that is not needed
- **Renewal and delay:** static, release 2016-09-01; NADCON 6 is in the beta NCAT
- **Old files:** permanent so far
- **Terms:** No licence sentence was found on the NGS pages read. These are works of a US agency; NGS says of its own code: "Software code created by U.S. Government employees is not subject to copyright in the United States (17 U.S.C. §105)." PROJ-data labels the NOAA grids "Public Domain".
- **Terms at:** `https://github.com/noaa-ngs/htdp` ; `https://cdn.proj.org/us_noaa_README.txt`
- **Use for profit:** yes, public domain by the licence list of the mirror
- **Right file?:** Release date in the file name; file size rule of the .b format.
- **Changes:** The .las/.los files of the old NADCON have the opposite longitude sign.
- **Frame, epoch, units:** arc-seconds, north and east positive; height shifts eht: unit not tested
- **Traps:** NAD 27 to 2011 is a chain of five grids; errors add up. HTDP must not be used between NAD 83 realisations: "It will not give correct results" (NGS).
- **Opened, and not opened:** Directory of all 30 pairs read, one file header; values tested by unit F2c.

## VERTCON 3.0

Record `ngs-vertcon3`, checked 2026-12-24.

- **File for 2026-12-01:** No day. NGVD 29 to NAVD 88, CONUS: `https://geodesy.noaa.gov/pub/vertcon3/20190601release/Builds/ngvd29.navd88.conus/vertcon_3.0_20190601.ngvd29.navd88.conus.oht.trn.b`
- **Login needed:** No.
- **May a product ship it:** **Yes, by inference.** Work of a US agency; no condition known.
- **What:** NGVD 29 to NAVD 88 and the island local tide datums to their vertical datums.
- **Needed for:** math 01 E.6; formats 05 .b
- **Issuer:** NGS
- **Original or mirror:** original
- **Address:** `https://geodesy.noaa.gov/pub/vertcon3/20190601release/Builds/<old>.<new>.<region>/vertcon_3.0_20190601.<old>.<new>.<region>.oht.<trn|err>.b`
- **File names:** <old>.<new>.<region>; trn = shift, err = its error. Pairs: ngvd29.navd88 (conus, alaska), lt.asvd02.as, lt.nmvd03.cnmi, lt.prvd02.pr, lt.vivd09.vi, guvd63.guvd04.guam.
- **Example:** `https://geodesy.noaa.gov/pub/vertcon3/20190601release/Builds/ngvd29.navd88.conus/vertcon_3.0_20190601.ngvd29.navd88.conus.oht.trn.b` : 200, 2 465 424 bytes, 2019-06-06
- **How to get it:** plain HTTPS
- **Mirrors:** PROJ CDN holds older VERTCON grids; whether version 3 is there was not established
- **Format:** .b, little-endian
- **Size:** CONUS 2.4 MB per file
- **Renewal and delay:** static, 2019-06-01; VERTCON 4 is in the beta NCAT
- **Old files:** permanent so far
- **Terms:** No licence sentence was found on the NGS pages read. These are works of a US agency; NGS says of its own code: "Software code created by U.S. Government employees is not subject to copyright in the United States (17 U.S.C. §105)." PROJ-data labels the NOAA grids it holds "Public Domain", but whether it holds version 3 was not established, so the answer above stays an inference.
- **Terms at:** `https://github.com/noaa-ngs/htdp` ; `https://cdn.proj.org/us_noaa_README.txt`
- **Use for profit:** yes, by inference
- **Right file?:** Version and date in the name.
- **Changes:** VERTCON 2 (three CONUS tiles) differs by centimetres.
- **Frame, epoch, units:** metres, add to the old height
- **Traps:** -999 marks nodes without data.
- **Opened, and not opened:** Directories read; the full file not downloaded.

## 2022 frames: Euler pole parameters, IFDM2022, NADCON 6, VERTCON 4

Record `ngs-nsrs2022`, checked 2026-12-24.

- **File for 2026-12-01:** No day. Euler poles: `https://beta.ngs.noaa.gov/NATRF2022/epp2022-beta-values.csv` . IFDM2022, NADCON 6 and VERTCON 4: no file address is known to us; a person uses the buttons of `https://beta.ngs.noaa.gov/NCAT/`
- **Login needed:** No.
- **May a product ship it:** **Yes, by inference.** Work of a US agency; no condition known. Mark the values as beta.
- **What:** Parameters of NATRF2022, PATRF2022, CATRF2022, MATRF2022 and the model for motion inside a frame.
- **Needed for:** math 01 D.1, D.6, D.8
- **Issuer:** NGS
- **Original or mirror:** original, beta
- **Address:** `https://beta.ngs.noaa.gov/NATRF2022/epp2022-beta-values.csv`
- **File names:** One file for four plates. IFDM2022, NADCON 6 and VERTCON 4 grids are offered by download buttons inside `https://beta.ngs.noaa.gov/NCAT/` ; no plain file address was found in the page.
- **Example:** `https://beta.ngs.noaa.gov/NATRF2022/epp2022-beta-values.csv` : 200, 181 bytes, 2025-06-16; read: NATRF2022 0.046, -0.704, -0.047 mas/yr
- **How to get it:** plain HTTPS (csv); web form (grids)
- **Mirrors:** none found
- **Format:** csv; IFDM2022 NetCDF
- **Size:** 181 bytes; grids not found
- **Renewal and delay:** beta; test period until at least March 2027 (formats 05)
- **Old files:** unknown
- **Terms:** No licence sentence was found on the NGS pages read. These are works of a US agency; NGS says of its own code: "Software code created by U.S. Government employees is not subject to copyright in the United States (17 U.S.C. §105)." PROJ-data labels the NOAA grids it holds "Public Domain", but this one is not among them.
- **Terms at:** `https://beta.ngs.noaa.gov/` ; `https://github.com/noaa-ngs/htdp`
- **Use for profit:** yes, by inference; beta, not authoritative
- **Right file?:** Compare the four rows with math 01 D.1.
- **Changes:** IFVM2022 renamed IFDM2022.
- **Frame, epoch, units:** mas per year, counterclockwise positive; equals ITRF2020 at 2020.0
- **Traps:** Printed equation has the sign problem described in math 01 D.1.
- **Opened, and not opened:** CSV read in full; IFDM2022 file not opened.

## HTDP velocity and earthquake model

Record `ngs-htdp`, checked 2026-12-24.

- **File for 2026-12-01:** No day. `https://raw.githubusercontent.com/noaa-ngs/htdp/master/htdp.f`
- **Login needed:** No.
- **May a product ship it:** **Yes, with conditions.** In the United States: no condition. In other countries: use, copies and changed versions are licensed free of charge; passing the program on is not named, so ask counsel before sales abroad.
- **What:** Program with built-in velocity grids and 14-parameter sets between ITRF, WGS 84 and NAD 83.
- **Needed for:** math 01 D.5, D.6
- **Issuer:** NGS
- **Original or mirror:** original (source on GitHub)
- **Address:** `https://raw.githubusercontent.com/noaa-ngs/htdp/master/htdp.f`
- **File names:** Repository noaa-ngs/htdp, branch master; data are in the source and beside it.
- **Example:** `https://raw.githubusercontent.com/noaa-ngs/htdp/master/htdp.f` : 200, 311 026 bytes; repository last pushed 2025-06-12
- **How to get it:** plain HTTPS, git
- **Mirrors:** `https://geodesy.noaa.gov/TOOLS/Htdp/Htdp.shtml` (page of the tool)
- **Format:** Fortran source; user guide PDF
- **Size:** about 0.3 MB for the main file
- **Renewal and delay:** irregular, about yearly at most
- **Old files:** git history
- **Terms:** "Software code created by U.S. Government employees is not subject to copyright in the United States (17 U.S.C. §105)." For other countries the department reserves its rights and "grants to Recipient a royalty-free, nonexclusive license to use, copy, and create derivative works of the Software outside of the United States."
- **Terms at:** `https://github.com/noaa-ngs/htdp`
- **Use for profit:** yes in the United States; outside the United States by the licence quoted under Terms
- **Right file?:** Git commit hash.
- **Changes:** Parameters change with each ITRF; keep the version printed by the program.
- **Frame, epoch, units:** metres, decimal years; NAD 83(2011) epoch 2010.0
- **Traps:** Not between NAD 83 realisations. Nearly no vertical motion.
- **Opened, and not opened:** README read; the code was read by the math unit.

## State plane definitions of 1983 and 2022

Record `ngs-spcs`, checked 2026-12-24.

- **File for 2026-12-01:** No day and no data file. 2022 zones: the table on `https://beta.ngs.noaa.gov/SPCS/zone-definitions.shtml` ; 1983 zones: EPSG definitions, record epsg
- **Login needed:** No.
- **May a product ship it:** **Yes, by inference.** Work of a US agency; its terms were not read. For the 1983 zones taken from EPSG the EPSG conditions apply.
- **What:** Zone parameters.
- **Needed for:** math 01 C.8
- **Issuer:** NGS; the EPSG registry carries the 1983 zones
- **Original or mirror:** original
- **Address:** `https://beta.ngs.noaa.gov/SPCS/zone-definitions.shtml`
- **File names:** 1983: take the zones from the EPSG set (EPSG:6355 and following for 2011) and compare with NOAA Manual NOS NGS 5. 2022: table on the beta page.
- **Example:** `https://beta.ngs.noaa.gov/SPCS/zone-definitions.shtml` : 200, 16 180 bytes
- **How to get it:** HTTPS page
- **Mirrors:** PROJ's proj.db for 1983
- **Format:** HTML; WKT from EPSG
- **Size:** small
- **Renewal and delay:** 1983 fixed by state laws; 2022 beta
- **Old files:** nothing known
- **Terms:** **The terms were not looked up: only headers or listings were opened.** US agency. For the EPSG copy the EPSG terms apply.
- **Terms at:** `https://github.com/noaa-ngs/htdp` ; `https://epsg.org/terms-of-use.html`
- **Use for profit:** yes, by inference
- **Right file?:** Compare zone constants between two sources.
- **Changes:** Foot definition by state; math 01 G.1.
- **Frame, epoch, units:** metres in the definition; output foot by state
- **Traps:** Never infer the zone set from the state name.
- **Opened, and not opened:** Page header only; math 01 C.8 read it. `https://geodesy.noaa.gov/pub/SPCS/` holds only model legislation.

## NRCan: CGG2013a, HT2, NTv2, velocity grids

Record `nrcan-grids`, checked 2026-12-24.

- **File for 2026-12-01:** No day. Geoid CGG2013a for NAD83(CSRS): `https://cdn.proj.org/ca_nrc_CGG2013an83.tif`
- **Login needed:** No at the mirror given here; yes at the original (NRCan account).
- **May a product ship it:** **Yes, with conditions.** Attribution statement of the Open Government Licence - Canada: "Contains information licensed under the Open Government Licence – Canada."
- **What:** Canadian geoid, CGVD28 conversion, NAD 27 shifts and NAD83(CSRS) velocities.
- **Needed for:** math 01 D.7, E.5; formats 05 BYN, NTv2
- **Issuer:** Natural Resources Canada, Canadian Geodetic Survey
- **Original or mirror:** mirror (address given); the original needs a login: `https://webapp.csrs-scrs.nrcan-rncan.gc.ca/geod/data-donnees/geoid.php` shows "Sign in to access this page"
- **Address:** `https://cdn.proj.org/ca_nrc_<name>.tif`
- **File names:** name = CGG2013an83 (from NAD83(CSRS)), CGG2013ai08 (from ITRF2008), HT2_2010v70, HT2_1997, HT2_2002v70, ntv2_0, NAD83v6VG, NAD83v70VG, ON27CSv1 and other provincial files. All names: `https://cdn.proj.org/files.geojson` , those beginning with ca_nrc.
- **Example:** `https://cdn.proj.org/ca_nrc_CGG2013an83.tif` : 200, 11 031 336 bytes; on the index also 2.7 MB (HT2_2010v70), 7.4 MB (ntv2_0), 1.1 MB (NAD83v70VG)
- **How to get it:** HTTPS from the mirror
- **Mirrors:** `https://cdn.proj.org/` (converted to GeoTIFF; original .byn and .gsb are not there)
- **Format:** original BYN and NTv2; mirror GTG
- **Size:** 35 files, about 106 MB
- **Renewal and delay:** static; the v8 velocity grid is not on the mirror
- **Old files:** permanent on the mirror
- **Terms:** "Use of Canadian Geodetic Survey products and data is subject to the Open Government Licence - Canada"
- **Terms at:** `https://cacsa.nrcan.gc.ca/` ; `http://open.canada.ca/en/open-government-licence-canada`
- **Use for profit:** yes, with attribution
- **Right file?:** No checksum file seen; compare the byte size with the server and keep your own SHA-256.
- **Changes:** CGG2013 was replaced by CGG2013a; take the a.
- **Frame, epoch, units:** metres; epoch by name (1997, 2002, 2010)
- **Traps:** CGG2013an83 and CGG2013ai08 differ by the frame of the input height, over a metre.
- **Opened, and not opened:** Page, mirror README and index read. Licence text itself was not opened. **Read before its robots.txt was seen: the licence sentence on the front page of cacsa.nrcan.gc.ca.**

## ITRF2020 and earlier: solutions, parameters, post-seismic models

Record `itrf`, checked 2026-12-24.

- **File for 2026-12-01:** No day. Parameters: `https://itrf.ign.fr/pub/transfo/Transfo-ITRF2020_ITRFs.txt` . Station positions of the first release: `https://itrf.ign.fr/pub/itrf2020/ITRF2020-IGS-TRF.SSC`
- **Login needed:** No.
- **May a product ship it:** **Not stated by the issuer.** Ask IGN before a file is bundled. The 14 published numbers of a transformation are facts and may be typed into the program (our reading).
- **What:** Station coordinates and velocities, transformation tables, discontinuities, post-seismic deformation.
- **Needed for:** math 01 D.2, D.5; formats 02 SINEX
- **Issuer:** IERS ITRS Centre, IGN France
- **Original or mirror:** original
- **Address:** `https://itrf.ign.fr/pub/<release>/<FILE>` and `https://itrf.ign.fr/pub/transfo/Transfo-<ITRF>_ITRFs.txt`
- **File names:** release = itrf94 ... itrf2014, itrf2020, itrf2020-u2023, -u2024, -u2025. FILE = <R>-IGS-TRF.SSC (GNSS positions), <R>_GNSS.SSC.txt, <R>-soln-gnss.snx (discontinuities), <R>-psd-gnss.snx (post-seismic), with <R> = ITRF2020 in folder itrf2020 and ITRF2020-u2025 in folder itrf2020-u2025.
- **Example:** `https://itrf.ign.fr/pub/transfo/Transfo-ITRF2020_ITRFs.txt` : 200, 3 969 bytes, 2026-12-10; read
- **How to get it:** plain HTTPS
- **Mirrors:** IGS extracts: record igs-frame
- **Format:** SINEX, SSC text, gzip
- **Size:** parameters 4 KB; GNSS SSC text 1.0 MB; full SINEX with covariance 3.8 to 4.1 GB
- **Renewal and delay:** Annual updates of ITRF2020 (u2023, u2024, u2025 of December 2026).
- **Old files:** all releases since ITRF94 are listed
- **Terms:** No licence sentence found: the rest of the ITRF site was offline on the check date (IGSMAIL-8795).
- **Terms at:** `https://itrf.ign.fr/pub/README`
- **Use for profit:** not stated
- **Right file?:** No checksum seen. Release name in every file.
- **Changes:** The FTP server itrf-ftp.ign.fr is closed for good (IGSMAIL-8795, 2026-12-15). Annual updates keep origin, scale and orientation of ITRF2020.
- **Frame, epoch, units:** metres; positions at epoch 2015.0; table in mm, ppb, mas at epoch 2015.0, position vector signs
- **Traps:** Add the post-seismic model where a station has one. Table epoch is 2015.0, HTDP's is 2010.0.
- **Opened, and not opened:** README, parameter file and three listings read; no solution fetched. The plate motion file was not found on the server; values are in math 01 D.6.

## IGS20, IGb20, IGc20, IGd20

Record `igs-frame`, checked 2026-12-24.

- **File for 2026-12-01:** No day. Frame in use at the end of 2026: `ftp://igs-rf.ign.fr/pub/IGc20/IGc20.ssc`
- **Login needed:** No.
- **May a product ship it:** **Not stated by the issuer.** Cite the IGS. The issuer names no licence and says nothing on passing on: fetch at the user's computer, do not bundle until the IGS has answered.
- **What:** The IGS copy of ITRF2020 that orbits refer to.
- **Needed for:** math 05 H.1; formats 02 SINEX, SP3
- **Issuer:** IGS Reference Frame Coordinator (IGN) and Central Bureau
- **Original or mirror:** original at both addresses: IGN computes the frame, the IGS publishes it
- **Address:** `ftp://igs-rf.ign.fr/pub/<frame>/<frame>.ssc` ; original `https://files.igs.org/pub/station/coord/<frame>/<frame>.ssc`
- **File names:** frame = IGc20 or IGd20 on the FTP server (older ones not looked up there); IGb08 to IGc20 at files.igs.org; also psd_<frame>.snx, soln_<frame>.snx, <frame>_core.txt, <frame>.snx.gz.
- **Example:** `ftp://igs-rf.ign.fr/pub/IGc20/IGc20.ssc` : in the folder listing: 1 343 296 bytes, the same size as at files.igs.org; also IGc20.snx.gz 425 MB, psd 40 KB, soln 136 KB
- **How to get it:** plain HTTPS; FTP anonymous for IGc20 and IGd20 (listing opened)
- **Mirrors:** both addresses above; IGc20.ssc has the same size on both, contents not compared
- **Format:** SINEX, SSC, gzip
- **Size:** use the .ssc: 1.3 MB
- **Renewal and delay:** Yearly since 2025. IGd20 (346 stations) was proposed on 2026-12-16.
- **Old files:** files.igs.org lists all frames since ITRF92; only names since IGb08 are given above
- **Terms:** "By accessing data, products, and any other information from the IGS, users agree to appropriately cite and attribute these resources to providers and their sponsors"
- **Terms at:** `https://igs.org/documents-posters/`
- **Use for profit:** not stated; citation required
- **Right file?:** Frame name in the file; no checksum in the listing.
- **Changes:** IGS14 from 2017-01-29, IGb14 2020-05-17, IGS20 2022-11-27, IGb20 2025-02-02 (math 05 H.1), IGc20 in final products since about January 2026 (IGSMAIL-8634, 8657), IGd20 next.
- **Frame, epoch, units:** metres, epoch 2015.0; same origin, scale and orientation as ITRF2020
- **Traps:** A new letter is not a new datum: treat IGS20, IGb20, IGc20, IGd20 as ITRF2020, but stop on an unknown name.
- **Opened, and not opened:** Listings and mails read; no solution fetched. The exact switch date to IGc20 was not read. **Read before its robots.txt was seen: the terms sentence on igs.org and the folder lists of files.igs.org.**

## EGM2008 and EGM96

Record `egm`, checked 2026-12-24.

- **File for 2026-12-01:** No day. EGM96: `https://cdn.proj.org/us_nga_egm96_15.tif` ; EGM2008: `https://cdn.proj.org/us_nga_egm08_25.tif`
- **Login needed:** No.
- **May a product ship it:** **Yes.** Public domain by the README of the mirror. Name the source in the notice file.
- **What:** World geoid grids and coefficients.
- **Needed for:** math 01 E.5, E.7
- **Issuer:** US National Geospatial-Intelligence Agency (NGA)
- **Original or mirror:** original unreachable; mirror used; `https://earth-info.nga.mil/` failed in the TLS handshake (curl error 35) on the check date
- **Address:** `https://cdn.proj.org/us_nga_<name>.tif`
- **File names:** name = egm08_25 (EGM2008, 2.5 arc-minutes), egm96_15 (EGM96, 15 arc-minutes).
- **Example:** `https://cdn.proj.org/us_nga_egm96_15.tif` : 200, 2 710 815 bytes; EGM2008 is on the index with 76.9 MB
- **How to get it:** HTTPS from the mirror
- **Mirrors:** `https://cdn.proj.org/` ; coefficients: `https://icgem.gfz.de/tom_longtime` ; interpolated tables: `https://geographiclib.sourceforge.io/C++/doc/geoid.html` . The robots.txt of geographiclib.sourceforge.io forbids programs on that page
- **Format:** GTG; ICGEM text
- **Size:** 76.9 MB; 2.6 MB
- **Renewal and delay:** static (2008, 1996); a successor EGM2020 was announced, not looked for
- **Old files:** permanent
- **Terms:** The PROJ-data README for this agency says "License: Public Domain".
- **Terms at:** `https://cdn.proj.org/us_nga_README.txt`
- **Use for profit:** yes
- **Right file?:** Test values in math 01 E.5.
- **Changes:** NGA moved its address several times.
- **Frame, epoch, units:** WGS 84 ellipsoid, metres, tide-free, EGM2008 grid includes the -0.41 m zero-degree term (math 01 E.5; for EGM96 not checked)
- **Traps:** Not for NAVD 88 work. The 1-minute grid is not on the CDN.
- **Opened, and not opened:** Mirror README and index; ICGEM and GeographicLib headers only. **Read before its robots.txt was seen: one page header at geographiclib.sourceforge.io.**

## ISG geoid repository

Record `isg`, checked 2026-12-24.

- **File for 2026-12-01:** No day. **No file address is known to us.** There is no rule; look the model up by country at `https://www.isgeoid.polimi.it/Geoid/geoid_rep.html`
- **Login needed:** No for public models; not known for private ones.
- **May a product ship it:** **Not stated by the issuer.** There is no common licence. Where a model's own page names one, that counts; which pages do was not looked at. Without such a sentence do not ship it.
- **What:** National and regional geoid models of more than 100 countries.
- **Needed for:** formats 05 ISG format
- **Issuer:** International Service for the Geoid, Politecnico di Milano
- **Original or mirror:** mirror and archive of the authors' models
- **Address:** `https://www.isgeoid.polimi.it/Geoid/geoid_rep.html`
- **File names:** One page per country, then per model; file names follow the model name (.isg). No general rule.
- **Example:** `https://www.isgeoid.polimi.it/Geoid/geoid_rep.html` : 200; one guessed file address answered 404
- **How to get it:** HTTPS pages
- **Mirrors:** PROJ-data for many of the same models
- **Format:** ISG text
- **Size:** varies
- **Renewal and delay:** as authors submit
- **Old files:** archive
- **Terms:** No common licence sentence on the page read; terms depend on each model.
- **Terms at:** `https://www.isgeoid.polimi.it/Geoid/geoid_rep.html`
- **Use for profit:** not stated, per model
- **Right file?:** Header fields of the ISG format.
- **Changes:** nothing known
- **Frame, epoch, units:** in the file header
- **Traps:** Research models and official ones stand side by side.
- **Opened, and not opened:** Repository page; one guessed file address answered 404.

## ETRS89 / EUREF parameters

Record `etrs89`, checked 2026-12-24.

- **File for 2026-12-01:** No day. `https://etrs89.ign.fr/pub/EUREF-TN-1.pdf`
- **Login needed:** No.
- **May a product ship it:** **Not known.** The terms of the document were not read. The parameters in it are facts and may be typed into the program (our reading).
- **What:** Transformation between ITRF and ETRF.
- **Needed for:** math 01 D.5
- **Issuer:** EUREF / IGN
- **Original or mirror:** original
- **Address:** `https://etrs89.ign.fr/pub/EUREF-TN-1.pdf`
- **File names:** one technical note; station solutions: record epn
- **Example:** `https://etrs89.ign.fr/pub/EUREF-TN-1.pdf` : 200, 82 390 bytes, 2026-09-22
- **How to get it:** plain HTTPS
- **Mirrors:** EPSG registry
- **Format:** PDF
- **Size:** 82 KB
- **Renewal and delay:** with each ITRF; this copy is dated 2026-09-22, later than the text used in math 01
- **Old files:** current version only seen
- **Terms:** **The terms were not looked up: only headers or listings were opened.** 
- **Terms at:** `https://etrs89.ign.fr/pub/EUREF-TN-1.pdf`
- **Use for profit:** not known; numbers are facts
- **Right file?:** Version inside the note.
- **Changes:** ETRF2000, ETRF2014, ETRF2020.
- **Frame, epoch, units:** mm, mas per year, epoch 1989.0
- **Traps:** Countries froze different ETRF versions and epochs.
- **Opened, and not opened:** Header only; whether the September 2026 issue changes math 01 D.5 is open.

## GDA2020, AUSGeoid2020

Record `ausgeoid`, checked 2026-12-24.

- **File for 2026-12-01:** No day. `https://s3-ap-southeast-2.amazonaws.com/geoid/AUSGeoid/AUSGeoid2020_20180201.gsb`
- **Login needed:** No.
- **May a product ship it:** **Yes, with conditions.** CC BY 4.0: name Geoscience Australia and the licence.
- **What:** Australian geoid (ellipsoid to AHD) and datum grids.
- **Needed for:** math 01 D.5; formats 05 NTv2
- **Issuer:** Geoscience Australia, ICSM
- **Original or mirror:** original
- **Address:** `https://s3-ap-southeast-2.amazonaws.com/geoid/AUSGeoid/AUSGeoid2020_20180201.gsb`
- **File names:** model and date in the name; smaller GeoTIFF copies: au_ga_*, au_icsm_* on the CDN
- **Example:** `https://s3-ap-southeast-2.amazonaws.com/geoid/AUSGeoid/AUSGeoid2020_20180201.gsb` : 200, 247 277 168 bytes
- **How to get it:** HTTPS bucket
- **Mirrors:** `https://cdn.proj.org/` (au_ga 80 MB, au_icsm 39 MB together)
- **Format:** NTv2 .gsb; GTG
- **Size:** 247 MB
- **Renewal and delay:** static
- **Old files:** permanent so far
- **Terms:** "All material on this website is licensed under the Creative Commons Attribution 4.0 International Licence", with listed exceptions; the PROJ README files for both agencies also say CC BY 4.0.
- **Terms at:** `https://www.ga.gov.au/copyright`
- **Use for profit:** yes, with attribution
- **Right file?:** Date in the name.
- **Changes:** AUSGeoid09 belongs to GDA94.
- **Frame, epoch, units:** GDA2020 = ITRF2014 at 2020.0; metres stored in NTv2 shift fields
- **Traps:** The geoid is stored in a horizontal shift format: the first field is the height, not a latitude shift.
- **Opened, and not opened:** Header; the ICSM site refused (403).

## Tidal datums, IGLD 85 and water levels

Record `igld-tides`, checked 2026-12-24.

- **File for 2026-12-01:** No day (values of the present tidal epoch). Boston: `https://api.tidesandcurrents.noaa.gov/mdapi/prod/webapi/stations/8443970/datums.json?units=metric`
- **Login needed:** No.
- **May a product ship it:** **Yes, by inference.** Work of a US agency; its terms were not read.
- **What:** Datum heights at gauges (MLLW, MHW, NAVD 88) and the Great Lakes datum.
- **Needed for:** math 01 E.6
- **Issuer:** NOAA CO-OPS
- **Original or mirror:** original
- **Address:** `https://api.tidesandcurrents.noaa.gov/mdapi/prod/webapi/stations/<station>/datums.json?units=metric`
- **File names:** station = 7 digits, for example 8443970 Boston.
- **Example:** `https://api.tidesandcurrents.noaa.gov/mdapi/prod/webapi/stations/8443970/datums.json?units=metric` : 200, 2 225 bytes
- **How to get it:** HTTPS API
- **Mirrors:** none needed
- **Format:** JSON
- **Size:** 2 KB per station
- **Renewal and delay:** With each tidal epoch; IGLD 2020 is in preparation: `https://tidesandcurrents.noaa.gov/datum-updates/igld/`
- **Old files:** current epoch
- **Terms:** **The terms were not looked up: only headers or listings were opened.** US agency.
- **Terms at:** `https://api.tidesandcurrents.noaa.gov/api/prod/`
- **Use for profit:** yes, by inference
- **Right file?:** math 01 E.6 lists the fields of the answer.
- **Changes:** National Tidal Datum Epoch 1983-2001 is being replaced (math 01 E.6).
- **Frame, epoch, units:** metres above station datum
- **Traps:** Values are relative to the station datum, not to NAVD 88.
- **Opened, and not opened:** One station header.

## VDatum

Record `vdatum`, checked 2026-12-24.

- **File for 2026-12-01:** No day. Grid files: no file address is known to us; the download page refused programs, a person must fetch them. Single points: the service `https://vdatum.noaa.gov/vdatumweb/api/convert` with the parameters explained on `https://vdatum.noaa.gov/docs/services.html`
- **Login needed:** No for the service; not known for the grid files.
- **May a product ship it:** **Yes, by inference.** Work of a US agency; its terms were not read.
- **What:** Grids and program between tidal, orthometric and ellipsoidal datums on the coast.
- **Needed for:** math 01 E.6; formats 05 GTX
- **Issuer:** NOAA NOS (NGS, OCS, CO-OPS)
- **Original or mirror:** original
- **Address:** `https://vdatum.noaa.gov/vdatumweb/api/convert?<parameters>`
- **File names:** The parameters were not copied into this entry: see `https://vdatum.noaa.gov/docs/services.html` .
- **Example:** `https://vdatum.noaa.gov/docs/services.html` : 200; the download page `https://vdatum.noaa.gov/download.php` refused (403)
- **How to get it:** HTTPS API; regional grid files only from the download page, by hand
- **Mirrors:** PROJ-data carries no VDatum tidal grids (index searched by name: none with vdatum)
- **Format:** JSON; GTX grids
- **Size:** not found (page refused)
- **Renewal and delay:** irregular
- **Old files:** unknown
- **Terms:** **The terms were not looked up: only headers or listings were opened.** US agency.
- **Terms at:** `https://vdatum.noaa.gov/docs/services.html`
- **Use for profit:** yes, by inference
- **Right file?:** Not known: the service was not called.
- **Changes:** Regions are replaced one by one.
- **Frame, epoch, units:** metres or feet by parameter
- **Traps:** Uncertainty up to a decimetre or more in some regions.
- **Opened, and not opened:** Service page header. The refusal ends that address for our lanes.

# B. Reference positions

## NGS datasheets and mark services

Record `ngs-datasheets`, checked 2026-12-24.

- **File for 2026-12-01:** No day (present state). All marks of Louisiana: `https://geodesy.noaa.gov/pub/DS_ARCHIVE/DataSheets/LA.ZIP` ; one mark: `https://geodesy.noaa.gov/api/nde/pid?pid=AB1234`
- **Login needed:** No.
- **May a product ship it:** **Yes, by inference.** Work of a US agency; no condition known. Better fetched live: values change.
- **What:** Published control: coordinates, heights, accuracies, descriptions.
- **Needed for:** formats 05 datasheet, web services
- **Issuer:** NGS
- **Original or mirror:** original
- **Address:** `https://geodesy.noaa.gov/pub/DS_ARCHIVE/DataSheets/<ST>.ZIP` ; `https://geodesy.noaa.gov/api/nde/pid?pid=<PID>`
- **File names:** ST = two-letter state code in capitals; PID = 6 characters, comma list allowed. One text sheet: `https://www.ngs.noaa.gov/cgi-bin/ds_mark.prl?PidBox=<PID>` .
- **Example:** `https://geodesy.noaa.gov/pub/DS_ARCHIVE/DataSheets/` : 200, listing: LA.ZIP 15 MB, CA.ZIP 45 MB, dated 2026-12-19/20
- **How to get it:** plain HTTPS; JSON API
- **Mirrors:** none needed
- **Format:** datasheet text in zip; shapefile in `https://geodesy.noaa.gov/pub/DS_ARCHIVE/ShapeFiles/` ; JSON
- **Size:** 3 KB to 45 MB per state; `https://geodesy.noaa.gov/pub/DS_ARCHIVE/BETA_PRODUCTS/` has ALL_DATASHEETS.zip with 102 MB
- **Renewal and delay:** Archive monthly by its readme; the files seen were 4 to 5 days old. The API is live.
- **Old files:** The files hold the present state only. A folder `https://geodesy.noaa.gov/pub/DS_ARCHIVE/ARCHIVE/` exists; what it holds is not known
- **Terms:** No terms in the folder lists read; US agency.
- **Terms at:** `https://geodesy.noaa.gov/pub/DS_ARCHIVE/readme.txt`
- **Use for profit:** yes, by inference
- **Right file?:** Last line '***retrieval complete.'; retrieval date on line 1.
- **Changes:** New mark pages will replace the text sheet; last submissions to the present system 2027-01-13 (formats 05).
- **Frame, epoch, units:** named per mark: NAD 83(2011) epoch 2010.00, NAVD 88; metres and feet
- **Traps:** Sheets can name private persons (recovery notes): do not store them without need. API limit 500 marks. robots.txt of www.ngs.noaa.gov forbids the ds_mark.prl address to programs: use the API or the state archive.
- **Opened, and not opened:** Listings; layout tested by unit F2c.

## NOAA CORS Network: coordinates and velocities

Record `cors-coord`, checked 2026-12-24.

- **File for 2026-12-01:** No day (the lists hold the present values). Station 1LSU: `https://noaa-cors-pds.s3.amazonaws.com/coord/coord_20/1lsu_20.coord.txt`
- **Login needed:** No.
- **May a product ship it:** **Yes, with conditions.** Name NOAA as source (requested), and as conditions: no hint of endorsement, do not call changed data original.
- **What:** Official positions of the reference stations, ITRF2020 and NAD 83.
- **Needed for:** math 05 I.1, H.2; formats 05 CORS files
- **Issuer:** NGS
- **Original or mirror:** original, on NOAA's public bucket
- **Address:** `https://noaa-cors-pds.s3.amazonaws.com/coord/coord_20/<ssss>_20.coord.txt` and `https://noaa-cors-pds.s3.amazonaws.com/coord/coord_20/<frame>_<xyz|geo>.<comp|htdp>.txt`
- **File names:** ssss = 4-character station in lower case. frame = itrf2020, nad83_2011, nad83_pa11, nad83_ma11. xyz = metres from the centre of the Earth, geo = latitude, longitude, height. comp = computed velocity, htdp = modelled velocity. coord_14, coord_08 ... are older generations. Date, week, station and centre parts: see "Parts of a file name".
- **Example:** `https://noaa-cors-pds.s3.amazonaws.com/coord/coord_20/nad83_2011_xyz.comp.txt` : 200, 273 585 bytes, 2026-12-23; first lines read
- **How to get it:** plain HTTPS, S3 without credentials
- **Mirrors:** the bucket is the main place; `https://geodesy.noaa.gov/corsdata/` answers 410 since November 2026
- **Format:** text; formats 05
- **Size:** lists 0.3 MB each; one sheet a few KB
- **Renewal and delay:** The lists carry the date of the day; coordinates change when NGS revises a station.
- **Old files:** older generations kept
- **Terms:** "NOAA data disseminated through NODD are open to the public and can be used as desired." ... "NOAA requests attribution for the use or dissemination of unaltered NOAA data. However, it is not permissible to state or imply endorsement by or affiliation with NOAA. If you modify NOAA data, you may not state or imply that it is original, unaltered NOAA data."
- **Terms at:** `https://registry.opendata.aws/noaa-ncn/`
- **Use for profit:** yes, with the conditions given above
- **Right file?:** Date on line 1; S3 ETag (MD5 for simple uploads); No checksum file seen; compare the byte size with the server and keep your own SHA-256.
- **Changes:** MYCS2 (2019, ITRF2014) was replaced by MYCS3 on 2025-06-10 (ITRF2020).
- **Frame, epoch, units:** metres, mm per year; ITRF2020 epoch 2020.00, NAD 83 epoch 2010.00; antenna reference point
- **Traps:** Position is the ARP, not L1. Status column: use only Operational stations. A header in RINEX or a site log is approximate only.
- **Opened, and not opened:** nad83 list opened in part; other names from the listing and the NGS page. pa11 and ma11 lists named by formats 05.

## NOAA CORS Network: observation data

Record `cors-rinex`, checked 2026-12-24.

- **File for 2026-12-01:** Station AB02: `https://noaa-cors-pds.s3.amazonaws.com/rinex/2026/335/ab02/ab023350.26d.gz`
- **Login needed:** No.
- **May a product ship it:** **Yes, with conditions.** Name NOAA as source (requested), and as conditions: no hint of endorsement, do not call changed data original.
- **What:** Daily and hourly receiver files of about 3 000 stations.
- **Needed for:** math 05 I; formats 02 RINEX 2, CRINEX
- **Issuer:** NGS and station owners
- **Original or mirror:** original, public bucket
- **Address:** `https://noaa-cors-pds.s3.amazonaws.com/rinex/<YYYY>/<DDD>/<ssss>/<ssss><DDD>0.<YY><d|o>.gz`
- **File names:** ssss = 4-character station in lower case. DDD = day of year with 3 digits, YY = year. d = Hatanaka, o = plain. Hourly: letter a to x instead of the 0. S = quality summary. Date, week, station and centre parts: see "Parts of a file name".
- **Example:** `https://noaa-cors-pds.s3.amazonaws.com/rinex/2026/300/1lsu/1lsu3000.26d.gz` : 200, 1 290 340 bytes, 2026-10-28
- **How to get it:** plain HTTPS, S3 without credentials
- **Mirrors:** EarthScope and SOPAC hold many of the same stations (EarthScope needs an account)
- **Format:** RINEX 2.11, Hatanaka, gzip
- **Size:** 1.3 MB (d) to 3 MB (o) per station and day; about 0.5 GB per station and year
- **Renewal and delay:** "Most data are available within 1 hour"; a few sites 24 hours
- **Old files:** Hourly 2 days. Daily for ever; after 30 days reduced to 30 s; after 6 months only the d file.
- **Terms:** "NOAA data disseminated through NODD are open to the public and can be used as desired." ... "NOAA requests attribution for the use or dissemination of unaltered NOAA data. However, it is not permissible to state or imply endorsement by or affiliation with NOAA. If you modify NOAA data, you may not state or imply that it is original, unaltered NOAA data."
- **Terms at:** `https://registry.opendata.aws/noaa-ncn/`
- **Use for profit:** yes, with the conditions given above
- **Right file?:** ETag; list per day: `https://noaa-cors-pds.s3.amazonaws.com/rinex/2026/300/2026.300.files.list`
- **Changes:** Since 2026-11-01 only the bucket. High-rate originals: NCEI CLASS, 30 days late.
- **Frame, epoch, units:** GPS time; approximate header position
- **Traps:** Fetch before 30 days when 1, 5 or 15 s data are needed. The o files vanish after 6 months. Antenna height is to the ARP.
- **Opened, and not opened:** One station day listed and one header; content not read here. The number of stations is not verified.

## NOAA CORS Network: station logs and equipment list

Record `cors-logs`, checked 2026-12-24.

- **File for 2026-12-01:** No day (the log holds the history). Station 1LSU: `https://noaa-cors-pds.s3.amazonaws.com/station_log/1lsu.log.txt`
- **Login needed:** No.
- **May a product ship it:** **Yes, with conditions.** Name NOAA as source (requested), and as conditions: no hint of endorsement, do not call changed data original. Take out the names and addresses of contact persons.
- **What:** Receiver, antenna and firmware history.
- **Needed for:** math 05 D.4; formats 05 IGS site log
- **Issuer:** NGS
- **Original or mirror:** original
- **Address:** `https://noaa-cors-pds.s3.amazonaws.com/station_log/<ssss>.log.txt`
- **File names:** ssss = 4-character station in lower case; all stations in one table: `https://noaa-cors-pds.s3.amazonaws.com/station_log/cumulative.station.info.cors` . Date, week, station and centre parts: see "Parts of a file name".
- **Example:** `https://noaa-cors-pds.s3.amazonaws.com/station_log/cumulative.station.info.cors` : 200, 5 063 139 bytes, 2026-12-24
- **How to get it:** plain HTTPS
- **Mirrors:** none needed
- **Format:** IGS site log text; GAMIT station.info style table
- **Size:** about 30 KB per station; 5.1 MB for all
- **Renewal and delay:** table: daily; logs: on change
- **Old files:** current version
- **Terms:** "NOAA data disseminated through NODD are open to the public and can be used as desired." ... "NOAA requests attribution for the use or dissemination of unaltered NOAA data. However, it is not permissible to state or imply endorsement by or affiliation with NOAA. If you modify NOAA data, you may not state or imply that it is original, unaltered NOAA data."
- **Terms at:** `https://registry.opendata.aws/noaa-ncn/`
- **Use for profit:** yes, with the conditions given above
- **Right file?:** modification date
- **Changes:** IGS stations are not in the table: take their logs from the IGS.
- **Frame, epoch, units:** metres; antenna height to ARP
- **Traps:** Logs hold names and e-mail addresses: strip sections 11 and 12.
- **Opened, and not opened:** Header only.

## OPUS shared solutions, GPS on bench marks, MYCS

Record `opus-share`, checked 2026-12-24.

- **File for 2026-12-01:** No day. One mark: `https://geodesy.noaa.gov/api/opus/pid?pid=AB1234`
- **Login needed:** No to read shared solutions.
- **May a product ship it:** **Yes, by inference.** Work of a US agency; its terms were not read. Leave out names and photos entered by users.
- **What:** Positions of marks from users' OPUS runs; the bench mark list behind GEOID18.
- **Needed for:** math 01 E.4; formats 02 OPUS
- **Issuer:** NGS
- **Original or mirror:** original
- **Address:** `https://geodesy.noaa.gov/api/opus/pid?pid=<PID>`
- **File names:** PID as on the datasheet. Field list: `https://geodesy.noaa.gov/api/opus/meta` . GEOID18 bench marks: `https://geodesy.noaa.gov/GEOID/GEOID18/files/geoid18_gpsonbm_shape.zip` .
- **Example:** `https://geodesy.noaa.gov/api/opus/pid?pid=AB1234` : 200 (JSON; content of this PID not read)
- **How to get it:** HTTPS API; shapefile
- **Mirrors:** none
- **Format:** JSON; shapefile zip 2.5 MB
- **Size:** small
- **Renewal and delay:** live; GEOID18 set fixed 2019-09-09
- **Old files:** FAQ and progress page of NGS disagree whether sharing continues (formats 05)
- **Terms:** **The terms were not looked up: only headers or listings were opened.** US agency.
- **Terms at:** `https://geodesy.noaa.gov/OPUS/`
- **Use for profit:** yes, by inference
- **Right file?:** peak-to-peak values as quality
- **Changes:** The list of fields may change; NGS plans new services for 2022 (formats 05).
- **Frame, epoch, units:** NAD 83(2011) 2010.0 and ITRF at epoch of observation; metres
- **Traps:** Not published control: a user's single result.
- **Opened, and not opened:** Field list opened; the GPS on bench marks page `https://geodesy.noaa.gov/GPSonBM/` is reachable, its current data table was not found.

## NGS calibration base lines

Record `ngs-cbl`, checked 2026-12-24.

- **File for 2026-12-01:** No day. Alabama: `https://geodesy.noaa.gov/pub/BASELINES/al`
- **Login needed:** No.
- **May a product ship it:** **Yes, by inference.** Work of a US agency; its terms were not read.
- **What:** Lengths of EDM test lines by state.
- **Needed for:** math 02
- **Issuer:** NGS
- **Original or mirror:** original
- **Address:** `https://geodesy.noaa.gov/pub/BASELINES/<st>`
- **File names:** st = two-letter state in lower case, no extension; .his = history
- **Example:** `https://geodesy.noaa.gov/pub/BASELINES/` : 200, listing: al 68 KB (2016), ak 26 KB (2010)
- **How to get it:** plain HTTPS
- **Mirrors:** none
- **Format:** text
- **Size:** 6 to 70 KB
- **Renewal and delay:** irregular; many files are 10 to 20 years old
- **Old files:** history files
- **Terms:** **The terms were not looked up: only headers or listings were opened.** US agency.
- **Terms at:** `https://geodesy.noaa.gov/CBLINES/calibration.shtml`
- **Use for profit:** yes, by inference
- **Right file?:** date in the listing
- **Changes:** .his files
- **Frame, epoch, units:** metres, mark to mark
- **Traps:** Ask the state whether the monuments still stand.
- **Opened, and not opened:** Listing only; found beyond the brief's list.

## IGS stations: list, site logs, SINEX

Record `igs-stations`, checked 2026-12-24.

- **File for 2026-12-01:** Daily positions of all stations: `ftp://igs.gnsswhu.cn/pub/gps/products/2447/IGS0OPSSNX_20263350000_01D_01D_CRD.SNX.gz` ; the week: the same with 20263330000_07D_07D (first day of the week, a Sunday). Site log: the date in its name is that of its last change, so take the name from `https://files.igs.org/pub/station/log/`
- **Login needed:** No at the servers given here; yes at the original for SINEX (CDDIS, NASA Earthdata).
- **May a product ship it:** **Not stated by the issuer.** Cite the IGS. The issuer names no licence and says nothing on passing on: fetch at the user's computer, do not bundle until the IGS has answered.
- **What:** World reference stations, their equipment and weekly positions.
- **Needed for:** math 05; formats 02 SINEX, 05 site log
- **Issuer:** IGS Central Bureau; combination by IGN
- **Original or mirror:** site logs and list: original; SINEX: mirror (WHU), the original is at CDDIS
- **Address:** `https://files.igs.org/pub/station/log/<ssssmrccc>_<yyyymmdd>.log` ; `https://files.igs.org/pub/station/general/IGSNetwork.json` ; `ftp://igs.gnsswhu.cn/pub/gps/products/<WWWW>/IGS0OPSSNX_<YYYYDDD>0000_<07D_07D|01D_01D>_<CRD|SOL>.SNX.gz`
- **File names:** ssssmrccc = 9-character station, in lower case for site logs; WWWW = GPS week; 07D_07D = weekly, <YYYYDDD> is then the Sunday that begins the week; 01D_01D = daily. yyyymmdd = date of the log's last change. SOL = with covariance, CRD = coordinates only. Date, week, station and centre parts: see "Parts of a file name".
- **Example:** `https://files.igs.org/pub/station/log/ac2300usa_20260624.log` : 200, 13 104 bytes
- **How to get it:** HTTPS (logs, list); FTP anonymous (SINEX)
- **Mirrors:** WHU (opened: week 2447). ESA GSSC and IGN keep the same folders, this file was not looked up there. Original for SINEX: CDDIS, login
- **Format:** site log, JSON, SINEX gzip
- **Size:** list 0.9 MB; daily CRD 0.1 MB, SOL 13 MB; weekly SOL 14 MB
- **Renewal and delay:** Daily positions: latency "11 - 17 days", every Thursday; list daily; cumulative solution every 8 weeks
- **Old files:** for ever
- **Terms:** "By accessing data, products, and any other information from the IGS, users agree to appropriately cite and attribute these resources to providers and their sponsors". No sentence on commercial use or redistribution was found.
- **Terms at:** `https://igs.org/documents-posters/`
- **Use for profit:** not stated; citation required
- **Right file?:** WHU keeps MD5SUMS and SHA512SUMS in some folders (seen for ionosphere and bias files).
- **Changes:** 4-character names became 9-character names; long file names since week 2238.
- **Frame, epoch, units:** metres, mean epoch of the day or week, frame named in the file
- **Traps:** Weekly file epoch is mid-week. Site logs hold personal contacts.
- **Opened, and not opened:** Listing of week 2447, one log header. Accuracy stated by IGS: 2 mm horizontal, 5 mm vertical. **Read before its robots.txt was seen: the terms sentence on igs.org, the folder list and one site log header at files.igs.org.**

## Canada: CACS stations and CSRS-PPP

Record `cacs`, checked 2026-12-24.

- **File for 2026-12-01:** Folder of the day: `https://cacsa.nrcan.gc.ca/gps/data/gpsdata/26335/` . The file names inside it are not known to us, and robots.txt forbids programs
- **Login needed:** No for station files; yes for CSRS-PPP (free account).
- **May a product ship it:** **Yes, with conditions.** Attribution statement of the Open Government Licence - Canada: "Contains information licensed under the Open Government Licence – Canada."
- **What:** Canadian reference station data; PPP as a service.
- **Needed for:** formats 02 CSRS-PPP
- **Issuer:** Natural Resources Canada
- **Original or mirror:** original
- **Address:** `https://cacsa.nrcan.gc.ca/gps/data/gpsdata/<YYDDD>/`
- **File names:** YYDDD = year and day of year; file names below not read.
- **Example:** `https://cacsa.nrcan.gc.ca/gps/data/gpsdata/26300/` : 200 (header)
- **How to get it:** HTTPS and anonymous FTP. **The site's robots.txt says "User-Agent: * Disallow: /"**. **robots.txt of igs.bkg.bund.de forbids /root_ftp/ to all programs: ask BKG before the tool fetches there by itself.**
- **Mirrors:** IGS stations of Canada at WHU, seen in the listing of day 335: `ftp://igs.gnsswhu.cn/pub/gps/data/daily/2026/335/26d/ALBH00CAN_R_20263350000_01D_30S_MO.crx.gz` ; also `https://igs.bkg.bund.de/root_ftp/IGS/obs/2026/300/ALBH00CAN_R_20263000000_01D_30S_MO.crx.gz` (200, 2.9 MB)
- **Format:** RINEX
- **Size:** about 3 MB per station and day
- **Renewal and delay:** nrtdata folder is live
- **Old files:** archive back at least to 2013 by the folder count
- **Terms:** "Use of Canadian Geodetic Survey products and data is subject to the Open Government Licence - Canada"
- **Terms at:** `https://cacsa.nrcan.gc.ca/`
- **Use for profit:** yes, with attribution
- **Right file?:** none seen
- **Changes:** old FTP names moved to cacsa
- **Frame, epoch, units:** NAD83(CSRS) and ITRF by product
- **Traps:** robots.txt bars every program: no automatic fetch, not even of single files, until NRCan has answered.
- **Opened, and not opened:** Two listings, two headers and one FTP listing were opened before robots.txt was read; no further request was made after. **Read before its robots.txt was seen: two listings and the front page of cacsa.nrcan.gc.ca, and one file header at BKG.**

## Europe: EUREF Permanent Network (EPN)

Record `epn`, checked 2026-12-24.

- **File for 2026-12-01:** Positions (no day; solution up to week 2430): `https://epncb.oma.be/pub/product/referenceframe/C2430/EUR0OPSSNX_1996001_2026220_00U_SOL_ETRF2020.SSC` . Observations of ACOR: `https://igs.bkg.bund.de/root_ftp/EUREF/obs/2026/335/ACOR00ESP_R_20263350000_01D_30S_MO.crx.gz`
- **Login needed:** No for the files named here. The policy: "Access is provided without user registration whenever possible."
- **May a product ship it:** **Yes, with conditions.** Positions and station data: CC BY 4.0 unless the asset names CC0; the policy accepts no other licence. Give credit to the station's operator and the EPN, and say what was changed. Credit line of the policy: "<Agency> (<year>), <Title>, Retrieved <Date>, from <URL>"; with a DOI, the citation on its page.
- **What:** European reference stations: positions, logs, data.
- **Needed for:** math 01 D.5
- **Issuer:** EPN Central Bureau, Royal Observatory of Belgium
- **Original or mirror:** original
- **Address:** `https://epncb.oma.be/pub/product/referenceframe/C<WWWW>/EUR0OPSSNX_1996001_<YYYYDDD>_00U_SOL[_<ETRF>].SSC`
- **File names:** C2430 = cumulative solution up to GPS week 2430; ETRF = ETRF2000, ETRF2014, ETRF2020; <WWWW> and <YYYYDDD> belong together: week and last day of the solution. Without the ETRF part = ITRF/IGS frame. Data: `https://igs.bkg.bund.de/root_ftp/EUREF/obs/<YYYY>/<DDD>/<ssssmrccc>_R_<YYYYDDD>0000_01D_30S_MO.crx.gz` . Date, week, station and centre parts: see "Parts of a file name".
- **Example:** `https://epncb.oma.be/pub/product/referenceframe/C2430/EUR0OPSSNX_1996001_2026220_00U_SOL_ETRF2020.SSC` : 200, 374 714 bytes; and BKG ACOR00ESP day 300: 200, 2 893 360 bytes
- **How to get it:** plain HTTPS. **robots.txt of epncb.oma.be and of igs.bkg.bund.de forbids programs in the folders named here: ask both before the tool fetches by itself.**
- **Mirrors:** For positions none found; observations are only at BKG (address above). For ACOR no open server was found: it was not in the WHU listing of day 335
- **Format:** SINEX, SSC, RINEX 3 Hatanaka gzip
- **Size:** 0.4 MB positions; 3 MB per station and day
- **Renewal and delay:** cumulative solution irregular, about every 15 weeks (not verified)
- **Old files:** archive
- **Terms:** "CC BY (Attribution): Anyone may use, copy, modify, and distribute the data, including for commercial purposes, provided that appropriate credit is given to the original data provider and any modifications are clearly indicated." "EPN assets for which no explicit licence has been declared are considered to be distributed under CC BY 4.0." The only other licence the policy accepts is CC0, which asks for nothing.
- **Terms at:** `https://epncb.oma.be/_documentation/EPNDataAccessandUsePolicy_2026.pdf`
- **Use for profit:** yes, with credit
- **Right file?:** DOI per data set; No checksum file seen; compare the byte size with the server and keep your own SHA-256.
- **Changes:** policy of 2026; long names in RINEX 3
- **Frame, epoch, units:** metres, named frame and epoch
- **Traps:** The operator of a station chooses between CC BY and CC0. Where no licence is declared, CC BY 4.0 holds. No station file was opened to see whether it names one.
- **Opened, and not opened:** Policy searched for its licence rules, page and two headers read. **Read before its robots.txt was seen: one file header at epncb.oma.be/pub/ and one at BKG.**

## Australia: GNSS archive of Geoscience Australia

Record `ga-gnss`, checked 2026-12-24.

- **File for 2026-12-01:** Station 3WKB: `https://ga-gnss-data-rinex-v1.s3.amazonaws.com/public/daily/2026/335/3WKB00AUS_R_20263350000_01D_30S_MO.crx.gz` . Another station: its name cannot be built, look it up first in `https://ga-gnss-data-rinex-v1.s3.amazonaws.com/?list-type=2&prefix=public/daily/2026/335/` and add the four characters in capitals
- **Login needed:** No.
- **May a product ship it:** **Yes, with conditions.** CC BY 4.0: name Geoscience Australia and the licence. That the licence of the web site covers this bucket is our reading, not confirmed.
- **What:** Observation data of the Australian and Pacific stations.
- **Needed for:** formats 02 RINEX 3
- **Issuer:** Geoscience Australia
- **Original or mirror:** original, public bucket
- **Address:** `https://ga-gnss-data-rinex-v1.s3.amazonaws.com/public/daily/<YYYY>/<DDD>/<ssssmrccc>_<R|S>_<YYYYDDD>0000_01D_30S_MO.crx.gz`
- **File names:** <ssssmrccc>_<R|S>: take both from the list of the day, `https://ga-gnss-data-rinex-v1.s3.amazonaws.com/?list-type=2&prefix=public/daily/2026/335/` (XML, at most 1000 names per answer; add the station's four characters in capitals to the prefix to find one station). 30 s, one day per file. Date, week, station and centre parts: see "Parts of a file name".
- **Example:** `https://ga-gnss-data-rinex-v1.s3.amazonaws.com/index.html` : 200; listing of 2026/300 shows 3WKB00AUS_R_20263000000_01D_30S_MO.crx.gz
- **How to get it:** HTTPS, S3 without credentials
- **Mirrors:** IGS stations of Australia are likely at WHU too, `ftp://igs.gnsswhu.cn/pub/gps/data/daily/2026/335/26d/` (3WKB is not there)
- **Format:** RINEX 3 Hatanaka gzip
- **Size:** about 3 MB per station and day
- **Renewal and delay:** same day by the listing
- **Old files:** archive
- **Terms:** "All material on this website is licensed under the Creative Commons Attribution 4.0 International Licence" (GA site; whether it covers the bucket was not confirmed).
- **Terms at:** `https://www.ga.gov.au/copyright`
- **Use for profit:** yes, with attribution; that the licence of the web site covers this bucket is our reading, not confirmed
- **Right file?:** ETag
- **Changes:** nothing known
- **Frame, epoch, units:** GPS time
- **Traps:** R and S in the name tell the source (receiver, stream).
- **Opened, and not opened:** Listing of three files. `https://data.gnss.ga.gov.au/` is the portal.

## Real-time networks of the US states

Record `state-rtn`, checked 2026-12-24.

- **File for 2026-12-01:** No file: a live stream. Host and mount point come with the account; see the table 'State real-time networks'
- **Login needed:** Yes, in every network looked at.
- **May a product ship it:** **Does not apply.** Nothing to ship: the account belongs to the user.
- **What:** RTK corrections from state networks.
- **Needed for:** math 05 F.8, H.1; formats 02 NTRIP
- **Issuer:** state transport departments and partners
- **Original or mirror:** original
- **Address:** no common address; see the table 'State real-time networks'
- **File names:** NTRIP host, port and mount points are given after registration
- **Example:** `https://www.dot.state.mn.us/surveying/cors/mncors_faq.html` : 200; fee question answered "No."
- **How to get it:** NTRIP
- **Mirrors:** static data of many of these stations: record cors-rinex, no login
- **Format:** RTCM 3 over NTRIP
- **Size:** stream
- **Renewal and delay:** real time
- **Old files:** none
- **Terms:** Per network; Oregon: "At this time ODOT is authorizing rover accounts for ORGN rover users at no direct charge to the user."
- **Terms at:** `https://www.oregon.gov/odot/ORGN/Pages/Account-Requests.aspx`
- **Use for profit:** per network
- **Right file?:** ask the operator for frame and epoch
- **Changes:** Networks change frame when they adopt new CORS coordinates.
- **Frame, epoch, units:** frame of the base coordinates, usually NAD 83(2011) 2010.0
- **Traps:** RTCM does not carry the datum.
- **Opened, and not opened:** Pages of five states opened, two more by search extract looked at, not all fifty.

## PLSS corners and county control

Record `plss`, checked 2026-12-24.

- **File for 2026-12-01:** No day and no file: a query service. `https://gis.blm.gov/arcgis/rest/services/Cadastral/BLM_Natl_PLSS_CadNSDI/MapServer?f=pjson` lists the layers; query one as in formats 05
- **Login needed:** No. That is for the national service; state and county servers were not looked at, except one page of Utah.
- **May a product ship it:** **Depends on the file.** National set: yes, by inference (US agency); its terms were not read. State and county data: not known, the terms were not read; do not ship them.
- **What:** Township, section and corner points of the public land survey.
- **Needed for:** formats 05 CadNSDI and GCDB; math 04
- **Issuer:** US Bureau of Land Management (BLM); states; counties
- **Original or mirror:** original
- **Address:** `https://gis.blm.gov/arcgis/rest/services/Cadastral/BLM_Natl_PLSS_CadNSDI/MapServer?f=pjson`
- **File names:** layers by number, query per ArcGIS REST; states by their own sites, for example Utah
- **Example:** `https://gis.blm.gov/arcgis/rest/services/Cadastral/BLM_Natl_PLSS_CadNSDI/MapServer?f=pjson` : 200, JSON
- **How to get it:** HTTPS REST; state downloads
- **Mirrors:** `https://gis.utah.gov/products/sgid/cadastre/cadnsdi/` (200)
- **Format:** ArcGIS JSON, file geodatabase
- **Size:** per query
- **Renewal and delay:** irregular, by state
- **Old files:** current
- **Terms:** **The terms were not looked up: only headers or listings were opened.** National set: US agency. States and counties have their own.
- **Terms at:** `https://gis.blm.gov/arcgis/rest/services/Cadastral/BLM_Natl_PLSS_CadNSDI/MapServer?f=pjson`
- **Use for profit:** yes, by inference; state data: check
- **Right file?:** accuracy fields of the points (formats 05)
- **Changes:** GCDB was merged into CadNSDI
- **Frame, epoch, units:** NAD 83, degrees
- **Traps:** A GCDB coordinate is a computed position, not the corner. Never use it as control.
- **Opened, and not opened:** Service header. No national list of county control data bases was found.

# C. Satellite data

## IGS combined orbits and clocks (GPS)

Record `igs-orbits`, checked 2026-12-24.

- **File for 2026-12-01:** Final: `https://noaa-cors-pds.s3.amazonaws.com/rinex/2026/335/IGS0OPSFIN_20263350000_01D_15M_ORB.SP3.gz` ; clocks: `ftp://igs.gnsswhu.cn/pub/gps/products/2447/IGS0OPSFIN_20263350000_01D_30S_CLK.CLK.gz`
- **Login needed:** No at the mirrors given here; yes at the original (CDDIS, NASA Earthdata).
- **May a product ship it:** **Not stated by the issuer.** Cite the IGS. The issuer names no licence and says nothing on passing on: fetch at the user's computer, do not bundle until the IGS has answered. NOAA's open terms may not cover this copy of IGS work.
- **What:** Precise satellite positions and clocks: final, rapid, ultra-rapid.
- **Needed for:** math 05 B.5, I.1; formats 02 SP3, RINEX clock
- **Issuer:** IGS Analysis Center Coordinator (NASA GSFC since 2026)
- **Original or mirror:** mirrors (NOAA, WHU); the original is at CDDIS, behind a login
- **Address:** `https://noaa-cors-pds.s3.amazonaws.com/rinex/<YYYY>/<DDD>/IGS0OPS<FIN|RAP|ULT>_<YYYYDDDHHMM>_<01D|02D>_15M_ORB.SP3.gz` (orbits only) ; `ftp://igs.gnsswhu.cn/pub/gps/products/<WWWW>/IGS0OPS<FIN|RAP|ULT>_<YYYYDDDHHMM>_<01D|02D>_<15M_ORB.SP3|05M_CLK.CLK|30S_CLK.CLK>.gz`
- **File names:** WWWW = GPS week = whole weeks since 1980-01-06. HHMM = 0000 for FIN and RAP, 0000, 0600, 1200, 1800 for ULT (02D: 24 h observed, 24 h predicted). 01D for FIN and RAP, 02D for ULT. Orbits are always 15M. Clocks 05M all, 30S final satellites. Before week 2238: igsWWWWD.sp3.Z, igrWWWWD, iguWWWWD_HH (D = day of week, 0 = Sunday). Date, week, station and centre parts: see "Parts of a file name".
- **Example:** `https://noaa-cors-pds.s3.amazonaws.com/rinex/2026/300/IGS0OPSFIN_20263000000_01D_15M_ORB.SP3.gz` : in the listing: 97 375 bytes, stored 2026-12-02
- **How to get it:** HTTPS: NOAA bucket (orbits, all three kinds), BKG (rapid and ultra-rapid only at present). Anonymous FTP: WHU and ESA GSSC (all). The IGN folder of week 2440 showed no combined final. **robots.txt of igs.bkg.bund.de forbids /root_ftp/ to all programs: ask BKG before the tool fetches there by itself.**
- **Mirrors:** see the table of mirrors. Original: `https://cddis.nasa.gov/archive/gnss/products/2447/` , which did not answer us
- **Format:** SP3-c, RINEX clock, gzip
- **Size:** orbit 0.1 MB per day (36 MB a year); clocks 1.6 MB (5 min), 3.3 MB (30 s)
- **Renewal and delay:** IGS table: ultra-rapid at 03, 09, 15, 21 UTC (predicted half ~5 cm orbit, ~3 ns clock; observed half ~3 cm, ~150 ps, 3-9 h late); rapid at 17 UTC daily (~2.5 cm, ~75 ps, 17-41 h late); final every Friday (~2.5 cm, ~75 ps, 12-19 days late). These are the times of the IGS; mirrors add to them: the final of 2026-12-01 was at WHU on 18 December and on the NOAA bucket on 24 December.
- **Old files:** for ever; ultra-rapid too on the mirrors seen
- **Terms:** "By accessing data, products, and any other information from the IGS, users agree to appropriately cite and attribute these resources to providers and their sponsors". No sentence on commercial use or redistribution was found.
- **Terms at:** `https://igs.org/documents-posters/`
- **Use for profit:** not stated; citation required
- **Right file?:** Same size on two mirrors: week 2440 day 284 final orbit 97 459 bytes at WHU and at ESA. gzip carries a CRC.
- **Changes:** Long names since week 2238 (2022-11-27). Frame of orbits changes: record igs-frame. GLONASS combined products ended with week 2418. The coordinator moved from GA/MIT to NASA in 2026.
- **Frame, epoch, units:** km and microseconds, GPS time, satellite centre of mass; frame named in the header (IGc20 in October 2026)
- **Traps:** **BKG has had no final products since about week 2432** (week 2431 complete; 2434, 2438, 2440 and 2447 none), while WHU had week 2447 on 2026-12-18. On the NOAA bucket the final of day 300 appeared 2026-12-02, five weeks after the day; that of day 335 on 2026-12-24, 23 days after. Never wait on one mirror. Delays happen (IGSMAIL-8775).
- **Opened, and not opened:** Listings of BKG, WHU, ESA, NOAA; the contents of the mirrors were compared by name and size only. **Read before its robots.txt was seen: the terms sentence on igs.org, the accuracy and delay table on igs.org, and the folder lists of BKG.**

## Orbits and clocks of single analysis centres, multi-GNSS

Record `ac-orbits`, checked 2026-12-24.

- **File for 2026-12-01:** CODE: `https://zhw-b.s3.cloud.switch.ch/aiub/CODE/2026/COD0OPSFIN_20263350000_01D_05M_ORB.SP3.gz` ; ESA: `http://navigation-office.esa.int/products/gnss-products/2447/ESA0OPSFIN_20263350000_01D_05M_ORB.SP3.gz` . GFZ and JPL: no file address is known to us, only the folders under "Address"
- **Login needed:** No.
- **May a product ship it:** **Not stated by the issuer.** Cite the centre and the IGS. No centre's page read has a sentence on passing on: fetch at the user's computer, do not bundle until the centre has answered.
- **What:** Products with Galileo, GLONASS, BeiDou, QZSS; bias files that belong to them.
- **Needed for:** math 05 B.5, F.9
- **Issuer:** CODE (Bern), GFZ, ESA, JPL, CNES/GRGS, NRCan (EMR), Wuhan University (WUM)
- **Original or mirror:** CODE, ESA, GFZ, JPL: original at each centre; WHU: mirror
- **Address:** `https://zhw-b.s3.cloud.switch.ch/aiub/CODE/<YYYY>/COD0OPSFIN_<YYYYDDD>0000_01D_05M_ORB.SP3.gz` ; `http://navigation-office.esa.int/products/gnss-products/<WWWW>/ESA0OPSFIN_<YYYYDDD>0000_01D_05M_ORB.SP3.gz` ; `https://isdc-data.gfz.de/gnss/products/rapid/` ; `https://sideshow.jpl.nasa.gov/pub/JPL_GNSS_Products/Final/<YYYY>/` ; `ftp://igs.gnsswhu.cn/pub/gps/products/mgex/<WWWW>/`
- **File names:** AAA0<OPS|MGX><FIN|RAP|ULT|NRT>, AAA = COD, GFZ, ESA, JPL, GRG, EMR, WUM. MGX = all systems. Date, week, station and centre parts: see "Parts of a file name".
- **Example:** `https://zhw-b.s3.cloud.switch.ch/aiub/CODE/2026/COD0OPSFIN_20263350000_01D_05M_ORB.SP3.gz` : 200, 665 107 bytes, 2026-12-10; ESA0OPSFIN same day: 200, 964 388 bytes
- **How to get it:** HTTPS; FTP for WHU
- **Mirrors:** WHU holds all centres in one folder; `http://www.aiub.unibe.ch/download/` redirects to the CODE bucket
- **Format:** SP3, CLK, ERP, OSB.BIA, ORBEX; JPL uses its own GipsyX formats
- **Size:** orbit 0.7 to 1 MB per day; 30 s clocks 3 to 12 MB
- **Renewal and delay:** CODE final: 5 to 11 days after the day in week 2447; ESA final 4 days; ultra-rapid hours
- **Old files:** archives
- **Terms:** CODE: cite DOI 10.48350/197025 and the like (IAR_README.TXT). ESA calls its products "freely available" (page of its navigation office) and says no more there. GFZ, JPL, WHU: no licence sentence found in the listings read. As IGS contributions also: "By accessing data, products, and any other information from the IGS, users agree to appropriately cite and attribute these resources to providers and their sponsors". No sentence on commercial use or redistribution was found.
- **Terms at:** `https://www.aiub.unibe.ch/download/CODE/IAR_README.TXT` ; `https://igs.org/documents-posters/`
- **Use for profit:** not stated; citation required
- **Right file?:** WHU: MD5SUMS, SHA512SUMS in some folders.
- **Changes:** ftp.aiub.unibe.ch no longer resolves; use the web address.
- **Frame, epoch, units:** km and microseconds, GPS time, satellite centre of mass; frame named in the header
- **Traps:** Never mix the clocks of one centre with the orbits or biases of another.
- **Opened, and not opened:** Headers of CODE and ESA, listings of the others. GFZ and JPL file names below the folders not read. JPL's formats: `https://sideshow.jpl.nasa.gov/pub/JPL_GNSS_Products/` . **Read before its robots.txt was seen: the terms sentence on igs.org.**

## Real-time orbit and clock streams (IGS RTS, HAS)

Record `realtime`, checked 2026-12-24.

- **File for 2026-12-01:** No file: a live stream, `https://www.igs.org/rts/` . For a past day use the rapid orbit, record igs-orbits
- **Login needed:** Yes, a free registration.
- **May a product ship it:** **Does not apply.** Nothing to ship. The IGS states a duty to cite.
- **What:** Corrections to broadcast orbits for PPP in real time.
- **Needed for:** math 05 F.9; formats 02 RTCM, NTRIP
- **Issuer:** IGS Real-Time Service; BKG caster
- **Original or mirror:** original
- **Address:** NTRIP mount points SSRA/SSRC...; page `https://www.igs.org/rts/`
- **File names:** mount point names in the caster's source table
- **Example:** `https://www.igs.org/rts/` : 200, page
- **How to get it:** NTRIP
- **Mirrors:** Files after the event: rapid and ultra-rapid orbits without login
- **Format:** RTCM SSR
- **Size:** stream
- **Renewal and delay:** seconds
- **Old files:** WHU archives streams (IGSMAIL-8724, title only)
- **Terms:** "By accessing data, products, and any other information from the IGS, users agree to appropriately cite and attribute these resources to providers and their sponsors". No sentence on commercial use or redistribution was found.
- **Terms at:** `https://igs.org/documents-posters/`
- **Use for profit:** not stated; citation required
- **Right file?:** IOD fields
- **Changes:** temporary contact address since autumn 2026 (IGSMAIL-8782, title)
- **Frame, epoch, units:** ITRF-like, named by the stream
- **Traps:** Antenna reference: some streams give the phase centre, others the centre of mass.
- **Opened, and not opened:** Page header only. Galileo HAS by internet also needs registration; not opened. **Read before its robots.txt was seen: the page of www.igs.org (header) and the terms sentence on igs.org.**

## Broadcast ephemerides, merged daily

Record `brdc`, checked 2026-12-24.

- **File for 2026-12-01:** GPS: `https://noaa-cors-pds.s3.amazonaws.com/rinex/2026/335/brdc3350.26n.gz` ; all systems: `ftp://igs.gnsswhu.cn/pub/gps/data/daily/2026/335/26p/BRDM00DLR_S_20263350000_01D_MN.rnx.gz`
- **Login needed:** No.
- **May a product ship it:** **Depends on the file.** GPS and GLONASS files of NOAA: yes, with conditions (name NOAA as source, no hint of endorsement, do not call changed data original). Merged files of DLR, BKG and IGS: not stated by the issuer; fetch at the user's computer, do not bundle.
- **What:** Navigation messages of all satellites.
- **Needed for:** math 05 B.1 to B.4; formats 02 RINEX navigation
- **Issuer:** BKG (BRDC00WRD), DLR (BRDM00DLR, BRD400DLR), IGS (BRDC00IGS); NGS for GPS and GLONASS
- **Original or mirror:** NOAA: original of its own GPS and GLONASS files; WHU: mirror of the merged files; the originals of those are at BKG, DLR and the IGS
- **Address:** `https://noaa-cors-pds.s3.amazonaws.com/rinex/<YYYY>/<DDD>/brdc<DDD>0.<YY><n|g>.gz` (GPS, GLONASS) ; `ftp://igs.gnsswhu.cn/pub/gps/data/daily/<YYYY>/<DDD>/<YY>p/<NAME>_<R|S>_<YYYYDDD>0000_01D_MN.rnx.gz` ; `https://igs.bkg.bund.de/root_ftp/IGS/BRDC/<YYYY>/<DDD>/<NAME>_<R|S>_<YYYYDDD>0000_01D_MN.rnx.gz` (robots.txt forbids programs)
- **File names:** NAME = BRDC00WRD, BRDC00IGS or BRDM00DLR (RINEX 3) or BRD400DLR (RINEX 4). R in the name = made from receiver files, S = from real-time streams. n = GPS, g = GLONASS (RINEX 2). Date, week, station and centre parts: see "Parts of a file name".
- **Example:** `https://noaa-cors-pds.s3.amazonaws.com/rinex/2026/335/brdc3350.26n.gz` : 200, 70 600 bytes. At WHU the listing of day 335 shows BRDM00DLR_S with 1 314 345 bytes; at BKG BRDC00WRD_S of day 300 answered 200, 1 321 316 bytes
- **How to get it:** plain HTTPS. **robots.txt of igs.bkg.bund.de forbids /root_ftp/ to all programs: ask BKG before the tool fetches there by itself.**
- **Mirrors:** Each file has its own maker; copies: WHU, listing of day 335 opened: `ftp://igs.gnsswhu.cn/pub/gps/data/daily/<YYYY>/<DDD>/<YY>p/` holds BRDC00IGS_R, BRDM00DLR_S and BRD400DLR_S (BRDC00WRD not seen there); NOAA bucket for GPS and GLONASS
- **Format:** RINEX 2, 3, 4, gzip
- **Size:** 1.3 to 1.8 MB per day all systems; 0.07 MB GPS only
- **Renewal and delay:** WRD_S at the end of the day itself; others next day. ~100 cm orbit, ~5 ns clock by the IGS table
- **Old files:** for ever; NOAA's GPS file of day 300 was rewritten four days later
- **Terms:** No licence line in the files or the BKG listing. "By accessing data, products, and any other information from the IGS, users agree to appropriately cite and attribute these resources to providers and their sponsors". No sentence on commercial use or redistribution was found. NOAA copy: NOAA's sentence.
- **Terms at:** `https://igs.org/documents-posters/` ; `https://registry.opendata.aws/noaa-ncn/`
- **Use for profit:** NOAA copy: yes; the others: not stated, citation required
- **Right file?:** Check record counts and orbit size (formats 02).
- **Changes:** BKG closed FTP in October 2026.
- **Frame, epoch, units:** WGS 84(G2296) for GPS; own frames of the others; antenna phase centre
- **Traps:** The file of the current day is incomplete. Do not mix with centre-of-mass orbits.
- **Opened, and not opened:** Listing and headers; content tested by unit F2e. **Read before its robots.txt was seen: the terms sentence on igs.org, the accuracy figures on igs.org, and the folder list of BKG.**

## Antenna calibrations

Record `antex`, checked 2026-12-24.

- **File for 2026-12-01:** The release named in the orbit file of the day. The orbit file of this day was not opened; by date the release is `https://zhw-b.s3.cloud.switch.ch/aiub/BSWUSER54/REF/I20_2447.ATX` or, if the orbit names it, I20_2444.ATX in the same folder ; NGS calibrations: `https://geodesy.noaa.gov/ANTCAL/LoadFile?file=ngs20.atx`
- **Login needed:** No.
- **May a product ship it:** **Depends on the file.** NGS file: yes, by inference (US agency). IGS file, also the copy at CODE: not stated by the issuer; cite the IGS and CODE, fetch at the user's computer, do not bundle until the IGS has answered.
- **What:** Phase centre models of satellites and receiver antennas.
- **Needed for:** math 05 B.7, D.4; formats 02 ANTEX
- **Issuer:** IGS Antenna Committee; NGS
- **Original or mirror:** CODE's copy first, because it is open to us; the original is at the IGS; NGS is the original for its own calibrations
- **Address:** `https://zhw-b.s3.cloud.switch.ch/aiub/BSWUSER54/REF/I20.ATX` (newest; CODE's copy) ; `https://zhw-b.s3.cloud.switch.ch/aiub/BSWUSER54/REF/I20_<WWWW>.ATX` (fixed release) ; original `https://files.igs.org/pub/station/general/igs20_<WWWW>.atx.gz` ; NGS `https://geodesy.noaa.gov/ANTCAL/LoadFile?file=ngs20.atx`
- **File names:** WWWW = GPS week of the release, not of the survey: 2388, 2401, 2405, 2408, 2415, 2417, 2423, 2425, 2434, 2437, 2444, 2447 lie at CODE. The comment PCV: in the SP3 file names the right one; without it take the newest release not later than the week of the survey. At files.igs.org also ANTEX 2: igs20_<WWWW>_rcv.atx2.gz and _sat.atx2.gz. Old releases: folder pcv_archive. Date, week, station and centre parts: see "Parts of a file name".
- **Example:** `https://zhw-b.s3.cloud.switch.ch/aiub/BSWUSER54/REF/I20.ATX` : in the folder listing: 61 594 647 bytes, 2026-12-15, stored together with the release 2447 of CODE's own antenna file. The original igs20.atx.gz answered 200, 7 795 721 bytes, 2026-11-30 (week 2447)
- **How to get it:** plain HTTPS
- **Mirrors:** CODE (above): likely the same as the IGS file, not compared; the unpacked size agrees to the megabyte (59 MiB = 61.6 MB). NGS for its own calibrations
- **Format:** ANTEX 1.4, 2.0; gzip
- **Size:** 61.6 MB at CODE, not packed; 7.8 MB packed at the IGS
- **Renewal and delay:** every few weeks (twelve releases at CODE in 2026, see File names)
- **Old files:** CODE keeps fixed releases since week 2388; the IGS keeps pcv_archive
- **Terms:** "By accessing data, products, and any other information from the IGS, users agree to appropriately cite and attribute these resources to providers and their sponsors". No sentence on commercial use or redistribution was found. The ANTEX 2.0 format text is CC BY 4.0 (formats 02); no licence for the data was found. NGS file: US agency.
- **Terms at:** `https://igs.org/documents-posters/` ; `https://geodesy.noaa.gov/ANTCAL/`
- **Use for profit:** not stated; citation required; NGS file: yes, by inference
- **Right file?:** Release name in the header must equal the PCV comment of the SP3 file.
- **Changes:** igs05, igs08, igs14, igs20: one per frame. IGSMAIL-8787 names the November release 'IGS20_2467' in its text; the files say 2447.
- **Frame, epoch, units:** mm; north, east, up
- **Traps:** Week 2444 changed GPS, BeiDou and QZSS satellite offsets: use the release named in the orbit file. Antenna names are 20 characters with radome.
- **Opened, and not opened:** Headers, listing and mails. **Read before its robots.txt was seen: the terms sentence on igs.org and the folder list of files.igs.org.**

## IGS satellite metadata

Record `sat-meta`, checked 2026-12-24.

- **File for 2026-12-01:** No day (holds the history): `https://files.igs.org/pub/station/general/igs_satellite_metadata.snx`
- **Login needed:** No.
- **May a product ship it:** **Not stated by the issuer.** Cite the IGS. The issuer names no licence and says nothing on passing on: fetch at the user's computer, do not bundle until the IGS has answered.
- **What:** PRN to satellite number, block, mass, power, dates.
- **Needed for:** math 05 B.7
- **Issuer:** IGS
- **Original or mirror:** original
- **Address:** `https://files.igs.org/pub/station/general/igs_satellite_metadata.snx`
- **File names:** fixed release: igs_satellite_metadata_<WWWW>.snx; old ones in old_sat_meta/
- **Example:** `https://files.igs.org/pub/station/general/igs_satellite_metadata.snx` : 200, 280 153 bytes, 2026-12-11
- **How to get it:** plain HTTPS
- **Mirrors:** none found
- **Format:** SINEX blocks
- **Size:** 0.3 MB
- **Renewal and delay:** on each constellation change
- **Old files:** old_sat_meta
- **Terms:** "By accessing data, products, and any other information from the IGS, users agree to appropriately cite and attribute these resources to providers and their sponsors". No sentence on commercial use or redistribution was found.
- **Terms at:** `https://igs.org/documents-posters/`
- **Use for profit:** not stated; citation required
- **Right file?:** The current file has no week in its name: compare size and date. Fixed releases have it
- **Changes:** PRNs are reused: R01, R10, R26, R28 changed satellites in November 2026.
- **Frame, epoch, units:** SI units
- **Traps:** Always look up PRN with a date.
- **Opened, and not opened:** Header and mails. **Read before its robots.txt was seen: the terms sentence on igs.org and the file header at files.igs.org.**

## Code and phase biases (DCB, OSB)

Record `biases`, checked 2026-12-24.

- **File for 2026-12-01:** CODE: `https://zhw-b.s3.cloud.switch.ch/aiub/CODE/2026/COD0OPSFIN_20263350000_01D_01D_OSB.BIA.gz`
- **Login needed:** No at the servers given here; yes at CDDIS.
- **May a product ship it:** **Not stated by the issuer.** Cite CODE (DOI in `https://www.aiub.unibe.ch/download/CODE/IAR_README.TXT` ) and the IGS; fetch at the user's computer, do not bundle until the centre has answered.
- **What:** Differential and observable-specific signal biases.
- **Needed for:** math 05 B.4, F.9; formats 02 Bias-SINEX
- **Issuer:** CODE, GFZ, CAS and others
- **Original or mirror:** CODE: original of its own files; WHU: mirror of the others
- **Address:** `https://zhw-b.s3.cloud.switch.ch/aiub/CODE/<YYYY>/COD0OPSFIN_<YYYYDDD>0000_01D_01D_OSB.BIA.gz` ; `https://zhw-b.s3.cloud.switch.ch/aiub/CODE/CODE.BIA` ; `ftp://igs.gnsswhu.cn/pub/gps/products/mgex/dcb/<YYYY>/<AAA>0<OPS|MGX>RAP_<YYYYDDD>0000_01D_01D_DCB.BIA.gz`
- **File names:** AAA = GFZ, CAS; which of OPS and MGX exists, the folder list shows. Monthly P1P2 of CODE at BKG: p1p2<YY><MM>.dcb.Z (MM = month). Date, week, station and centre parts: see "Parts of a file name".
- **Example:** `https://zhw-b.s3.cloud.switch.ch/aiub/CODE/2026/COD0OPSFIN_20263350000_01D_01D_OSB.BIA.gz` : 200, 135 221 bytes; CODE.BIA 200, 42 363 bytes, updated the same day
- **How to get it:** HTTPS; FTP at WHU. **robots.txt of igs.bkg.bund.de forbids /root_ftp/ to all programs: ask BKG before the tool fetches there by itself.**
- **Mirrors:** WHU (daily files); `https://igs.bkg.bund.de/root_ftp/IGS/products/dcb/` (monthly files of CODE)
- **Format:** Bias-SINEX, Bernese DCB; gzip or .Z
- **Size:** 0.01 to 0.14 MB per day
- **Renewal and delay:** daily; final with the orbits
- **Old files:** archive
- **Terms:** CODE: cite its DOI. Others: "By accessing data, products, and any other information from the IGS, users agree to appropriately cite and attribute these resources to providers and their sponsors". No sentence on commercial use or redistribution was found.
- **Terms at:** `https://www.aiub.unibe.ch/download/CODE/IAR_README.TXT` ; `https://igs.org/documents-posters/`
- **Use for profit:** not stated; citation required
- **Right file?:** MD5SUMS, SHA512SUMS in WHU's dcb folder
- **Changes:** DCB gave way to OSB
- **Frame, epoch, units:** nanoseconds
- **Traps:** Sign and reference signals belong to the clock product used.
- **Opened, and not opened:** Headers and listings. **Read before its robots.txt was seen: the terms sentence on igs.org and the folder list of BKG.**

## Ionosphere maps

Record `ionex`, checked 2026-12-24.

- **File for 2026-12-01:** CODE: `https://zhw-b.s3.cloud.switch.ch/aiub/CODE/2026/COD0OPSFIN_20263350000_01D_01H_GIM.INX.gz` ; IGS combined: `ftp://igs.gnsswhu.cn/pub/gps/products/ionex/2026/335/IGS0OPSFIN_20263350000_01D_02H_GIM.INX.gz`
- **Login needed:** No at the servers given here; yes at CDDIS.
- **May a product ship it:** **Not stated by the issuer.** Cite the IGS. The issuer names no licence and says nothing on passing on: fetch at the user's computer, do not bundle until the IGS has answered. For CODE's own maps cite CODE too.
- **What:** Global maps of electron content.
- **Needed for:** math 05 C.4; formats 02 IONEX
- **Issuer:** IGS and centres (CODE, ESA, JPL, UPC, NRCan)
- **Original or mirror:** CODE: original of its own maps; WHU: mirror of the IGS and other maps
- **Address:** `ftp://igs.gnsswhu.cn/pub/gps/products/ionex/<YYYY>/<DDD>/<AAA>0OPS<FIN|RAP>_<YYYYDDD>0000_01D_<01H|02H>_GIM.INX.gz` ; `https://zhw-b.s3.cloud.switch.ch/aiub/CODE/<YYYY>/COD0OPSFIN_<YYYYDDD>0000_01D_01H_GIM.INX.gz`
- **File names:** step 02H for IGS, 01H for COD; the folder list shows the others. AAA = IGS, COD, ESA, JPL, EMR, UPC; P0D, P1D = predictions. Old: igsgDDD0.YYi.Z. Date, week, station and centre parts: see "Parts of a file name".
- **Example:** `https://zhw-b.s3.cloud.switch.ch/aiub/CODE/2026/COD0OPSFIN_20263350000_01D_01H_GIM.INX.gz` : 200, 305 648 bytes; the same size at WHU
- **How to get it:** HTTPS; FTP
- **Mirrors:** WHU, CODE, `https://isdc-data.gfz.de/gnss/products/iono/` . The GFZ folder holds GFZ's own maps
- **Format:** IONEX 1.0, gzip
- **Size:** 0.1 to 0.3 MB per day
- **Renewal and delay:** rapid < 24 h (2-9 TECU), final ~11 days (2-8 TECU) by the IGS table
- **Old files:** archive
- **Terms:** "By accessing data, products, and any other information from the IGS, users agree to appropriately cite and attribute these resources to providers and their sponsors". No sentence on commercial use or redistribution was found.
- **Terms at:** `https://igs.org/documents-posters/`
- **Use for profit:** not stated; citation required
- **Right file?:** MD5SUMS and SHA512SUMS in the WHU day folder; CODE file has equal size on two servers
- **Changes:** long names; the switch for CODE's predictions was in 2026 (IGSMAIL-8739, title)
- **Frame, epoch, units:** 0.1 TECU by exponent, shell 450 km
- **Traps:** Grid 2.5° x 5°; read the exponent.
- **Opened, and not opened:** Listing of day 335 and one header. **Read before its robots.txt was seen: the terms sentence on igs.org and the delay table on igs.org.**

## Troposphere: VMF3, VMF1, GPT3

Record `vmf`, checked 2026-12-24.

- **File for 2026-12-01:** Grid at 00 UTC: `https://vmf.geo.tuwien.ac.at/trop_products/GRID/1x1/VMF3/VMF3_OP/2026/VMF3_20261201.H00` ; GNSS stations: `https://vmf.geo.tuwien.ac.at/trop_products/GNSS/VMF3/VMF3_OP/daily/2026/2026335.vmf3_g`
- **Login needed:** No for operational products; yes for current forecasts.
- **May a product ship it:** **Depends on the file.** Operational products (the files named above) older than 24 hours: yes, with conditions (CC BY 4.0: name the VMF Data Server, doi 10.17616/R3RD2H, and ECMWF). The same files in their first 24 hours: the terms name only older data, so not stated by the issuer. Current forecasts: no ("non-commercial, scientific use only"). GPT3 grid and code: not stated by the issuer apart from "free of charge".
- **What:** Mapping functions and zenith delays from weather models; the empirical GPT3 grid.
- **Needed for:** math 05 C.6, C.7
- **Issuer:** TU Wien
- **Original or mirror:** original
- **Address:** `https://vmf.geo.tuwien.ac.at/trop_products/GRID/1x1/VMF3/VMF3_OP/<YYYY>/VMF3_<YYYYMMDD>.H<00|06|12|18>` ; `https://vmf.geo.tuwien.ac.at/trop_products/GNSS/VMF3/VMF3_OP/daily/<YYYY>/<YYYYDDD>.vmf3_g` ; `https://vmf.geo.tuwien.ac.at/codes/gpt3_1.grd`
- **File names:** .H00, .H06, .H12, .H18 = hour UTC, four files a day; station files one per day. Date, week, station and centre parts: see "Parts of a file name".
- **Example:** `https://vmf.geo.tuwien.ac.at/trop_products/GRID/1x1/VMF3/VMF3_OP/2026/VMF3_20261027.H00` : 200, 3 434 750 bytes; station file 2026300.vmf3_g 200, 217 136 bytes
- **How to get it:** plain HTTPS
- **Mirrors:** GFZ publishes its own VMF1 (folder on its FTP server, not opened)
- **Format:** text, not compressed
- **Size:** 3.4 MB per epoch (5 GB a year); station file 0.2 MB per day; gpt3_1.grd 28.6 MB (5° grid is smaller)
- **Renewal and delay:** next day about 17:30 UTC
- **Old files:** archive
- **Terms:** "The use of all products provided on this server is free of charge." Operational data older than 24 hours are CC BY 4.0: "These products may be used commercially, subject to attribution." Forecast-based models are "password protected and for non-commercial, scientific use only".
- **Terms at:** `https://vmf.geo.tuwien.ac.at/terms.html`
- **Use for profit:** yes for operational products older than 24 hours; **no for current forecast products**; GPT3 not stated apart
- **Right file?:** No checksum file seen; compare the byte size with the server and keep your own SHA-256.
- **Changes:** VMF1 and VMF3 differ in coefficients and grid
- **Frame, epoch, units:** metres; ellipsoidal grid heights in a separate file
- **Traps:** Grid values belong to the grid's own height.
- **Opened, and not opened:** Terms read; three headers.

## Ocean tide loading

Record `otl`, checked 2026-12-24.

- **File for 2026-12-01:** No day. Station list of CODE: `https://www.aiub.unibe.ch/download/BSWUSER54/REF/FES2014b.BLQ` . Other stations: the form at `http://holt.oso.chalmers.se/loading/`
- **Login needed:** No; the form sends its result to an e-mail address.
- **May a product ship it:** **Not stated by the issuer.** Ask Onsala, and CODE for its file; cite both.
- **What:** Amplitudes and phases of 11 tides per station.
- **Needed for:** math 05 D.3; formats 02 BLQ
- **Issuer:** Onsala Space Observatory (Chalmers); CODE for a ready station list
- **Original or mirror:** Onsala: original service; the CODE file: CODE's own station list
- **Address:** `http://holt.oso.chalmers.se/loading/` ; `https://www.aiub.unibe.ch/download/BSWUSER54/REF/FES2014b.BLQ`
- **File names:** web form per station; the CODE file holds its stations
- **Example:** `https://www.aiub.unibe.ch/download/BSWUSER54/REF/FES2014b.BLQ` : 200 after a redirect to `https://zhw-b.s3.cloud.switch.ch/aiub/BSWUSER54/REF/FES2014b.BLQ` , 827 424 bytes
- **How to get it:** HTTPS file; web form that sends results by e-mail
- **Mirrors:** no gridded coefficient set was found that may be fetched freely
- **Format:** BLQ text
- **Size:** 0.8 MB
- **Renewal and delay:** file of 2026-08-20; static by nature
- **Old files:** nothing known
- **Terms:** No licence sentence on Onsala's page, which was read. CODE asks for citation of its products (IAR_README.TXT); nothing on this file was found.
- **Terms at:** `http://holt.oso.chalmers.se/loading/`
- **Use for profit:** not stated
- **Right file?:** Model name in the file (FES2014b).
- **Changes:** models FES2004, FES2014b; a corrected FES2014b was announced by the IGS coordinator's page
- **Frame, epoch, units:** metres, degrees; order up, west, south
- **Traps:** Centre-of-mass correction must match the orbits.
- **Opened, and not opened:** Onsala's page read, header of the CODE file. Needed only for long lines and coasts (math 05 D.3).

## Earth orientation: Bulletins A and B, finals, C04

Record `eop`, checked 2026-12-24.

- **File for 2026-12-01:** The file holds all days around now: `https://maia.usno.navy.mil/ser7/finals2000A.daily` ; days since 1962: `https://hpiers.obspm.fr/iers/eop/eopc04/eopc04.1962-now`
- **Login needed:** No.
- **May a product ship it:** **Depends on the file.** USNO files (maia): yes, by inference (US agency). Files of the IERS data centre and Paris Observatory: not known, their terms were not read; do not bundle.
- **What:** Pole position, UT1-UTC, predictions.
- **Needed for:** math 01 F.3; math 05 D.3
- **Issuer:** IERS (USNO for A, Paris Observatory for B and C04)
- **Original or mirror:** original
- **Address:** `https://maia.usno.navy.mil/ser7/finals2000A.daily` ; `https://datacenter.iers.org/data/9/finals2000A.all` ; `https://hpiers.obspm.fr/iers/eop/eopc04/eopc04.1962-now` ; `https://hpiers.obspm.fr/iers/bul/bulb_new/bulletinb.dat` ; `https://datacenter.iers.org/data/latestVersion/bulletinA.txt`
- **File names:** fixed names, content changes
- **Example:** `https://maia.usno.navy.mil/ser7/finals2000A.daily` : 200, 34 028 bytes, 2026-12-23
- **How to get it:** plain HTTPS
- **Mirrors:** the IERS data centre and USNO carry the same series; IGS ERP files with the orbits
- **Format:** fixed-column text (record layout: IERS)
- **Size:** daily 34 KB; finals2000A.all 3.8 MB; C04 5.2 MB
- **Renewal and delay:** daily (USNO), weekly on Thursday (Bulletin A), monthly (B), C04 daily to weekly
- **Old files:** complete series since 1962 or 1973 in one file
- **Terms:** USNO: no sentence in the one file read. IERS and Paris Observatory: not looked up, except one guessed page that answered 404.
- **Terms at:** `https://maia.usno.navy.mil/ser7/ser7.dat`
- **Use for profit:** USNO files: yes, by inference; the others: not known
- **Right file?:** flags I (observed) and P (predicted) in each line
- **Changes:** C04 series 14 became 20 with ITRF2020
- **Frame, epoch, units:** arc-seconds, seconds of time; ITRF pole
- **Traps:** A name with 'latestVersion' once answered 404 for finals2000A.all: use the numbered path.
- **Opened, and not opened:** Headers. IGS products contain what a baseline needs, so this set is optional for survey work.

## Leap seconds (IERS Bulletin C)

Record `leap`, checked 2026-12-24.

- **File for 2026-12-01:** No day (whole history): `https://hpiers.obspm.fr/iers/bul/bulc/Leap_Second.dat`
- **Login needed:** No.
- **May a product ship it:** **Not stated by the issuer.** The dates of the leap seconds are facts and may be typed into the program (our reading); the file itself: fetch it.
- **What:** UTC minus TAI table and announcements.
- **Needed for:** math 01 F.1
- **Issuer:** IERS Earth Orientation Centre, Paris Observatory
- **Original or mirror:** original
- **Address:** `https://hpiers.obspm.fr/iers/bul/bulc/Leap_Second.dat`
- **File names:** fixed name; `https://datacenter.iers.org/data/latestVersion/bulletinC.txt` for the text
- **Example:** `https://hpiers.obspm.fr/iers/bul/bulc/Leap_Second.dat` : 200, 1 352 bytes, 2026-07-06; line "File expires on 28 June 2027"
- **How to get it:** plain HTTPS
- **Mirrors:** `https://data.iana.org/time-zones/data/leap-seconds.list`
- **Format:** text
- **Size:** 1.4 KB
- **Renewal and delay:** twice a year, January and July
- **Old files:** whole history in the file
- **Terms:** None in the file itself; the pages of the observatory were not read.
- **Terms at:** `https://hpiers.obspm.fr/iers/bul/bulc/Leap_Second.dat`
- **Use for profit:** not stated; facts
- **Right file?:** Expiry date in the file.
- **Changes:** 37 s since 2017-01-01
- **Frame, epoch, units:** seconds, MJD
- **Traps:** Refuse a table past its expiry date, or warn.
- **Opened, and not opened:** Expiry line read.

## Planetary ephemerides (JPL DE440)

Record `jpl-de`, checked 2026-12-24.

- **File for 2026-12-01:** No day (1849 to 2150): `https://ssd.jpl.nasa.gov/ftp/eph/planets/bsp/de440s.bsp`
- **Login needed:** No.
- **May a product ship it:** **Not stated by the issuer.** Not needed for survey work.
- **What:** Sun and Moon for solid tides.
- **Needed for:** math 05 D.1, D.2
- **Issuer:** NASA JPL
- **Original or mirror:** original
- **Address:** `https://ssd.jpl.nasa.gov/ftp/eph/planets/bsp/de440s.bsp` ; `https://ssd.jpl.nasa.gov/ftp/eph/planets/ascii/de440/`
- **File names:** deNNN; s = short span (1849 to 2150)
- **Example:** `https://ssd.jpl.nasa.gov/ftp/eph/planets/bsp/de440s.bsp` : 200, 32 726 016 bytes, 2020-12-22
- **How to get it:** plain HTTPS
- **Mirrors:** `https://naif.jpl.nasa.gov/pub/naif/generic_kernels/spk/planets/de440s.bsp` (same size)
- **Format:** SPK binary; ASCII
- **Size:** 32.7 MB
- **Renewal and delay:** static
- **Old files:** permanent
- **Terms:** No licence sentence on the export page `https://ssd.jpl.nasa.gov/planets/eph_export.html` .
- **Terms at:** `https://ssd.jpl.nasa.gov/planets/eph_export.html`
- **Use for profit:** not stated
- **Right file?:** two servers, equal size
- **Changes:** DE405, DE421, DE430, DE440
- **Frame, epoch, units:** km, TDB, ICRF
- **Traps:** none for survey work
- **Opened, and not opened:** Headers. The low-precision series of math 05 D.2 is enough (under 0.01 mm in 100 km), so do not ship it.

## Solar flux and geomagnetic activity

Record `spaceweather`, checked 2026-12-24.

- **File for 2026-12-01:** No day (whole series): `https://services.swpc.noaa.gov/json/solar-cycle/observed-solar-cycle-indices.json`
- **Login needed:** No.
- **May a product ship it:** **Yes, by inference.** Work of a US agency; its terms were not read.
- **What:** Solar activity by month (sunspot number, F10.7), for planning.
- **Needed for:** math 05 C.3, H.4
- **Issuer:** NOAA Space Weather Prediction Center
- **Original or mirror:** original
- **Address:** `https://services.swpc.noaa.gov/json/solar-cycle/observed-solar-cycle-indices.json`
- **File names:** fixed names
- **Example:** `https://services.swpc.noaa.gov/json/solar-cycle/observed-solar-cycle-indices.json` : 200, 512 758 bytes, 2026-12-24
- **How to get it:** plain HTTPS
- **Mirrors:** none needed
- **Format:** JSON
- **Size:** 0.5 MB
- **Renewal and delay:** monthly values; page touched daily
- **Old files:** whole series
- **Terms:** **The terms were not looked up: only headers or listings were opened.** US agency.
- **Terms at:** `https://www.swpc.noaa.gov/products/27-day-outlook-107-cm-radio-flux-and-geomagnetic-indices`
- **Use for profit:** yes, by inference
- **Right file?:** none
- **Changes:** nothing known
- **Frame, epoch, units:** solar flux units
- **Traps:** The names of the fields were not checked: only the header was opened. No processing step of the baseline processor needs it.
- **Opened, and not opened:** Header only.

## Constellation status, NANU, almanacs

Record `constellation`, checked 2026-12-24.

- **File for 2026-12-01:** Newest GPS almanac: `https://www.navcen.uscg.gov/sites/default/files/gps/almanac/current_yuma.alm` . Past day: `https://celestrak.org/GPS/almanac/Yuma/2026/almanac.yuma.week0399.147456.txt` (several per week; for another day look the name up on the year page `https://celestrak.org/GPS/almanac/Yuma/2026/` )
- **Login needed:** No.
- **May a product ship it:** **Depends on the file.** US almanac: yes, by inference (US agency), but it ages in days, so fetch it. European, Russian and Japanese status pages: not known, their terms were not read; do not ship.
- **What:** Outages, health, planned manoeuvres.
- **Needed for:** math 05 H.4; formats 02 YUMA, SEM
- **Issuer:** US Coast Guard NAVCEN; EUSPA; Roscosmos IAC; Cabinet Office Japan
- **Original or mirror:** original
- **Address:** `https://www.navcen.uscg.gov/sites/default/files/gps/almanac/current_yuma.alm` ; past almanacs `https://celestrak.org/GPS/almanac/Yuma/2026/` ; `https://www.navcen.uscg.gov/gps-constellation` ; `https://www.gsc-europa.eu/system-service-status/constellation-information` ; `https://glonass-iac.ru/en/sostavOG/` ; `https://qzss.go.jp/en/`
- **File names:** The Coast Guard file is always the newest. Past days: the year page at CelesTrak links files named almanac.yuma.week<WWWW>.<SSSSSS>.txt (WWWW = GPS week modulo 1024, SSSSSS = time of applicability in seconds of the week); 2026-12-01 is in week 0399 (2447 - 2048), take the name from the page. Notices: `https://celestrak.org/GPS/NANU/2026/` , files nanu.<YYYYNNN>.txt with a running number NNN.
- **Example:** `https://www.navcen.uscg.gov/sites/default/files/gps/almanac/current_yuma.alm` : 200, 19 008 bytes, 2026-12-24
- **How to get it:** HTTPS
- **Mirrors:** `https://celestrak.org/GPS/NANU/` (copy)
- **Format:** YUMA text, HTML
- **Size:** 19 KB
- **Renewal and delay:** almanac daily; NANU on event
- **Old files:** CelesTrak has a page per year for almanacs and NANU; the Coast Guard page links its own archive (not opened)
- **Terms:** **The terms were not looked up: only headers or listings were opened.** Coast Guard: US agency. The others: unknown.
- **Terms at:** `https://www.navcen.uscg.gov/gps-nanus-almanacs-opsadvisories-sof`
- **Use for profit:** US files: yes, by inference; European, Russian and Japanese pages: not known, terms not read
- **Right file?:** none
- **Changes:** Coast Guard pages answered 403 to an earlier unit, 200 to header requests in this one
- **Frame, epoch, units:** almanac units: formats 02
- **Traps:** Week number rolls over at 1024. A satellite marked unhealthy in the navigation file must be left out whatever these pages say. celestrak.org bars the crawler ClaudeBot by name in robots.txt.
- **Opened, and not opened:** Headers of all pages. BeiDou status: no page tried. **Read before its robots.txt was seen: the almanac and NANU year pages of celestrak.org.**

# D. Other data

## World Magnetic Model 2025

Record `wmm`, checked 2026-12-24.

- **File for 2026-12-01:** No day (2025.0 to 2030.0): `https://www.ncei.noaa.gov/sites/default/files/2024-12/WMM2025COF.zip`
- **Login needed:** No.
- **May a product ship it:** **Yes.** Public domain. Requested, not required for the file alone: the notice that it is US government material (17 U.S.C. 403).
- **What:** Declination today.
- **Needed for:** math 01 G.4
- **Issuer:** NOAA NCEI and BGS for NGA and UK DGC
- **Original or mirror:** original
- **Address:** `https://www.ncei.noaa.gov/sites/default/files/2024-12/WMM2025COF.zip`
- **File names:** fixed for this edition
- **Example:** `https://www.ncei.noaa.gov/sites/default/files/2024-12/WMM2025COF.zip` : 200, 42 887 bytes, 2024-12-16
- **How to get it:** plain HTTPS
- **Mirrors:** none needed
- **Format:** text .COF in zip
- **Size:** 43 KB
- **Renewal and delay:** every 5 years; "the current model expires on December 31, 2029"
- **Old files:** old editions at NCEI
- **Terms:** "The WMM source code is in the public domain and not licensed or under copyright. The information and software may be used freely by the public." A notice of the government material is asked for (17 U.S.C. 403).
- **Terms at:** `https://www.ncei.noaa.gov/products/world-magnetic-model`
- **Use for profit:** yes
- **Right file?:** published test values, math 01 G.4
- **Changes:** WMM2020 had an out-of-cycle predecessor (WMM2015v2)
- **Frame, epoch, units:** nT, nT per year; epoch 2025.0; WGS 84
- **Traps:** Refuse dates outside 2025.0 to 2030.0.
- **Opened, and not opened:** Header and page.

## IGRF-14

Record `igrf`, checked 2026-12-24.

- **File for 2026-12-01:** No day (1900 to 2030): `https://www.ngdc.noaa.gov/IAGA/vmod/coeffs/igrf14coeffs.txt`
- **Login needed:** No.
- **May a product ship it:** **Not stated by the issuer.** The page's public domain sentence is about the software only. The model is by the IAGA working group, not by a US agency alone; no sentence on the coefficients was found. Ask NOAA NCEI or IAGA, or use WMM2025 for present dates.
- **What:** Main field 1900 to 2030.
- **Needed for:** math 01 G.4 (old bearings)
- **Issuer:** IAGA; served by NOAA NCEI
- **Original or mirror:** original server of the working group
- **Address:** `https://www.ngdc.noaa.gov/IAGA/vmod/coeffs/igrf14coeffs.txt`
- **File names:** igrfNNcoeffs.txt
- **Example:** `https://www.ngdc.noaa.gov/IAGA/vmod/coeffs/igrf14coeffs.txt` : 200, 42 411 bytes, 2024-11-18
- **How to get it:** plain HTTPS
- **Mirrors:** none needed
- **Format:** text table
- **Size:** 42 KB
- **Renewal and delay:** every 5 years
- **Old files:** old generations: `https://ngdc.noaa.gov/IAGA/vmod/igrf_old_models.html` (from a search, not opened)
- **Terms:** For the Geomag program: "The software code is in the public domain and not licensed or under copyright." For the coefficients no separate sentence was found.
- **Terms at:** `https://www.ncei.noaa.gov/products/international-geomagnetic-reference-field`
- **Use for profit:** not stated for the coefficients; software: public domain
- **Right file?:** generation number
- **Changes:** definitive (DGRF) values change only for the last epochs
- **Frame, epoch, units:** nT; linear between 5-year epochs
- **Traps:** Before 1900 use gufm1.
- **Opened, and not opened:** Header and page.

## Historic field model gufm1

Record `gufm1`, checked 2026-12-24.

- **File for 2026-12-01:** No value for this day: the model covers 1590 to 1990. **No file address is known to us.** A person uses the download link on `https://geomag.colorado.edu/node/669`
- **Login needed:** Not known: the page shows no login, but the file was not fetched.
- **May a product ship it:** **No.** The university offers it with the author's permission and names no licence: not before the author agrees.
- **What:** Declination 1590 to 1990 for old deeds.
- **Needed for:** math 01 G.4
- **Issuer:** Jackson, Jonkers and Walker (2000)
- **Original or mirror:** copy by the University of Colorado with the author's permission
- **Address:** `https://geomag.colorado.edu/node/669`
- **File names:** download link on the page; the page's own link `https://geomag.colorado.edu/gufm1.html` answers 404
- **Example:** `https://geomag.colorado.edu/node/669` : 200, page read; file 0.73 MB by a search extract, not fetched
- **How to get it:** HTTPS page
- **Mirrors:** NOAA's calculator uses it: `https://www.ngdc.noaa.gov/geomag/calculators/magcalc.shtml`
- **Format:** text, "spherical harmonic coefficients" by the page; layout not read
- **Size:** 0.73 MB
- **Renewal and delay:** static
- **Old files:** unknown
- **Terms:** "we have the model available for download and use on this page ... with permission from the model owner, Prof. Dr. Andrew Jackson". No licence.
- **Terms at:** `https://geomag.colorado.edu/node/669`
- **Use for profit:** no, not before the author agrees
- **Right file?:** compare with NOAA's calculator
- **Changes:** NOAA blends gufm1 into IGRF between 1890 and 1900
- **Frame, epoch, units:** nT at the core or Earth radius: read the paper
- **Traps:** Declination before 1900 is uncertain by a degree and more in the interior; a local record is better.
- **Opened, and not opened:** Page only. Two guessed other places failed. Other model COV-OBS: server did not answer.

## USGS 3DEP elevation and lidar

Record `3dep`, checked 2026-12-24.

- **File for 2026-12-01:** No day. 1/3 arc-second tile with north-west corner 31 N 92 W: `https://prd-tnm.s3.amazonaws.com/StagedProducts/Elevation/13/TIFF/current/n31w092/USGS_13_n31w092.tif` . 1 m grids and lidar have no rule by place: the project name must be found first, from the folder list of the bucket
- **Login needed:** No.
- **May a product ship it:** **Yes.** Public domain, "There are no restrictions". Requested, not required: the statement "Data available from U.S. Geological Survey, National Geospatial Program."
- **What:** Terrain grids and point clouds of the US.
- **Needed for:** math 06; formats 05 3DEP, 04 LAS
- **Issuer:** US Geological Survey
- **Original or mirror:** original on public buckets
- **Address:** `https://prd-tnm.s3.amazonaws.com/StagedProducts/Elevation/13/TIFF/current/<nYYwXXX>/USGS_13_<nYYwXXX>.tif` ; `https://prd-tnm.s3.amazonaws.com/StagedProducts/Elevation/1m/Projects/<project>/` ; `https://s3-us-west-2.amazonaws.com/usgs-lidar-public/<project>/ept.json`
- **File names:** nYYwXXX = latitude and longitude of the north-west corner of the 1° tile; <project> = folder names, to be listed first; folder 13 = 1/3 arc-second, 1 = 1 arc-second, 1m, LPC = lidar
- **Example:** `https://prd-tnm.s3.amazonaws.com/StagedProducts/Elevation/13/TIFF/current/n31w092/USGS_13_n31w092.tif` : 200, 523 223 970 bytes, 2026-03-18; IA_FullState/ept.json 200, 2 507 bytes
- **How to get it:** HTTPS with ranges, S3; the search API `https://tnmaccess.nationalmap.gov/api/v1/products` refused a header request (403)
- **Mirrors:** NOAA coastal lidar: `https://noaa-nos-coastal-lidar-pds.s3.amazonaws.com/laz/index.html`
- **Format:** Cloud optimised GeoTIFF, LAZ, EPT
- **Size:** 0.5 GB per 1° tile; lidar GB per project: read by range
- **Renewal and delay:** by project
- **Old files:** 'historical' versions exist for the grids (not checked)
- **Terms:** "Map services and data downloaded from The National Map are free and in the public domain. There are no restrictions; however, we request that the following acknowledgment statement of the originating agency be included": "Data available from U.S. Geological Survey, National Geospatial Program."
- **Terms at:** `https://www.usgs.gov/faqs/what-are-terms-uselicensing-map-services-and-data-national-map`
- **Use for profit:** yes
- **Right file?:** ETag, date
- **Changes:** bare 'NED' names became USGS_13_
- **Frame, epoch, units:** NAD 83, NAVD 88 metres; lidar in EPT often in Web Mercator
- **Traps:** EPT coordinates may be EPSG:3857: heights in metres, plane distances scaled. Not survey control.
- **Opened, and not opened:** Listings and headers. The API answered GET requests of unit F2c; we did not try again.

## NAIP imagery

Record `naip`, checked 2026-12-24.

- **File for 2026-12-01:** No day (one flight every few years). **No file address is known to us.** Look the image up in the catalogue, `https://planetarycomputer.microsoft.com/api/stac/v1/collections/naip` (its answer links to the images); the AWS buckets are the second way, with a billed account
- **Login needed:** Yes for the AWS buckets (an account that is billed); not known for images at Planetary Computer.
- **May a product ship it:** **Yes, with conditions.** "Public Domain with Attribution": name the USDA.
- **What:** Aerial images 0.3 to 1 m as a check.
- **Needed for:** formats 04
- **Issuer:** USDA; copies by Esri and Microsoft
- **Original or mirror:** mirror
- **Address:** `s3://naip-analytic/` and `s3://naip-source/` ; `https://planetarycomputer.microsoft.com/api/stac/v1/collections/naip`
- **File names:** not known; look the image up in the catalogue
- **Example:** `https://registry.opendata.aws/naip/` : 200, page read; the STAC collection answered GET with 200; the USDA image service did not answer
- **How to get it:** S3 requester pays; STAC API
- **Mirrors:** none tested without an account
- **Format:** GeoTIFF, MRF
- **Size:** hundreds of MB per quarter quad
- **Renewal and delay:** each state every 2 to 3 years
- **Old files:** archive
- **Terms:** "Public Domain with Attribution"
- **Terms at:** `https://registry.opendata.aws/naip/`
- **Use for profit:** yes, with the conditions given above
- **Right file?:** none seen
- **Changes:** nothing known
- **Frame, epoch, units:** NAD 83 UTM
- **Traps:** Position accuracy of metres: a check of blunders only.
- **Opened, and not opened:** The registry page, and the head of the catalogue answer; no image.

## BLM land records, parcels, flood zones

Record `land-records`, checked 2026-12-24.

- **File for 2026-12-01:** No day. **No file address is known to us.** There is no rule; a person searches by township or accession number at `https://glorecords.blm.gov/default.aspx`
- **Login needed:** No. That is for BLM and FEMA; county servers were not looked at.
- **May a product ship it:** **Depends on the file.** BLM and FEMA documents: yes, by inference (US agency); no condition, but we advise to fetch them per job. County parcels: not known, each county has its own terms and none were read; do not ship them.
- **What:** Patents, survey plats, field notes; parcels of counties; FEMA flood layer.
- **Needed for:** formats 05, 06
- **Issuer:** BLM General Land Office records; counties; FEMA
- **Original or mirror:** original
- **Address:** `https://glorecords.blm.gov/default.aspx` ; `https://www.fema.gov/flood-maps/national-flood-hazard-layer`
- **File names:** web search by state, township, range; documents by accession number
- **Example:** `https://glorecords.blm.gov/default.aspx` : 200, now redirected to `https://glorecords.blm.gov/s/`
- **How to get it:** web pages; FEMA also names a map service, which gave us no answer
- **Mirrors:** none
- **Format:** PDF, images; ArcGIS REST
- **Size:** 0.1 to some MB per plat
- **Renewal and delay:** scans added
- **Old files:** permanent
- **Terms:** **The terms were not looked up: only headers or listings were opened.** BLM, FEMA: US agencies. No national parcel data set without a fee was found; counties set own terms.
- **Terms at:** `https://glorecords.blm.gov/default.aspx`
- **Use for profit:** BLM and FEMA: yes, by inference; county data: not known
- **Right file?:** signed copies come from BLM offices
- **Changes:** The site's address scheme has changed to /s/ : old deep links may be broken (not tested)
- **Frame, epoch, units:** chains and links in notes
- **Traps:** A web page is not a certified copy.
- **Opened, and not opened:** Headers. FEMA's map service address gave no answer.

## Weather for reductions

Record `weather`, checked 2026-12-24.

- **File for 2026-12-01:** The present: `https://aviationweather.gov/api/data/metar?ids=KBTR` . A past day: no file address is known to us; look it up from `https://noaa-global-hourly-pds.s3.amazonaws.com/index.html`
- **Login needed:** No.
- **May a product ship it:** **Yes, by inference.** Work of a US agency; its terms were not read.
- **What:** Pressure, temperature, humidity for EDM and troposphere.
- **Needed for:** math 02; math 05 C.6
- **Issuer:** NOAA National Weather Service, NCEI, CO-OPS
- **Original or mirror:** original
- **Address:** `https://aviationweather.gov/api/data/metar?ids=<ICAO>` ; `https://api.weather.gov/stations/<ICAO>/observations/latest` (robots.txt forbids programs)
- **File names:** ICAO = 4 letters, for example KBTR. History: NCEI bucket `https://noaa-global-hourly-pds.s3.amazonaws.com/index.html` ; also CORS met files.
- **Example:** `https://aviationweather.gov/api/data/metar?ids=KBTR` : 200, header only, 2026-12-24
- **How to get it:** HTTPS API. The robots.txt of api.weather.gov forbids all programs, although it is an API made for programs; for a user's own request this is probably not meant, but ask. It asks for a User-Agent that names the program.
- **Mirrors:** CO-OPS air pressure: `https://api.tidesandcurrents.noaa.gov/api/prod/`
- **Format:** GeoJSON, METAR text
- **Size:** some KB
- **Renewal and delay:** hourly
- **Old files:** API days; NCEI decades
- **Terms:** **The terms were not looked up: only headers or listings were opened.** US agency.
- **Terms at:** `https://aviationweather.gov/api/data/metar?ids=KBTR`
- **Use for profit:** yes, by inference
- **Right file?:** quality flags
- **Changes:** nothing known
- **Frame, epoch, units:** Pa, °C by the unit code in the answer
- **Traps:** METAR pressure is reduced to sea level (altimeter setting): convert it to station pressure before use. 1 hPa is 0.3 ppm in EDM.
- **Opened, and not opened:** Headers only. **Read before its robots.txt was seen: one header at api.weather.gov.**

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
| Antenna file | antex | 62 MB unpacked, from CODE | must be the release named in the orbit file, or newer without a changed satellite | SP3 `PCV:` comment (formats 02) |

"By itself" here means: without the user having to look for the file. It is still bound by the section "What the program may fetch by itself". Free there: GEOID18, GEOID12B and NADCON 5 from cdn.proj.org, WMM2025, and all NOAA data in the CORS bucket. Not stated there, so only as single files on the user's request until the operator has answered: VERTCON 3 (geodesy.noaa.gov), IGRF-14, leap seconds, the antenna file at CODE, broadcast files of all systems at Wuhan, and the IGS orbits even in the NOAA bucket.

Without observations this is about 200 MB; with the NAD 27 step only, about 115 MB; the antenna file is 62 MB of both and shrinks to about 8 MB when packed. A static baseline of one day with three CORS adds about 5 MB.
How wrong an old orbit is: the error in a baseline is about (orbit error / 20 000 km) x length. The predicted half (~5 cm) gives 0.25 mm on 100 km, the broadcast orbit (~1 m) 5 mm. This is a rule of thumb, derived here.

## Mirrors without a login

| Product | Original with login | Mirrors opened without one | Same files? |
|---|---|---|---|
| IGS orbits, clocks | CDDIS `https://cddis.nasa.gov/archive/gnss/products/2447/` (did not answer us) | `ftp://igs.gnsswhu.cn/pub/gps/products/2447/` ; `ftp://gssc.esa.int/gnss/products/2447/` ; `https://noaa-cors-pds.s3.amazonaws.com/rinex/2026/300/` (orbits only) ; `https://igs.bkg.bund.de/root_ftp/IGS/products/2440/` (no finals from about week 2432 on; robots.txt) ; `ftp://igs.ign.fr/pub/igs/products/2440/` | names and sizes equal at WHU and ESA for week 2440; CDDIS could not be compared. ESA had no final yet for week 2447 when WHU had it. The IGN folder of week 2440 showed no IGS0OPSFIN file |
| Same, older or partial | | `ftp://garner.ucsd.edu/pub/products/2447/` (SOPAC: centre products and own orbits; no IGS final seen) ; `ftp://nfs.kasi.re.kr/gps/products/2447/` (KASI) | not compared |
| Daily RINEX of IGS stations | CDDIS | WHU, `ftp://igs.gnsswhu.cn/pub/gps/data/daily/2026/335/` ; `https://igs.bkg.bund.de/root_ftp/IGS/obs/2026/300/` (robots.txt) | not compared |
| Broadcast, merged | none: the makers' files are open; CDDIS has copies behind its login | NOAA bucket (GPS, GLONASS) ; WHU, `ftp://igs.gnsswhu.cn/pub/gps/data/daily/2026/335/26p/` ; `https://igs.bkg.bund.de/root_ftp/IGS/BRDC/2026/300/` (robots.txt) | different merges by different makers |
| Ionosphere | CDDIS | `ftp://igs.gnsswhu.cn/pub/gps/products/ionex/2026/335/` ; CODE bucket ; GFZ folder (own maps) | CODE file has the same size on both |
| Biases | CDDIS | `ftp://igs.gnsswhu.cn/pub/gps/products/mgex/dcb/2026/` ; CODE bucket ; BKG, monthly files (robots.txt) | not compared |
| Station SINEX | CDDIS | WHU, `ftp://igs.gnsswhu.cn/pub/gps/products/2447/` | not compared |
| Frame files (IGc20, IGd20) | none: `https://files.igs.org/pub/station/coord/` is open | `ftp://igs-rf.ign.fr/pub/` | IGc20.ssc has the same size; contents not compared |
| Canadian grids | NRCan account | `https://cdn.proj.org/` | converted copies; not compared with the originals |
| EGM2008, EGM96 | NGA (TLS failure here, no login known) | `https://cdn.proj.org/us_nga_egm08_25.tif` ; ICGEM | converted |
| EarthScope (US west) | account | NOAA bucket for stations that are also CORS | not compared |

"robots.txt" marks folders that their server bars to programs, see the section on what the program may fetch. BKG has HTTPS only since October 2026. FTP is unencrypted: verify such files (size on a second mirror, gzip test, header).

`files.igs.org` and BKG are closed to this team, see below.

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
| France, RGP | Institut national de l'information géographique et forestière (IGN) | Station coordinates on the page and as TXT, KML and CSV; RINEX by HTTPS and FTP | `https://rgp.ign.fr/` 200; `https://rgp.ign.fr/STATIONS/coordonnees.php` 200; `https://rgp.ign.fr/DONNEES/serveurs.php` 200; `https://rgpdata.ign.fr/` 200 (top folder only; read before its robots.txt was seen) | No login or fee mentioned on the pages read. Today's notice: "site en mode restreint ; services de calcul en ligne et interface de diffusion des données actuellement indisponibles" | Licence Ouverte: "sont diffusés sous Licence Ouverte", `https://rgp.ign.fr/DONNEES/serveurs.php` 200. The page does not give the version |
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
| Germany, BKG | DGM200: 200 m | `https://gdz.bkg.bund.de/index.php/default/digitales-gelandemodell-gitterweite-200-m-dgm200.html` 200 | "Preis: kostenfrei"; direct download link on the page | Datenlizenz Deutschland Namensnennung 2.0: "für die kommerzielle und nicht kommerzielle Nutzung", `https://www.govdata.de/dl-de/by-2-0` 200 (read before its robots.txt was seen) |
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

# What the program may fetch by itself

**The rule for the tool:** it respects each server's robots.txt and each service's terms, and it never fetches in bulk by default. No test of the program fetches from the web.

Two different things are kept apart here:

- **What binds a surveyor's program:** a bar for all programs (`User-agent: *`) and the terms of the service. The three lists below are about this.
- **What binds this research team:** also every bar of AI agents by name. For us these servers are closed as a whole: files.igs.org, igs.org, celestrak.org, rgpdata.ign.fr. A surveyor's program is not named there. Whether an operator would count it as one of those agents was not asked.

"Free" means: no bar was found and a sentence or licence allows use. "Not stated" means: no bar was found, or robots.txt could not be read, and no sentence that covers a program's fetching is known: none was found, the terms were not read, or they are known but robots.txt could not be read. The third column says which. Our suggestion for "not stated": single files on the user's request, not in the background, until the operator has answered; the owner decides. "No bar" was read on 2026-12-24 and can change, so the tool reads robots.txt itself.

## Free to fetch

| Server | robots.txt | Terms |
|---|---|---|
| cdn.proj.org | no bar | open licence per grid; mirroring invited |
| github.com | no bar | licence of each repository |
| noaa-cors-pds.s3.amazonaws.com | no bar | open to the public, attribution; its copies of IGS orbits: not stated |
| prd-tnm.s3.amazonaws.com | no bar | "free and in the public domain" |
| raw.githubusercontent.com | no bar | licence of each repository (HTDP: free of copyright in the US) |
| vmf.geo.tuwien.ac.at | no bar | operational products free, CC BY 4.0; current forecasts not |
| www.ga.gov.au | no bar | CC BY 4.0; pages for persons |
| www.ncei.noaa.gov | no bar | WMM: "may be used freely by the public" |

## Barred: the tool does not fetch there

| Server | robots.txt | Terms |
|---|---|---|
| api.weather.gov | bars everything to all | US agency; terms not read |
| cacsa.nrcan.gc.ca | bars everything to all | Open Government Licence - Canada |
| epncb.oma.be | bars /pub/product/referenceframe/ (at least) to all | CC BY 4.0 by default |
| geographiclib.sourceforge.io | bars the page named in record egm to all | page for persons |
| igs.bkg.bund.de | bars /root_ftp/ to all | no sentence found |
| www.govdata.de | bars /dl-de/by-2-0 to all | text of a licence, for persons |
| www.ngs.noaa.gov | bars ds_mark.prl to all | US agency, no sentence found |

At www.ngs.noaa.gov, www.govdata.de and geographiclib.sourceforge.io only the named addresses are barred. For epncb.oma.be the exact line of robots.txt was not kept; two addresses in `/pub/product/referenceframe/` matched it, the policy page did not.

## Not stated

| Server | robots.txt | Terms |
|---|---|---|
| api.tidesandcurrents.noaa.gov | robots.txt refused (403); the API answered | US agency; terms not read |
| apps.epsg.org | no bar | EPSG terms: use in commercial packages allowed on conditions; nothing on automatic use of the API |
| aviationweather.gov | no bar | US agency; terms not read |
| beta.ngs.noaa.gov | no bar | US agency, no sentence found; beta |
| cddis.nasa.gov | not asked; no answer | login (NASA Earthdata) |
| celestrak.org | no bar for a surveyor's program; bars an AI crawler by name | not read |
| data.gnss.ga.gov.au | no bar | portal; terms not read |
| data.iana.org | no bar | not read |
| datacenter.iers.org | no bar | terms not read |
| earth-info.nga.mil | not asked; no connection | not read |
| epsg.org | no bar | page for persons |
| etrs89.ign.fr | no bar | terms not read |
| files.igs.org | no bar for a surveyor's program; bars AI agents by name | IGS: cite; no more stated |
| ga-gnss-data-rinex-v1.s3.amazonaws.com | robots.txt refused (403) | CC BY 4.0 on the web site; for the bucket our reading |
| garner.ucsd.edu (FTP) | FTP has none | not read |
| geodesy.noaa.gov | no bar | US agency, no sentence found |
| geomag.colorado.edu | no bar | with the author's permission; no licence |
| gis.blm.gov | no bar | US agency; terms not read |
| gis.utah.gov | no bar | state terms not read |
| glonass-iac.ru | no bar | not read |
| glorecords.blm.gov | no bar | US agency; terms not read |
| gssc.esa.int (FTP) | FTP has none | not read |
| holt.oso.chalmers.se | no answer to robots.txt | no sentence found; results go by e-mail |
| hpiers.obspm.fr | no bar | terms not read |
| icgem.gfz.de | no bar | not read |
| igs-rf.ign.fr (FTP) | FTP has none | no sentence found |
| igs.gnsswhu.cn (FTP) | FTP has none | no sentence found; IGS data |
| igs.ign.fr (FTP) | FTP has none | not read |
| igs.org, www.igs.org | no bar for a surveyor's program; bars AI agents by name | pages for persons |
| isdc-data.gfz.de | no bar | no sentence found |
| itrf.ign.fr | no bar | no sentence found |
| maia.usno.navy.mil | no bar | US agency, no sentence found |
| naif.jpl.nasa.gov | no bar | terms not read |
| navigation-office.esa.int | no bar | "freely available"; no more read |
| nfs.kasi.re.kr (FTP) | FTP has none | not read |
| ngdc.noaa.gov | redirects, no rules read | US agency, no sentence found |
| noaa-global-hourly-pds.s3.amazonaws.com | no bar | NOAA bucket; its own terms page not read |
| noaa-nos-coastal-lidar-pds.s3.amazonaws.com | no bar | NOAA bucket; its own terms page not read |
| open.canada.ca | no bar | licence page for persons |
| planetarycomputer.microsoft.com | no bar | not read |
| qzss.go.jp | no bar | not read |
| registry.opendata.aws | no bar | pages for persons, no data |
| s3-ap-southeast-2.amazonaws.com | robots.txt refused (403) | AUSGeoid: CC BY 4.0 |
| s3-us-west-2.amazonaws.com | robots.txt refused (403) | USGS lidar: same sentence as prd-tnm |
| services.swpc.noaa.gov | no bar | US agency; terms not read |
| sideshow.jpl.nasa.gov | no bar | no sentence found |
| ssd.jpl.nasa.gov | no bar | no sentence found |
| tidesandcurrents.noaa.gov | no bar | US agency; terms not read |
| tnmaccess.nationalmap.gov | not asked; the API refused a header request (403) | USGS: public domain |
| vdatum.noaa.gov | not asked; the download page refused (403) | US agency; terms not read |
| webapp.csrs-scrs.nrcan-rncan.gc.ca | no bar | login |
| www.aiub.unibe.ch | no bar | CODE: cite the DOI; no more stated |
| www.dot.state.mn.us | no bar | page for persons |
| www.fema.gov | no bar | US agency; terms not read |
| www.gsc-europa.eu | no bar | not read |
| www.isgeoid.polimi.it | no bar | per model |
| www.navcen.uscg.gov | robots.txt refused (403); an earlier unit was refused too | US agency; terms not read |
| www.ngdc.noaa.gov | no bar | software sentence only; US agency |
| www.oregon.gov | no bar | page for persons |
| www.swpc.noaa.gov | no bar | US agency; terms not read |
| www.usgs.gov | no bar | pages for persons |
| zhw-b.s3.cloud.switch.ch | no bar | CODE: cite the DOI; no more stated |

## Operators to ask first

| Operator | Servers | What to ask |
|---|---|---|
| IGS Central Bureau | files.igs.org | May a commercial program download orbits, antenna file and metadata for its user, from there or from a mirror? May it contain the antenna file? Does the bar of AI agents concern such a program? |
| CODE, University of Bern | zhw-b.s3.cloud.switch.ch, www.aiub.unibe.ch | May a commercial program fetch single product files and the antenna file for its user? Which citation must it show? |
| Wuhan University | igs.gnsswhu.cn | May a program fetch single files by anonymous FTP? Is there an encrypted address? |
| BKG, Frankfurt | igs.bkg.bund.de | Does the bar of `/root_ftp/` also mean single files that a user asks for? Why do final orbits stop near week 2432? |
| EPN Central Bureau, Brussels | epncb.oma.be | The same question for `/pub/`. |
| Natural Resources Canada | cacsa.nrcan.gc.ca | The licence is open, robots.txt bars all: may a program fetch station files for its user? |
| US National Weather Service | api.weather.gov | Is robots.txt meant for programs that use the API as documented? |
| NOAA NGS | geodesy.noaa.gov | Confirm that the grids are in the public domain; is there a limit for automatic requests? |
| IGN France | itrf.ign.fr, igs-rf.ign.fr, etrs89.ign.fr | Licence of the ITRF and frame files; may a program fetch and contain them? |
| US Coast Guard | www.navcen.uscg.gov | May a program fetch the current almanac? The server has refused some requests. |

# Data on servers barred to us, and open sources for them

"robots.txt bars automated reading" stands for all rows; the third column says for whom. No request was made to a barred server for this table.

| Issuer | Address | Bar | Open source | Same data? |
|---|---|---|---|---|
| IGS, antenna file | `https://files.igs.org/pub/station/general/igs20.atx.gz` | AI agents by name | `https://zhw-b.s3.cloud.switch.ch/aiub/BSWUSER54/REF/I20.ATX` (CODE) | likely the same, not compared; sizes agree to the megabyte |
| IGS, frame files | `https://files.igs.org/pub/station/coord/IGc20/` | AI agents by name | `ftp://igs-rf.ign.fr/pub/IGc20/` | likely the same; IGc20.ssc has the same size (1 343 296 bytes), contents not compared |
| IGS, satellite metadata | `https://files.igs.org/pub/station/general/igs_satellite_metadata.snx` | AI agents by name | none found | |
| IGS, station list and site logs | `https://files.igs.org/pub/station/log/` | AI agents by name | single logs of stations that are also CORS may be in the CORS bucket (record cors-logs; its equipment table leaves IGS stations out); others: none found | likely the same, not compared |
| IGS, product table and terms | `https://igs.org/products/` ; `https://igs.org/documents-posters/` | AI agents by name | none found; a person reads them | |
| CelesTrak, past almanacs and NANU | `https://celestrak.org/GPS/almanac/Yuma/2026/` | an AI crawler by name | current almanac at NAVCEN (the issuer); past ones: none opened | the source of the copy is NAVCEN; not compared |
| IGN France, RGP data | `https://rgpdata.ign.fr/` | AI crawlers by name | none found; station coordinates are on `https://rgp.ign.fr/STATIONS/coordonnees.php` | not compared |
| BKG, IGS products | `https://igs.bkg.bund.de/root_ftp/IGS/products/` | all programs | WHU `ftp://igs.gnsswhu.cn/pub/gps/products/2447/` ; NOAA bucket for orbits | likely the same, not compared with BKG |
| BKG, broadcast files | `https://igs.bkg.bund.de/root_ftp/IGS/BRDC/` | all programs | WHU `ftp://igs.gnsswhu.cn/pub/gps/data/daily/2026/335/26p/` | BRDC00IGS, BRDM00DLR, BRD400DLR: likely the same, not compared. BRDC00WRD: none found |
| BKG, monthly bias files of CODE | `https://igs.bkg.bund.de/root_ftp/IGS/products/dcb/` | all programs | CODE bucket (daily files; the monthly ones were not looked up) | not compared |
| BKG, station data | `https://igs.bkg.bund.de/root_ftp/IGS/obs/` ; `https://igs.bkg.bund.de/root_ftp/EUREF/obs/` | all programs | IGS stations: WHU `ftp://igs.gnsswhu.cn/pub/gps/data/daily/2026/335/26d/` ; stations only in EUREF (ACOR): none found | likely the same, not compared |
| EPN, positions | `https://epncb.oma.be/pub/product/referenceframe/` | all programs | none found | |
| NRCan, CACS | `https://cacsa.nrcan.gc.ca/gps/data/gpsdata/` | all programs | IGS stations in Canada (ALBH seen) at WHU; others: none found | likely the same, not compared |
| US National Weather Service | `https://api.weather.gov/` | all programs | `https://aviationweather.gov/api/data/metar?ids=KBTR` | likely the same observations, not compared |
| NGS, datasheet script | `https://www.ngs.noaa.gov/cgi-bin/ds_mark.prl` | all programs | state archive and API, record ngs-datasheets | likely the same, not compared here |
| GeographicLib, geoid tables | `https://geographiclib.sourceforge.io/C++/doc/geoid.html` | all programs | `https://cdn.proj.org/us_nga_egm08_25.tif` | the same model by its name; grids not compared |
| GovData, text of the licence dl-de/by-2-0 | `https://www.govdata.de/dl-de/by-2-0` | all programs | none looked up; a person reads it | |

# For the owner or counsel

1. **IGS products** (orbits, clocks, antenna file, SINEX, ionosphere). Only a duty to cite was found. Question to the IGS Central Bureau: may a commercial program download them for its user, and may it contain them? This touches the core of the baseline processor. The IGS "Terms of Use" page itself was not found (two guessed addresses answered 404).
2. **EPSG**: "Distribution for profit is forbidden", but inclusion in a commercial package is allowed when the price is not for the data. Needs an acknowledgment, and the terms must reach every customer.
3. **CC BY-SA 4.0** grids of Brazil and Hungary: share-alike. Leave out until decided.
4. **CC BY 4.0, Licence Ouverte, dl-de/by, OGL Canada**: allowed for profit, with a notice per source. The product needs a data notice page.
5. **VMF forecast products**: "for non-commercial, scientific use only". Do not use. Operational products older than 24 hours are CC BY 4.0.
6. Servers and operators, see "Operators to ask first". **CACS (Canada), BKG and EPN (Europe), api.weather.gov**: robots.txt forbids automatic visits to the data. Ask the operators before the tool fetches there.
7. **EPN stations**: commercial use is allowed. The policy accepts only CC BY 4.0 (the default, credit and a note of changes) and CC0. An earlier version of this report said that an operator may exclude commercial use; that was wrong.
8. **NOAA**: no hint of endorsement; changed data must not be called original.
9. **HTDP**: free in the United States. For other countries the US government licenses use, copying and changed versions, but does not name passing on. Matters for sales abroad.
10. **gufm1, IGRF-14 coefficients, Onsala loading, ITRF files, JPL DE, Paris Observatory files**: no licence found. Do not ship without an answer.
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
| IGS mail 2026 (server refused its robots.txt later) | 350 367 | `https://lists.igs.org/pipermail/igsmail/2026.txt` |
| EPN policy | 338 087 | `https://epncb.oma.be/_documentation/EPNDataAccessandUsePolicy_2026.pdf` |
| PROJ licence list | 39 349 | `https://raw.githubusercontent.com/OSGeo/PROJ-data/master/copyright_and_licenses.csv` |
| Bulletin A | 34 669 | `https://maia.usno.navy.mil/ser7/ser7.dat` |
| PROJ README | 5 326 | `https://cdn.proj.org/README.DATA` |
| ITRF README | 4 084 | `https://itrf.ign.fr/pub/README` |
| HTDP readme | 3 194 | `https://raw.githubusercontent.com/noaa-ngs/htdp/master/README.md` |
| Euler poles 2022 | 181 | `https://beta.ngs.noaa.gov/NATRF2022/epp2022-beta-values.csv` |

**Fresh readers.** Each had this text only, and gave the address of a file for a day and place, the login, and the right to ship.

| Round | Data sets, drawn at random | Result |
|---|---|---|
| 1 | igs-orbits, ngs-napgd2022, brdc, egm, constellation, and cors-rinex as a sixth, chosen | login 6 of 6, address 4 of 6, right to ship 3 of 6 clear. Led to the three uniform answers at the head of all 54 entries |
| 2 | vmf, ngs-nadcon5, isg, 3dep, ngs-geoid-old, gufm1 | 15 of 18 answers clear. Not clear: address of ngs-geoid-old, login of gufm1, condition of 3dep. The same faults were looked for in all entries and corrected |
| 3 | sat-meta, igrf, ga-gnss, otl, antex, vdatum | 16 of 18 answers clear. Not clear: address of another station in ga-gnss, right to ship igrf. Led to the table "Parts of a file name", and to a plain statement wherever terms had not been read |
| 4 | etrs89, ngs-datasheets, state-rtn, ngs-vertcon3, naip, igs-stations | 17 of 18 answers clear. Not clear: naip said "not opened" where it meant that no file address is known. The same wording was made plain in all entries |
| 5 | ngs-nsrs2022, ngs-cbl, spaceweather, ngs-deflec, epn, cacs | 17 of 18 answers clear. Not clear: which licence an EPN station has. The source showed that the entry was wrong there; corrected, and all quoted terms were compared with the saved pages |
| 6 | ngs-htdp, cors-logs, nrcan-grids, plss, biases, land-records | 18 of 18 answers clear. Weak wording it named was improved afterwards; no reader has seen those last changes |

A separate reader compared all rows of the tables with the entries and found 13 larger and 8 small differences; all were corrected.

**Files in `research-samples/` that came from barred servers or paths.** All fetched on 2026-12-24, before the robots.txt was seen. They are listings and web pages, not data; they are not used as test data and nothing was deleted. Headers only were asked of api.weather.gov, geographiclib.sourceforge.io, files at files.igs.org, one file each at EPN and BKG.

| File | Bytes | Address |
|---|---|---|
| bkg_products.html | 53395 | `https://igs.bkg.bund.de/root_ftp/IGS/products/` |
| bkg_2440.html | 27439 | `https://igs.bkg.bund.de/root_ftp/IGS/products/2440/` |
| bkg_brdc.html | 2170 | `https://igs.bkg.bund.de/root_ftp/IGS/BRDC/2026/300/` |
| bkg_root.html | 3356 | `https://igs.bkg.bund.de/root_ftp/IGS/` |
| igs_pub.html | 3405 | `https://files.igs.org/pub/` |
| igs_gen.html | 8808 | `https://files.igs.org/pub/station/general/` |
| igs_coord.html | 5110 | `https://files.igs.org/pub/station/coord/` |
| igs_igc20.html | 2906 | `https://files.igs.org/pub/station/coord/IGc20/` |
| igs_da.html | 1000000 | `https://igs.org/data-access/` |
| b2425.html | 41739 | `https://igs.bkg.bund.de/root_ftp/IGS/products/2425/` |
| b2430.html | 41739 | `https://igs.bkg.bund.de/root_ftp/IGS/products/2430/` |
| b2447.html | 33489 | `https://igs.bkg.bund.de/root_ftp/IGS/products/2447/` |
| bm.html | 72674 | `https://igs.bkg.bund.de/root_ftp/IGS/products/mgex/` |
| bo.html | 303263 | `https://igs.bkg.bund.de/root_ftp/IGS/products/orbits/` |
| bd.html | 102938 | `https://igs.bkg.bund.de/root_ftp/IGS/products/dcb/` |
| b2431.html | 27989 | `https://igs.bkg.bund.de/root_ftp/IGS/products/2431/` |
| igsprod.html | 1148912 | `https://igs.org/products/` |
| b2434.html | 33489 | `https://igs.bkg.bund.de/root_ftp/IGS/products/2434/` |
| b2438.html | 33489 | `https://igs.bkg.bund.de/root_ftp/IGS/products/2438/` |
| terms.html | 1000000 | `https://igs.org/terms-of-use/` |
| acc2.html | 1000000 | `https://igs.org/acc/` |
| tou.html | 1026998 | `https://igs.org/about/terms-of-use/` |
| igsdoc.html | 1043656 | `https://igs.org/documents-posters/` |
| cac.html | 2245 | `https://cacsa.nrcan.gc.ca/` |
| ya.html | 43714 | `https://celestrak.org/GPS/almanac/Yuma/2026/` |
| na.html | 28777 | `https://celestrak.org/GPS/NANU/2026/` |
| national/fr-dataroot.html | 704 | `https://rgpdata.ign.fr/` |
| national/de-dl.html | 32078 | `https://www.govdata.de/dl-de/by-2-0` |

Not counted as barred, but doubtful: lists.igs.org refused its robots.txt (403) on 2026-12-24, after the mail archive had been read there; acc.igs.org was read (one page) and its robots.txt never asked.

**Refusals and breaches, for the record.** Refused (403): VDatum's download page, the National Map search API, the ICSM site, MaCORS, and two IBGE pages: `https://vdatum.noaa.gov/download.php`, `https://tnmaccess.nationalmap.gov/api/v1/products`, `https://www.icsm.gov.au/gda2020` and `https://www.icsm.gov.au/elvis` (both lead to `https://www.anzlic.gov.au/ICSM`, which refused), the MaCORS page of www.mass.gov, `https://servicodados.ibge.gov.br/api/docs/rbmc?versao=1` and the RBMC page of www.ibge.gov.br (table of national networks). These addresses are closed for our lanes. The VDatum page was requested a second time, by a script that had both requests in one chain; the rule allows one. The CACS server was visited (two listings, two headers, one FTP listing) before its robots.txt was read, which forbids it. The same mistake was made at a larger scale: robots.txt of all servers was read only at the end, after the listings and headers. So folders at BKG, one file at EPN, the weather API and pages at files.igs.org, igs.org and CelesTrak were requested although their robots.txt bars all programs or AI crawlers by name. The helper opened the top folder of rgpdata.ign.fr in the same way, asked again for the ICSM site that had already refused this lane, and opened IBGE's separate file server after two other IBGE addresses had refused. No request was made to a barred address after it was known. Six web pages of the IGS and of Ordnance Survey were a little over 1 MB each (up to 1.15 MB); they are pages, not data files.
