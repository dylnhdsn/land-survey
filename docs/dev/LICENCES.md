# Licences and terms for a product that is sold

**This is a list of facts with their sources. It is not legal advice.** Words such as "our reading" mark what the source does not say itself. Read on 2026-12-24.

The full table is `licences.tsv` in this folder: 850 rows, tab separated, one row for each thing. This text gives the results and the three lists.

| Column | Meaning |
|---|---|
| `name`, `kind` | the thing; library, data service, test data, samples, standard |
| `licence_or_terms` | the licence, or the sentence that decides, in quotation marks when copied |
| `source_of_statement` | where that stands, or "looked at" with the places where nothing was found |
| `may_use`, `may_ship`, `may_fetch_by_itself` | for a sold product: use it; pass it on; let the program fetch it without a person |
| `duties`, `open_question` | what must be done; what is not settled |
| `list` | `no`, `duties`, `unknown` or `free`: in which list below the row counts |

| Kind | Not allowed | With duties | Not known | Free | Rows |
|---|---|---|---|---|---|
| Libraries | 0 | 131 | 0 | 1 | 132 |
| Data services | 7 | 37 | 30 | 3 | 77 |
| Test data in the repository | 0 | 16 | 129 | 367 | 512 |
| Data built into the program | 0 | 0 | 3 | 6 | 9 |
| Data that the caller names | 0 | 2 | 0 | 0 | 2 |
| Samples outside the repository, by source | 12 | 31 | 18 | 6 | 67 |
| Standards and specifications | 2 | 32 | 14 | 3 | 51 |
| **All** | **21** | **249** | **194** | **386** | **850** |

## What matters most

1. **No library bars a sale.** All 131 packages of `Cargo.lock` that are not our own declare MIT or a choice that includes it, except `openssl`, which is under Apache 2.0 alone and is used on Linux only. SQLite, the C code in `libsqlite3-sys`, is in the public domain. `unicode-ident` adds the Unicode licence. The product must carry a file with all notices.
2. **faer** declares MIT, but its package holds parts from Eigen under the Mozilla Public License 2.0, and parts of LAPACK, AMD and COLAMD under BSD. Ship its four `COPYING` files, say where its source is, and keep it unchanged (`DEPENDENCIES.md`).
3. **13 packages hold no text of the MIT licence they declare**, faer among them: equator 0.2.2, equator-macro 0.2.1, faer 0.24.4, faer-traits 0.24.0, nano-gemm 0.2.2, nano-gemm-c32 0.2.1, nano-gemm-c64 0.2.1, nano-gemm-codegen 0.2.1, nano-gemm-core 0.2.1, nano-gemm-f32 0.2.1, nano-gemm-f64 0.2.1, pulp-wasm-simd-flag 0.1.1, r-efi 7.2.0 (not built on Windows). MIT asks that its text and the copyright line go along, so both must be taken from the repositories of these packages before the first sale.
4. **CODE products (Bern)**: the files ask only for a citation, but the web notice of the University of Bern forbids commercial use of "the information on this website". Whether it covers the products is open. Orbits, clocks, biases and ionosphere maps of CODE wait for an answer.
5. **IGS products**: the terms ask for a citation and are silent on commercial use and on passing on. The baseline processor needs such orbits, so this is the most urgent question.
6. **ESA** allows use of its own geodetic data in applications, but the data may not be passed on for commercial gain without its written consent: fetch at the user's computer, never bundle.
7. **GLONASS centre (glonass-iac.ru)**: firms need a written agreement.
8. **NGS data: the sentence that was missing is found.** It stands on the beta server and speaks of the web servers and sites of NGS in general: "The information on NGS Web pages are in the public domain, unless specifically noted otherwise, and may be used without charge for any lawful purpose".
9. **No test vector uses numbers of the UNSW textbook any more.** 14 did; they have numbers of our own since part 2 of the cogo crate. The document `docs/research/math/04-cogo.md` prints numbers of our own in those places too, and cites the book for its methods only.

## 1. Libraries

Source: `Cargo.toml` and the licence files in each package. The 33 packages that came with the HTTP client of the crate `fetch` were read on 2026-12-25 in the local cargo registry; 17 of them are only for other systems than Windows. Of the others, 67 packages of `Cargo.lock` lay in the local cargo registry. 14 did not and came from static.crates.io; the hashes of 13 equal those in `Cargo.lock`. `windows-sys` is 2.5 MB, so only its first part was read and its hash was not checked. Several packages are used only while building or only on other systems; the table does not separate them, because the duties are small.

## 2. Data services

All 77 servers of `docs/research/data/catalogue.json` have a row. What was read earlier is quoted from there and from `01-public-data.md`, and was not fetched again. robots.txt was read before the first page of each server that was asked; where a server sent us on to another address (such as kingcounty.gov), the robots.txt of the second one was not read first. Servers that refuse or bar us were left closed, and their rows say what was known before.

- **Automatic fetching** is a question of its own. Where the terms are good but robots.txt bars everybody, the server counts as not allowed, and the row names another source when there is one.
- **"US agency" is not enough for JPL.** It is run by Caltech under contract, so the rule that works of US government employees have no copyright may not reach it. For ephemerides NAIF has clear terms: "Use of SPICE components in commercial products is allowed".
- **California:** garner.ucsd.edu is left to lane R3.

New for the list of closed servers: `www.buildingsmart.org` and `technical.buildingsmart.org` (robots.txt bars AI agents by name); `www.fema.gov`, `www.earthdata.nasa.gov`, `www.nga.mil` and `www.usno.navy.mil` (robots.txt refused, 403); `www.noaa.gov/disclaimer`, `www.noaa.gov/information-technology/open-data-dissemination` and `www.jpl.nasa.gov/jpl-image-use-policy` (403); `www.federalregister.gov` (stops requests as automated).

## 3. Test data in the repository

The table has rows for 499 vectors and 3 files of points of `testdata/`, for 4 files with invented rules, and for tests and examples in source files and documents (6 rows). 360 vectors are our own numbers or come from US government works, or come from a test set under CC0 (20). 4 come from ERFA and 12 from the unit tests of RTKLIB (both BSD). 123 vectors and those 6 rows use numbers printed in papers, notes or manuals without a stated licence. A few numbers are facts by our reading, but no source says so. None comes from the UNSW textbook any more. A product does not contain any of them.

## 4. Samples outside the repository

Counted from `INDEX.tsv` of the samples folder: 501 files from 66 sources, 102 private, 20 barred. The licence of a repository is that of the whole; where single files came from was not traced. Three sources count as not known although a licence stands beside them, because the files themselves carry none (`docs/research/formats/02-gnss.md`): georinex (code under MIT), RTKLIB (program under BSD) and the CSRS-PPP samples of Natural Resources Canada (the agency's data are under its open licence).

- **Not in tests:** the 20 barred files, from igs.bkg.bund.de, files.igs.org, celestrak.org and s3-us-west-2.amazonaws.com.
- **In tests, but never passed on:** files under GPL or AGPL, all private files, and every source of list 3.
- **In tests and beyond:** all other sources, with the duties in the table.

## 5. Standards and specifications

Nothing found forbids writing a reader for a published format. The limits lie elsewhere: texts that are sold (NMEA, RTCM, ASTM, ISO, AASHTO) were not read, closed scan formats need a contract, and the ALTA commitment form may not be produced. Names of formats are marks of their owners in part. The rule used here is to name a format only to say what the tool reads or writes; a search for registered marks was not made.

The points that wait for counsel stand in `docs/research/formats/06-legal-and-records.md`, section "Points for counsel". The table refers to their numbers.

# The three lists

## Not allowed for a sold product (21)

- **Data services (7):** api.weather.gov, cacsa.nrcan.gc.ca, epncb.oma.be, geomag.colorado.edu, glonass-iac.ru, igs.bkg.bund.de, www.govdata.de. By their terms: glonass-iac.ru and gufm1 at geomag.colorado.edu. By robots.txt, so for automatic fetching only: the others.
- **Samples (12 sources, with number of files):** github.com/totalopenstation/totalopenstation (20), igs.bkg.bund.de (10), files.igs.org (7), github.com/OpenDroneMap/odm_data_helenenschacht (6), github.com/OpenDroneMap/ODM (5), github.com/LibreDWG/libredwg (3), github.com/GitMirroring/gama (3), github.com/JOSM/josm (3), celestrak.org (2), github.com/vargiattila/JXL-to-GSI (1), s3-us-west-2.amazonaws.com (1), github.com/leftfield-geospatial/orthority (1). GPL and AGPL files: tests only. Files of barred servers: not even that.
- **Standards (2):** Trimble TZF, RCP, LGS, FLS, ZFS, RXP; ALTA commitment form.

Also not allowed, inside services that count elsewhere: current forecasts of VMF ("non-commercial, scientific use only"), and bundling of ESA data. The CC BY-SA grids of Brazil and Hungary at cdn.proj.org stay out until counsel has looked.

## Allowed with duties (249)

- **Libraries (131):** all packages. Ship the notices; for faer also the MPL 2.0 and BSD files.
- **Data services (37):** api.tidesandcurrents.noaa.gov, apps.epsg.org, aviationweather.gov, beta.ngs.noaa.gov, cdn.proj.org, data.gnss.ga.gov.au, earth-info.nga.mil, epsg.org, ga-gnss-data-rinex-v1.s3.amazonaws.com, geodesy.noaa.gov, geographiclib.sourceforge.io, gis.blm.gov, gis.utah.gov, github.com, glorecords.blm.gov, gssc.esa.int (FTP), naif.jpl.nasa.gov, noaa-cors-pds.s3.amazonaws.com, noaa-global-hourly-pds.s3.amazonaws.com, noaa-nos-coastal-lidar-pds.s3.amazonaws.com, open.canada.ca, qzss.go.jp, raw.githubusercontent.com, registry.opendata.aws, s3-ap-southeast-2.amazonaws.com, s3-us-west-2.amazonaws.com, services.swpc.noaa.gov, tidesandcurrents.noaa.gov, tnmaccess.nationalmap.gov, vmf.geo.tuwien.ac.at, webapp.csrs-scrs.nrcan-rncan.gc.ca, www.ga.gov.au, www.gsc-europa.eu, www.ncei.noaa.gov, www.ngdc.noaa.gov, www.ngs.noaa.gov, www.swpc.noaa.gov. Mostly: name the source, no hint of endorsement, do not call changed data original.
- **Data that the caller names (2):** the numbers of HTDP 3.6.0 and of WMM2025. Neither is shipped.
- **Test vectors (16):** core/date-from-mjd-1996, core/date-to-mjd-2003, geodesy/earth-rotation-angle-erfa and geodesy/polar-motion-erfa of ERFA; the 12 of gnss that take printed values of the RTKLIB unit tests (c2-klobuchar-*, c6-saastamoinen-first, -low and -south, c7-niell-*, f4-published-6 and -10).
- **Samples (31 sources):** github.com/OSGeo/gdal (85), geodesy.noaa.gov (24), github.com/PDAL/PDAL (24), github.com/OSGeo/PROJ (17), github.com/laspy/laspy (11), github.com/GeoscienceAustralia/DynAdjust (10), github.com/libLAS/libLAS (10), pria.us (10), github.com/noaa-ngs/htdp (8), huggingface.co (7), github.com/PointCloudLibrary/pcl (6), schemas.opengis.net (5), gis.blm.gov (5), github.com/semuconsulting/pynmeagps (5), github.com/norwegian-geotechnical-institute/kof-parser (4), noaa-cors-pds.s3.amazonaws.com (4), github.com/mrahnis/opusxml (3), github.com/semuconsulting/pyrtcm (3), github.com/semuconsulting/pysbf2 (3), github.com/mozman/ezdxf (2), github.com/KubaSzostak/JobXML (2), github.com/OpenRoLand/rw5 (2), github.com/semuconsulting/pyubx2 (2), github.com/davidcaron/pye57 (2), github.com/willsmith443/12da_to_agent (1), github.com/davidpettersson/joddla (1), sourceforge.net (1), proj.org (1), apps.epsg.org (1), github.com/GeoscienceAustralia/GeodesyML-Java-Bindings (1), www.blm.gov (1).
- **Standards (32):** RINEX 2, 3, 4; Compact RINEX (Hatanaka); SP3, RINEX clock, IONEX, ERP, Bias-SINEX; SINEX 2.02; ANTEX 1.4 and 2.0; BLQ; RTKLIB .pos and .stat; CSRS-PPP files, BYN grid; Trimble JobXML; Topcon GTS-7, Sokkia SDR, Nikon raw; Carlson RW5, TDS raw, FieldGenius raw; STAR*NET .dat; DynaML, DNA text; GNU Gama XML; KOF, GeoLab IOB, Columbus text; DXF; LandInfra and InfraGML, GML, KML, GeoPackage, WKT 2, GGXF, GeoTIFF; GeoJSON (RFC 7946); Shapefile; 12d ASCII; LAS 1.0 to 1.5; LAZ, COPC; E57 (ASTM E2807); NTv2 .gsb; ISG format; PROJ strings, PROJJSON, GTG; PRIA eRecording XML; ISO 19152, ISO 17123, ISO 19111; ASPRS accuracy standard 2024; EPSG registry and Guidance Note 7-2; Satellite interface documents (GPS, Galileo, BeiDou, GLONASS); IERS Conventions 2010.

## Not known (194)

- **Data services (30):** cddis.nasa.gov, celestrak.org, datacenter.iers.org, etrs89.ign.fr, files.igs.org, garner.ucsd.edu (FTP), holt.oso.chalmers.se, hpiers.obspm.fr, icgem.gfz.de, igs-rf.ign.fr (FTP), igs.gnsswhu.cn (FTP), igs.ign.fr (FTP), igs.org, www.igs.org, isdc-data.gfz.de, itrf.ign.fr, maia.usno.navy.mil, navigation-office.esa.int, nfs.kasi.re.kr (FTP), ngdc.noaa.gov, planetarycomputer.microsoft.com, sideshow.jpl.nasa.gov, ssd.jpl.nasa.gov, vdatum.noaa.gov, www.aiub.unibe.ch, www.dot.state.mn.us, www.fema.gov, www.isgeoid.polimi.it, www.navcen.uscg.gov, www.oregon.gov, zhw-b.s3.cloud.switch.ch.
- **Tests and examples outside `testdata/` (6 rows):** crates/cli/tests/gnss.rs (one ephemeris of the ESA book TM-23); crates/adjust/tests/published_nets.rs, crates/adjust/tests/level_net.rs, nets of the same source in crates/jobs/tests/runs.rs and crates/cli/tests/project.rs, and one row for single values in datum.rs, precision.rs and weights.rs of crates/adjust/src, crates/cli/src/request.rs, crates/cli/tests/adjust.rs and the examples of docs/dev/CLI.md (all Stuttgart network examples); crates/adjust/src/distributions.rs (NIST/SEMATECH handbook); three examples in docs/research/math/02-observations.md, F.4, F.7 and F.10 (Middle Harbour paper of UNSW).
- **Data built into the program (3):** crates/geodesy/data/spcs83.tsv, for one zone that comes from a regulation of Kentucky; frame-parameters.tsv, for 6 lines from the EPSG dataset, EUREF and the Canadian Geodetic Survey; plates.tsv, from a paper.
- **Test vectors (123):** numbers of EPSG Guidance Note 7-2, EUREF and Moritz (20, geodesy), numbers from the Stuttgart network examples (56, also computed ones that take their data), the notes of R.E. Deakin on traverses (2) and a paper on resection by H. Ince and others (3), both in adjust, the ASPRS accuracy standard (1, adjust/g8-asprs), an xyHt article (3), Pope's table of tau (1), the WSDOT manual, the papers of Karney and Vincenty, an ESA book, a web log and two conference papers (the second is Sokol and others, INGEO 2014: observations/a5-iso-manual, observations/a5-iso-automatic), the paper on the global spatial data model (1, observations/f12-gsdm); in gnss the exercise of the ESA book TM-23 (5), the IERS programs GMF.F and DEHANTTIDEINEL (2), a program of TU Wien (1) and the report of TU Delft on LAMBDA (3: f3-reduction, f4-search, f5-partial).
- **Samples (18 sources):** www.federalregister.gov (44), landxml.org (22), github.com/geospace-code/georinex (20), github.com/buildingSMART/IFC4.x-IF (18), webapp.csrs-scrs.nrcan-rncan.gc.ca (10), github.com/International-GNSS-Service/GeodesyML (8), github.com/tomojitakasu/RTKLIB (8), easysurveying.wordpress.com (5), spatialreference.org (4), www.aiub.unibe.ch (4), gis.idwr.idaho.gov (3), gismaps.kingcounty.gov (2), vdatum.noaa.gov (2), ww2.trimble.com (1), services.arcgis.com (1), holt.oso.chalmers.se (1), maia.usno.navy.mil (1), www.denvergov.org (1).
- **Standards (14):** NMEA 0183; RTCM 2, 3 and NTRIP; UBX, SBF, NovAtel OEM, GREIS, BINEX; Leica SKI ASCII, GSI, DBX, HeXML; AASHTO SDMS; LandXML 1.0 to 2.0; DWG; DGN; IFC 4.3; GeodesyML, IGS site log; MISMO reference model; ALTA/NSPS survey standards 2026; the makers' ppm constants, formulas of ISO 17123-2, -3 and -4 and centring formulas of STAR*NET in the code of crates/observations; the tables of GMF, Niell and MOPS in the code of crates/gnss. Unlike test data, these are part of the product.

The other 386 rows are free: SQLite, 3 data services, 360 test vectors, 3 files of points, 4 files with invented rules, 5 tables built into the program, our file of methods for the rules of California, 6 sources of samples and 3 groups of standards.

## Whom to ask first

Nobody has been contacted. In this order: the IGS (use and passing on), AIUB in Bern (CODE products), IGN (ITRF and ETRS89 files), GFZ (GNSS products), Onsala (ocean loading), ESA (which text holds for its orbit products). A person can settle some rows by opening a page that refuses programs: FEMA, VDatum, NAVCEN, Planetary Computer, and the licence of the IFC text.
