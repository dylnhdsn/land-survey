# Market research on land surveying software (unit R2)

Date: 2026-12-24. All pages were read on this date unless a line says otherwise. Public pages only.

## Summary

**The five findings that matter most for what to build first**

1. **Nobody we found sells the whole path from field data to a checked plat, with a data layer and an agent API.** TPC Desktop and Carlson Survey cover raw data to plat today, but by hand, inside a desktop program, with no agent API found. The closest commercial rival, [LineWork](https://lineworkhq.com/), reads deeds and plats, draws the record, compares it with field points and checks finished sheets. It lists drafting, least squares and a legal description writer as "Soon", and its home and pricing pages mention no API. One solo open source project, [SurveySuite](https://github.com/crieck2010/survey-suite), claims the full path, but only for Emlid GNSS files. The lead is open, but others are moving to the same place.
2. **The single parts do not set a product apart.** At least twelve tools state least squares. Deed plotting costs from about $0.25 a page. GitHub shows 44 hits for Civil 3D agent servers. What we did not find is the join, open to other programs: observation, adjustment, boundary, drawing and legal description held in one record that must agree with itself.
3. **Checking looks like a better first product than drawing.** Drafting is the largest single task in the one real time study we found, but still only about 18% of the hours ([Canada, 2018](http://web.archive.org/web/20240727193844/https://www.acls-aatc.ca/wp-content/uploads/2018/09/Cost-Study-FINAL.pdf)). Surveyors on the forums accept AI for checking and reading, and distrust it for judgement. The 2026 ALTA/NSPS rules contain many checks a program can run. LineWork already sells sheet checks, but we saw no sign that it checks against raw observations.
4. **Users complain most about cost, slow or buggy programs, and data that breaks between programs.** They rarely ask for "provenance" or "uncertainty" by name. So sell the result (nothing lost, nothing typed twice, errors caught), and let the data layer be how it is done. Read and write the files they have, and do not ask them to leave their CAD.
5. **The US market is real but small, so price and reach matter.** About 7,000 firms with staff, 58% of offices with under five people. Our own estimate of US office software spend is $23 to $170 million a year, on assumed seat counts. Price anchors for a small firm are TPC Professional at $995 a year and Carlson Survey at about $2,350 once. Published "market size" reports in the billions are not credible.

**Two facts that set the timing.** The 2026 ALTA/NSPS standards took effect on 2026-02-23. The new US datums are in beta until at least March 2027. The official switch is projected for September 2027, as [reported by the Wisconsin State Cartographer](https://www.sco.wisc.edu/2026/12/10/modernized-national-spatial-reference-system-coming-in-september-2027/); we found no NGS page that gives this date, and earlier dates have slipped. A data layer that stores datum, epoch and covariance with every point is easier to sell during such a change than after it.

**What we would build first.** An engine without a screen that (1) reads raw field files without loss, (2) adjusts them, (3) checks a finished plat and legal description against them and against the ALTA rules, and (4) is open to agents through an API. Automatic drafting for one state and one survey type comes next. Section 8 gives the reasons. The open source parts for this exist under licences that also fit a closed product (section 6).

**What we could not confirm**

- Whether small firms would pay for this. We found no survey of buyers. Ask ten firms before building much.
- Any measured US figure for hours from field to plat. The time study is Canadian; US figures are single opinions or vendor claims.
- What LandSurv.ai can do. It claims the most (about 20 agents, field data to plats), but its pages barely loaded and show no price, customer or proof.
- The accuracy of any AI deed reader, plat checker or drafter. We found no independent test, and we tested nothing ourselves.
- Reddit r/Surveying (automated reading not allowed), and the Autodesk forum, G2 and Capterra (refused). The complaints therefore come mostly from one forum.
- Several prices: Leica Infinity bundles, LISCAD, 12d Model, current US Trimble list prices (the best list is from 2023-24). Civil 3D and BricsCAD prices come from search results, not from an opened maker's page.
- Whether tools without a documented API truly have none. "Not found" means only that.

A longer list is in Appendix B.

## How to read this report

- **No mark**: the page was opened and the statement seen there. **†**: seen only in a search result; the page was not opened. **‡**: general knowledge, no source checked.
- **LIST** = the maker's own price or a list price in a public contract. **RESELLER** = a dealer's page. **USER REPORT** = somebody said so.
- Pages were read as extracted text by several research helpers and merged. The claims that carry the summary were opened a second time: LineWork, the Autodesk pages, Mach9, the ALTA changes, TPC prices, the STAR\*NET command line, the survey3d roadmap, the SurveySuite readme and eight key licence files.
- **Checks on the finished report.** All links were called by program, except the main forum, Autodesk and a few shops known to refuse; three were dead and are marked, about twenty sites refuse programs but answered a normal page read or are marked †. Ten links drawn at random were compared with their sentences: nine held, and one price was wrong and was removed. The other prices from public contract files were then compared with those files.
- Vendor pages say what vendors want to say. Nothing was installed or tested.
- **Access to the main forum.** RPLS.com lets a normal page fetch read its threads, and those reads gave the quotes. It answers scripts with a bot check. Our attempt to check all quotes by script ran into that check and was stopped, so only a sample was read twice (section 3).

## 1. The tools, by job

**In short**

- A survey CAD seat for a small US firm costs about $2,000 to $3,500 once, or about $400 to $2,900 a year.
- "Field to finish" means that coded points become symbols and lines. It works when crews type the right codes and the office keeps the code tables. TPC Desktop and Carlson Survey hold all the steps from raw data to plat, but a person drives them. No established product we read about claims to do it automatically.
- Uncertainty is normally a report at the end of the adjustment. We found no maker that says it travels with each point into the drawing. Esri's Parcel Fabric is the nearest: it stores error ellipses as data.
- Field apps exchange files only. We found no public API for any of them.
- We found no product that plans a whole survey.

### 1.1 Office processing and adjustment

#### Trimble Business Center (TBC)
- **Maker / platform:** Trimble. Windows desktop ‡.
- **Does:** GNSS, total station and level processing, adjustment, survey CAD, surfaces; higher plans add point clouds, GIS and UAV ([plans](https://geospatial.trimble.com/en/products/software/trimble-business-center/subscription-plans)).
- **Licence:** one-year subscription, one named user per seat ([plans](https://geospatial.trimble.com/en/products/software/trimble-business-center/subscription-plans)). Perpetual licences (dongle or software key) are still documented ([help](https://help.fieldsystems.trimble.com/tbc/licensing-perpetual.htm)). Trimble is pushing owners to subscribe: a trade-in discount ends December 31 (plans).
- **Plans:** Starter (adjustment, basic CAD). Site + Field ("field-to-finish survey CAD"). Survey + Mapping (adds point clouds, GIS). Four or more specialty plans. **Starter lists "CAD" but not "CAD + drafting"** (plans).
- **In:** RINEX, JobXML, DXF/DWG, DGN, LAS/LAZ, E57, FXL, 12da, KML, geodatabase, IFC and many more ([list](https://help.fieldsystems.trimble.com/tbc/3805.htm)). Scripts read STAR*NET DAT, FBK, LISCAD FLD, Leica GSI and HeXML, TDS RAW, Carlson RW5, SDR, Topcon TXML ([help](https://help.fieldsystems.trimble.com/tbc/20412.htm)).
- **Out:** third-party exports and GIS write-back are stated; a full export list was not read.
- **Scripting:** import scripts are plain Python files run by IronPython and can be edited ([help](https://help.fieldsystems.trimble.com/tbc/20412.htm)). Macros use Trimble Macro Language and IronPython ([resource sheet](https://cdn.shopify.com/s/files/1/1726/7267/files/TBC_Resources.pdf)). A public macro set needs "at least the Survey Advanced license" and had to be split in two when TBC 5.90 moved IronPython 2.7 to 3.4 ([GitHub](https://github.com/RonnySchneider/SCR_Macros_Public)).
- **Strength:** widest set of raw formats found. Trimble now advertises "AI-driven feature extraction and automated reporting" ([product page](https://geospatial.trimble.com/en/products/software/trimble-business-center)).
- **Weakness:** users ask for reports that the product does not give directly, such as horizontal and vertical precision shown separately after adjustment ([community thread](https://community.trimble.com/discussion/standard-deviation-positional-accuracy-report)). Macros run inside the desktop program.

#### Leica Infinity
- **Maker:** Leica Geosystems (Hexagon). Windows desktop ‡.
- **Does:** levels, total stations, GNSS, imaging UAV and scanners in one project; network adjustment; volumes; export to CAD, GIS and BIM ([product](https://leica-geosystems.com/en-US/products/gnss-systems/software/leica-infinity)).
- **Licence:** modular; subscription or perpetual. No price on the maker's page.
- **Formats:** GSI, LEV, RINEX, SP3, RW5, HeXML/LandXML, DXF, DWG, DGN (2023 datasheet) †. Drawing templates import and export as DWT, DWG and DXF ([drafting guide](https://leica-geosystems.com/products/gnss-systems/software/leica-infinity/how-to-create-drawings-to-document-your-field-work)).
- **API / scripting:** not found.
- **Strength:** one project for all Leica sensors, with a Drafting module and reusable sheets. **Weakness:** no public price; modules bought one by one.

#### Topcon MAGNET Office (was "Topcon Office" for a time)
- Topcon returned to the MAGNET name with v2026.0. Windows 10/11, standalone, no other CAD needed ([dealer FAQ, status 2026-10-08](https://thatcadgirl.com/faq/what-you-should-know-about-purchasing-topcon/)).
- **Survey module:** "finished survey CAD deliverables" for plots and subdivisions; includes MAGNET Tools, which processes and adjusts total station, GNSS and level data.
- **Licence:** perpetual (first year of service plan included) or 1- and 3-year subscription. Sold through dealers.
- **Formats:** DWG and DXF in and out; RVT in. **API:** not found.
- **Strength:** low dealer entry price. **Weakness:** repeated renaming, and dealers list many licence variants, so price comparison is hard.

#### Carlson Survey / SurvNET
- **Maker / platform:** Carlson Software, Kentucky. Windows. Runs on built-in IntelliCAD, built-in AutoCAD OEM, or the user's own AutoCAD ([product](https://www.carlsonsw.com/product/carlson-survey/)).
- **Does:** raw data editor, traverse adjustment, SurvNET least squares, field to finish, COGO, deed entry, map check, lot layout, labels, surfaces, legal description from the drawing.
- **SurvNET:** adjusts total station, GPS and level data together. Sold inside Survey; also listed alone at $595 in 2018 ([WA State list](https://apps.des.wa.gov/contracting/PPISoftwarecarlson.pdf)). No current stand-alone listing found.
- **Licence:** perpetual, standalone or network; two activations per seat ([dealer FAQ, 2026-10-09](https://thatcadgirl.com/faq/what-you-should-know-about-purchasing-carlson/)).
- **Formats:** native DWG; user-defined point import and export. RW5 raw data ‡.
- **API:** no Carlson API found. IntelliCAD itself offers LISP, COM and C++ interfaces †.
- **Strength:** perpetual price, and the broadest boundary/plat tool list among the general survey packages read. It has rules that fix label overlaps automatically. **Weakness:** automation goes through the CAD platform.

#### MicroSurvey STAR*NET
- **Maker:** MicroSurvey (Hexagon). Windows. STAR*NET 15 announced 2026-12-03 ([news](https://www.microsurvey.com/products/starnet/whats-new/)).
- **Does one job:** least squares for 1D, 2D and 3D networks from total stations, levels, GNSS and gyroscopes ([product](https://www.microsurvey.com/products/starnet/)).
- **Licence:** perpetual floating, one year of maintenance ([store](https://store.microsurvey.com/products/microsurvey-star-net)). The store now sells only Plus, Pro and Ultimate. **The cheapest entry is $2,855.** An older upgrade table also had cheaper "Lev" and "Standard" levels †.
- **In:** plain text, one record per line, "can be edited with any text editor" (product); converters for major makers. **Out:** CSV, TXT, KML, DXF, LandXML ([directory](https://geo-matching.com/products/star-net)).
- **Automation:** the feature table lists "Automated adjustments from command line" and 65,000 stations ([table](https://www.microsurvey.com/products/starnet/pricing/)). An older release describes both as Ultimate features †. Ultimate costs $10,725.
- **Strength:** trusted name; open text input. The maker claims it is mandatory in some jurisdictions (product; maker claim). **Weakness:** no drafting. The maker itself says "Interpreting raw listing files takes experience" ([v15 news](https://www.microsurvey.com/news/introducing-starnet-15-modernize-your-project-deliverables/)).

#### GeoLab
- **Maker:** GeoLab Solutions / Callon Dietz, Ontario; earlier BitWise Ideas. Windows ([features](https://www.geolabsolutions.com/features)).
- **Does:** 1D, 2D, 3D and mixed adjustment, pre-analysis, internal and external reliability, deformation, geoids, transformations. No software limit on stations.
- **Price:** $1,050 for "GeoLab Software for one-year" ([shop](https://www.geolabsolutions.com/geolab-products/get-started)).
- **In:** plug-ins for Bernese, DiNi, FBK, GSI, GrafNet, Bluebook, SINEX, TDS, SDR and others. **Out:** KML and listing files (features).
- **API:** yes, an add-on. It is file-based: the program must be open on one tab, polls for a `*glcmd.txt` file every several seconds, runs it and writes a result file ([API page](https://www.geolabsolutions.com/geolabapi)).
- **Strength:** deepest statistics of the paid tools read. **Weakness:** no plats; awkward API.

#### Columbus (Best-Fit Computing)
- Windows 10 Pro. Version 4.6; the site footer says 2023 ([pricing](http://bestfit.com/pricing.html)).
- 1D, 2D and 3D; pre-analysis; covariance, ellipses, ellipsoids and "ALTA uncertainty errors"; up to 25,000 stations ([features](http://bestfit.com/features.html)).
- **In:** OPUS, STAR*NET, Trimble, RW5, Ashtech, Leica, Topcon, Bluebook. **Out:** CSV. Adjusts from a text file as well as from the screen (features).
- **Strength:** cheap; free version adjusts your own files ([free version](http://bestfit.com/freeVersion.html)). **Weakness:** signs of low maintenance: old geoid models (2012 and earlier), known touch-screen crash. No API found.

#### TPC Desktop (Traverse PC)
- **Name check:** the same product family. Company: Traverse PC, Inc.; product: TPC Desktop, now "TPC 2027" ([home](https://traverse-pc.com/)). For PC / Windows.
- **Does:** traverses, COGO, least squares, drawings, legal descriptions, plat checking, PLSS, surfaces, without a separate CAD program ([comparison](https://traverse-pc.com/purchase/)).
- **Licence:** subscription, 3 months or 1 year. Perpetual stopped as a regular product 2024-09-01 ([licences](https://traverse-pc.com/licenses/)), but is offered "a few times each year"; at the time of reading 25% off, no price shown ([blog, Nov/Dec 2026](https://traverse-pc.com/renting-vs-owning-why-a-tpc-perpetual-license-is-still-a-smart-investment/)).
- **Edition limits (tick marks checked in the page source):** blunder detection and positional tolerance reports start at Premium. ALTA error ellipse test, PLSS, linework codes and LandXML are Professional only (comparison).
- **Formats:** DXF, DWG, DGN, SHP, KML/KMZ, LandXML, CSV, Emlid CSV. **API:** not found.
- **Strength:** lowest-cost complete path from raw data to plat for a small US firm. **Weakness:** own CAD, desktop only, no scripting found.

#### 12d Model
- **Maker:** 12d Solutions, Australia. Survey, civil and water design ([home](https://www.12d.com/)).
- Survey group: "Process and adjust survey observations in a least-squares environment". Licensed by discipline, per seat, quote only ([UK pricing](https://12d.co/pricing/)).
- Maintenance is 15% of purchase price a year; subscription also exists ([third-party guide](https://layeredgeo.com.au/articles/12d-model-cost-licence-australia)).
- **Scripting:** 12dPL, a language based on a subset of C++, with a public manual †.
- **Formats:** 12da is its exchange format, which TBC reads ([TBC list](https://help.fieldsystems.trimble.com/tbc/3805.htm)).
- **Strength:** strong macro language and survey-to-design chain. **Weakness:** no US plat focus found; closed prices.

#### LISCAD (and LISTECH Neo)
- **Maker:** LISTECH, Melbourne (Hexagon). LISCAD 2026 released October 2026, described as fixes and small improvements ([news](https://listech.com/about-us/news/2026/10/liscad-2026-release)).
- Modules: input/output, COGO, modelling, volumes, rigorous least squares adjustment, design, point cloud. DWG, DGN and LandXML ([LISCAD](https://listech.com/products/liscad)).
- Neo is LISTECH's "next generation" product. Its CAD module is said to make "final quality plans" with no third-party CAD ([Neo](https://listech.com/products/neo)).
- **Licence:** perpetual or subscription for both. Price on request. API: not found.

#### rmGEO (rmDATA, Austria)
- The maker now leads with **rmDATA Geomatik**, a subscription platform. Only its "Professional" level includes "GEO functionality", which covers geodetic measurement data ([price page](https://www.rmdatagroup.com/en/software/rmdata-geomatik/pricing-model/)). That this replaces the older rmGEO product is our reading, not confirmed.
- **Useful model:** a base platform plus cheap "production modules". Each module bundles object models, imports, exports, scripts, coding templates and print layouts for one client's or authority's rules (for example Austrian division plans). This is close to "per-county plat rules as a package".

#### Others that matter (one line each)
- **SALSA** (Applied Research Laboratories, UT Austin): free, GPL-3.0, rigorous 3D geodetic least squares with public source ([site](https://arlut.utexas.edu/salsa/)). The best open engine or cross-check found for this project; check the GPL terms before linking.
- **n4ce** (Applications in CADD, UK): survey processing, CAD editor, volumes, point clouds; £700-£1,795 a year ([products](https://appsincadd.co.uk/products/)).
- **LSS** (UK): survey and terrain modelling; "for £250 a year" ([site](https://www.dtmsoftware.com/)).
- **GEOgraf** (HHK, a Trimble company, Germany): cadastral CAD/GIS with ALKIS and NAS interfaces and matching field software ([site](https://www.hhk.de/produkte/geograf/)). Price not found.
- **Covadis** (France, on AutoCAD): third-party "indicative pricing 500 - 1000", no currency †. Weak.
- **SCC** (Atlas Computers, Ireland): survey processing; price not found †.

### 1.2 Drafting and plats

#### Autodesk Civil 3D
- **Platform / licence:** Windows; subscription only ‡.
- **Survey:** survey database, least squares (`.lsi` in, `.adj` and `.lso` out), then update the database and drawing ([workflow](https://help.autodesk.com/cloudhelp/2023/ENU/Civil3D-UserGuide/files/GUID-879389D0-C49B-49A0-B542-F89F617ECE0E.htm)). The help text covers "distance and angle measurements" ([about](https://help.autodesk.com/cloudhelp/2023/ENU/Civil3D-UserGuide/files/GUID-00FB26B1-BAB5-4190-B3FB-7FE3624E7F1E.htm)); we did not see GNSS vectors mentioned there.
- **Field to finish:** needs three matching set-ups: linework code set, description keys, figure prefix database ([help](https://help.autodesk.com/cloudhelp/2023/ENU/Civil3D-UserGuide/files/GUID-2DC2AA57-057B-41AC-BA2E-C893FF01A300.htm)).
- **Formats:** DWG, FBK, LandXML; point files. **API:** .NET, plus COM for the gaps; .NET "exposes less than the COM API" ([guide](https://help.autodesk.com/cloudhelp/2024/ENU/Civil3D-DevGuide/files/GUID-DD447A5A-DF8B-4905-8BFC-4CBFA1C7C121.htm)). Forum users report very limited survey features in .NET and direct edits of the SQLite file †.
- **Strength:** the file format clients and engineers expect ‡; large add-on market. **Weakness:** survey points can lose their link to the database after undo ([2016 blog](https://cadpilot.com/home/jump-on-c3d/jump-on-c3d/2016/12/20/reprise-civil-3d-survey-sand-traps/)); wrong default units caused trouble in one state's set-up ([WisDOT, 2020 version](https://c3dkb.dot.wi.gov/Content/c3d/knwn-isu/knwn-isu-wisdot-c3d20-sdb.htm)). Both are old.

#### Carlson with IntelliCAD
See Carlson Survey above. Same program; IntelliCAD is included, so no Autodesk subscription is needed. The OEM version includes an AutoCAD engine.

#### MicroSurvey CAD, embeddedCAD, inCAD
- **CAD** runs on included IntelliCAD. **embeddedCAD** runs on included AutoCAD OEM. **inCAD** adds to your own AutoCAD or Civil 3D ([dealer FAQ, 2026-10-08](https://thatcadgirl.com/faq/what-you-should-know-about-purchasing-microsurvey/?print=pdf)). The 2027 versions need Windows 11.
- Field to finish, COGO, lot closures, metes and bounds descriptions, cadastral annotation, 3D least squares, point clouds in Ultimate. DWG, DXF, DGN, DAE, SHP, KML ([features](https://www.microsurvey.com/products/mscad/pricing/)). Which edition first includes least squares was not verified.
- **Scripting:** LISP functions that reach the MicroSurvey database ([help](https://helpdesk.microsurvey.com/article/57-microsurvey-cad-lisp-programming)). Better documented than Carlson's, as far as we found.

#### BricsCAD with survey add-ons
- DWG CAD; now under the Octave brand (Hexagon group). **Pro**, not Lite, lists the "Land surveying toolset" and support for third-party applications; Lite has LISP ([store](https://bricscad.octave.com/store/bricscad)). Licences: 1 year, 3 years or perpetual. Lite is sold only in packs of 5 seats.
- Leica data links are a selling point ([Pro](https://bricscad.octave.com/bricscad/pro)).
- **SurveyTools for BricsCAD** (MicroSurvey) is the survey add-on found. One dealer says it is subscription only; the maker's store sells it perpetual as well. We trust the store.

#### Bentley OpenRoads Designer
- Road design with survey: raw formats, feature coding, "Adjustments: least squares, compass, Crandall, and transit" ([product](https://www.bentley.com/en/products/openroads-designer/)).
- Field to finish through feature definitions and link codes. South Dakota DOT's guide says linework is automatically assigned the correct symbology and level ([guide](https://dot.sd.gov/media/yrngpj0c/ord-survey-processing-guidelines.pdf)).
- **Fit:** aimed at state DOTs and engineering firms. Too costly for a small boundary firm unless a DOT asks for it. API details not found.

#### Esri ArcGIS Pro Parcel Fabric
- A parcel record system, not a plat drafting tool. Needs the Professional user type ([user types](https://www.esri.com/en-us/arcgis/products/user-types/overview)). Can be deployed in a file, mobile or enterprise geodatabase, with a REST API in enterprise ([help 3.2](https://pro.arcgis.com/en/pro-app/3.2/help/data/parcel-editing/deploylicenseparcelfabric.htm)).
- **Least squares on record dimensions,** with outlier tests and 95% error ellipses stored as fields on points ([help 3.5](https://pro.arcgis.com/en/pro-app/3.5/help/data/parcel-editing/analyzeadjustmentresults.htm)). **The best example found of uncertainty kept as data.**
- **Scripting:** `arcpy.parcel.AnalyzeParcelsByLeastSquaresAdjustment` ([tool](https://pro.arcgis.com/en/pro-app/3.5/tool-reference/parcel/analyze-parcels-by-least-squares-adjustment.htm)).

#### QGIS with plugins (free)
| Plugin | What it states | State |
|---|---|---|
| [Survey Adjustment & Network Analysis](https://plugins.qgis.org/plugins/survey_adjustment/) | 2D, levelling, GNSS and mixed least squares; chi-square, reliability, ellipses; JSON and HTML reports; GeoPackage output | v1.1.2; one author |
| [QNET](https://plugins.qgis.org/plugins/QNET/) | Control network least squares, free and robust | v1.0.0, 2025-12; 1,373 downloads |
| [COGO Workbench](https://plugins.qgis.org/plugins/cogo_workbench/) | Paste a legal description, review each call against its clause, closure, parcels; optional AI deed reading | v1.2.1, 2026-11-25; 196 downloads |
| [SurveyingCalculation](https://plugins.qgis.org/plugins/SurveyingCalculation/) | Traverse, resection, network, area division | Last release 2015 |

Strength: free, open formats, Python. Weakness: small plugins by single authors, and no plat drafting workflow found. COGO Workbench's review step ("Nothing is drawn until you review the calls") is a good pattern for AI agents.

#### Deed plotters
- **Net Deed Plotter** (Greenbrier Graphics): Windows. Area, closure, precision ratio, gaps and overlaps, missing call. Made for non-surveyors. Version 5.62 dates from 2019 ([site](https://deedplotter.com/)).
- **Metes and Bounds** (Sandy Knoll): Windows, macOS, iOS. Closure analysis, compass rule, section drawings; DXF, KML, SHP and CSV; AI help to make a call list ([site](https://www.tabberer.com/sandyknoll/more/metesandbounds/metes.html)).
- **BoundaryLogic Trace** (was DeedPlotter AI): web. AI reads the calls; "A deterministic coordinate geometry engine does the math" ([blog](https://boundarylogic.com/blog/looking-for-a-model-to-process-deeds-and-easements-heres-what-you-need-to-know/)). DXF export is free ([pricing](https://boundarylogic.com/trace/pricing/)).
- **Deed Reader Pro:** $40 a month paid yearly or $50 monthly, from a forum post †.

### 1.3 What the office tools state about uncertainty

| Tool | Least squares | What it reports |
|---|---|---|
| TBC | Yes | Reference factor, covariance terms, ellipses ([report](https://help.fieldsystems.trimble.com/tbc/398.htm)); ALTA/NSPS relative tolerance report ([users](https://community.trimble.com/discussion/altansps-allowable-relative-tolerance-report)). In that thread the tolerance had to be set by hand to 0.07 ft + 50 ppm |
| Leica Infinity | Yes, 1D/2D/3D †; network adjustment | Adjustment reports ([processing](https://leica-geosystems.com/products/gnss-systems/software/leica-infinity/capabilities/processing)); content not verified |
| MAGNET Office | "Processing and adjusting"; method not stated | Not found |
| Carlson SurvNET | Yes | Chi-square, ellipses, relative ellipses between two points at 95%, ALTA option ([2022 tutorial](https://files.carlsonsw.com/mirror/manuals/Carlson_2022/source/Tutorials/SurvNet/LstSqrTut.htm)) |
| STAR*NET | Yes | Statistics, reliability of positions; PDF report new in v15 |
| GeoLab | Yes | Residual tests, internal and external reliability, relative confidence regions |
| Columbus | Yes | Covariance, ellipses, ellipsoids, ALTA uncertainty |
| TPC Desktop | Yes; can weight by RTK RMS | Positional tolerances; ALTA 0.07 ft + 50 ppm at 95% |
| 12d Model | Yes | Not found |
| LISCAD / Neo | Yes; Neo has minimally constrained option | Not found |
| rmDATA Geomatik | Not stated on pages read | Statistical tests in the deformation module |
| Civil 3D | Yes | Text output; ellipses by network style † |
| MicroSurvey CAD | Yes, 3D | Not found |
| OpenRoads | Yes | Not found |
| Parcel Fabric | Yes, on parcel dimensions | Outliers, 95% ellipses stored as attributes |
| QGIS | By plugin | Ellipses, reliability, JSON |
| SALSA | Yes | Not read in detail |
| BricsCAD, Deed Plotter, Metes and Bounds | Not stated | Closure and precision ratio only (deed plotters) |

### 1.4 Field to finish: what is automated today

| Step | State today | Evidence |
|---|---|---|
| Read raw data | Good within a brand; converters across brands | TBC scripts, STAR*NET converters, GeoLab plug-ins |
| Reduce and adjust | Automatic run; person sets weights and rejects blunders | Esri's advice is to fix the largest outlier, then rerun |
| Codes to symbols and linework | Automatic **if** codes and tables match | Civil 3D, Carlson, MicroSurvey, TPC Professional, TBC, OpenRoads |
| Fix bad coding | Partly manual | Carlson has an "Inspector" to check and redraw; TBC now keeps moved labels after reprocessing ([2025.10 notes](https://help.fieldsystems.trimble.com/tbc/release-notes/2025.10.htm)) |
| Deed to geometry | Typed calls; AI reading is arriving | BoundaryLogic, COGO Workbench, Metes and Bounds |
| Boundary decision (which corner holds) | Human. No tool read claims to do it | Absence of evidence |
| Labels, line and curve tables, legal description | Commands and rules, started by a person | Carlson, TPC, MicroSurvey |
| Sheet, notes, certificates, county rules | Templates | Infinity templates, rmDATA modules, Plat Mapper |
| Check of finished plat | Map check of closure; TPC turns CAD lines and labels back into survey data for checking ([home](https://traverse-pc.com/)) | |

**Reading for the product (our inference):** the gaps are (a) one open data model from raw observation to plat label, with uncertainty kept, (b) an API that needs no open desktop program, (c) the sheet, notes and jurisdiction-rule step, and (d) checks that compare plat, deed and field data. Adjustment and symbol drafting are well served; join them by files (DWG, LandXML, STAR*NET text, RW5, JobXML) first.

### 1.5 Field data collection

| Tool / maker | What it does | Platform | Licence | Formats | API / scripting |
|---|---|---|---|---|---|
| **Trimble Access** (Trimble) | GNSS, optical and scan data in one job; COGO, coding, staking. Add-on apps: Roads, Pipelines, Mines, Tunnels, Monitoring. ([plans](https://geospatial.trimble.com/en/products/software/trimble-access/subscription-plans)) | Windows and Android controllers; DWG and NWD copy only to Windows devices ([files](https://help.fieldsystems.trimble.com/trimble-access/latest/en/data-files-supported.htm)) | One-year subscription, or perpetual through a dealer. The two types cannot be mixed. (plans) | In: CSV, TXT, DXF, SHP, LandXML, RXL, 12da, KML/KMZ, IFC, DWG, TTM, GENIO, RWCX (files). Job data: JOB and JobXML (JXL) | No public API found. Reports and exports are XSLT stylesheets run on JobXML. ([export](https://help.fieldsystems.trimble.com/trimble-access/latest/en/job-custom-export.htm)) |
| **Leica Captivate** (Hexagon) | 3D field software for Leica total stations and GNSS | v12: MS60, TS60, CS20 and others. Captivate 2027: TS20, CS50, CS30, CC180, CC200, other Windows tablets ([features](https://leica-geosystems.com/products/total-stations/software/leica-captivate/new-features)) | Licence per device plus Customer Care Package (CCP). New releases need an active CCP. (features) | IFC, DWG/DXF, XML, ASCII ([datasheet](https://cm-dr.leica-geosystems.com/-/media/files/leicageosystems/products/datasheets/leica%20captivate%20ds%200621en%20lr.ashx)) † | None found |
| **Carlson SurvPC / SurvCE** (Carlson) | Works with many brands of instrument. Modules: Basic (total station), Robotics, GPS, Roading, Hybrid+, BIM, Monitoring, Tunneling. ([modules](https://globalgpssystems.com/carlson-survpc)) | SurvPC: Windows. SurvCE: Windows CE/Mobile, an old platform. † | One-time purchase by module ([listing](https://www.sourceforge.net/software/compare/SurvPC-vs-Trimble-Access)) † | DXF, DWG, SHP, XML, DGN, ASCII, DTM ([brochure](https://content.dicarlotech.com/hubfs/Software/SurvPC/carlson-survPC_brochure.pdf)) †; raw data RW5 | None found. RW5 is a text format ‡ |
| **MAGNET Field** (Topcon, also Sokkia) | Total station and GNSS collection, staking, roads, hybrid. Sold for a time as "Topcon Field"; release notes of July 2026 use MAGNET Field again. ([notes](https://www.aptella.com/wp-content/uploads/2026/08/MAGNET-Field-v2026.0-Release-Notes-July-2026.pdf)) † | Windows; onboard version. MAGNET Field Mobile: Android, iOS ([Aptella](https://www.aptella.com/product/topcon-field-mobile/)) | 1 or 3 year subscription with all modules, or perpetual by module | Topcon pages claim "over 100+" formats in one place and "more than 50" in another † | None found |
| **FieldGenius** (MicroSurvey, Hexagon group) | Map-driven collection, linework without codes, COGO, staking, roads. Works with many GNSS brands. ([Bad Elf](https://bad-elf.com/pages/microsurvey-field-genius)) | Windows 10/11 and Android ([pricing](https://www.microsurvey.com/products/fieldgenius-for-android/pricing)) | Subscription or perpetual, with 1 year maintenance (pricing) | DXF, TXT, CSV, SHP ([listing](https://platform.softwareone.com/product/fieldgenius-for-android/PCP-9094-0248)) †; LandXML alignments (pricing) | None found |
| **Emlid Flow / Flow 360** (Emlid) | Phone app for Reach receivers plus web office. Coding, linework, COGO, localization, staking. GNSS only. | Android, iOS, web | Free, Pro, Business ([plans](https://docs.emlid.com/emlid-flow/workspace-and-team-management/plan-management/)) | CSV, DXF, SHP, KML ([Flow 360](https://emlid.com/emlidflow360/)) | None found |

**Strengths and weaknesses**

| Tool | Strong | Weak |
|---|---|---|
| Trimble Access | One job file for optical, GNSS and scan. JobXML is documented by a schema linked in each file, so it is a good import target. | Prices not on the maker's site. Stylesheets need XSLT skill. |
| Captivate | Deep link to Leica instruments. | Yearly care package cost. No open interface found. |
| SurvPC | Mixed brands. Pay once, by module. | Cost adds up: a total station + robotics + GNSS set is $3,750 (section 2). SurvCE is on a dead platform. |
| MAGNET Field | Subscription has every module. | Subscription stops working after 12 months without renewal. |
| FieldGenius | Low price. Many receivers. Phones and tablets. | The multi-platform version got Leica and GeoMax robots only in release 3.1, July 2025 ([news](https://www.microsurvey.com/news/fieldgenius-3-1-connect-more-setup-faster-manage-smarter/)) †. Support for other robots was not checked. |
| Emlid Flow | Cheapest. Free tier covers basic collection. | No total station. No boundary tools seen on its feature pages. |

We searched for recent surveyor opinions comparing these apps and found none worth citing. Strengths and weaknesses above are our reading of maker pages.

### 1.6 Planning

#### GNSS planning tools

- **Trimble GNSS Planning Online** (web). Input: place, date, time, duration, constellations. Output: satellites in view, geometry, ionosphere. ([TBC help](https://help.fieldsystems.trimble.com/tbc/22735.htm)) It opens in a browser with no licence step mentioned; "free" is not stated on the page we read.
  - Users say the web version cannot draw obstructions by direction, though the old Windows tool could: "A major impediment to assessing the sky is allowing for a user to map the obstacles". ([Trimble Community, 2023](https://community.trimble.com/discussion/adding-obstacles-in-trimble-gnss-planning-online-tool-1)) We did not check if this has changed.
  - No API found.
- **Others.** Most GNSS office suites can draw sky plots and DOP charts for single points, with obstructions drawn by hand. Research tools use a terrain model for this instead. ([paper](https://iris.polito.it/retrieve/handle/11583/2715515/e384c430-48c4-d4b2-e053-9f05fe0a1d67/paper.pdf)) † SurvPC shows a live sky plot in the field. ([help](https://help.carlsonsw.com/en/survpc/main-menu/equip/monitor-skyplot/monitor-skyplot.html)) †
- With four or five constellations, pure satellite counts matter less than before. Obstructions and occupation times matter more ‡.

#### UAS flight planners, only as they touch survey control

| Tool | Point for survey control | Price | Automation |
|---|---|---|---|
| **DJI Pilot 2** (on controller) | Area, oblique, strip and waypoint routes. Terrain follow and RTK are set in the app. † | not found; ships with DJI enterprise controllers ‡ | Routes are KMZ files in the published WPML format, so another program can write them. ([WPML](https://developer.dji.com/doc/cloud-api-tutorial/en/api-reference/dji-wpml/overview.html)) † |
| **DJI FlightHub 2** (cloud) | Fleet and route management. No control network tools seen. | $99 for 1 month Professional; Enterprise $3,280 for 1 year, 1 device ([store](https://store.dji.com/product/dji-flighthub-2), [Enterprise](https://store.dji.com/product/dji-flighthub-2-enterprise-version-1-year-1-device)) † | OpenAPI named for the on-premises version † |
| **PIX4Dcapture / Capture Pro** | **Discontinued.** Support "officially ended"; Pix4D advises against use. ([notice](https://support.pix4d.com/hc/end-of-life-pix4dcapture)) A rival's blog gives 2025-07-31 for Capture Pro. ([Pixpro](https://www.pix-pro.com/blog/pixpro-vs-pix4d)) | gone | none |
| **DroneDeploy** | Flight plus cloud processing. Unlimited GCP mapping is listed on the "Advanced" plan, which has no public price. ([pricing](https://dronedeploy.com/pricing)) | $4,188/yr Flight & Analysis | not checked |
| **UgCS** (SPH Engineering) | Terrain following from your own DEM or DSM. The pricing page does not mention ground control. ([pricing](https://shop.sphengineering.com/pages/ugcs-license-types-pricing)) | $109/month or $1,090 perpetual (Pro) | SDK with Enterprise. Exports KMZ to DJI Pilot 2 † |

Ground control layout is handled by rules of thumb. Esri Site Scan: at least 3 points, 5 recommended for any site. ([Esri](https://support.esri.com/en/technical-article/000023040)) † DJI: at least 3, 4 or more recommended. ([DJI FAQ](https://enterprise.dji.com/dji-terra/faq)) One search for a tool that predicts map accuracy from a control layout found none.

#### Planning support for a whole survey

| Need before going out | What exists | What is missing |
|---|---|---|
| **Network design and expected accuracy** | **STAR*NET** pre-analysis: give a layout and expected errors, get error ellipses. It can test ALTA tolerance at 95%: "Run an adjustment or pre-analysis and check in the Positional Tolerance Check section of the listing". ([MicroSurvey](https://helpdesk.microsurvey.com/article/2373-testing-relative-error-ellipses-to-satisfy-alta-or-class-and-order-standards)) **JAG3D** (GPL v3) "supports a pre-analysis of an intended network." ([JAG3D](https://software.applied-geodesy.org/en/)) **MOVE3** is for "design, adjustment and quality control" of networks. ([MOVE3](https://move3software.com/)) | The user must invent the layout, type the points and shots, and choose the error values. The tool checks a plan; it does not propose one. |
| **Same, in the big suites** | One forum user was told by a Leica rep that Infinity lacks network pre-analysis (2023). ([RPLS](https://rpls.com/?p=1569548)) † Nothing found for Trimble Business Center or Carlson SurvNET. | Weak evidence. Check manuals before any claim. |
| **Choosing control** | NGS Data Explorer, OPUS shared solutions and CORS data by JSON API. ([NGS](https://geodesy.noaa.gov/web_services/index.shtml)) | We found no tool that ranks marks by quality, reach, sky view and fit to the network. |
| **GNSS sessions** | Trimble GNSS Planning Online. NGS proposals ask for a network sketch and an observation schedule, and at least two independent static occupations of 2 h or more per mark. For RTK, at least three occupations of 5 minutes or more, agreeing within 3 cm horizontal and 5 cm ellipsoid height. ([OP guide](https://geodesy.noaa.gov/OPUS-Projects/user_guide/section2.html)) | These rules can be checked by a program. We saw no tool that builds the sketch and schedule for the user. |
| **Total station and scanner setups** | Research only: programs that choose scan positions from a model of the site. ([ISPRS 2026](https://isprs-annals.copernicus.org/articles/XI-1-2026/111/2026/isprs-annals-XI-1-2026-111-2026.pdf), [review](https://www.cyberbuild.eng.ed.ac.uk/sites/cyberbuild.eng.ed.ac.uk/files/attachments/Planning_for_Scanning__A_Review.pdf)) † | No commercial setup planner for land surveyors was found in two searches. |
| **Drone flights** | Good route planning, terrain following. | Control layout by rule of thumb. No accuracy forecast found. |
| **Whole job** (records, control, setups, crew time, equipment, expected accuracy) | Nothing found. | **Possible gap.** |

**Is the gap real?** The math is old and well known. A Purdue course describes pre-analysis as something to do "Prior to any deployment of equipment or instruments in the field". ([Purdue](https://engineering.purdue.edu/~bethel/ep.pdf)) The missing part is joining the pieces and proposing a layout. The evidence does not show that small firms want this or would pay for it. That must be asked. Many boundary jobs may be too small for formal network design ‡.

A cheap first step: an API call that takes a site outline, finds NGS marks and CORS, proposes a control layout, runs pre-analysis against the ALTA tolerance, and returns a schedule. Data sources and math for this are public.

### 1.7 GNSS processing and the new US datums

#### NSRS modernization: status in late 2026

| Fact | Source |
|---|---|
| Core beta products and tools were released 2026-09-15. | ([NOAA, updated 09/23/26](https://oceanservice.noaa.gov/geodesy/road-to-modernization.html)); ([Iowa DOT, 2026-10-08](https://iowadot.gov/announcement/2026-10-08/natfr2022-beta-testing)) |
| Open for testing "until at least March 2027" (summary of the page, not a checked quote). | ([NGS beta](https://beta.ngs.noaa.gov/)) |
| The beta site marks NATRF2022 (and Pacific, Caribbean, Mariana frames), NAPGD2022 and SPCS2022 as final. DDS, OPUS Static and NCAT are beta. | ([NGS beta](https://beta.ngs.noaa.gov/)) |
| After "at least six months of testing" NGS will "formally publish the modernized NSRS." That page gives no adoption date. | ([GPS World, 2026-10-07](https://www.gpsworld.com/?p=116718) (read before its robots.txt was seen)) |
| NAD 83 and NAVD 88 remain official until approval and rollout. First reference epoch is planned as 2020.00. | ([NGS FAQ](https://geodesy.noaa.gov/datums/newdatums/FAQNewDatums.shtml)) |
| Last day for OPUS Projects 5 and leveling submissions in the current NSRS: 2027-01-13. | ([NGS notice, 2026-07-13](https://content.govdelivery.com/accounts/USNOAANOS/bulletins/41fc2a7)) |
| After that, OPUS Projects 5 still computes baselines and adjustments during the transition, but not for publication. | same |
| "OPUS 6 will not be available when the new NSRS is officially adopted by the Federal government." | ([GPS World, 2026-08-05](https://www.gpsworld.com/?p=116298)) |

**Sources disagree.** The NGS progress page still says OPUS is "PENDING FOR BETA RELEASE" ([progress](https://geodesy.noaa.gov/datums/newdatums/TrackOurProgress.shtml)), but the beta site runs OPUS-S 5.2. The FAQ expects the federal vote "likely in mid 2026", which does not fit a test period to March 2027. We treat the beta site and the autumn notices as current. Two outside pages now report that NGS **projects the official switch for September 2027**: the [Wisconsin State Cartographer, 2026-12-10](https://www.sco.wisc.edu/2026/12/10/modernized-national-spatial-reference-system-coming-in-september-2027/) and [Lidar News, 2026-12-22](https://lidarnews.com/nsrs-modernization-day-september-2027-natrf2022/). The second lists the first among its sources, so they are not independent. Lidar News adds that a federal vote, an endorsement and a Federal Register notice are still to come, and that the date "has slipped more than once". We found no NGS page with this date. An April 2026 article expects the official change in 2027 ([Geo Week](https://www.geoweeknews.com/news/don-t-be-scared-of-nsrs-modernization-be-prepared)) †.

#### OPUS family

| Version | State | What it does |
|---|---|---|
| **OPUS-S / OPUS-RS (today)** | Live | GPS only. Other signals in the file are ignored. Static 2 to 48 h; rapid static 15 min to 2 h. RINEX 2 and 3. Results by email in ITRF2014 and NAD 83(2011) epoch 2010.0, with UTM, State Plane and NAVD 88 by GEOID18. "Within a few centimeters" under normal conditions. ([about](https://geodesy.noaa.gov/OPUS/about.jsp)) |
| **OPUS-S 5.2** | Beta | M-PAGES engine. GPS, GLONASS, Galileo, BeiDou, QZSS. Output "standard" or "standard + JSON". ([beta](https://beta.ngs.noaa.gov/OPUS/)) |
| **OPUS-RS** | To end | It will not be in the modernized NSRS. OPUS-S will take multi-GNSS files under 2 h instead. ([NGS slides, June 2026](https://ncgs.state.nc.us/docs/NGS_NCDWG_202606_update.pdf)) |
| **OPUS Projects 5.3** | Live, publishing ends 2027-01-13 | Multi-mark networks with the PAGES engine. Only trained managers may create a project. ([OP](https://geodesy.noaa.gov/OPUS-Projects/OpusProjects.shtml)) Accepts RTK and post-processed vectors in GVX format. ([about](https://geodesy.noaa.gov/OPUS/about.jsp)) |
| **OPUS 6.0** | In development | Cloud rewrite; one mark, one or more occupations. (NGS slides) |
| **OPUS 6.1** | In development, no date | Many marks in a network; replaces OPUS Projects. (NGS slides) Leveling and total station input is planned. ([GPS World](https://www.gpsworld.com/?p=116298) (read before its robots.txt was seen)) |

- Shared solutions "should not be used as geodetic control", says NGS as quoted by [GPS World](https://www.gpsworld.com/?p=116298) (read before its robots.txt was seen).
- **NGS web services** return JSON: Geoid, Gravity, Data Explorer (control marks), NCAT (conversion), VDatum Tidal, OPUS (shared solutions), NCN (CORS). ([list](https://geodesy.noaa.gov/web_services/index.shtml)) The OPUS API has lookups by mark ID, radius and box, at most 500 results, and no upload call. ([OPUS API](https://geodesy.noaa.gov/web_services/opus-api.shtml)) These services are a direct base for a "find control near my site" function.

#### Other GNSS processors

| Tool | What it does | Input and limits | Licence | Automation |
|---|---|---|---|---|
| **AUSPOS** (Geoscience Australia) | Static solution anywhere on Earth. ITRF, GDA2020, GDA94. | Dual-frequency GPS only; other systems ignored. At least 1 h; 6 h or more for centimetre level. RINEX 2, 3, 4. ([GA](https://www.ga.gov.au/geodesy/sgc/wwwgps/)) Up to 20 files per job. ([NSW](https://www.spatial.nsw.gov.au/__data/assets/pdf_file/0015/230622/2022_Janssen_and_McElroy_APAS2022_practical_guide_to_AUSPOS.pdf)) † | Free | Web form; no API found |
| **CSRS-PPP v5** (Natural Resources Canada) | Precise point positioning, static or kinematic. Ambiguity fixing for GPS and Galileo. | GPS, GLONASS, Galileo (Galileo since 2025-05-14 with rapid and final products). Frame IGc20 since 2026-01-11. Output PDF, SUM, POS, CSV and more. ([info](https://webapp.csrs-scrs.nrcan-rncan.gc.ca/geod/tools-outils/ppp-info.php?locale=en)) | Free, account needed † | NRCan slides of 2018 list "Script for automated/batch processing" as a submission route. ([IGS](https://files.igs.org/pub/resource/pubs/workshop/2018/IGSWS-2018-PY04-05.pdf) (read before its robots.txt was seen)) Present state not confirmed. |
| **RTKLIB** and **RTKLIB-EX** (was demo5) | RTK, PPK and PPP toolkit. EX is tuned for low-cost receivers. ([repo](https://github.com/rtklibexplorer/RTKLIB)) | RINEX and raw receiver files. EX 2.5.1 is the latest release, dated 22 June (year not shown). ([releases](https://github.com/rtklibexplorer/RTKLIB/releases)) | BSD 2-clause; commercial use allowed. ([licence](https://raw.githubusercontent.com/rtklibexplorer/RTKLIB/main/license.txt)) Free | Console programs on Windows and Linux. Good to embed. |
| **Emlid Studio 1.13** (2026-12-09) | Static and kinematic PPK, stop and go, drone photo geotags, RINEX conversion. ([log](https://docs.emlid.com/emlid-studio/reference/changelogs/)) | RINEX, UBX, RTCM3. ([docs](https://docs.emlid.com/emlid-studio)) † | Free † | None found |

Weak points: OPUS, AUSPOS and CSRS-PPP are single-owner public services with no uptime promise that we saw. RTKLIB needs skill and gives no NSRS tie by itself. Debian lists open security bugs in RTKLIB's RINEX reader ([Debian](https://tracker.debian.org/pkg/rtklib)) †, so run it in a sandbox on files from others.

### 1.8 Photogrammetry and point clouds

| Tool / maker | What it does for a surveyor | Platform | Licence | Formats out | Automation |
|---|---|---|---|---|---|
| **PIX4Dmatic 2.x** (Pix4D) | Photos, phone scans and lidar to point cloud, DSM, orthomosaic. Analyst and Pro add DTM, TIN, contours and CAD vectors. ([pricing](https://www.pix4d.com/pricing/pix4dmatic/)) | Desktop | Monthly, yearly, 3 years. One-time licences through sales. | not listed on pages read | PIX4Dengine SDK is a separate Python product, price by quote (Pix4D FAQ, link now 404) † |
| **PIX4Dsurvey** | Merged into PIX4Dmatic as the Analyst plan on 2026-01-05. Support ends December 2027. ([notice](https://support.pix4d.com/hc/pix4dmatic-and-pix4dsurvey-unification)) | - | closed | - | - |
| **PIX4Dmapper** | Older photogrammetry tool. **No sale or renewal from 2027-01-01. Support ends 2027-12-01.** ([timeline](https://support.pix4d.com/hc/pix4dmapper-end-of-support-timeline)) | Desktop | closing | - | - |
| **Agisoft Metashape Pro** | Photogrammetry with ground control and full reports | Windows, macOS, Linux | Perpetual, one machine | LAS, E57, DXF, GeoTIFF and others ‡ | **Strong.** Script from the command line without a screen: `metashape.sh -r <script.py> -platform offscreen`. ([headless](https://agisoft.freshdesk.com/support/solutions/articles/31000133141-how-to-run-the-script-in-headless-mode-from-the-command-line)) Python is in Pro only; a stand-alone Python module exists. ([docs](https://www.agisoft.com/pdf/metashape_python_api_2_3_0.pdf)) † |
| **DJI Terra** | DJI photos and lidar to maps and clouds. Ground control and check points. L2 lidar processing is free. No upgrade fee from V5.0.0. ([FAQ](https://enterprise.dji.com/dji-terra/faq)) | Windows ‡ | Yearly or permanent | GeoTIFF, LAS, LAZ, PLY, OBJ, PCD and more (FAQ) | TerraAPI is a cloud service on DJI servers ([FAQ](https://developer.dji.com/doc/terra_api_tutorial/en/faq.html)) † |
| **Trimble RealWorks** | Scan registration, inspection, volumes, orthophotos, modelling. Tiers: Starter, Core, Performance, Storage Tank. ([plans](https://geospatial.trimble.com/en/products/software/trimble-realworks/subscription-plans)) | Desktop | Yearly, or perpetual through a dealer | E57, LAS, LAZ, PTS, RCP † | None found |
| **Leica Cyclone REGISTER 360 PLUS** | Scan registration for Leica scanners | Windows ‡ | Yearly, or permanent on the NASPO list | E57, LGS, RCP ([tutorial](https://sites.google.com/view/unsurveyed/my-tutorials/deliver/3dr-flow-tool-for-leica-cyclone-3dr)) | Command line mode; the tutorial says it needs a Cyclone WORKFLOW licence |
| **Leica Cyclone 3DR** | Clean, classify, mesh, compare and extract from clouds | Windows ‡ | Yearly | not checked | JavaScript engine; scripts can run from a command line ([scripting](https://leica-geosystems.com/products/laser-scanners/software/leica-cyclone/leica-cyclone-3dr/scripting-in-cyclone-3dr)) |
| **CloudCompare 2.14.0** (2026-12-13) | General cloud and mesh tool: compare, ICP, ground filter, volumes, sections. ([release](https://cloudcompare.org/release/index.html)) | Windows, Linux, macOS (Apple silicon) | Open source, free. GPL ‡ | LAS, E57, PLY, PCD, ASC, OBJ, STL ([command line](https://www.cloudcompare.org/doc/wiki/index.php/Command_line_mode)) | **Strong.** Long command list, plus the CloudComPy Python module ([repo](https://github.com/CloudCompare/CloudComPy)) † |

Weak points: photogrammetry tools do not draw a survey plat. PIX4Dmatic Analyst and RealWorks draw lines, but the drawing work moves to CAD. DJI Terra leans to DJI sensors. CloudCompare has no survey coordinate systems or feature codes ‡. Its GPL licence must be checked before it is built into a closed product; calling it as a separate program is the usual way ‡.

### 1.9 New entrants and AI claims

Product pages are vendor claims unless a line says otherwise.

#### Most relevant to the idea

| Product / maker | What it does today (per its pages) | Price | Formats / API | Proof, size, weak points |
|---|---|---|---|---|
| **LineWork**, formerly TerrainPlot. Founders Vance Grissom, Brandon Hills, Antonio Ferris; started from talks in fall 2023 ([story](https://lineworkhq.com/story)) | Finds deeds, plats and legals in a records package, draws them, checks closure, georeferences them, exports to CAD. Takes the crew's points and reconciles "found vs. called". Checks finished sheets against a checklist, sheet against sheet, and set against record ([home](https://lineworkhq.com/)) | LIST: Research $125/device/month; QA/QC $99, $249 or $449/month for 20, 60 or 125 sheets; both from $179/month; extra sheets $8 ([pricing](https://lineworkhq.com/pricing)). An older landing page shows other terms: $125/month plus redraws at $10/hour ([landing](https://lineworkhq.com/landing/)) | In: PDF, DOC, TIFF, JPEG, CSV/TXT points. Out: DXF, redline PDF. No API or MCP seen | Named surveyors give testimonials (vendor-chosen). Investor page: [pre-seed, invested 2024, amount not given](https://verissimo.vc/verissimo-portfolio/terrainplot); that page calls the firm Merestone, with the same three founders. **Sheet drafting, least squares and legal writer are marked "Soon".** Plat redraws come back "within one business day" |
| **LandSurv.ai**, LSAI, Inc. | About 20 "agents": raw data, COGO, boundary/deed, DXF, RINEX, contours, stakeout, Civil Drafter, Civil 3D connector, "AI Gateway and REST API" ([site list](https://landsurv.ai/), [gateway](https://gateway.landsurv.ai/)). Search text says Civil Drafter connects to Civil 3D over MCP and can make complete boundary plats from field data and deeds ([civildrafter](https://civildrafter.landsurv.ai/) †) | not found | REST API is named, but no endpoints were readable | **Broadest claim, least proof.** Pages show little without JavaScript. No customers, founder, funding or price seen. The plat claim is unconfirmed |
| **SurveySuite** and survey-agent, C. Rieck (solo, open source) | Emlid CSV import, coded linework, weighted least squares with a written report, PDF plat with line and curve tables. It refuses to draft if the adjustment is not valid ([README](https://github.com/crieck2010/survey-suite)) | Free, MIT | Python engines plus a command line. Agent layer sequences import, records, checks and a review package | Repository created 2026-09, 1 star. Agent layer is ["pre-commercial development"](https://github.com/crieck2010/survey-agent) (read from the copy inside survey-suite); Windows build leaves it out. Import is described for Emlid files only |
| **survey3d** (GitHub user sumedho, open source) | Traverse, network least squares from Leica GSI and Trimble JobXML, field-to-finish codes, parcels, closures, TIN, plan sheets to PDF/SVG ([repo](https://github.com/sumedho/survey3d)) | Free, MIT | Rust. CSV, DXF, LandXML, LAS, GeoPackage. **Own MCP server** with audit trail and undo | Created 2026-10-21, 0 stars. Its roadmap says ["No legal descriptions; DXF only"](https://github.com/sumedho/survey3d/blob/main/docs/ROADMAP.md). Generic plan sheets, not US plats |
| **Mach9** (founded 2021, CEO Alex Baikovitz) | Web CAD that drafts curbs, striping, poles, signs, wires and breaklines from mobile, aerial and terrestrial scans ([site](https://www.mach9.ai/)) | Not published ("contact") † | Out: DXF, DWG, SHP, GDB, LandXML †. API not found | [$34M Series A, $49M total](https://amerisurv.com/2026/10/21/mach9-raises-34m-series-a-to-bring-civil-engineering-into-the-ai-era/). [Nearly 100 customers, 2,500+ projects; described as private beta](https://techcrunch.com/2026/10/21/mach9-raises-34m-after-pivoting-to-ai-cad-software/). Speed claims (10x) are the vendor's. Buyers named are large firms and DOTs |
| **Plat Mapper**, Forefront Design Specialist | Civil 3D add-in for plat exhibits and legal sheets, one or hundreds at a time, from GIS and deeds ((https://www.forefrontdesignspecialist.com/plat-mapper.html)) | LIST: PRO about $7,000/seat; LT $4,000/seat. Subscription; period not stated | Civil 3D. No API seen | Aimed at pipeline and right-of-way exhibits. "AI" claim is not explained |
| **ALTA-Plot / Legal-Plot** family | Reads a title commitment, fetches linked exception documents, plots them, writes Schedule B text, Table A items and certificate into a drawing. Legal-Plot also writes legals from CAD linework ([guide](https://alta-plot.com/guide), [Legal-Plot](https://legal-plot.com/)) | LIST: ALTA-Plot 25 credits $25, 200 for $100; 5 credits per commitment plus 1 per plotted exception ([pricing](https://alta-plot.com/pricing)). Legal-Plot 50 for $29, 200 for $99; CAD Bridge $400/year ([pricing](https://legal-plot.com/pricing)) | DWG, KML, GeoJSON, DXF, geodatabase, ZIP. Guide mentions a "Legal-Plot API"; no public docs seen | Best evidence that ALTA paper work can be automated. It uses no field data. Maker's legal name and customers not found |

#### Deed readers and plotters

| Product | Price (LIST unless noted) | Output | API | Notes |
|---|---|---|---|---|
| **BoundaryLogic** (formerly DeedPlotter AI) | App $29.99 or $49.99/seat/month, $3.00 per AI plot ([its own comparison, Aug 2026](https://boundarylogic.com/blog/comparing-ai-tools-for-plotting-metes-and-bounds/)). API $2.00 falling to $1.00 per call ([API pricing](https://boundarylogic.com/api/pricing/)) | DXF, GeoJSON, SHP, KML, PDF | **Yes, a REST API**: text or scan in; calls, closure, polygon, DXF and GeoJSON out ([API](https://boundarylogic.com/api/)) | Access through sales. Up to 4 minutes per complex document. No adjustment or legal writing described. Plat reading is on its undated [roadmap](https://boundarylogic.com/roadmap/) |
| **Deed Reader Pro** | $25/month or $18/month billed yearly (from the rival's comparison above; not checked on its own price page) | DXF, ArcGIS traverse, Word, Excel ([site](https://www.deedreaderpro.com/)) | None per that rival | Reads cursive. 30-day trial |
| **Deed Traverse Pro**, IAmTheMap LLC | [$0.25/page; 5 pages free](https://deedtraversepro.com/) | SHP, KMZ, ArcGIS, DXF, PDF | Not seen | Also PLSS, Texas abstracts, plats |
| **Surveycadpro** | Not listed | DXF, DWG, KML, PDF ([site](https://surveycadpro.com/)) | "API access" named, no docs | Weak page: anonymous testimonials and an unexplained "28% Closure Accuracy" |
| **CADastral** | not found | DXF † ([site](https://cadastral.pro/)) | not found | Site sent us to a sign-in page; not followed |
| **Boundary.IQ** (open source) | Free, MIT | DXF, legal description text ([README](https://github.com/band72/Boundary.IQ)) | Local REST server | Claims "95%+" of closures resolved; no test data shown. Compass rule can hide a misread call, so "resolved" is not "correct" (our judgement) |
| **GeoRuler**, Connect Brands LLC | DXF depends on subscription; price not found | Phone app, maps, DXF | **MCP server** ([listing](https://glama.ai/mcp/servers/davimaciel1/georuler-mcp)) | Land-measurement app, not survey grade |

Also seen: TractBuilder (ArcGIS Pro add-in with AI parsing), Numeriqs Description Reader for AutoCAD (2026-03), DeedPro, Land Intelligence, DeedAI by Acres (all † or named in the BoundaryLogic comparison).

#### Review, records and linework

- **Survey XYZ**: AI review of plats and legals; beta, per search text. The [site](https://surveyxyz.com/) showed only its title. Price not found.
- **TerraCAD, built by Red Buffer**: a neural network that predicts which survey points connect. This is the only find aimed at linework from *uncoded* total station or GNSS points. Vendor reports [89% connection accuracy and 80% recall on clean data; Civil 3D link is still planned](https://redbuffer.ai/portfolio/automating-survey-to-cad-workflows-with-ai-powered-civil-engineering-intelligence/). At 80% recall a drafter must still find the missing fifth.
- **Title research**: RecordsOnline (Texas, June 2026, lists surveyors as users), TitleBrain, TitleTrackr, V7 deed agents. All †, built for title firms first. Adjoiner research for surveyors was not described ([RecordsOnline release](https://www.prnewswire.com/news-releases/recordsonline-unveils-its-ai-suite-for-title-at-tlta-2026-pairing-three-ai-engines-with-professional-examiner-review-302791568.html) †).
- **AirWorks**: aerial data to CAD. A 2023 trade article says it extracts ["usually around 85 percent"](https://www.xyht.com/aerialuas/tackling-the-aerial-to-cad-bottleneck/) of linework, with people finishing it (2023-04). The [site](https://www.airworks.io/) now speaks mostly to telecom, power and engineering.
- **Looq AI**: handheld photogrammetry. Funding totals disagree, $3.75M to $4.65M, all † ([CB Insights](https://www.cbinsights.com/company/looq/financials)).
- **Old warning sign**: a [$100,000 prize for automated ALTA surveys](https://www.herox.com/AiLTA) got no qualified prototype by October 2017.

#### Business and workflow software

| Product | Finding |
|---|---|
| FieldCamp | Proposal to sealed plat as a workflow. States that ["your CAD tool still does the math"](https://fieldcamp.ai/land-surveying/). Price not listed |
| SurveyOps | Jobs, dispatch, invoices, "Ops AI" questions † ([site](https://survey-ops.com/ai-land-surveying-software)). Price not found (page did not render) |
| Survey Manager App | CRM, QGIS plugin with AI assistant, and [GIS Asset Builder at $290/year: address to editable DXF and Exhibit A](https://surveymanagerapp.com/) |
| ServGround, Qfactor | Survey-specific business tools † |
| QuoteIQ | Contractor CRM with an MCP connector; not survey-specific † |
| Lydia Solutions | People plus AI. Useful price marks: boundary or lot plat $800-$1,500, ALTA $1,500-$3,000 for drafting ([LIST](https://lydia-solutions.com/)) |

None of these computes survey geometry, so far as seen.

#### Incumbents

| Maker | AI today | What it is not |
|---|---|---|
| **Trimble** | TBC Assistant (beta) now ["can execute certain workflows in your project"](https://assets.ctfassets.net/citn2sn5tdjr/3HLkhNY9uZg1zNDgPdX6Fi/a8b0d8b66090d9c45290a8252039bb05/Trimble_Business_Center_Release_Notes_-_v2026_20_-_English_US.pdf) (v2026.20 notes); in [2026.10](https://help.fieldsystems.trimble.com/tbc/release-notes/2026.10.htm) it was described as chat. Agent Studio and Trimble Assist sit in Trimble Connect. [Six of ten listed Connect AI features are available](https://www.marketscale.com/industries/engineering-and-construction/which-trimble-connect-ai-tools-contractors-can-actually-use-today) | No AI plat drafting, legal writing or MCP for TBC found. **This is the incumbent to watch**: it holds the field data, the adjustment and now an acting assistant |
| **Autodesk** | Civil 3D MCP server, tech preview; it can query, change and check objects, and [Autodesk Assistant is the only listed client](https://help.autodesk.com/view/ADSKMCP/ENU/?guid=ADSKMCP_AutoCADCivil3DMcp_autodesk_autocad_civil_3d_mcp_html) | No parcel, plat or legal description AI found |
| **Esri** | MCP beta for location services, [since 2026-06-29](https://www.geolink.dev/en/blog/arcgis-mcp-ai-assistants) (third party). Pro Assistant 3.8 beta can use MCP servers † (community post) | No official MCP server that drives ArcGIS Pro. A parcel fabric assistant appears only on a [third-party roadmap post](https://www.sidwellco.com/arcgis-pro-3-6-esri-updates-2025-roadmap/) † |
| **Carlson** | 2026 list: [deed reader imports text from PDF and detects settings](https://carlsonsw.com/api/wp-content/uploads/Carlson-2026-Improvement-List-web.pdf); the list text has no "AI". Point Cloud Advanced [creates linework for curbs, buildings, paint](https://carlsonsw.com/product/carlson-point-clouds); a search summary calls this AI-based, the page did not | No agent, assistant or MCP found |
| **Hexagon / Leica** | GeoCloud has AI point classification †. A third-party directory lists [one Hexagon MCP server](https://apis.io/providers/hexagon/); not confirmed at Hexagon | Nothing found for Infinity |
| **Topcon** | MAGNET 2026.0 adds an AI help chatbot and voice commands; MAGNET Bridge extracts signs, poles and markings † ([news](https://corsstations.com/news/topcon-launches-magnet-2026-0-with-ai-tools-voice-control-and-smarter-gnss/), [product](https://www.topconpositioning.com/us/en/solutions/technology/infrastructure-software-and-services/magnet-bridge)) | Help and scan extraction, not drafting |
| **Bentley** | MicroStation MCP server, open to outside agents, for [all MicroStation 2026.2 users](https://www.bentley.com/en/blog/microstation-mcp-ai/) (2026-11-18). [Product page](https://www.bentley.com/en/infrastructure-ai/mcp-servers/) still says Technology Preview | No OpenRoads server listed |

#### Independent evidence and user reactions (thin)

- Geo Week News, 2026-12-16: a rival vendor says early tools get users only [30-40% of the way](https://www.geoweeknews.com/articles/from-point-clouds-to-cad-can-ai-reunite-measurement-and-interpretation/) to a final deliverable. A Trimble expert there says "AI feature extraction cannot enhance the underlying positional accuracy of your dataset." Both speakers sell products.
- RPLS forum, April 2026: some use ChatGPT and Claude for field reports, deed closures and level loops. Others refuse: ["I would never have allowed AI to handle any data, especially if a judgement call is needed."](https://rpls.com/forums/strictly-surveying/using-ai-in-your-survey-workflow/)
- Texas board, 2024-11-14: AI is allowed as a tool, but licensees must review output and stay responsible, and must protect client data ([opinion 71](https://www.pels.texas.gov/nm/2024/pao-71-response.pdf)).
- **No independent accuracy test was found for any deed reader, plat drafter or plat checker.** A published test on real records would set a newcomer apart.

#### Judgement: who is closest, and what is missing

| Candidate | Records | Field data in | Adjustment | Linework | Plat sheet | Legal writer | Data layer | Agent API |
|---|---|---|---|---|---|---|---|---|
| LineWork | Yes | Points only | Soon | From records | Soon | Soon | Inside the app | Not seen |
| LandSurv.ai | Claimed | Claimed | Not shown | Claimed | Claimed | Claimed | Not shown | Claimed |
| SurveySuite | In progress | Emlid CSV | Yes | Yes, coded | Yes, PDF | Yes (metes and bounds) | Project file | Partial (CLI, agent layer) |
| survey3d | No | GSI, JobXML | Yes | Yes, coded | Generic sheets | No | Yes (SQLite, audit) | **Yes (MCP)** |
| ALTA-Plot | Yes | No | No | From records | ALTA drawing starter | Yes (Legal-Plot) | No | Named only |
| Mach9 | No | Scans | No | Yes, from scans | No | No | Not shown | Not seen |
| Trimble TBC | No | Yes | Yes | Yes, coded ‡ | Drafting tools | Not checked | Desktop project | Built-in assistant; macros |

**Ranking for the full idea:** LineWork first as a commercial threat, because it has the buyers, the record data and the missing steps on its list. Trimble second, because it has the rest and the money but no visible US plat focus. SurveySuite and survey3d show that one person can build the engine in months, so **the engine alone is not a moat**. What would be: tested correctness, state and county plat rules, traceable results, and links to the tools firms already use.

## 2. Prices

US dollars unless stated. "Undated" or "none" means that the page shows no price date; it was live on the reading date. **Every row was read on 2026-12-24.** Prices marked † were seen only in a search result.

### Office and drafting

| Tool | Edition | Type | Price | Kind | Source | Page date |
|---|---|---|---|---|---|---|
| TBC | Starter | Subscription, year | $922 | RESELLER | [AAI Survey](https://aaisurvey.com/products/trimble-business-center-subscription) | Undated |
| TBC | Starter | Subscription, year | $1,025 | RESELLER | [AllTerra Central](https://allterracentral.com/collections/survey-equipment) | Undated |
| TBC | Site and Field | Subscription, year | $1,849 | RESELLER | [AAI Survey](https://aaisurvey.com/products/trimble-business-center-subscription) | Undated |
| TBC | Survey and Mapping | Subscription, year | $2,776 | RESELLER | [AAI Survey](https://aaisurvey.com/products/trimble-business-center-subscription) | Undated |
| TBC | Site and Field (UK) | Subscription, year | £1,369.57; sale £1,300 | RESELLER | [SEP](https://www.sepltd.com/buy/office-software-services/trimble-business-center/) | Undated |
| TBC | Aerial Survey (UK) | Subscription, year | £2,943.48; sale £2,900 | RESELLER | SEP, same | Undated |
| TBC | Enterprise (UK) | Subscription, year | £4,091.30; sale £4,000 | RESELLER | SEP, same | Undated |
| TBC | Site Modeling, dongle (UK) | Perpetual | £4,895.65; sale £4,800 | RESELLER | SEP, same | Undated |
| TBC | Survey Intermediate, dongle / network | Perpetual | $3,265 / $2,865 | LIST in state contract | [WA State](https://apps.des.wa.gov/contracting/Trimble.Survey.USA.Catalog_23-FEB-2024.xlsx) | 2023-24 |
| TBC | Survey Advanced, dongle / network | Perpetual | $4,805 / $4,405 | LIST in state contract | [WA State](https://apps.des.wa.gov/contracting/Trimble.Survey.USA.Catalog_23-FEB-2024.xlsx) | 2023-24 |
| Leica Infinity | Core | Term not stated | $770 | RESELLER (shown as "List Price") | [FLT Geosystems](https://secure.fltgeosystems.com/software/leica-office-software/leica-infinity-core-lca969678/) | Undated |
| Leica Infinity | Basic | Perpetual (node-locked or floating) | $500 | LIST in state contract, old | [WA State](https://apps.des.wa.gov/contracting/KRLeicaGeomatics.pdf) | Aug 2018 |
| Leica Infinity | Adjustment 3D module | Perpetual | $1,550 | LIST, old | WA State, same | Aug 2018 |
| Leica Infinity | Complete GNSS & Terrestrial | Perpetual | $6,540; care $850/yr | LIST, old | WA State, same | Aug 2018 |
| Leica Infinity | Current Survey bundles | Both | not found | - | - | - |
| MAGNET Office | Basic (SKU 1064657) | Subscription, 12 months | $495 | RESELLER | [Capital Surveying](https://www.capitalsurveyingsupplies.com/topcon-sokkia-magnet-office-basic/); term from EngineerSupply † | Undated |
| MAGNET Office | + Survey | Subscription and perpetual options | $850 default; range $510-2,550 by option | RESELLER | [Capital Surveying](https://www.capitalsurveyingsupplies.com/topcon-sokkia-magnet-office-survey-software/) | Undated |
| MAGNET Office | + Survey + Site Prep | Subscription and perpetual options | $2,200-6,885 by option | RESELLER | [Capital Surveying](https://www.capitalsurveyingsupplies.com/topcon-sokkia-magnet-office-survey-site-prep-complete/) | Undated |
| Carlson Survey 2027 | IntelliCAD | Perpetual | $2,349.95 | RESELLER | [Carlson Preferred Solutions](https://carlsonps.com/collections/all) | Updated 2026-12-24 |
| Carlson Survey 2026 | IntelliCAD | Perpetual | $2,350 | RESELLER | [Capital Surveying](https://www.capitalsurveyingsupplies.com/carlson-survey-2026/), [Wachusett](https://www.wachusettsurvey.com/survey-office-field-software) | Undated |
| Carlson Survey 2027 | AutoCAD OEM | Perpetual | $2,995 | RESELLER, may be a year-end offer | Carlson Preferred Solutions, same | Updated 2026-12-24 |
| Carlson Survey 2026 | AutoCAD OEM | Perpetual | $3,450 | RESELLER | [AAI Survey](https://aaisurvey.com/products/carlson-survey-oem-2026-software), Wachusett | Undated |
| Carlson Civil Suite 2027 | Civil, Survey, Hydrology, GIS | Perpetual | $4,450 | RESELLER | Carlson Preferred Solutions, same | Updated 2026-12-24 |
| SurvNET alone | - | Perpetual | $595 | LIST, old | [WA State](https://apps.des.wa.gov/contracting/PPISoftwarecarlson.pdf) | 2018-07-13 |
| STAR*NET | Plus | Perpetual, floating | $2,855 | LIST | [store](https://store.microsurvey.com/products/microsurvey-star-net) | Updated 2026-12-24 |
| STAR*NET | Pro | Perpetual, floating | $5,390 | LIST | same | Updated 2026-12-24 |
| STAR*NET | Ultimate | Perpetual, floating | $10,725 | LIST | same | Updated 2026-12-24 |
| GeoLab | One-year package | One year | $1,050 | LIST | [shop](https://www.geolabsolutions.com/geolab-products/get-started) | Undated |
| GeoLab | API add-on | Perpetual | not found | - | [pricing](https://www.geolabsolutions.com/pricing) | - |
| Columbus | 4.6 | Perpetual (assumed; term not stated) | $725 | LIST | [pricing](http://bestfit.com/pricing.html); $525 also appears in the page code | Footer 2023 |
| TPC Desktop | Personal | Subscription | $395/yr or $150/3 months | LIST | [purchase](https://traverse-pc.com/purchase/) | Undated |
| TPC Desktop | Premium | Subscription | $695/yr or $250/3 months | LIST | same | Undated |
| TPC Desktop | Professional | Subscription | $995/yr or $350/3 months | LIST | same | Undated |
| TPC Desktop | Perpetual | Perpetual, limited offers | not found | - | - | - |
| 12d Model | Base | Perpetual | AUD 7,000-8,000; about 4,000 per extra module | USER REPORT, very old | [guide quoting a forum](https://layeredgeo.com.au/articles/12d-model-cost-licence-australia) | Forum Dec 2015 |
| 12d Model | Current | Both | not found (quote only) | - | [12d UK](https://12d.co/pricing/) | - |
| LISCAD / Neo | All | Both | not found (quote only) | - | [LISTECH](https://listech.com/products/liscad) | - |
| rmDATA Geomatik | Standard | Subscription | EUR 90/month/user | LIST | [prices](https://www.rmdatagroup.com/en/software/rmdata-geomatik/pricing-model/) | Undated |
| rmDATA Geomatik | Professional | Subscription | EUR 130/month/user | LIST | same | Undated |
| rmDATA Geomatik | Austrian division plans module | Subscription | EUR 40/month/user, plus set-up fee | LIST | same | Undated |
| rmGEO (older product) | - | - | not found | - | - | - |
| n4ce | Lite | Either | £700/yr or £1,627.50 | LIST | [products](https://appsincadd.co.uk/products/) | Undated |
| n4ce | Professional | Either | £1,250/yr or £2,943 | LIST | same | Undated |
| n4ce | Designer | Either | £1,795/yr or £4,235 | LIST | same | Undated |
| LSS | Entry version ("LSS Solo" in the search result) | Subscription | £250/yr | LIST | [site](https://www.dtmsoftware.com/) | Undated |
| SALSA | - | Free, GPL-3.0 | $0 | LIST | [site](https://arlut.utexas.edu/salsa/) | Undated |
| Civil 3D | - | Subscription, year | $2,870 | LIST † | [Autodesk FAQ](https://www.autodesk.com/solutions/aec/civil-3d-subscription-faq) refused reading; same regular price in a [news offer](https://www.bleepingcomputer.com/offer/deals/get-a-year-of-autodesk-civil-3d-for-27997-and-save-90-percent/) | Undated |
| Civil 3D | - | Subscription, 3 years | $8,610 | LIST † | Autodesk FAQ, same | Undated |
| Civil 3D | - | Subscription, month | $360 | LIST † | [Autodesk product page](https://www.autodesk.com/products/civil-3d/overview) (refused reading) | Undated |
| Civil 3D 2027 | 1 seat | Subscription, year | $3,174.99 | RESELLER † | [CDW](https://www.cdw.com/product/autodesk-civil-3d-2027-new-subscription-annual-1-seat/9123922); the figure may belong to CDW's government listing | Undated |
| MicroSurvey CAD | Standard | Perpetual, floating | $2,945 | LIST | [store](https://store.microsurvey.com/collections/software) | Updated 2026-12-24 |
| MicroSurvey CAD | Premium | Perpetual, floating | $3,720 | LIST | [store](https://store.microsurvey.com/products/microsurvey-cad) | Updated 2026-12-24 |
| MicroSurvey CAD | Ultimate | Perpetual, floating | $11,515 | LIST | same | Updated 2026-12-24 |
| embeddedCAD | Premium | Perpetual, floating | $5,365 | LIST | [store](https://store.microsurvey.com/collections/software) | Updated 2026-12-24 |
| inCAD | - | Subscription, year | $710 | LIST | same | Updated 2026-12-24 |
| SurveyTools for BricsCAD | Single | Subscription or perpetual | $750/yr or $2,045 | LIST | [store](https://store.microsurvey.com/products/surveytools-for-bricscad) | Updated 2026-12-24 |
| BricsCAD | Pro | Subscription, year | $780 | LIST † | [store](https://www.bricsys.com/store); prices did not load when opened | Undated |
| BricsCAD | Pro + maintenance | Perpetual | from $1,752 | RESELLER † | Novedge offer, link now 404, page now gone | Sept 2026 sale |
| BricsCAD | Lite | Subscription, year (5-seat pack only) | EUR 330 per pack | LIST | [store](https://bricscad.octave.com/store/bricscad) | Undated |
| OpenRoads Designer | - | "Starting at"; term not stated beside the price | $7,226 | LIST | [Bentley](https://www.bentley.com/en/products/openroads-designer/) | Undated |
| ArcGIS Pro | Professional (needed for Parcel Fabric) | Subscription, year | $2,200 | LIST, reported by a third party | [TerraLab](https://terra-lab.ai/blog/arcgis-pro-pricing) | Dec 2026 |
| ArcGIS Online | Professional | Subscription, year | $2,150 | State contract; names and prices are shifted in the file, matched by order | [North Carolina](https://it.nc.gov/documents/it-contracts/esri-mpa-pricing/open) | 2026-04-24 |
| ArcGIS Pro | Standard, single use | Perpetual | $6,615; maintenance $1,840/yr | State contract; names and prices are shifted in the file, matched by order | [Idaho](https://purchasing.idaho.gov/wp-content/uploads/SBPO1218-Pricing.pdf) | Q1 2026 |
| QGIS + plugins | - | Free | $0 | - | [plugins](https://plugins.qgis.org/plugins/survey_adjustment/) | - |
| Net Deed Plotter | First licence | Perpetual | $200; extra seats $100 | LIST | [order page](https://deedplotter.com/order-download/) | Undated |
| Metes and Bounds | Pro | Perpetual, 1 year of updates | $79.95 | LIST | [site](https://www.tabberer.com/sandyknoll/more/metesandbounds/metes.html) | Undated |
| Metes and Bounds | Basic | Perpetual, 1 year of updates | $39.95 | LIST | same | Undated |
| BoundaryLogic Trace | Free / Professional / Expert | Subscription | $0 / $29.99 / $49.99 per seat per month, plus about $2 per AI-read document | LIST | [pricing](https://boundarylogic.com/trace/pricing/) | Undated |
| Deed Reader Pro | - | Subscription | $40/month (yearly) or $50 monthly | USER REPORT † | [forum](https://rpls.com/?p=1627767) refused reading | Unknown |
| Plat Mapper | - | Per seat | $7,000 | LIST | [maker's page](https://forefrontdesignspecialist.com/plat-mapper.html) | Undated |
| GEOgraf, SCC | - | - | not found | - | - | - |

**What this means for pricing (our inference):** TPC Professional at $995 a year and Carlson Survey at $2,350 once are the anchors for a small US firm. An add-on that automates only plat sheets asks $7,000 a seat, which suggests that value is seen there, though we found no sales figures.

### Field, GNSS, drones and point clouds

Sources used often:
- **WA-T**: Washington State contract 02918, [Trimble Survey USA price list](https://apps.des.wa.gov/contracting/Trimble.Survey.USA.Catalog_23-FEB-2024.xlsx). File name says 23 Feb 2024; the cover says 1 June 2023. List price column; the state gets 10 to 15% off.
- **NASPO-L**: [Leica pricing, November 2026](https://s3.us-east-1.amazonaws.com/nvp/Master%20Agreements/Leica%20Geosystems%2C%20Inc./Leica%20Geosystems%20Pricing%20November%202026.pdf), marked "Updated: 10/01/2026". List price column; contract price is 3% lower.
- **WA-C**: [Carlson retail price list](https://apps.des.wa.gov/contracting/PPISoftwarecarlson.pdf), 2018-07-13. Old.
- **WA-M**: [Topcon price list](https://apps.des.wa.gov/contracting/PPITopcon.xlsx), effective 2018-04-11. Old.

| Tool | Edition | Perpetual or subscription | Price | Kind | Source | Page date |
|---|---|---|---|---|---|---|
| Trimble Access | General Survey | Subscription, 1 yr | $1,540 | LIST | WA-T | 2023-24 |
| Trimble Access | General Survey | Subscription, 1 yr | $1,540 | RESELLER | ([NEI](https://neigps.com/shop/trimble-access-gnss-only-general-survey-1-year-subscription-license/)) † | about 3 years old |
| Trimble Access | General Survey | Subscription, 1 yr | $1,620 (sold out) | RESELLER | ([Waypoint](https://waypointtech.com/products/trimble-access-general-survey-per-year-subscription)) † | none |
| Trimble Access | General Survey | Subscription, 1 month | $195 | LIST | WA-T | 2023-24 |
| Trimble Access | General Survey | Perpetual | $3,590 | LIST | WA-T | 2023-24 |
| Trimble Access | GNSS only | Subscription, 1 yr | $1,025 | LIST | WA-T | 2023-24 |
| Trimble Access | GNSS only | Subscription, 1 month | $130 | LIST | WA-T | 2023-24 |
| Trimble Access | GNSS only | Perpetual | $1,935 | LIST | WA-T | 2023-24 |
| Trimble Access | Roads add-on | Subscription, 1 yr | $615 | LIST | WA-T | 2023-24 |
| Trimble Access | Roads add-on | Perpetual | $1,935 | LIST | WA-T | 2023-24 |
| Leica Captivate | Measure & Stakeout, CS20 | One licence item; term not stated | $1,210 | LIST | NASPO-L | 2026-10-01 |
| Leica Captivate | Bronze CCP for CS20 LTE Disto controller (care plan) | 2 yr | $1,545 | LIST | NASPO-L | 2026-10-01 |
| Carlson SurvPC 7 | Basic (total station) or GNSS only | Licence term not stated on page | $1,750 to $1,950; page does not say which is which | RESELLER | ([Carlson Survey Solutions](https://www.carlson-us.com/product/carlson-survpc/)) | none |
| Carlson SurvPC 7 | Total station (TS) | same | $1,750 | RESELLER | ([Transit & Level](https://www.transitandlevel.com/shop/carlson-survpc-software-v-7-xx-6506)) | none |
| Carlson SurvPC 7 | GPS only | same | $1,950 | RESELLER | same | none |
| Carlson SurvPC 7 | Add-on: GNSS | same | +$1,250 | RESELLER | both pages above | none |
| Carlson SurvPC 7 | Add-ons: Robotics, Roading, Hybrid+, BIM | same | +$750 each | RESELLER | both pages above | none |
| Carlson SurvPC 7 | Upgrade from older versions | Upgrade | $395 to $1,295 | RESELLER | ([Carlson ES](https://www.carlsones.com/product/survpc-7-upgrade/)) | none |
| Carlson SurvPC 6 | Basic / GPS only | Perpetual | $1,500 / $1,750 | LIST, old | WA-C | 2018-07-13 |
| Carlson SurvCE | Current edition | - | not found | - | - | - |
| MAGNET Field | All modules | Subscription, 12 months | $825 | RESELLER | ([Geo-Tronics](https://geo-tronics.com/product/magnet-field-subscription-12-mo/)) | none |
| MAGNET Field | All modules, 1 to 3 yr | Subscription | $795 to $2,450 | RESELLER | ([Laser Liquidators](https://laserliquidators.com/product/magnet-field-subscription-license/)) | none |
| MAGNET Field | By module | Perpetual | $395 to $3,465 | RESELLER | ([Laser Liquidators](https://laserliquidators.com/product/magnet-field-software-perpetual-license/)) | none |
| MAGNET Field | GPS (+mmGPS) | Perpetual | $1,495 | RESELLER | (Geo-Tronics) | none |
| MAGNET Field | + Robotics + GPS | Perpetual | $2,744 | RESELLER | ([Geo-Tronics](https://geo-tronics.com/product/magnet-field-robotics-gps-mmgps/)) † | none |
| MAGNET Field | 12 months / GPS + Robotics + Roads | Subscription / perpetual | $768 / $2,627 | LIST, old | WA-M | 2018-04-11 |
| MAGNET Field Mobile | 12 or 36 months | Subscription | 1,408 to 4,169 incl. GST (Australian dealer) | RESELLER | ([Aptella](https://www.aptella.com/product/topcon-field-mobile/)) | none |
| FieldGenius | Windows + Android | Perpetual | $2,265 | LIST | ([MicroSurvey store](https://store.microsurvey.com/products/microsurvey-fieldgenius-for-android)) † | none |
| FieldGenius | Windows + Android | Subscription, 1 yr | $870 | LIST | same † | none |
| FieldGenius | Maintenance renewal | 1 yr | $310 | LIST | ([store](https://store.microsurvey.com/products/microsurvey-fieldgenius-for-android-ams)) † | none |
| Emlid Flow | Free | Free | $0 | LIST | ([Emlid](https://emlid.com/emlidflow360/)) | none |
| Emlid Flow | Pro | Subscription | $20 per member per month billed yearly; $25 billed monthly | LIST | same | none |
| Emlid Flow | Business | Per rover per year | not found (quote) | - | same | - |
| Trimble GNSS Planning Online | - | - | not found (no price stated) | - | ([help](https://help.fieldsystems.trimble.com/tbc/22735.htm)) | - |
| DJI Pilot 2 | - | - | not found | - | - | - |
| DJI FlightHub 2 | Professional | 1 month | $99 | LIST | ([DJI](https://store.dji.com/product/dji-flighthub-2)) † | none |
| DJI FlightHub 2 | Enterprise, 1 device | 1 yr / 3 yr | $3,280 / $8,860 | LIST | ([DJI](https://store.dji.com/product/dji-flighthub-2-enterprise-version-1-year-1-device)) † | none |
| PIX4Dcapture | - | Discontinued | not sold | - | ([notice](https://support.pix4d.com/hc/end-of-life-pix4dcapture)) | - |
| DroneDeploy | Flight & Analysis | Subscription, 1 yr | $4,188 | LIST | ([pricing](https://dronedeploy.com/pricing)) | none |
| DroneDeploy | Ag Lite | Subscription, 1 yr | $1,908 | LIST | same | none |
| DroneDeploy | Advanced, Aerial, Ground, Unified | Subscription | not found (quote) | - | same | - |
| UgCS | Pro | 1 month / perpetual | $109 / $1,090 | LIST | ([SPH](https://shop.sphengineering.com/pages/ugcs-license-types-pricing)) | none |
| UgCS | Expert | 1 month / perpetual | $189 / $1,890 | LIST | same | none |
| UgCS | Enterprise | 1 month / perpetual | $279 / $2,790 | LIST | same | none |
| OPUS, OPUS Projects | All | Free | $0 | LIST | ([NGS](https://geodesy.noaa.gov/sitemsgs/OPUS/about/aboutIncludes.html)) | none |
| AUSPOS | - | Free | $0 | LIST | ([GA](https://www.ga.gov.au/geodesy/sgc/wwwgps/)) | none |
| CSRS-PPP | - | Free ‡ | $0 | - | - | - |
| RTKLIB, RTKLIB-EX | - | Open source | $0 | LIST | ([licence](https://raw.githubusercontent.com/rtklibexplorer/RTKLIB/main/license.txt)) | none |
| Emlid Studio | - | Free | $0 | LIST | ([Emlid](https://emlid.com/emlid-studio/)) † | none |
| PIX4Dmatic | Analyst | Subscription, 1 yr | $2,290 list; $2,061 shown now | LIST | ([Pix4D](https://www.pix4d.com/pricing/pix4dmatic/)) | none |
| PIX4Dmatic | Standard | Subscription, 1 yr | $3,990 list; $3,591 shown now | LIST | same | none |
| PIX4Dmatic | Pro | Subscription, 1 yr | $4,990 list; $4,491 shown now | LIST | same | none |
| PIX4Dmatic | Analyst | Perpetual (one-time) | $9,290 | RESELLER | ([Drone Nerds](https://www.dronenerds.com/collections/all/products/pix4dmatic-analyst-one-time-charge)) † | none |
| PIX4Dsurvey | - | Replaced by Analyst | not sold | - | ([notice](https://support.pix4d.com/hc/pix4dmatic-and-pix4dsurvey-unification)) | - |
| PIX4Dmapper | - | Subscription, 1 yr | $3,990 ($332.50 per month) | LIST | ([Pix4D](https://pix4d.com/pricing/pix4dmapper)) | ends 2027-01-01 |
| PIX4Dengine SDK | - | Subscription | not found (quote) | - | (Pix4D FAQ, link now 404) † | - |
| Agisoft Metashape | Professional, one machine | Perpetual | $3,499 | LIST | ([Agisoft](https://www.agisoft.com/buy/online-store/)) | none |
| Agisoft Metashape | Standard (no survey tools) | Perpetual | $179 | LIST | same | none |
| DJI Terra | Agriculture, 3 devices | 1 yr | $300 | LIST | ([DJI](https://ent-store.dji.com/product/dji-terra?vid=106946)) | none |
| DJI Terra | Standard | 1 yr / permanent | $1,850 / $5,280 | Blog quoting the DJI store | ([SkyeBrowse](https://www.skyebrowse.com/news/posts/dji-terra-vs-pix4d.md)) | 2026-09-30 |
| DJI Terra | Flagship | 1 yr / permanent | $3,700 / $10,580 | same | same | 2026-09-30 |
| Trimble RealWorks | Starter | 1 yr / perpetual (software key) | $1,595 / $4,055 | LIST | WA-T | 2023-24 |
| Trimble RealWorks | Core | 1 yr / perpetual (software key) | $3,695 / $9,845 | LIST | WA-T | 2023-24 |
| Trimble RealWorks | Core, dongle | Perpetual | $11,425 | RESELLER | ([Waypoint](https://waypointtech.com/products/trimble-realworks-core-dongle-license)) † | none |
| Trimble RealWorks | Performance | 1 yr / perpetual (software key) | $4,995 / $17,365 | LIST | WA-T | 2023-24 |
| Trimble RealWorks | Storage Tank | 1 yr / perpetual (software key) | $7,995 / $24,895 | LIST | WA-T | 2023-24 |
| Cyclone REGISTER 360 PLUS | Full | Permanent | $11,200 + $2,130 first-year care = $13,330 | LIST | NASPO-L | 2026-10-01 |
| Cyclone REGISTER 360 PLUS | Full | Subscription, 1 yr | $5,100, including the $65 base | RESELLER | ([Kuker-Ranken](https://kukerranken.com/product/leica-cyclone-register-360plus/)) | none |
| Cyclone REGISTER 360 PLUS | BLK Edition | Subscription, 1 yr | $2,650 | Article quoting the Leica shop | ([3DMag](https://www.3dmag.com/3d-scanners/3d-laser-scanner-for-buildings-price-2026/)) | 2026-09-03 |
| Cyclone 3DR | Edition not stated | Term not stated | $4,500 | Article quoting the Leica shop | same | 2026-09-03 |
| Cyclone 3DR | Standard | Subscription, 1 yr | GBP 2,900 without VAT | LIST (UK) | ([Leica UK](https://shop.leica-geosystems.com/gb/leica-blk/package/leica-cyclone-3dr)) † | none |
| Cyclone 3DR | Pro | Subscription, term not stated | $9,150 (MSRP) | RESELLER | ([SHI](https://www.shi.com/product/39724246)) † | none |
| CloudCompare | - | Open source | $0 ‡ | - | - | - |

Notes:
- The two REGISTER 360 PLUS sources differ on the $65 base. Kuker-Ranken says it is inside the $5,100; the 3DMag article lists it on top.
- Search summaries for RealWorks on review sites show EUR 1 or "$8,500 Advanced". These do not match any Trimble edition and are ignored.
- One site offers a SurvPC "lifetime license" for $49.99. It is far below every dealer and is ignored.

### New entrants

| Product | Edition | Type | Price | Kind | Source | Page date |
|---|---|---|---|---|---|---|
| LineWork | Research | Subscription, month | $125 per device | LIST | [pricing](https://lineworkhq.com/pricing) | Undated |
| LineWork | QA/QC, 20 / 60 / 125 sheets | Subscription, month | $99 / $249 / $449; extra sheet $8 | LIST | same | Undated |
| LineWork | Complete (Research and QA/QC) | Subscription, month | $179 / $469 / $839 | LIST | same | Undated |
| BoundaryLogic | API | Per call | $2.00 falling to $1.00 | LIST | [API pricing](https://boundarylogic.com/api/pricing/) | Undated |
| ALTA-Plot | Credits | Pay as you go | 25 for $25, 200 for $100 | LIST | [pricing](https://alta-plot.com/pricing) | Undated |
| Legal-Plot | Credits; CAD Bridge | Pay as you go; yearly | 50 for $29, 200 for $99; $400 a year | LIST | [pricing](https://legal-plot.com/pricing) | Undated |
| Deed Traverse Pro | Per page | Pay as you go | $0.25; 5 pages free | LIST | [site](https://deedtraversepro.com/) | Undated |
| Deed Reader Pro | - | Subscription, month | $25, or $18 billed yearly | A rival's comparison | [BoundaryLogic blog](https://boundarylogic.com/blog/comparing-ai-tools-for-plotting-metes-and-bounds/) | Aug 2026 |
| Survey Manager App | GIS Asset Builder | Subscription, year | $290 | LIST | [site](https://surveymanagerapp.com/) | Undated |
| Plat Mapper | LT | Subscription; period not stated | $4,000 per seat (PRO is in the table above) | LIST | [page](https://www.forefrontdesignspecialist.com/plat-mapper.html) | Undated |
| SurveySuite, survey3d | - | Open source, MIT | $0 | - | [SurveySuite](https://github.com/crieck2010/survey-suite), [survey3d](https://github.com/sumedho/survey3d) | - |
| Mach9, LandSurv.ai, Survey XYZ, SurveyOps, CADastral | - | - | not found | - | - | - |

The two Deed Reader Pro prices (this table and the drafting table) disagree. Neither is from the maker's price page.

## 3. What users complain about

**In short.** We collected 110 complaints or wishes from 52 threads, plus 15 statements of praise and 7 in favour of AI. In threads that nobody started in order to complain, five themes lie close together: bugs and slowness, cost, learning curve, formats that do not travel, and clumsy interfaces. Over all threads cost leads, partly because we searched for it. State plat rules and grid/ground errors came up almost only when we searched for them. That does not show that they are rare or cheap.

This section shows a selection by theme. Appendix A has every statement with its link.

### How this was collected

- RPLS.com is the present home of RPLS Today / SurveyorConnect. Old `surveyorconnect.com` links redirect to `rpls.com`.
- "neutral" = found by a neutral search ("what software do you use", "wish list", "switching from") or in the forum listing, and the thread itself asks no loaded question. "theme" = found by a theme search, or the thread title is already a complaint or a named theme.
- Pages were read with a fetch tool that returns extracts through a small language model. Quotes are as that tool gave them. It cuts long sentences, so some quotes are parts of sentences. Passages in 6 threads were fetched twice with the same words, and a separate check found 4 of 4 sampled quotes word for word on their pages. The rest were not checked twice. **Check a quote on its page before you publish it.**
- Themes were assigned by one reader, from the quote and the same poster's other sentences. One statement can carry two or three themes.
- One posted text pasted from a chatbot, and one post by a forum administrator in a vendor-promoted thread, were left out.

### Count per theme

Sorted by all statements. Total: 110 statements in 52 threads; 46 of them in 19 neutral threads. Rows overlap, so columns do not add up to the total.

| Code | Theme | Statements | Threads | Statements, neutral threads only | Neutral threads |
|---|---|---|---|---|---|
| COST | Cost and subscriptions | 22 | 16 | 7 | 7 |
| BUGS | Crashes, bugs, slowness | 17 | 13 | 9 | 8 |
| LOCK | Lock-in, formats that do not travel | 12 | 10 | 6 | 6 |
| SUPPORT | Support, vendor does not listen | 10 | 9 | 5 | 4 |
| F2F | Field-to-finish code setup | 10 | 6 | 5 | 3 |
| UX | Added: clumsy interface, too many steps | 9 | 7 | 6 | 5 |
| LEARN | Learning curve, complexity | 9 | 7 | 7 | 5 |
| DRAFT | Drafting labour, weak drafting tools | 9 | 7 | 3 | 3 |
| DATUM | Datum, units, grid/ground, calibration | 8 | 7 | 1 | 1 |
| OVER | Added: too much program for the work | 7 | 7 | 4 | 4 |
| HOURS | Hours between field and finished plat | 7 | 4 | 2 | 1 |
| LSQ | Least squares: misuse or weak tools | 6 | 4 | 3 | 2 |
| XFER | Added: raw data lost or bypassed between field and office | 5 | 3 | 4 | 2 |
| STAFF | Staffing shortage, training new people | 5 | 4 | 1 | 1 |
| AIDIS | Distrust of AI or automation | 5 | 2 | 0 | 0 |
| STATE | State or county plat rules | 3 | 1 | 0 | 0 |
| REC | Added: unreadable or non-closing record plats | 3 | 2 | 0 | 0 |

#### Bias, plainly

- **This is a hand-picked sample, not a survey.** Counts show what was easy to find. They do not give the share of surveyors with a problem.
- About 90% of the complaints come from one US forum. Its posters are likely older, more often licensed, solo or small-firm, and more often on Carlson and Star\*Net than the whole trade ‡.
- Searching for a theme finds that theme. The neutral columns are the fairer ones, but they are small: a difference of one or two means nothing. "Neutral" threads are mostly about choosing software, so they favour cost, learning curve and comparison, and say little about plat rules or datums.
- Age: 52 of 110 complaints are from 2022 or later. Faults named in old threads (2011 to 2018) may be fixed. Cost, slowness of TBC and vendor silence are confirmed by 2024 to 2026 posts.
- Large-firm users, Leica office software, Esri and Bentley users are thin or missing here.
- Happy users write less. For balance, praise is shown below.

### Selected statements by theme (52 of 110)

**Cost and subscriptions**

- "frankly if the prices were in anywhere in the same ballpark, I'd be back on Civil." (Civil 3D vs Carlson, 2022, [AutoCAD Civil vs Carlson IntelliCAD](https://rpls.com/forums/software-cad-mapping/autocad-civil-vs-carlson-intelicad/))
- "after 4 years of rental it will cost $1500 more per year for the rental than the perpetual." (AutoCAD, 2015, [Autodesk end of perpetual license](https://rpls.com/forums/software-cad-mapping/autodesk-end-of-perpetual-license/))
- "we were told that the cost of maintenance will increase to the point that it no longer makes sense" (TBC, 2026, [Trimble TBC subscription packages](https://rpls.com/forums/software-cad-mapping/trimble-tbc-subscription-packages-and-what-is-included/))
- "I think I paid $3800 for it 3 years ago so yeah I think I'm already getting priced out of Trimble stuff." (TBC, 2026, [Trimble TBC subscription packages](https://rpls.com/forums/software-cad-mapping/trimble-tbc-subscription-packages-and-what-is-included/))
- "we loathe the required Autodesk tax and upgrading our software every 3 years just to satisfy their stockholders." (Civil 3D, 2020, [Carlson to Civil 3D](https://rpls.com/forums/software-cad-mapping/carlson-to-civil-3d-2/))
- "I'm looking for something that is a lot cheaper considering i won't be using it all the much or often." (layout software, 2022, [Newbie looking for software](https://rpls.com/forums/software-cad-mapping/newbie-looking-for-software/))

**Crashes, bugs, slowness**

- "It crashes, it's slow, and I spend too much time getting a drawing out the door." (Civil 3D, 2011, [Honest answer of Civil 3D](https://rpls.com/forums/software-cad-mapping/honest-answer-of-civil-3d/))
- "my current survey software which whilst very good for cadastral work crashes too often." (not named, 2015, [Surveying software used in Europe](https://rpls.com/forums/software-cad-mapping/surveying-software-used-in-europe/))
- "It's so bad we are thinking about moving away from TBC on several work flows" (TBC, 2025, [Loading graphics for plan view slowdown](https://community.trimble.com/discussion/what-is-this-loading-graphics-for-plan-view-slowdown-anybody-else-411), Trimble Community)
- "over time it just seems to be getting clunkier and clunkier, with the cost ever increasing" (TBC, 2025, [TBC taking forever to open](https://community.trimble.com/discussion/tbc-taking-forever-to-open), Trimble Community)
- "I found it buggy and had problems exporting out my raw files correctly." (Topcon Magnet, 2017, [Field software poll](https://rpls.com/forums/software-cad-mapping/field-software-poll/))

**Lock-in, and formats that do not travel**

- "I have had issues trying to get their required .fbk exports from Trimble Access to work properly on Civil 3D" (Trimble Access, Civil 3D, 2022, [Office software for Trimble & Carlson needs](https://rpls.com/forums/software-cad-mapping/office-software-for-trimble-carlson-needs/))
- "Nothing worse than having to worry about what release different clients were on" (Civil 3D, 2024, [C3D 2024](https://rpls.com/forums/software-cad-mapping/c3d-2024/))
- "Trimble doesn't seem to respect raw data the same way other survey software does." (Trimble Access, Carlson, 2013, [Carlson Survey and Trimble Access](https://rpls.com/forums/software-cad-mapping/carlson-survey-and-trimble-access/))
- "The issue is when I go to export this to a dwg. or dxf. the lines and points are not coming across." (TBC, 2019, [Export issue](https://community.trimble.com/discussion/export-issue), Trimble Community)
- "Linework, points and other data simply disappear" (TBC, 2024, [Export issue](https://community.trimble.com/discussion/export-issue), Trimble Community)
- "Unfortunately cad programs don't like alpha numerical point names." (Civil 3D, CAD, 2024, [Data management](https://rpls.com/forums/strictly-surveying/data-management/))

**Raw data lost between field and office**

- "the all too common practice of just downloading coordinates straight from the dc into a CAD drawing" (workflow, 2024, [Data management](https://rpls.com/forums/strictly-surveying/data-management/))
- "I have been shocked time and time again by office surveyors who had no oversight of the raw" (workflow, 2024, [Data management](https://rpls.com/forums/strictly-surveying/data-management/))
- "Does anyone have a solution that's simple and works?" (data collector e-mail, 2019, [Sending field data back to office](https://rpls.com/forums/strictly-surveying/sending-field-data-back-to-office/))

**Hours from field to finished plat, and drafting labour**

- "I've been using Civil 3D for about a year now and it seems to take me longer to produce a drawing from start to finish." (Civil 3D, 2011, [Honest answer of Civil 3D](https://rpls.com/forums/software-cad-mapping/honest-answer-of-civil-3d/))
- "I estimate that for every hour spent in the field, 2.5 hours will be spent in the office" (whole job, 2023, [How long does it take?](https://rpls.com/forums/software-cad-mapping/how-long-does-it-take/))
- "The time killers can be reviews and edits, or a client not knowing what they actually want." (workflow, 2023, [How long does it take?](https://rpls.com/forums/software-cad-mapping/how-long-does-it-take/))
- "I ran back and forth and changed some of those plats a hundred times I bet." (CAD plats, 2017, [Engineers preparing subdivision plats](https://rpls.com/forums/strictly-surveying/engineers-preparing-subdivision-plats/))
- "substandard linework that generates lots that won't close" (CAD plats, 2017, [Engineers preparing subdivision plats](https://rpls.com/forums/strictly-surveying/engineers-preparing-subdivision-plats/))

**Field-to-finish codes**

- "My ultimate goal is to get back into "field to finish" like I had with my dearly departed Eagle Point." (TBC, Civil 3D, 2016, [Training preference: Civil 3D or TBC](https://rpls.com/forums/software-cad-mapping/training-preference-civil-3d-or-tbc/))
- "I can rotate an object 20 different ways with civil3d but draw from a code in points nope." (Civil 3D, 2022, [Office software for Trimble & Carlson needs](https://rpls.com/forums/software-cad-mapping/office-software-for-trimble-carlson-needs/))
- "it took several months to get all of the field crews on the same page" (Civil 3D codes, 2021, [Civil 3D point description coding](https://rpls.com/forums/software-cad-mapping/civil-3d-point-description-coding/))
- "C3D line generation will take more time and provide a generally lower quality than Access or SurvCE." (Civil 3D, 2021, [Civil 3D point description coding](https://rpls.com/forums/software-cad-mapping/civil-3d-point-description-coding/))

**Learning curve, too much program for the work**

- "He got extremely discouraged trying to learn how to use it." (Carlson, 2021, [Potential transition from Civil 3D and Star*Net to Carlson](https://rpls.com/forums/software-cad-mapping/carlson-survey-potential-transition-from-civil3d-and-starnet/))
- "Civil3D seems too complicated for what I do." (Civil 3D, 2021, [Potential transition from Civil 3D and Star*Net to Carlson](https://rpls.com/forums/software-cad-mapping/carlson-survey-potential-transition-from-civil3d-and-starnet/))
- "there's no learning everything that C3D can do...it's the ultimate onion of all" (Civil 3D, 2023, [Software beginner](https://rpls.com/forums/software-cad-mapping/software-beginner/))
- "Be forewarned, there will definitely be a lot of setup time involved, especially with styles." (Civil 3D, 2020, [Carlson to Civil 3D](https://rpls.com/forums/software-cad-mapping/carlson-to-civil-3d-2/))

**Datum, units, grid and ground**

- "if my project units are set to US Feet then I want EVERYTHING exported and reported in US Feet." (TBC, 2016, [Training preference: Civil 3D or TBC](https://rpls.com/forums/software-cad-mapping/training-preference-civil-3d-or-tbc/))
- "We have never gotten the software to handle Grid to Ground conversions in a reliable manner." (Topcon Magnet, 2015, [Magnet Tools (again)](https://rpls.com/forums/software-cad-mapping/magnet-tools-again/))
- "Problem is they calibrated in a fairly straight line only a few points" (GNSS site calibration, 2025, [Has anyone had this problem arise before](https://rpls.com/forums/software-cad-mapping/has-anyone-had-this-problem-arise-before/))
- "We had a similar nightmare a few years ago...which only further reaffirmed my desire to avoid calibrations at all costs." (GNSS site calibration, 2025, [Has anyone had this problem arise before](https://rpls.com/forums/software-cad-mapping/has-anyone-had-this-problem-arise-before/))
- "the CSV export option no longer includes the height datum in the 'CS Name' column." (Emlid Flow, 2022, [Meet the Emlid Flow app](https://community.emlid.com/t/meet-the-emlid-flow-app-with-the-linework-coding-and-more/32862), Emlid Community)

**State and county plat rules**

- "i'm confused as heck on the mapping standards and size requirements." (NC plat rules, 2022, [North Carolina questions](https://rpls.com/forums/strictly-surveying/north-carolina-questions/))
- "NC's admin rules are needlessly confusing in regards to platting." (NC plat rules, 2022, [North Carolina questions](https://rpls.com/forums/strictly-surveying/north-carolina-questions/))
- "Some want paper copies & others want mylar." (NC county recording, 2022, [North Carolina questions](https://rpls.com/forums/strictly-surveying/north-carolina-questions/))

**Least squares**

- "We only have one copy of Starnet and I am the only person capable of using it." (Star*Net, 2021, [Potential transition from Civil 3D and Star*Net to Carlson](https://rpls.com/forums/software-cad-mapping/carlson-survey-potential-transition-from-civil3d-and-starnet/))
- "I find their SurvNet program rather clunky and not nearly as capable as the user manual says it is." (Carlson SurvNet, 2021, [Potential transition from Civil 3D and Star*Net to Carlson](https://rpls.com/forums/software-cad-mapping/carlson-survey-potential-transition-from-civil3d-and-starnet/))
- "it is a mistake to say or imply that one can use least squares adjustment on non-redundant data." (least squares, 2014, [Least squares on non-redundant measurements](https://rpls.com/forums/strictly-surveying/using-least-squares-adjustment-on-non-redundant-measurements/))

**Support**

- "When I asked for support their response wasn't upto the expected level." (Liscad, 2023, [Carlson Survey vs Liscad 2022](https://rpls.com/forums/software-cad-mapping/carlson-survey-vs-liscad-2022/))
- "I have passed this request along to them multiple times, but it is never addressed." (Star*Net, 2026, [Star*Net annoying behavior](https://rpls.com/forums/software-cad-mapping/starnet-annoying-behavior-please-help-lobby-them/))
- "when we had more experience than the support person, it was time to rethink and drop support and software upgrades." (CAD in general, 2026, [BricsCAD maintenance renewal](https://rpls.com/forums/software-cad-mapping/bricscad-maintenance-renewal/))

**Staffing**

- "There is a huge shortage of good help" (staff, 2018, [My take on solo surveying](https://rpls.com/forums/strictly-surveying/my-take-on-solo-surveying/))
- "it always falls to the folks who actually do have that 10+ years' worth of experience to fix those new-hire screwups" (staff, 2022, [Survey career progression model](https://rpls.com/forums/business-finance-legal/survey-career-progression-model/))

**Distrust of AI**

- "that still requires me to stop, go back, check its results, and make changes manually." (Deed Reader Pro, 2023, [Deed Reader Pro](https://rpls.com/forums/deed-reader-pro/deed-reader-pro-plot-deeds-in-seconds/))
- "using AI probably would not allow me to examine the very minute subtlies that sometimes lead to further investigation." (AI, 2026, [Using AI in your survey workflow](https://rpls.com/forums/strictly-surveying/using-ai-in-your-survey-workflow/))
- "I would not recommend for anything requiring an educated/experienced determination." (AI, 2026, [Using AI in your survey workflow](https://rpls.com/forums/strictly-surveying/using-ai-in-your-survey-workflow/))

### What they praise (do not break these)

| # | Quote (verbatim) | Thread | Forum | Year | Tool | Search |
|---|---|---|---|---|---|---|
| P1 | "Carlson will do absolutely everything you need, is easier to setup ands configure" | [Best software for simple survey work](https://rpls.com/forums/software-cad-mapping/what-is-the-best-software-for-simple-survey-work/) | RPLS.com | 2013 | Carlson | neutral |
| P2 | "Their technical support is far better than AutoCad." | [Potential transition from Civil 3D and Star*Net to Carlson](https://rpls.com/forums/software-cad-mapping/carlson-survey-potential-transition-from-civil3d-and-starnet/) | RPLS.com | 2021 | Carlson | neutral |
| P3 | "Labeling feature is the bomb, and they are editable." | [Potential transition from Civil 3D and Star*Net to Carlson](https://rpls.com/forums/software-cad-mapping/carlson-survey-potential-transition-from-civil3d-and-starnet/) | RPLS.com | 2021 | Carlson | neutral |
| P4 | "Star*Net is the best least squares software I've used due to its speed" | [Potential transition from Civil 3D and Star*Net to Carlson](https://rpls.com/forums/software-cad-mapping/carlson-survey-potential-transition-from-civil3d-and-starnet/) | RPLS.com | 2021 | Star*Net | neutral |
| P5 | "It rules in surface modeling work like topographic surveying." | [Honest answer of Civil 3D](https://rpls.com/forums/software-cad-mapping/honest-answer-of-civil-3d/) | RPLS.com | 2011 | Civil 3D | neutral |
| P6 | "its so easy in tbc just edit the code hit recompute and it redraws." | [Office software for Trimble & Carlson needs](https://rpls.com/forums/software-cad-mapping/office-software-for-trimble-carlson-needs/) | RPLS.com | 2022 | TBC | neutral |
| P7 | "What I find is that each year the program gets slightly faster and more responsive." | [C3D 2024](https://rpls.com/forums/software-cad-mapping/c3d-2024/) | RPLS.com | 2024 | Civil 3D | neutral |
| P8 | "Everything flows together a million times better." | [Field software poll](https://rpls.com/forums/software-cad-mapping/field-software-poll/) | RPLS.com | 2017 | Carlson field + office | neutral |
| P9 | "And Access is about as user friendly as you can make something that's also that powerful." | [Field software poll](https://rpls.com/forums/software-cad-mapping/field-software-poll/) | RPLS.com | 2017 | Trimble Access | neutral |
| P10 | "Carlson field coord files, and Carlson office coord files are 100% identical." | [Transitioning from Survey Pro to Carlson](https://rpls.com/forums/software-cad-mapping/transitioning-from-survey-pro-to-carlson/) | RPLS.com | 2016 | Carlson | neutral |
| P11 | "being able to share data back and forth was a game changer" | [Sending field data back to office](https://rpls.com/forums/strictly-surveying/sending-field-data-back-to-office/) | RPLS.com | 2019 | field/office sync | neutral |
| P12 | "When it doesn't there is no RUN button to force it to." | [Adjustment software, considering Star*Net](https://rpls.com/forums/software-cad-mapping/adjustment-software-considering-starnet/) | RPLS.com | 2023 | Star*Net | theme |
| P13 | "TBC is head & shoulders above StarNET when it comes to QC/QA." | [Adjustment software, considering Star*Net](https://rpls.com/forums/software-cad-mapping/adjustment-software-considering-starnet/) | RPLS.com | 2023 | TBC | theme |
| P14 | "Once we shifted to this method we will never go back." | [Field to finish, Civil 3D](https://rpls.com/forums/software-cad-mapping/field-to-finish-civil-3d/) | RPLS.com | 2014 | Civil 3D linework from .txt/.csv | theme |
| P15 | "our setup requires little to no manual editing of any linework upon import." | [Civil 3D point description coding](https://rpls.com/forums/software-cad-mapping/civil-3d-point-description-coding/) | RPLS.com | 2021 | Civil 3D | theme |

### What they say in favour of AI

| # | Quote (verbatim) | Thread | Forum | Year | Tool | Search |
|---|---|---|---|---|---|---|
| A1 | "that saves me hours not only in the initial writing but every week drafting boundaries." | [Anyone using AI to make LISP routines](https://rpls.com/forums/software-cad-mapping/anyone-using-ai-to-make-new-lisp-routines/) | RPLS.com | 2026 | AI-written LISP | theme |
| A2 | "It does require some handholding -- trust but verify! -- but all things considered it's an amazing tool." | [Anyone using AI to make LISP routines](https://rpls.com/forums/software-cad-mapping/anyone-using-ai-to-make-new-lisp-routines/) | RPLS.com | 2026 | AI-written LISP | theme |
| A3 | "I've been amazed by how well Claude can create efficient LISP routines for very complex concepts." | [Anyone using AI to make LISP routines](https://rpls.com/forums/software-cad-mapping/anyone-using-ai-to-make-new-lisp-routines/) | RPLS.com | 2026 | AI-written LISP | theme |
| A4 | "I don't use it for any data processing or cad drafting since I prefer doing that myself, but overall I can say it's saved me time." | [Using AI in your survey workflow](https://rpls.com/forums/strictly-surveying/using-ai-in-your-survey-workflow/) | RPLS.com | 2026 | ChatGPT | theme |
| A5 | "Now if AI can adequately address comments from local government for plan approvals." | [Using AI in your survey workflow](https://rpls.com/forums/strictly-surveying/using-ai-in-your-survey-workflow/) | RPLS.com | 2026 | AI (wish) | theme |
| A6 | "I dropped the Kentucky standards of practice into Google Gemini, then dropped in a PDF of a plat." | [AI. I'm sure I'm late to the game](https://rpls.com/forums/software-cad-mapping/ai-im-sure-im-late-to-the-game-but/) | RPLS.com | 2026 | Gemini as plat checker | theme |
| A7 | "this tool gets me 90% of the way there in just a few minutes." | [Deed Reader Pro](https://rpls.com/forums/deed-reader-pro/deed-reader-pro-plot-deeds-in-seconds/) | RPLS.com | 2023 | Deed Reader Pro | theme |

Two trade-press voices, not counted above:
- A practising surveyor's column (2026): "AI can draft, calculate, and even compose the perfect general note, but it can't sign a survey." [The American Surveyor](https://amerisurv.com/2026/05/20/ai-professional-judgment-part-1/)
- A **vendor** chief executive (2026): "The problem is, how do I turn that data into usable information and digital maps?" [xyHt](https://www.xyht.com/lidarimaging/between-the-scanner-and-the-deliverable-how-mach9-is-building-the-missing-layer-in-geospatial-production/)

### Our reading

**What they suffer from most.** Three things hold up in neutral threads and in recent posts. First, paying more each year for programs that get slower or do not change: one TBC user in 2025 names both together, another says their firm and a large client think of moving some work away, and 2026 posts complain of the new TBC prices. Second, data that breaks when it changes hands. Examples are Trimble to Civil 3D field book files, lines that vanish on DWG export, point names that CAD will not accept, and crews who send bare coordinates and lose the raw data. Third, programs made for engineers. Civil 3D is called too complicated, or poor for survey, by several people, while others who invested in the setup are happy with it. On hours, the figures are single opinions and disagree: 2.5 office hours per field hour (this counts proposal, research, boundary, drafting and checking), 1 to 1 "by a factor of 2 in either direction", and 1 hour of *drafting* per 4 field hours in a shop with a good base map and heavy field coding ([How long does it take?](https://rpls.com/forums/software-cad-mapping/how-long-does-it-take/)). The last figure suggests that drafting can already be small where coding is good, and that research, boundary decisions, review and edits are a large part of the rest. That is our inference, and it matters for a tool whose promise is automatic plats.

**What they praise.** Field and office files that are the same file. Editing a code and seeing the lines redraw. Star\*Net's speed, and its refusal to give an answer when the network does not solve. Good support (Carlson is praised for it in several threads, though not by everyone). Editable labels. Perpetual licences. Lines made from a plain text point file. So a new tool should keep raw observations, read and write plain files, let the user edit every label, show its adjustment statistics, and never force a result. It should not ask a firm to rebuild its code list: one firm needed "several months" to get crews on the same codes.

**What they say about AI and automatic drafting.** The threads read are split. People who object fear invented data, missed small clues, and careless colleagues who will not check. People who use AI name bounded jobs: writing LISP routines (one says it saves hours every week on drafting boundaries), checking a plat PDF against state standards (it found a misspelled word but needed prompting), reading deeds ("90% of the way there"), and answering software questions. One user who saves time with AI still keeps it away from data processing and CAD drafting. The common condition is "trust but verify". For our first build this points to checking and reading tools, and a drafter that marks what it is unsure of (a deed-reader user asked whether it would "flag" questionable text), before a plat with no hand on it. The sample is 5 sceptical and 7 favourable statements, so take it as direction only.

## 4. How the work flows today

### Steps, tools and files

Steps marked M are common practice stated from trade knowledge ‡. State rules differ.

| # | Step | Boundary survey | ALTA/NSPS survey (what is added) | Topographic survey | Usual tools and files |
|---|---|---|---|---|---|
| 1 | Request, scope, price | Client, parcel, purpose (M) | Written request must name a "2026 ALTA/NSPS LAND TITLE SURVEY" and the Table A items [A1] | Area, contour interval, datum, scale (M) | Email, PDF, spreadsheet, job system (M) |
| 2 | Records research | Deeds, adjoining deeds, plats, corner records, old job files (M) | Surveyor must be given the title commitment, record description, easement documents [A1] | Control data sheets, utility plans (M) | County web sites, GIS, scanned PDF/TIFF (M) |
| 3 | Pre-field calculation | Plot deeds, compute search points (M) | Same, plus plotting easements (M) | Plan control (M) | CAD drawing, point list to the collector (CSV/TXT) (M) |
| 4 | Field work | Find evidence, tie corners, traverse or GNSS, set monuments (M) | Also access, possession, improvements within 5 ft of the line, utility evidence, water [A1] | Ground shots, breaklines, features, utilities; sometimes drone or scanner (M) | Total station, GNSS, collector (.job, .raw, .rw5, .jxl), field book, photos (M) |
| 5 | Reduce and adjust | Traverse closure or least squares (M) | Least squares is the usual way to state precision [A1] | Check control, build surface (M) | Star\*Net, Trimble Business Center, Carlson, Civil 3D; .dat, .fbk, LandXML (M) |
| 6 | Boundary decision | Weigh evidence; licensed judgement (M) | Same; major decisions not clear from the plat need a note (6.B.viii) [A1] | Usually none (M) | Head, paper, CAD layers (M) |
| 7 | Drafting | Linework, labels, tables, notes, title block (M) | Easement summary, required notes, fixed certificate [A1] | Contours, symbols, spot levels (M) | DWG, templates (M) |
| 8 | Check and sign | Licensee review (M) | Table A items and certificate listed [A1] | Licensee review (M) | Marked-up PDF, seal (M) |
| 9 | Deliver or record | Record where state law requires (M) | Copies to insurer and client; record if state law requires [A1] | DWG, surface, PDF (M) | PDF, DWG, LandXML, mylar in some counties (M) |

[A1] = [2026 ALTA/NSPS Standards, copy at the Oklahoma licensing board](https://oklahoma.gov/content/dam/ok/en/pes/documents/publications/2026_OFFICIAL_FINAL_PDF_ALTA.pdf), not the issuer's site; report 01, section 5, compared it word by word with ALTA's own copy and found the same requirements.

**A documented real example.** A Florida public agency published its [survey office procedure, FY2014](https://www.swfwmd.state.fl.us/sites/default/files/medias/documents/FY14_Standard_Operating_Procedure_-_Office.pdf) (parts read). It is old and it is not a small private firm, but it is a rare written record of the hand-offs:

- Work order in a database. Reference data found by searching old drawing indexes, GIS, plats and corner records.
- Crew gets a printed folder and a field book. The book is later scanned to `Field Notes.pdf` and compared by eye with the digital data.
- Raw files (.job, .raw, .gsi, .lev) are copied to a job folder. A converter turns them into .dat files for StarNet. Rule: "Do not modify the .raw file." Corrections go in a second file, `Modified.dat`.
- GNSS vectors go through Trimble Business Center, then StarNet. The chi-square test and 95% confidence results are read by a person.
- Drawing in AutoCAD, coordinates and descriptions in Excel, then peer review, then final review.

One job therefore touches at least a database, paper, PDF, two adjustment tools, CAD and Excel.

Autodesk's own Civil 3D boundary workflow has the same shape: create a network, "Import the field book file", run traverse and least squares, then adjust ([Autodesk help](https://help.autodesk.com/cloudhelp/2024/ENG/Civil3D-UserGuide/files/GUID-C570A82C-AB4E-46A0-9425-99532820C146.htm)).

### Where data or provenance is lost

No study that measures these losses was found. The list is a reasoned reading of the file types and procedures. Evidence is given where it exists.

| Hand-off | What is lost | Evidence |
|---|---|---|
| Collector to office as a coordinate list (CSV/TXT) | Angles, distances, set-ups, rod heights, GNSS quality, covariance | Trimble's CSV export carries only the fields the user picks: "To exclude a value from the exported file, select Unused" ([Trimble Access help](https://help.fieldsystems.trimble.com/trimble-access/latest/en/job-export-data.htm)). The rest is ‡ |
| One vendor format to another | Computed means, long names, attributes | Trimble notes that information on mean angles is lost in TDEF export, and that names over 16 characters are cut for older JOB files † (Trimble help). Dealer Cansel says some data loss can occur in transfer between systems † (page now 404) |
| Collector to adjustment tool | Link between the original reading and the edited one | The Florida procedure needs three files (raw, original .dat, modified .dat) and a log to keep the link |
| Datum and epoch | Realization, epoch, geoid model, grid-to-ground factor | USGS says the horizontal reference should state realization and epoch † ([USGS](https://www.usgs.gov/about/organization/science-support/office-science-quality-and-integrity/horizontal-vertical-datums)). A DWG or CSV does not force this ‡ |
| Adjustment to CAD | Uncertainty of each point | Points arrive in CAD as bare coordinates ‡ |
| Boundary decision to plat | Rejected evidence and the reasons | ALTA 6.B.viii asks for a note only when results differ significantly from record or a fundamental decision is not clear. The rest stays in the file or in the surveyor's head ‡ |
| Field book to office | Sketches and remarks become a PDF image | Florida procedure |
| CAD edit after review | Labels, tables and text get out of step | ACLS: "moving one line can cause a lot of additional work to address other parts of the digital file" ([ACLS office work sheet, archived](http://web.archive.org/web/20240212113548/https://www.acls-aatc.ca/wp-content/uploads/2019/07/ACLS-Cost-Drivers_Plan-Preparation-and-Office-Work.pdf)) |
| Final plat to next job | Everything except the drawing | The recorded plat is an image ‡ |

### Where the hours go

#### Best evidence: Canadian Survey Cost Study, 2018

Source: [ACLS Survey Cost Study, archived copy](http://web.archive.org/web/20240727193844/https://www.acls-aatc.ca/wp-content/uploads/2018/09/Cost-Study-FINAL.pdf). The live link is dead. It covers 73 boundary, parcel and right-of-way surveys on First Nations reserves. Method: time-driven activity-based costing through an online questionnaire to the surveyors who did the jobs.

**Reliability: medium.** Real projects and a stated method. But hours are self-reported, sites are often remote, and federal approval steps add work. Do not read it as a US figure.

| Activity | Average labour hours | Share of jobs |
|---|---|---|
| Drafting / CAD (includes calculations) | 23.3 | 99% |
| Boundary demarcation (setting corners, marking lines) | 14.5 | 96% |
| Evidence searches in the field | 12.7 | 97% |
| Travel to site | 7.9 | 85% |
| Quality control of plans | 6.4 | 96% |
| Quality control of field returns | 5.7 | 99% |
| Travel back | 4.6 | 75% |
| Control set-up | 4.0 | 77% |
| Georeferencing | 3.5 | 86% |
| First contact with client | 2.45 | 100% |

Totals by stage [our arithmetic, by adding the bar labels in Figures 30 to 38; small reading errors possible]:

| Stage | Hours | Share |
|---|---|---|
| Procurement and estimating | about 11 | 9% |
| Project set-up | about 9 | 7% |
| Field work, with travel | about 59 | 45% |
| Analysis, drafting, checks, approvals | about 45 | 35% |
| Delays | about 5 | 4% |
| **Sum** | **about 130** | 100% |

- Drafting alone is about 18% of the sum. Drafting plus both quality checks is 35.4 hours, about 27%.
- Field to other work is about 59 to 66 before delays, or 1 to 1.1.
- By type: parcel survey 94.2 hours, right of way 107.3, jurisdictional boundary 359.9.
- Poor boundary evidence doubles the job: 170 hours against 86 with good evidence.
- An unclear scope raised average effort by 31%.
- The study does not agree with itself fully. The office sheet calls the 5.7 hours "calculations"; the study calls them quality control of field returns. Its averages by group also imply different overall means.

#### US evidence: weak

| Claim | Source | Kind | Reliability |
|---|---|---|---|
| 2.5 office hours per field hour (research, boundary, drafting and checks included); another says 1 to 1, "by a factor of 2 in either direction"; a third drafts 1 hour per 4 field hours with good field coding | [RPLS.com thread, 2023](https://rpls.com/forums/software-cad-mapping/how-long-does-it-take/) | Forum opinions | Low |
| Traditional ALTA of 1 to 5 acres: 18 to 20 field hours, 22.5 to 23.5 office hours, $6,788 to $7,171, delivered in 14 days to 3 weeks. With its product: 9.5 to 11 field hours, about 7 office hours, 3 days | [ROCK Robotic, Aug 2025](https://www.rockrobotic.com/articles/alta-survey-playbook-traditional-vs-rock-ultra/) | **Vendor claim**. Two of three examples read as illustrations | Low |
| 52-acre site plan from aerial images: 26 hours in Civil 3D by hand, 4 hours with the product, "nearly $1,100" saved | [AirWorks, July 2022](https://blog.airworks.io/ruben-case-study) | **Vendor claim** | Low |
| Plan drafting time cut 60 to 70% at a Florida firm; four days of work done in one | [AEC+Tech, AirWorks case, 2022](https://www.aecplustech.com/projects/allen---company-completes-projects-quickly-and-cos) | **Vendor claim**, customer's own estimate | Low |

ROCK's traditional examples give about 1.15 to 1.25 office hours per field hour [our arithmetic]. That is close to the Canadian ratio and to the forum. Three weak sources agree on "about equal, slightly more office". None is a measurement of small US firms.

**Topographic surveys:** no published hours split was found, apart from vendor claims.
**State societies:** no public fee, hours or workload survey was found. Society results may exist behind member logins.

#### ALTA price and turnaround

| Figure | Source | Reliability |
|---|---|---|
| $2,500 to $10,000 for a comprehensive survey; $10,000 to $25,000+ for large commercial sites; rush adds $500 to $2,000; "Most ALTA surveys in Utah take 2 to 4 weeks" | [Anderson Engineering, Utah](https://www.andersoneng.com/what-does-an-alta-land-survey-cost-in-utah/) | Low to medium: one firm, one state, marketing page |
| $2,500 to $10,000 | [HomeAdvisor](https://homeadvisor.com/cost/architects-and-engineers/hire-a-land-surveyor) † | Low: lead-generation site |
| Field stage 10 to 14 business days | Guide seen in search only † | Low |
| Busy Florida firms booked 2 to 4 weeks ahead, some 4 to 6 | [findlandsurveyor.com](https://findlandsurveyor.com/guides/how-long-does-a-land-survey-take/) † | Low |

No national measurement of ALTA price or turnaround was found.

### What ALTA/NSPS requires that software could check

The 2026 standards took effect on **23 February 2026** and replace all earlier versions [A1, page]. The 2021 version matters for older jobs. The changes below are from [The American Surveyor, Feb 2026](https://amerisurv.com/2026/02/01/the-2026-minimum-standard-detail-requirements-for-alta-nsps-land-title-surveys/). The 2021 text itself was not opened.

**Relative Positional Precision (section 3.E)**

- Limit: 2 cm (0.07 ft) plus 50 parts per million of the direct distance between the two corners tested. Search results say the limit is unchanged from 2021 †.
- Measure: semi-major axis of the 95% error ellipse of the line between **adjacent boundary corners**.
- Two routes: a correctly weighted least squares adjustment, or the full covariance matrix of the coordinate inverse. The article says the second route uses a factor of 1.96, where the ellipse uses 2.448.
- If exceeded, a note on site conditions is required (6.B.x).
- Example [our arithmetic]: for corners 500 ft apart the limit is 0.0656 + 0.025 = 0.091 ft.
- The standard warns that good precision does not make a corner legally correct. Software can check precision. It cannot certify the boundary.

**Checks a program could run**

| Rule | Check | Fit |
|---|---|---|
| 3.E.v | Compute precision for each adjacent corner pair, flag failures, require the note | Full, if observations are kept |
| 6.B.iv | Boundary closes from the printed bearings, distances and curves; note if the record description does not close; basis of bearings stated | Full |
| 6.B.iii | Record and measured dimensions both shown where they differ | Strong; "significant" is the surveyor's call |
| 6.B.vii | Gaps and overlaps with adjoiners or between parcels | Strong for geometry |
| 6.C.ii | Every title exception has a row and one of the listed conditions (shown, blanket, not plottable and so on) | Strong; reading the documents needs review |
| 6.C.viii | Easement found but not in the commitment: insurer told, note added | Workflow check |
| 5.C.ii, 5.E.iv | Features within 5 ft of the line and utility poles within 10 ft are located | Partial; cannot see what the crew missed |
| 6.D.ii | North arrow, scale, legend, vicinity map, sheet numbers, caption, "No buildings observed." note | Full |
| 7.A | Certificate wording unaltered; Table A list matches the order; field date present | Full |

**Table A items with simple data checks:** 1 monuments, 2 address, 3 flood zone, 4 area, 5 relief with contour interval, datum and benchmark, 6 zoning from a supplied report, 7 building sizes and height, 9 parking counts, 13 adjoining owners, 14 distance to the nearest street, 18 offsite easements, **20 table of possible encroachments and similar conditions (new in 2026)**. Item 15 lets imagery replace ground survey for some features, with a written agreement and a note on source, date and precision. That is a provenance rule already in the standard.

2026 also drops the duty of the title side to supply adjoining deeds. This probably moves research work to the surveyor.

## 5. The market

### People

| Figure | Value | Year | Source | Reliability and why |
|---|---|---|---|---|
| Surveyor jobs, US | 52,000; growth 6% to 2035; about 3,100 openings a year; median pay $75,440 | 2025 | [BLS OOH](https://www.bls.gov/ooh/architecture-and-engineering/surveyors.htm) | High: official. Counts people in the job, not licensees |
| Share in architecture, engineering and related firms | 71%; construction 10%; government 9%; self-employed 2% | 2025 | Same | High |
| Surveyors on payroll (OEWS) | 50,740; of these 38,520 in architecture/engineering services | May 2023 | [BLS OEWS](https://www.bls.gov/oes/2023/May/oes171022.htm) | High, but not the newest |
| Same, newer | 50,830 | May 2025 | [SurveyorHires quoting BLS](https://www.surveyorhires.com/hiring/surveyor-shortage/) (secondary) | Medium: BLS page not opened |
| Surveying and mapping technicians | 58,800; growth 6%; about 6,900 openings a year; median pay $54,240; 60% in architecture/engineering services | 2025 | [BLS OOH](https://www.bls.gov/ooh/architecture-and-engineering/surveying-and-mapping-technicians.htm) | High. Includes GIS and mapping technicians |
| Survey licences, all | 47,754 (34,661 resident, 13,093 non-resident) | 2025 | [NCEES Squared 2025](https://ncees.org/wp-content/uploads/2026/03/2025-Squared_access.pdf) | High for licences, medium for people: the total counts one person in several states. "Resident" is the best proxy for persons. Some states do not split the count |
| Resident licences over time | 44,448 (2010), 41,592 (2015), 34,996 (2020), 34,011 (2023), 34,661 (2025) | | Same | Medium: boards report unevenly year to year |
| FS exam (first step) | 2,286 sittings; first-time pass 63% | FY2024-25 | Same | High |
| PS exam (licence) | 1,825 sittings; 1,188 first-time at 60%, 637 repeat at 43% | FY2024-25 | Same | High. NCEES says FS and PS volumes are at a 15-year high |

About 990 PS passes a year [our arithmetic: 1,188 x 0.60 + 637 x 0.43]. That is about 2.9% of resident licences. It would just replace leavers over a 35-year career. This does not prove a growing shortage; it shows a thin pipeline.

### Age and staffing

| Figure | Source | Reliability |
|---|---|---|
| Texas licensees: average 57.05, median 59, 30.0% aged 65 or over, 48% aged 60 or over [last one own arithmetic]; count down from 2,597 (2007) to 2,434 (2018) | [Texas RPLS table, Sept 2018](https://www.tamucc.edu/engineering/departments/computer-science/geographic-information-science/images/rpls2018.pdf) | High for Texas, but 8 years old |
| Texas share aged 65+: 18.6% in 2004, 20.9% in 2009 | [FIG 2010 paper](https://fig.net/resources/proceedings/fig_proceedings/fig2010/papers/ts07h/ts07h_jeffress_barnes_3860.pdf) | High for Texas |
| All workers in the occupation, not licensees: median age 45, 32.8% aged 55+ | [Davron, citing Census ACS 2020-2024](https://www.davron.net/aging-surveying-workforce-next-licensed-land-surveyors/) † | Medium: recruiter's analysis of official data |
| Average licensed surveyor is 54; one new surveyor for every three who retire | [Axia Growth, citing The American Surveyor, Sept 2026](https://axiagrowth.com/resources/industries/engineering-environmental-services/land-surveying-geospatial) (secondary) | Low: original not found |
| Average 57 to 60, "from NSPS" | Trade blogs † | Low: no NSPS source found |

The figures disagree because some count licensees and some count all workers. Licensees are older. SurveyorHires also says it could not confirm a national average age from a primary source. BLS says most openings come from replacement, not growth.

### Firms and revenue (NAICS 541370)

| Figure | Value | Year | Source | Reliability and why |
|---|---|---|---|---|
| Establishments; employees; payroll | 7,288; 58,087; about $4.30 billion | 2023 | Census County Business Patterns, via [Histometrics](https://www.histometrics.com/primers/541370); same numbers on three more sites | High: official origin, several copies agree. Census table not opened (interface needs a key) |
| Firms with employees | 7,225 | 2022 | Economic Census, via Histometrics | Medium: secondary copy |
| Firms with employees | 6,927 | 2022 | Census SUSB, via [SurveyorHires](https://www.surveyorhires.com/hiring/surveyor-shortage/) | Medium: secondary copy |
| Receipts | about $10.97 billion | 2022 | Economic Census, via Histometrics | Medium to high |
| Receipts | about $8.88 billion | 2022 | SUSB, via SurveyorHires | Medium. The gap to $10.97 billion is not explained |
| Revenue, employer firms | $11.7 billion; 2021 $10.2 billion; 2015 $9.1 billion | 2022 | [Census via FRED](https://fred.stlouisfed.org/data/REVEF5413ZALLEST) | High: official. May include geophysical survey |
| Industry revenue | $11.0 billion | 2026 | [IBISWorld](https://www.ibisworld.com/united-states/industry/surveying-mapping-services/1407/) | Medium: model on Census data |
| All businesses | 16,909 | 2026 | [IBISWorld](https://www.ibisworld.com/united-states/number-of-businesses/surveying-mapping-services/1407/) | Medium: seems to include one-person businesses |
| One-person businesses | about 9,700 to 10,000 | | [our arithmetic: 16,909 less 6,927 to 7,225]. Census counted 9,821 in 2006 † | Low to medium |

**Size distribution**

- 4,248 of 7,288 establishments (58%) have fewer than five employees, 2023 (Axia, from Census) (secondary).
- 4,034 of 6,927 firms (58%) had receipts under $500,000, and 5,272 (76%) under $1 million, 2022 (SurveyorHires, from Census) (secondary).
- 47 firms had $100 million or more in receipts and 5,997 survey employees.
- The four largest firms hold 8.7% of receipts, the 50 largest 25.4% (Histometrics, from Census) (secondary).
- Average about 8 employees per establishment, and about $189,000 of receipts per employee [our arithmetic: 10.97 billion / 58,087; the years differ by one].

The full table by employee band (5 to 9, 10 to 19, 20 to 99) was not found on a page that could be opened. Many surveyors also work in engineering firms outside this code.

### Software market: published figures

| Claim | Source | Reliability |
|---|---|---|
| Land survey software, world: $8.62 billion in 2025, 9.0% a year; North America $2,950 million (34.2%) | [PMarketResearch](https://pmarketresearch.com/it/?p=11257) | **Very low.** Method not shown |
| Land survey software: $1.09 billion by 2032, 10.45% a year | Other report mill † | **Very low.** About one fourteenth of the first firm's 2032 figure ($15.76 billion) for the same words |
| Land survey apps: $2.49 billion in 2025 | [WiseGuy](https://www.wiseguyreports.com/reports/land-survey-app-market) † | **Very low** |
| Surveying share of geospatial analytics: $24.2 billion in 2025 | [Grand View](https://www.grandviewresearch.com/horizon/statistics/geospatial-analytics-market/application/surveying/global) † | **Very low** for this purpose: much wider scope |
| "94.2%" forecast accuracy, all values hidden | [Cognitive Market Research](https://www.cognitivemarketresearch.com/land-survey-software-market-report) | No usable figure |

**Sanity check [our arithmetic].** $2,950 million for North America would equal about 27% of all US survey firm receipts ($10.97 billion). No firm spends that on software. Reject these figures.

A second check: Hexagon's Geosystems division earned EUR 1,460 million in 2025, 28% of it from surveying. That is about EUR 409 million worldwide, **with instruments included**. One of the largest suppliers is thus at about 5% of the claimed software market, mostly with hardware.

### Our bottom-up check (assumptions, not findings)

Annual spend = seats x **P**, where P is the yearly price per seat. Example P = **$2,000**. This is an illustration, not a quoted price. For scale: Civil 3D appears at $2,870 a year in an Autodesk page snippet; the page refused reading.

| | Low | Middle | High |
|---|---|---|---|
| Employees in 541370 | 58,087 | 58,087 | 58,087 |
| Share who need an office seat (assumed) | 25% | 40% | 60% |
| Seats in employer firms | 14,500 | 23,200 | 34,900 |
| One-person firms that would buy (assumed, of 9,700) | 10% | 50% | 80% |
| Seats there | 1,000 | 4,900 | 7,800 |
| **Total seats** | **15,500** | **28,100** | **42,700** |
| Example P | $1,500 | $2,000 | $4,000 |
| **US spend a year** | **$23 million** | **$56 million** | **$170 million** |

- Smallest firms only: 4,248 establishments x 1.5 seats (assumed) x P = 6,400 seats, or $12.7 million at $2,000. With half the one-person firms added, 11,200 seats and about $22 million.
- Not counted: survey staff in engineering firms outside 541370, government, construction, and field software on collectors. These could double the figure.
- 1,000 firms x 2 seats x $2,000 = $4 million a year. This is a useful scale for a first product.
- **World:** no sound seat count was found. No estimate is offered.

**Work is a larger pool than software.** US survey payroll is about $4.3 billion. If drafting took 18% of labour, as in the Canadian study, it would be about $775 million a year. This is a rough transfer from another country, and payroll includes non-project time. It does suggest that a price tied to a finished plat has more room than a price per seat.

### Public companies

| Company | Fact | Year | Source | Reliability |
|---|---|---|---|---|
| Trimble | Revenue $3,587.3 million. Annual recurring revenue $2.39 billion, up 14% organic | 2025 | [Results release](https://s202.q4cdn.com/922416715/files/doc_news/Trimble-Announces-Fourth-Quarter-and-Full-Year-2025-Results-and-Initiates-2026-Guidance-2026.pdf) | High |
| Trimble Field Systems (survey, civil, positioning) | Revenue $1,539.5 million, margin 31.1% | 2025 | Same | High. Survey alone is not split out |
| Trimble Field Systems | Recurring revenue $409 million, up 20% | Q4 2025 | Earnings call copy, link now 404 † | Medium to high |
| Trimble AECO (construction software) | Revenue $1,498.6 million, margin 34.2% | 2025 | Release | High |
| Hexagon | Net sales EUR 5,426.5 million. Recurring revenue EUR 567.4 million in Q4, about 40% of that quarter's sales [our arithmetic] | 2025 | [Year-end report](https://mb.cision.com/Main/387/4300053/3907199.pdf), [annual report](https://mb.cision.com/Main/387/4324219/3996400.pdf) | High |
| Hexagon Geosystems (Leica) | Net sales EUR 1,459.7 million, organic -1%, margin 27.3%. Surveying is 28% of sales; Americas 35% | 2025 | Same | High |
| Topcon Positioning | Sales 30,485 million yen, profit 1,521 million yen, for one quarter (April to June 2025); 33,768 a year before | FY2025 Q1 | [TDnet filing](https://fs2.magicalir.net/tdnet/2025/7732/20250728521185.pdf) | High for the quarter |
| Topcon Positioning, full year | About 128 billion yen (company forecast) | Year to March 2025 | Quartr summary † | Medium: a forecast. Topcon has since been taken private, so data is thinner |

Hexagon's destocking of dealers cut Geosystems growth from +2% to -1% in the fourth quarter of 2025. Dealer stock moves these figures.

### Who buys, and how

- **Dealers dominate.** Trimble sells Field Systems "primarily through a global network of independent distribution partners" ([Trimble 2025 annual report, fiscal 2024](https://s202.q4cdn.com/922416715/files/doc_financials/2024/ar/Trimble-2025-Annual-Report.pdf)). It names survey **instrument** makers as its main competitors there.
- **Shift to subscription.** The same report lists the move from perpetual licences to subscription as a business risk.
- **Perpetual licences still sell.** A former dealer's page says Carlson sells direct and through dealers, with one-time purchase, two activations per seat, and optional maintenance ([That CAD Girl](https://thatcadgirl.com/faq/what-you-should-know-about-purchasing-carlson/)). That dealer lost its Carlson authority in early 2025 †, so check terms with Carlson.
- **Autodesk** sells Civil 3D by subscription, direct and through resellers such as CDW ($3,174.99 a year, RESELLER, 2026 version) †.
- **Bundles.** Field software usually comes with the collector and instrument from one dealer, who also trains and repairs ‡.
- **Buyer.** In a firm under five people the licensed owner chooses and pays [inference from firm size]. No survey of buying behaviour or software share among survey firms was found.

What this means: a data layer that reads and writes files from all makers does not need to displace the instrument dealer. An add-on also avoids asking a firm to leave its CAD system.

### Other countries

| Place | Figure | Source | Reliability |
|---|---|---|---|
| Australia | Workforce about 19,000 in 2021/22: 6,300 surveyors, 8,500 spatial scientists and technicians, 4,200 allied. Just under 2,400 licensed, down 7.7%. 86% of firms had severe trouble hiring licensees | [FIG 2023 paper on BIS Oxford Economics study](https://www.fig.net/resources/proceedings/fig_proceedings/fig2023/papers/ts08g/TS08G_blicavs_11926.pdf) | Medium to high |
| Australia | Gap of 1,408 now, over 2,000 in 2029 | [FIG 2025 slides](https://fig.net/resources/proceedings/fig_proceedings/fig2025/ppt/ts03f/TS03F_blicavs_13173_ppt.pdf) | Medium: from the trade body |
| Canada | About 2,000 land surveyors in Ontario and 1,100 in British Columbia, May 2021 | [Job Bank](https://www.jobbank.gc.ca/marketreport/outlook-occupation/24419/ON) † | Medium to high. No national total found |
| Ontario | Over 60 licensee and over 300 technical vacancies, 2021 | [AOLS](https://www.aols.org/blog---full-view_/s33034/s38984-land-surveying-workforce-deficit) † | Medium |
| Europe | CLGE said it represents almost 50,000 geodetic surveyors | [GIM International, 2011](https://www.gim-international.com/content/article/surveyors-from-tallinn-to-toledo) † | Low: old, a trade body's claim |
| UK | No count of land survey firms or staff found. RICS totals cover all kinds of surveyor and must not be used | | |

## 6. Open source parts and their licences

We are not lawyers. `[LEGAL]` marks a point for one. Nothing was run.

1. **The geodesy, geometry and GNSS base is free to use, closed or open.** PROJ, GDAL, GeographicLib, RTKLIB-EX, DynAdjust, Ginan, PDAL, Ceres and GTSAM are all MIT, BSD or Apache 2.0. GEOS is LGPL, which is workable if linked dynamically.
2. **DynAdjust (Apache 2.0) is the strongest network adjustment engine that a closed product may include.** GNU Gama, JAG3D and SALSA are GPL. No permissive engine was found that is mature AND made for a small firm's total station plus GNSS job. Some very young projects appeared in 2026; only a few are MIT.
3. **Trimble's own JobXML stylesheets carry a permissive notice.** The six we opened say "Permission is hereby granted to use, copy, modify, or distribute this style sheet for any purpose and without fee", if the notice is kept. They show how to read JobXML and write Carlson RW5 and other formats.
4. **DWG is the hard point.** The permissive way is ACadSharp (MIT, C#, active). LibreDWG is GPL. ODA costs USD 3,000 the first year but caps the entry level at 100 copies and allows SaaS only from USD 7,500. RealDWG is USD 8,000 per year and may not run on a server.
5. **Some PDF libraries are traps.** PDFsharp's current LICENSE file is AGPL or commercial. iText and PyMuPDF are AGPL or commercial. ReportLab (BSD), pdfkit (MIT) and Typst (Apache 2.0) are safe.
6. **Two very recent open projects overlap our idea.** GoSurvey (GPL-3.0-or-later, Windows CAD and COGO for surveyors) and MetesParser (AGPL-3.0, a Claude plugin that parses deeds and checks closure). See section 3.

### How to read the tables

- **(a)** linked inside a closed product. **(b)** inside an open one. **(c)** usable only as a separate program (when closed).
- Licence links go to the file in the repository. All were opened unless marked.
- **Release** = date on the project's GitHub releases page or feed. A feed can show a later edit date.
- **Activity** = date of the newest commit, then the date of the 20th newest. Close together = busy.
- **Contrib.** = count from api.github.com, including anonymous authors. "n/r" = not read, because the 60 requests per hour limit was reached.

General rules used below:

| Licence | Closed product | Open product |
|---|---|---|
| MIT, BSD, Apache 2.0 | Yes. Ship the notices. | Yes. Apache 2.0 does not mix with **GPLv2-only** code; it does with GPLv3. ‡ |
| MPL 2.0 | Yes. Changes to the MPL files themselves must be published. ‡ | Yes |
| LGPL 2.1 | Yes, if the user can replace the library. Section 6 also says your terms must permit "modification of the work for the customer's own use and reverse engineering for debugging such modifications" ([GEOS COPYING](https://github.com/libgeos/geos/blob/HEAD/COPYING)). A standard "no reverse engineering" EULA conflicts. `[LEGAL]` | Yes |
| GPL | Not linked. Separate program at arm's length only; how close is too close is a question of fact. `[LEGAL]` | Makes the whole distributed work GPL |
| AGPL | As GPL. Also section 13: if you **modify** it, remote users must be offered the source ([ODM LICENSE](https://github.com/OpenDroneMap/ODM/blob/HEAD/LICENSE)) | Combined work carries AGPL network duties |

If we only host a service and ship no binary, plain GPL is usually not triggered, but AGPL can be ‡ `[LEGAL]`. That is a weak base, because field and desktop parts will probably be shipped later.

### Geodesy, geometry, data store

| Part | What it does | Licence (file) | Language | Release | Activity | Contrib. | (a) | (b) | Notes |
|---|---|---|---|---|---|---|---|---|---|
| [PROJ](https://github.com/OSGeo/PROJ) | Coordinate systems, datum shifts | MIT style ([COPYING](https://github.com/OSGeo/PROJ/blob/HEAD/COPYING)) | C++ | 9.9.1, 2026-12-15 | 12-23 / 12-11 | 221 | Yes | Yes | Carries EPSG data, which has its own terms (see Data licences) |
| [pyproj](https://github.com/pyproj4/pyproj) | Python binding to PROJ | MIT text ([LICENSE](https://github.com/pyproj4/pyproj/blob/HEAD/LICENSE)) | Python/Cython | 3.8.0, 2026-09 | 12-23 / 10-12 | 95 | Yes | Yes | |
| [GeographicLib](https://github.com/geographiclib/geographiclib) | Geodesics, geoid, local frames | MIT ([LICENSE.txt](https://github.com/geographiclib/geographiclib/blob/HEAD/LICENSE.txt)) | C++ | 2.8, 2026-12-22 | 12-21 / 04-30 | 19 | Yes | Yes | |
| [GDAL/OGR](https://github.com/OSGeo/gdal) | Raster and vector formats, DXF, GeoPackage | MIT style; many sub-licences in one file ([LICENSE.TXT](https://github.com/OSGeo/gdal/blob/HEAD/LICENSE.TXT)) | C++ | 3.13.4, 2026-12-11 | 12-23 / 12-22 | 752 | Yes | Yes | Depends on the build: optional drivers can pull in GPL or paid libraries. DWG: the [CAD driver](https://gdal.org/en/stable/drivers/vector/cad.html) uses libopencad; the [DWG driver](https://gdal.org/en/stable/drivers/vector/dwg.html) needs the ODA library |
| [GEOS](https://github.com/libgeos/geos) | Polygon overlay, buffers, validity | **LGPL 2.1** ([COPYING](https://github.com/libgeos/geos/blob/HEAD/COPYING)) | C++ | 3.15.1, 2026-11-23 (3.14.2 fix on 12-22) | 12-23 / 12-02 | 113 | Yes, dynamic link | Yes | See the LGPL row above |
| [shapely](https://github.com/shapely/shapely) | Python on GEOS | BSD 3 ([LICENSE.txt](https://github.com/shapely/shapely/blob/HEAD/LICENSE.txt)) | Python/C | 2.2.0, 2026-10-07 | 12-21 / 11-06 | 181 | Yes | Yes | GEOS's LGPL still applies to the bundled library |
| [GeoPackage](https://github.com/opengeospatial/geopackage) | OGC standard for a SQLite spatial file | OGC permissive document licence ([LICENSE.md](https://github.com/opengeospatial/geopackage/blob/HEAD/LICENSE.md)) | Specification | 1.4.0, 2024-01-31 | 12-22 / 12-03 | 37 | Yes | Yes | Read and written through GDAL |
| [SpatiaLite](https://www.gaia-gis.it/fossil/libspatialite/index) | Spatial SQL inside SQLite | MPL 1.1, or GPL/LGPL, your choice (project page, not the file) | C | 5.1.0, 2023-08-04 | Slow; Fossil log not read | n/r | Yes, under MPL | Yes | Uses GEOS (LGPL). Check that no GPL option is built in `[LEGAL]` |
| [PostGIS](https://github.com/postgis/postgis) | Spatial database server | GPL v2 or later ([LICENSE.TXT](https://github.com/postgis/postgis/blob/HEAD/LICENSE.TXT)) | C | 3.7.1, 2026-12-22 | 12-24 / 12-23 | 142 | **No link; (c)** | Yes | Normal use is a server reached by SQL, which is the arm's length case |
| [QGIS](https://github.com/qgis/QGIS) | Desktop GIS, plugins, print layouts | GPL v2 ([COPYING](https://github.com/qgis/QGIS/blob/HEAD/COPYING)); "or later" in headers ‡ | C++/Python | 4.4.1, 2026-12-18 | 12-24 / 12-21 | 851 | **No; (c)** | Yes, GPL | A plugin is normally treated as GPL `[LEGAL]`. Good viewer for our files |

**The 2022 US datums.** NGS will replace NAD 83 and NAVD 88 ([NGS](https://geodesy.noaa.gov/datums/newdatums/index.shtml)). They were in beta during 2026, and one state notice expects effect from about Q2 2027 ([Iowa DOT](https://iowadot.gov/announcement/2026-10-08/natfr2022-beta-testing) †; later reports say September 2027, see section 1.7). PROJ's development branch already defines NATRF2022 and has over 1,600 lines of NATRF2022 projected systems ([projected_crs.sql](https://github.com/OSGeo/PROJ/blob/HEAD/data/sql/projected_crs.sql)). We found no NAPGD2022 height system or GEOID2022 grid in its [vertical](https://github.com/OSGeo/PROJ/blob/HEAD/data/sql/vertical_crs.sql) or [grid](https://github.com/OSGeo/PROJ/blob/HEAD/data/sql/grid_transformation.sql) files.

### Data licences: grids, EPSG, NGS

| Item | Licence | Closed use | Notes |
|---|---|---|---|
| [PROJ-data](https://github.com/OSGeo/PROJ-data) 1.26.0, 2026-12-15, 19 contributors | One licence per file ([copyright_and_licenses.csv](https://github.com/OSGeo/PROJ-data/blob/HEAD/copyright_and_licenses.csv)) | See rows below | No single licence file |
| US NOAA grids: NADCON, NADCON5, GEOID99 to GEOID18 | **All 130 `us_noaa` entries are "Public domain"** in that file | Yes | [README](https://github.com/OSGeo/PROJ-data/blob/HEAD/us_noaa/us_noaa_README.txt) lists the source of each |
| US NGA EGM96, EGM08 | Public domain (same file) | Yes | |
| Canada (NRCan) | OGL-Canada-2.0 | Yes, with attribution | |
| Most of Europe, Australia, New Zealand, Japan, Mexico | Mostly CC-BY-4.0. France: French open licence. Some German states: Data licence Germany | Yes, with attribution | |
| **Brazil (4 grids), Hungary (2 grids)** | **CC-BY-SA-4.0** | Care: share-alike on changed grids | Leave out of a US build `[LEGAL]` |
| [EPSG dataset](https://epsg.org/terms-of-use.html) (inside PROJ) | IOGP terms | Yes, with conditions | "Distribution for profit is forbidden", but it may be in a commercial package if the charge is for value added by the provider. Ownership by IOGP must be acknowledged |
| NGS [HTDP](https://github.com/noaa-ngs/HTDP) 3.6.0, 2025-06-12, Fortran | US government work: not under copyright in the US; licence to use, copy and create derivative works abroad ([License.txt](https://github.com/noaa-ngs/HTDP/blob/HEAD/License.txt)) | Yes | Motion over time, frame changes |
| NGS [ncat-lib](https://github.com/noaa-ngs/ncat-lib) 2.4.4, 2021-05-06 | Same text ([license.txt](https://github.com/noaa-ngs/ncat-lib/blob/HEAD/license.txt)) | Yes | "transformation algorithms/modules used by the NCAT web tool". No commit since 2021, so the web tool may be newer |
| NGS [intg](https://github.com/noaa-ngs/intg), [xintg](https://github.com/noaa-ngs/xintg), forward, inverse, [ngs_xml](https://github.com/noaa-ngs/ngs_xml) (GVX vector files) | xintg README has the same text. No licence file at root for intg | Yes, likely | Good test references. 9 public repositories in [noaa-ngs](https://github.com/orgs/noaa-ngs/repositories) |
| NGS [web services](https://geodesy.noaa.gov/web_services/) (NCAT, GEOID, OPUS shared solutions, stations) | Public † | Yes | No rate limit found in search |
| [nadcon5-ng](https://github.com/nc5ng/nadcon5-ng) | CC0 ([LICENSE](https://github.com/nc5ng/nadcon5-ng/blob/HEAD/LICENSE)) | Yes | Dead since 2018-08 |
| VDatum | [Terms of use agreement](https://vdatum.noaa.gov/runapp_agreement.php), 2013 † | Unclear `[LEGAL]` | No public source found. The site refused the download page (403), so we stopped |

### GNSS

| Part | What it does | Licence (file) | Language | Release | Activity | Contrib. | (a) | (b) | Notes |
|---|---|---|---|---|---|---|---|---|---|
| [RTKLIB](https://github.com/tomojitakasu/RTKLIB) (original) | RTK, static, PPP | BSD 2 clause; no licence file at root of the default branch | C | 2.4.3 b34, 2021-01-06 | Default branch: 2018 | 1 | Yes | Yes | Use the fork |
| [RTKLIB-EX](https://github.com/rtklibexplorer/RTKLIB) (rtklibexplorer, once "demo5") | Maintained fork, better with low-cost receivers | BSD 2 clause ([license.txt](https://github.com/rtklibexplorer/RTKLIB/blob/HEAD/license.txt)) | C | 2.5.1, 2026-06-22 | 12-10 / 10-14 | 52 | **Yes** | Yes | File says users may "produce or sell their own non-commercial or commercial products". Versions up to 2.4.1 were GPLv3: do not copy old code. RTKLIB-EX and demo5 are the same repository today |
| [Ginan](https://github.com/GeoscienceAustralia/ginan) | Precise point positioning, orbits | Apache 2.0 ([LICENSE.md](https://github.com/GeoscienceAustralia/ginan/blob/HEAD/LICENSE.md)) | C++/Python | 4.1.4, 2026-09-16 | 09-16 / 2024-02 on main (released in batches) | 9 | Yes | Yes | Heavy for boundary work |
| [georinex](https://github.com/geospace-code/georinex) | Reads RINEX 2/3, SP3 | MIT ([LICENSE.txt](https://github.com/geospace-code/georinex/blob/HEAD/LICENSE.txt)) | Python | 1.16.2, 2023-11-15 | 2026-05-27 / 2024-01 | 14 | Yes | Yes | Slow upkeep |
| [rinex](https://github.com/nav-solutions/rinex) | Reads and writes RINEX | MPL 2.0 ([LICENSE](https://github.com/nav-solutions/rinex/blob/HEAD/LICENSE)) | Rust | 0.24.0, 2026-10-12 | 12-10 / 09-08 | 21 | Yes | Yes | API still changes |
| [pyubx2](https://github.com/semuconsulting/pyubx2) | u-blox messages | BSD 3 ([LICENSE](https://github.com/semuconsulting/pyubx2/blob/HEAD/LICENSE)) | Python | 1.4.3, 2026-12-20 | 12-20 / 10-19 | n/r | Yes | Yes | Only for own receivers |

### Adjustment engines and solvers

| Part | What it does | Licence (file) | Language | Release | Activity | Contrib. | (a) | (b) | Notes |
|---|---|---|---|---|---|---|---|---|---|
| [DynAdjust](https://github.com/icsm-au/DynAdjust) | Rigorous geodetic adjustment, small to national size | Apache 2.0 ([LICENSE](https://github.com/icsm-au/DynAdjust/blob/HEAD/LICENSE)) | C++ | 1.4.1, 2026-10-19 | 10-19 / 09-28 | 18 | **Yes** | Yes | Best permissive choice. Has its own file formats; we write the bridge |
| [GNU Gama](https://www.gnu.org/software/gama/) | Local network adjustment, XML input | GPL. [COPYING](https://github.com/gitGNU/gnu_gama/blob/HEAD/COPYING) in an old mirror is v3; [Savannah](https://savannah.gnu.org/projects/gama) says "v2 or later" | C++ | [2.33, 2025-01-31](https://ftp.gnu.org/gnu/gama/) | Savannah git gave error 502 | 4 active members | **No; (c)** | Yes, GPL | Good as an independent check of our results |
| [JAG3D](https://github.com/loesler/applied-geodesy) | 1D to 3D network adjustment, deformation | GPL v3 ([LICENSE](https://github.com/loesler/applied-geodesy/blob/HEAD/LICENSE)) | Java | 2026-12-05 | 12-05 / 04-30 | 4 | **No; (c)** | Yes, GPLv3 | In effect one main author |
| [SALSA](https://github.com/sgl-ut/SALSA) (Univ. of Texas) | 3D geodetic adjustment for surveyors | GPL-3.0-only ((https://arlut.utexas.edu/salsa), [COPYING](https://github.com/sgl-ut/SALSA/blob/HEAD/COPYING)) | C++/Qt | 1.17.0, 2025-07-03 | One commit: code is dropped in per release | n/r | **No; (c)** | Yes, GPLv3 | US-made |
| CERN LGC | Adjustment for accelerator survey | Open since late 2025 ([paper](https://fig.net/resources/proceedings/fig_proceedings/fig2026/papers/ts08d/TS08D_kautzmann_gutekunst_et_al_13858_abs.pdf) †); licence not confirmed | n/r | n/r | n/r | n/r | ? | ? | Check later |
| [netadjust](https://github.com/crieck2010/netadjust) | 2D and level networks, chi-square, data snooping, ellipses | MIT ([LICENSE](https://github.com/crieck2010/netadjust/blob/HEAD/LICENSE)) | Python | 1.1.1, 2026-12-19 | 11 commits in all | n/r | Yes | Yes | Weeks old. Read it, do not rely on it |
| [Survey-Adjust](https://github.com/stephenking989/Survey-Adjust) | STAR*NET style, in the browser, offline | README: "No licence has been chosen yet, so all rights are reserved by default" | JavaScript | none | 2026-10-31 | n/r | **No** | **No** | Idea source only; the author could be asked |
| [survey_adjustment](https://github.com/Osman-Geomatics93/survey_adjustment) | QGIS plugin; core works without QGIS | GPL v2 text, README says v2+ ([LICENSE](https://github.com/Osman-Geomatics93/survey_adjustment/blob/HEAD/LICENSE)) | Python | 1.1.2, 2026-11-17 | 2026-11-17 | n/r | **No; (c)** | Yes, GPL | New |
| [lsgeolib](https://github.com/jankovicgd/lsgeolib) | Gauss-Markov network adjustment | MIT | Python | alpha, 2020 | 2023-01-09 | 1 | Yes | Yes | Dead |
| [Ceres](https://github.com/ceres-solver/ceres-solver) | General non-linear least squares, robust losses, covariance | BSD 3 ([LICENSE](https://github.com/ceres-solver/ceres-solver/blob/HEAD/LICENSE)) | C++ | 2.2.0 (last commit 2023-10-13; release page now shows 2026-11-27) | 12-22 / 12-18 | 124 | Yes | Yes | Optional SuiteSparse parts may be GPL/LGPL: check the build ‡ |
| [GTSAM](https://github.com/borglab/gtsam) | Factor graph solver | BSD ([LICENSE](https://github.com/borglab/gtsam/blob/HEAD/LICENSE)) | C++ | 4.3.0, 2026-09-18 | 12-24 / 12-23 | 360 | Yes | Yes | Made for robotics |
| [Eigen](https://gitlab.com/libeigen/eigen) | Matrices | MPL 2.0, some files permissive ([COPYING.README](https://gitlab.com/libeigen/eigen/-/blob/master/COPYING.README)) | C++ | 5.0.1, 2025-11-11 | n/r | n/r | Yes | Yes | |

### Point clouds, photos

| Part | Licence (file) | Release | Activity | Contrib. | (a) | (b) | Notes |
|---|---|---|---|---|---|---|---|
| [PDAL](https://github.com/PDAL/PDAL) (C++) | BSD ([LICENSE.txt](https://github.com/PDAL/PDAL/blob/HEAD/LICENSE.txt)) | 2.10.2, 2026-06-12 | 12-18 / 10-27 | 218 | Yes | Yes | LAS/LAZ pipelines, ground filters. Check plugins one by one |
| [LASzip](https://github.com/LASzip/LASzip) (C++) | Apache 2.0 ([COPYING.txt](https://github.com/LASzip/LASzip/blob/HEAD/COPYING.txt)) | 3.5.0, 2025-12-15 | 12-07 / 02-05 | n/r | Yes | Yes | |
| [CloudCompare](https://github.com/CloudCompare/CloudCompare) (C++) | GPL v2 or later ([license.txt](https://github.com/CloudCompare/CloudCompare/blob/HEAD/license.txt)) | 2.14.0, 2026-12-13 | 12-19 / 11-30 | 154 | **No; (c)** | Yes, GPL | Has a command line |
| [OpenDroneMap ODM](https://github.com/OpenDroneMap/ODM) (Python/C++) | **AGPL v3** ([LICENSE](https://github.com/OpenDroneMap/ODM/blob/HEAD/LICENSE)) | 3.6.2, 2026-08-12 | 12-16 / 11-24 | 161 | **No; (c), unmodified** | Only with AGPL duties | If we change it and serve it, we must offer the source `[LEGAL]` |

### DXF and DWG

| Part | Reads / writes | Licence (file) | Language | Release | Activity | Contrib. | (a) | (b) |
|---|---|---|---|---|---|---|---|---|
| [ezdxf](https://github.com/mozman/ezdxf) | DXF read and write; drawing to other formats | MIT ([LICENSE](https://github.com/mozman/ezdxf/blob/HEAD/LICENSE)) | Python | 1.4.5, 2026-10-16 | 12-24 / 12-23 | 92 | **Yes** | Yes |
| [ACadSharp](https://github.com/DomCR/ACadSharp) | **DWG and DXF, read and write**, AC1014 to AC1032 ([README](https://github.com/DomCR/ACadSharp/blob/HEAD/README.md)) | MIT ([LICENSE](https://github.com/DomCR/ACadSharp/blob/HEAD/LICENSE)) | C# | 3.8.67, 2026-12-03 | 12-23 / 12-17 | 53 | **Yes** | Yes |
| [LibreDWG](https://github.com/LibreDWG/libredwg) | README claims read and write of all DWG versions, some newer objects skipped; also AECC (Civil 3D) classes as plugins ([README](https://github.com/LibreDWG/libredwg/blob/HEAD/README)) | **GPL v3 or later** ([COPYING](https://github.com/LibreDWG/libredwg/blob/HEAD/COPYING)) | C | 0.15, 2026-11-28 | 12-23 / 12-22 | 75 | **No; (c)** | Makes the product GPLv3 |
| [netDxf](https://github.com/haplokuon/netDxf) | DXF | MIT ([LICENSE](https://github.com/haplokuon/netDxf/blob/HEAD/LICENSE)) | C# | 3.0.1, 2023-10-11 | **Stopped 2023-10** | 15 | Yes | Yes |
| [IxMilia.Dxf](https://github.com/ixmilia/dxf) | DXF | MIT ([LICENSE.txt](https://github.com/ixmilia/dxf/blob/HEAD/LICENSE.txt)) | C# | 0.8.4, 2024-06-13 | 12-23 / 2025-11 | 11 | Yes | Yes |
| [IxMilia.Dwg](https://github.com/ixmilia/dwg) | DWG R13 to R2000 only ([README](https://github.com/ixmilia/dwg/blob/HEAD/README.md)) | MIT ([LICENSE.txt](https://github.com/ixmilia/dwg/blob/HEAD/LICENSE.txt)) | C# | none | 12-23 / 12-21 | 1 | Yes | Yes |
| [dxf-rs](https://github.com/ixmilia/dxf-rs) | DXF | MIT ([LICENSE.txt](https://github.com/ixmilia/dxf-rs/blob/HEAD/LICENSE.txt)) | Rust | 0.6.2, 2026-10-03 | 12-20 / 2025-02 | n/r | Yes | Yes |
| dxflib (RibbonSoft) | Simple DXF | GPL 2+ or commercial ([QCAD LICENSE.txt](https://github.com/qcad/qcad/blob/HEAD/LICENSE.txt)) | C++ | not found | n/r | n/r | Only with the [paid licence](https://qcad.org/prestashop/en/home/33-dxflib-commercial-license.html): one developer, royalty-free, never expires; EUR 198.50 without tax, LIST † | GPL |
| [libdxfrw](https://github.com/LibreCAD/libdxfrw) | DXF, some DWG reading | GPL v2 or later ([COPYING](https://github.com/LibreCAD/libdxfrw/blob/HEAD/COPYING), header in [libdxfrw.h](https://github.com/LibreCAD/libdxfrw/blob/HEAD/src/libdxfrw.h)) | C++ | LC2.2.0, 2022-12-17 | 12-22 / 2023-10 | 24 | **No; (c)** | GPL |
| [LibreCAD](https://github.com/LibreCAD/LibreCAD) (application) | 2D CAD | **GPLv2** ([LICENSE](https://github.com/LibreCAD/LibreCAD/blob/HEAD/LICENSE)) | C++ | 2.2.1 candidate | 12-21 / 12-18 | n/r | **No** | File names version 2 with no "or later": conflicts with Apache 2.0 and GPLv3 code `[LEGAL]` |

**ODA (paid, for DWG).** All prices LIST, USD, [pricing page](https://www.opendesign.com/pricing.md) and [2026 PDF](https://www.opendesign.com/agreements/2026/en/ODA%20Membership%20&%20Extension%20pricing.pdf).

| Level | First year | Each later year | Limits |
|---|---|---|---|
| Commercial | 3,000 | 2,250 | Up to **100 copies**. No extensions, no source. Web/SaaS is first listed at the next level |
| Sustaining | 7,500 | 4,500 | Unlimited distribution, Web and SaaS permitted |
| Founding | 37,500 | 18,000 | As above plus source code |
| Non-commercial, Educational | price not found | | Product may not be sold; no extensions |

- The Civil extension (Civil 3D objects) is on top. **Sources disagree:** 10,000 on the web page, 20,000 in the 2026 PDF. Period not stated.
- "In case of termination of the subscription you lose the right to distribute the ODA-based product, even if it was developed during the validity of the license." ([compare page](https://www.opendesign.com/pricing/compare)) This is a lasting dependency.
- Agents: use of ODA MCP Servers inside our own application is covered from Sustaining up. Listing them for a general AI platform needs a separate licence priced by active users (same page).
- ODA code cannot go into a GPL product ‡ `[LEGAL]`.

**Autodesk RealDWG** ([Tech Soft 3D](https://www.techsoft3d.com/oem/realdwg)): **USD 8,000 or EUR 7,500 per year**, LIST, 12 month terms, no trial. "RealDWG is a Windows desktop application only, and it is not permissible to host a RealDWG application on a server." So it does not fit an API service.

### Field data formats

| Format | Open reader | Licence | State and notes |
|---|---|---|---|
| **Trimble JobXML (JXL)** | No full object reader found. [jxl2txt](https://github.com/mrahnis/jxl2txt) runs Trimble stylesheets from Python | BSD ([LICENSE.txt](https://github.com/mrahnis/jxl2txt/blob/HEAD/LICENSE.txt)) | 0.1.1, 2019; last commit 2024-09. Also [joddla](https://github.com/davidpettersson/joddla): Apache 2.0, dead since 2013 |
| JobXML schema | [XSD 6.27](https://ww2.trimble.com/schema/JobXML/6_2/JobXMLSchema-6.27.xsd), public and well commented | No licence or copyright text anywhere in the file | Raw angles and distances are kept uncorrected, says the schema. We can generate a reader from it `[LEGAL]` |
| **Trimble stylesheets** | [Download page](https://help.fieldsystems.trimble.com/trimble-access/latest/en/downloads-stylesheets.htm): 179 distinct files linked | Header in all 6 opened, e.g. [Carlson RW5](https://help.fieldsystems.trimble.com/trimble-access-downloads/Stylesheets/GeneralSurvey/Carlson%20RW5%20file.xsl): "Permission is hereby granted to use, copy, modify, or distribute this style sheet for any purpose and without fee" | Keep the notice. Check each file used; we did not open all 179. The best reference for JobXML reductions |
| Leica GSI 8/16 | [Total Open Station](https://github.com/totalopenstation/totalopenstation) | GPL v3 ([COPYING.txt](https://github.com/totalopenstation/totalopenstation/blob/HEAD/COPYING.txt)) | 0.7.3, 2026-02-02, 10 contributors, Python. Also [pyradials](https://github.com/adambonneruk/pyradials): MIT, GSI to DXF, demo from 2024 |
| **Leica DBX** | **None found** | | Closed database. A project issue points to Leica's own Windows tool †. Ask users for GSI, LandXML or HeXML exports |
| Carlson RW5 | Total Open Station module `carlson_rw5` | GPL v3 | `py_rw5` appears in search as a partial parser, but its repository now gives 404 |
| Topcon GTS | Total Open Station module `topcon_gts` | GPL v3 | |
| Topcon GT-1000 MJF | [mjf2gsi8](https://github.com/pas-by/mjf2gsi8) (Java); notes that MJF is in effect a SQLite file † | GPL v3 ([LICENSE](https://github.com/pas-by/mjf2gsi8/blob/HEAD/LICENSE)) | 9 commits, 2020 |
| Sokkia SDR33, Nikon RAW, Zeiss, Trimble ARE | Total Open Station modules ([list](https://github.com/totalopenstation/totalopenstation/tree/HEAD/totalopenstation/formats)) | GPL v3 | |
| **Trimble T00/T01/T02/T04** | **None found.** Trimble's `runpkr00` unpacks up to T02 ([UNAVCO](https://kb.unavco.org/article/trimble-runpkr00-latest-versions-744.html)); binary only | Closed; right to redistribute unknown `[LEGAL]` | Trimble's Windows "Convert to RINEX" also takes T04 †. [teqc-runpkr00](https://github.com/mrsiegfried/teqc-runpkr00) has no licence file. Plan: ask the user for RINEX |
| Trimble DAT / RT17 | RTKLIB-EX [rt17.c](https://github.com/rtklibexplorer/RTKLIB/blob/HEAD/src/rcv/rt17.c) | BSD | Source says it "handles GPS L1/L2 only"; no multi-constellation RT27 |
| **LandXML** | [ifc-lite-landxml](https://docs.rs/ifc-lite-landxml) (Rust): 1.0 to 1.2, COGO points, alignments, surfaces, coordinate systems | MPL 2.0 ([LICENSE](https://github.com/LTplus-AG/ifc-lite/blob/HEAD/LICENSE)) | First published 2026-09-24, already version 38. Very new, moves fast |
| LandXML, others | [landxml](https://github.com/abrman/landxml) (npm, surfaces only): MIT in package.json. [LandXML2glTF](https://github.com/nathancrews/LandXML2glTF): Apache 2.0. [LandXML SDK](https://sourceforge.net/projects/landxmlsdk/): OSL 3.0 (copyleft; avoid). Total Open Station: GPL | as named | None found that covers survey observations and parcels fully |

### COGO, deed text, PDF

| Part | What it does | Licence (file) | State | (a) | (b) |
|---|---|---|---|---|---|
| [MetesParser](https://github.com/domfahey/metesParser) | Reads metes and bounds text, checks closure, plots, exports GeoJSON. Python engine plus Claude plugin | **AGPL-3.0-only**, or commercial from the author ([LICENSE](https://github.com/domfahey/metesParser/blob/HEAD/LICENSE), [CHANGELOG](https://github.com/domfahey/metesParser/blob/HEAD/CHANGELOG.md)) | 0.8.0, 2026-12-14. Calls itself a "Proof of concept" | **Only with the paid licence (price not found); else (c)** | Only with AGPL |
| [GoSurvey](https://github.com/chetjones003/GoSurvey) | Windows CAD and COGO for surveyors | GPL-3.0-or-later ([License.txt](https://github.com/chetjones003/GoSurvey/blob/HEAD/installer/License.txt)) | 0.8.84, 2026-12-17 | **No; (c)** | GPLv3 |
| [deedplot](https://github.com/mos-jef/deedplot) | Browser deed plotter | No licence file found | 13 commits, 2026 | **No** | **No** |
| [GRASS m.cogo](https://github.com/OSGeo/grass) | Bearing and distance to coordinates; very simple | GPL ([COPYING](https://github.com/OSGeo/grass/blob/HEAD/COPYING)) | GRASS 8.6.0, 2026-12-21 | **No; (c)** | GPL |
| [ReportLab](https://pypi.org/project/reportlab/) | PDF drawing, Python | BSD (package page) | 5.2.0, 2026-12-22 | **Yes** | Yes |
| [pdfkit](https://github.com/foliojs/pdfkit) | PDF, JavaScript | MIT ([LICENSE](https://github.com/foliojs/pdfkit/blob/HEAD/LICENSE)) | 0.21.0, 2026-11-20 | Yes | Yes |
| [pdf-lib](https://github.com/Hopding/pdf-lib) | PDF edit, JavaScript | MIT ([LICENSE.md](https://github.com/Hopding/pdf-lib/blob/HEAD/LICENSE.md)) | 1.17.1; **stopped 2021-11** | Yes | Yes |
| [Typst](https://github.com/typst/typst) | Typesetting to PDF, Rust | Apache 2.0 ([LICENSE](https://github.com/typst/typst/blob/HEAD/LICENSE)) | 0.15.1, 2026-07-17 | Yes | Yes |
| [libHaru](https://github.com/libharu/libharu) | PDF writing, C | zlib style ([LICENSE](https://github.com/libharu/libharu/blob/HEAD/LICENSE)) | 2.4.6, 2026-03-26 | Yes | Yes |
| [Apache PDFBox](https://github.com/apache/pdfbox) | PDF read and write, Java | Apache 2.0 ([LICENSE.txt](https://github.com/apache/pdfbox/blob/HEAD/LICENSE.txt)) | 3.0.8, 2026-07 | Yes | Yes |
| [Cairo](https://www.cairographics.org/) | Vector drawing to PDF, C | LGPL 2.1 or MPL (project page) | n/r | Yes, take MPL | Yes |
| [fpdf2](https://github.com/py-pdf/fpdf2) | PDF, Python | LGPL v3 ([LICENSE](https://github.com/py-pdf/fpdf2/blob/HEAD/LICENSE)) | 2.9.0, 2026-10-29 | Yes, with relinking duty | Yes |
| [PDFsharp](https://github.com/empira/PDFsharp) | PDF, C# | **AGPL or commercial** on the default branch ([LICENSE](https://github.com/empira/PDFsharp/blob/HEAD/LICENSE)) | 6.5.1, 2026-12-14 | **Paid only** | AGPL |
| [QuestPDF](https://github.com/QuestPDF/QuestPDF) | PDF, C# | Own licence: free below a revenue limit, else paid ([LICENSE.md](https://github.com/QuestPDF/QuestPDF/blob/HEAD/LICENSE.md)) | 2026.9.2, 2026-11-12 | Conditional | Not a standard open licence `[LEGAL]` |
| [iText](https://github.com/itext/itext-dotnet), [PyMuPDF](https://github.com/pymupdf/PyMuPDF) | PDF | **AGPL**, commercial option ([iText](https://github.com/itext/itext-dotnet/blob/HEAD/LICENSE.md), [PyMuPDF](https://github.com/pymupdf/PyMuPDF/blob/HEAD/COPYING)) | Active | **Paid only** | AGPL |

### Two projects to watch

- **GoSurvey.** Its [README](https://github.com/chetjones003/GoSurvey/blob/HEAD/README.md) and [manual](https://gosurveycad.com/docs/) list a survey point database, raw observation reduction, "Face 1/Face 2, least-squares closure, FBK import", TIN surfaces, alignments, sheets, DXF and DWG. An [open issue](https://github.com/chetjones003/GoSurvey/issues/1875) asks for a legal description writer †. It is GPL because it links LibreDWG. Quality was not tested. It is a rival or a partner, not a part for a closed product.
- **MetesParser.** Its rule is "Use deterministic code wherever possible, and AI only where needed" ([README](https://github.com/domfahey/metesParser/blob/HEAD/README.md)). That is close to our core idea. Its changelog says AGPL-3.0-only replaced MIT, that no version was publicly released under MIT, and that commercial licences are available. So a paid licence is a real option for the legal description gap (row 7 below).

### What is missing in open source (we would write it)

"Missing" means not found in this search, under a licence fit for a closed product.

| # | Gap | Size (our judgement) |
|---|---|---|
| 1 | **One survey data model**: raw observation, setup, reduction, adjusted point, record call, found monument, and the source of each. Nothing found does this | Large. This is the product |
| 2 | **Total station reduction**: face means, prism and height offsets, curvature and refraction, grid and ground scale | Medium. Known mathematics |
| 3 | **Small-firm adjustment layer**: traverse rules (compass), mix of total station, level and GNSS vectors, sensible weights, blunder search, ALTA style relative precision, plain report. Engine: DynAdjust or our own on Ceres/Eigen | Medium to large |
| 4 | **Permissive readers for JobXML, RW5, GSI, SDR, FBK** | Medium. JobXML first: schema and stylesheets are public |
| 5 | **LandXML with survey observations and parcels** | Medium |
| 6 | **COGO library**: intersections, curves, spirals, areas, lot division | Medium |
| 7 | **Legal description reading and writing, incl. PLSS descriptions**, under a permissive licence | Large; needs a test set of real deeds |
| 8 | **Boundary reasoning**: weigh record against measured, proportion lost corners. Nothing found | Large. A licensed surveyor must decide |
| 9 | **Plat drawing**: label placement, line and curve tables, legends, state rules, sheet layout. ezdxf and ReportLab only draw what they are told | Large |
| 10 | **Civil 3D objects in DWG** (points, alignments). Open only in GPL LibreDWG; else the paid ODA extension | Avoid: use plain DXF/DWG plus LandXML |
| 11 | **Leica DBX and Trimble T02/T04** | Do not try. Use vendor exports and RINEX |
| 12 | **Field planning** from control, sky view and access. Not searched in depth | Medium |

### Recommended stacks

#### Closed product

| Layer | Choice | Licence |
|---|---|---|
| Coordinates | PROJ, pyproj, US NOAA grids only, GeographicLib | MIT, public domain |
| Geometry | shapely with GEOS as a **separate, replaceable** library | BSD, LGPL |
| Files and storage | GDAL (own controlled build), GeoPackage on the desktop; PostGIS as a separate server if hosted | MIT; GPL at arm's length |
| GNSS | RTKLIB-EX for baselines; user uploads RINEX | BSD |
| Adjustment | DynAdjust for networks; own small engine on Ceres/Eigen for daily jobs. Compare with GNU Gama in our tests only | Apache, BSD, MPL |
| Drawing | ezdxf for DXF, ReportLab for PDF, ACadSharp in a small .NET service for DWG | MIT, BSD |
| Field data | Own JobXML, RW5, GSI readers; Trimble stylesheets with notice | own |
| Point clouds | PDAL, LASzip | BSD, Apache |

Start with DXF plus PDF, and test ACadSharp output in AutoCAD, Civil 3D and Carlson. Buy ODA Sustaining (USD 7,500, then 4,500 per year) only if real files fail.
Keep out of the shipped product: GNU Gama, JAG3D, SALSA, LibreDWG, libdxfrw, CloudCompare, QGIS code, Total Open Station, MetesParser, ODM, PyMuPDF, iText, PDFsharp, anything without a licence.
Clean room: a developer who writes our RW5 or deed parser should not copy from the GPL or AGPL ones. File formats may be studied, code may not be copied `[LEGAL]`.

#### Open product

- **Core under Apache 2.0** with the same stack as for a closed product. Others can build on it, and a paid layer stays possible. We would choose this.
- **Or the whole under GPLv3** (or later). That opens LibreDWG, GNU Gama, JAG3D, SALSA, Total Open Station and QGIS (if v2 "or later" holds). AGPL code such as MetesParser may be combined with GPLv3, and its network duty then follows. A later closed version is then no longer possible with those parts.
- Do **not** choose GPLv2-only: it conflicts with Apache 2.0 (DynAdjust, Ginan, LASzip) and with GPLv3 parts.
- ODA and RealDWG do not fit an open GPL product.
- A mixed form works: Apache core, plus optional GPL helper programs (LibreDWG converter, Gama check) that the user installs separately `[LEGAL]`.

### Points for legal review

1. GEOS (LGPL 2.1): dynamic linking, replacement, and EULA wording on reverse engineering. App stores and sealed devices are harder.
2. How far a GPL program may be driven by our closed service before it counts as one work.
3. EPSG terms: acknowledgement, and no charge ascribed to the dataset.
4. NGS code outside the US: the grant names use, copy and derivative works. It does not name distribution.
5. JobXML schema: may we generate and ship a reader? Trimble stylesheets: notices, file by file.
6. DWG: "DWG" is a trade mark matter, and format compatibility claims need care ‡.
7. VDatum terms; `runpkr00` redistribution.
8. ODA: the loss of distribution rights at termination, and the no-reseller rule.
9. A full licence scan of our real builds of GDAL, PDAL and Ceres. Their optional parts decide the result.
10. Licence of any AI-written code that resembles GPL sources.

## 7. APIs and agents

### What a program or agent can drive today

| Tool | Interface | What it can do | Licence / headless? | Source |
|---|---|---|---|---|
| Civil 3D | .NET, COM, Dynamo | Nearly everything in the drawing | Paid seat; the app must run | ‡ for .NET scope; COM use shown by [this project](https://github.com/antonhofstader/Civil3D-mcp-python-COM) † |
| Civil 3D, Autodesk MCP | Local MCP, preview | Query, edit, check, styles | Windows; Autodesk Assistant only; not headless | [Autodesk](https://help.autodesk.com/view/ADSKMCP/ENU/?guid=ADSKMCP_AutoCADCivil3DMcp_autodesk_autocad_civil_3d_mcp_html) |
| Autodesk Platform Services, Automation API | Cloud | Runs AutoCAD, Revit, Inventor, 3ds Max, Fusion headless | Metered ([Flex tokens or pay as you go](https://aps.autodesk.com/blog/aps-business-model-evolution)). **Civil 3D is not on the engine list**; a [2020 beta](https://aps.autodesk.com/blog/design-automation-civil-3d-public-beta) existed | [Engine list](https://aps.autodesk.com/developer/overview/automation-api) |
| Carlson | LISP file CrdAPI.FAS | Read, add, edit, draw and select points in coordinate files | Inside Carlson/CAD; not headless. Page is the 2022 manual. Nothing found for SurvNET | [Carlson](https://files.carlsonsw.com/mirror/manuals/Carlson_2022/source/Programming_Interfaces/Coordinates/Coordinates.html) |
| Trimble Business Center | Macros (TML, IronPython) | Create, read, update, delete project objects † | Survey Advanced edition or higher; no headless mode found | [TBC help](https://help.fieldsystems.trimble.com/tbc/23627.htm) |
| Trimble Connect | Cloud REST; community MCP servers | Projects, files, permissions | Account; cloud. No official Connect MCP found | [Community server](https://glama.ai/mcp/servers/SimonTrim/trb-mcp-server-api) † |
| MicroStation | Python, official MCP | Query, create and change DGN content | MicroStation 2026.2; live session | [Bentley](https://www.bentley.com/en/infrastructure-ai/mcp-servers/) |
| **STAR*NET** | Command line `/run`, `/AUTOADJUST` | Batch least squares; result code in a .RUN file | **Ultimate licence needed**; silent on Windows | [MicroSurvey](https://helpdesk.microsurvey.com/article/1367-command-line-interface-with-star-net-v9-1) |
| **GNU Gama** | Command line, XML | Least squares of geodetic networks | Free (GPL ‡); headless | [Manual](https://www.gnu.org/software/gama/manual/html_node/Program-gama_002dlocal.html) † (timed out) |
| RTKLIB | `rnx2rtkp` | GNSS post-processing | Free; headless | [Man page](https://manpages.ubuntu.com/manpages/noble/man1/rnx2rtkp.1.html) |
| PDAL | Command line, JSON pipelines, Python | Point cloud filter and convert | Free; headless | [Docs](https://github.com/PDAL/PDAL/blob/87dcc7278c6fc762533eaa4f94e735b14f2ec172/doc/apps/pipeline.rst) † |
| Metashape Pro | Python module, Java | Photogrammetry | Pro licence activated on that machine; headless works | [Agisoft](https://agisoft.freshdesk.com/support/solutions/articles/31000148930-how-to-install-metashape-stand-alone-python-module) |
| PIX4Dengine | Python SDK; separate Cloud API | Photogrammetry on servers | Price by sales only; headless | Pix4D FAQ, link now 404 † |
| ArcGIS Pro | ArcPy, .NET SDK, community MCP | SDK has [traverse, misclose, compass adjustment](https://doc.esri.com/en/arcgis-pro/latest/sdk/api-reference/conceptdocs/docs/ProConcepts-COGO.html) | Esri licence; standalone use of the COGO classes not confirmed | same |
| QGIS | PyQGIS, community MCP | GIS, print layouts | Free; headless possible | [qgis_mcp](https://github.com/jjsantos01/qgis_mcp), 1,195 stars |
| NGS services | Web, JSON | Geoid, NCAT (state plane, datum), control marks, CORS data | Free; key not stated | [NGS](https://geodesy.noaa.gov/web_services/) |
| **OPUS** | Web API, **read only** | Looks up shared solutions. No upload for processing is described | Submission by program: not found | [OPUS API](https://geodesy.noaa.gov/web_services/opus-api.shtml) |

### MCP servers

| Area | Found | Comment |
|---|---|---|
| Civil 3D | 44 GitHub hits. [Jjo37/new-acad](https://github.com/Jjo37/new-acad) (86 stars, 274 tools), [Sacred-G](https://github.com/Sacred-G/Civil3D-mcp) (76, 180 tools), [barbosaihan](https://github.com/barbosaihan/civil3d-mcp) (63) | Sacred-G includes COGO inverse, direction-distance, curve and traverse, survey figures and parcel areas. All need Civil 3D open |
| Civil 3D | [AECO MCPs](https://aecomcps.com/civil3d) (not shown to be the firm AECOM, though one search result said so) | Reads parcels and points; creates points and surfaces |
| AutoCAD | 428 hits. [puran-water](https://github.com/puran-water/autocad-mcp) (789 stars), [U-C4N](https://github.com/U-C4N/Autocad-MCP) (696) | **Both have a headless DXF mode that needs no AutoCAD** |
| QGIS / ArcGIS | 147 / 280 hits, community-built | [Knight60/ArcGIS-Pro-MCP](https://github.com/Knight60/ArcGIS-Pro-MCP), 112 tools |
| GDAL / PROJ | [gdal-mcp](https://github.com/JordanGunn/gdal-mcp) (87 stars) includes PyProj; [gis-mcp](https://github.com/mahdin75/gis-mcp) | Good enough for projections and format work |
| PLSS | [Township America](https://townshipamerica.com/api) API, MCP on a business plan †; [us-places-mcp](https://glama.ai/mcp/servers/ianderso/us-places-mcp) † | Section location, not surveying |
| Parcels | [Regrid](https://regrid.com/mcp) and others (listed by [sparkgeo](https://github.com/sparkgeo/geo-mcp-servers)) | Data, not measurement |
| Survey maths | survey3d, GeoRuler, [Apify Surveying Calculator](https://apify.com/jumblemog/surveying-calculator), [Wever Labs record check](https://glama.ai/mcp/connectors/io.github.CodeWever/wever-labs-products/tools/wever_surveying-traverse-record-check) | See the engine table below |

Direct check of the [official MCP registry](https://registry.modelcontextprotocol.io/) on 2026-12-24 (first 30 results a term): "cogo" and "surveying" gave nothing relevant, and "legal-description" gave none. "civil3d" gave only AECO MCPs. "survey" gave questionnaires and parcel lookups. "trimble" gave none.

### Does anybody offer a survey computation engine without a user interface?

**Yes, but nothing found is complete, proven and supported.**

| Offer | Form | COGO | Adjustment | Legal descriptions | Gap |
|---|---|---|---|---|---|
| survey3d-mcp | MCP server, library (Rust) | Yes | Compass, transit, least squares | No | 2 months old, 0 stars |
| SurveySuite engines | Python libraries, command line | Yes | Least squares | Writes metes and bounds | 3 months old, solo, Emlid focus |
| [cogokit](https://github.com/devinmlowe/cogokit) | Python library, command line | Yes | Compass, least squares | Not seen | 2 stars; no MCP seen; 850+ tests claimed |
| Apify Surveying Calculator | Hosted, MCP through Apify | Yes | Compass, transit. ["Least squares isn't covered."](https://apify.com/jumblemog/surveying-calculator) | No | 2 users in total |
| BoundaryLogic API | Hosted REST | Closure, area | Not described | **Reads**, does not write | Sales-gated; one document per call |
| STAR*NET Ultimate | Windows command line | Some, in its own files ‡ | **Industry-grade least squares** | No | Paid desktop licence |
| GNU Gama | Command line | No | Least squares, free | No | Own XML; no US field formats seen |
| [pyTRS](https://github.com/JamesPImes/pyTRS) | Python library | No | No | Reads PLSS text | Licence is custom; check before use |

No major vendor was found selling such an engine as a library, service or MCP server. No supported product was found that combines COGO, adjustment, and legal description reading and writing behind one API. This is an absence of evidence from public search, not proof.

## 8. Where the gap is

This section is our judgement. It rests on sections 1 to 7.

### The gap in one sentence

Each tool holds its own copy of the job, so the link from the shot in the field to the number on the plat lives in the surveyor's head. A core that keeps that link, and lets a program or an agent ask about it, is what we did not find.

### Ranking

"Suffering" is how much users lose, judged from section 3 and the time study. "Voiced" says whether they complain about it themselves. A high loss that nobody voices is harder to sell.

| Rank | Gap | Suffering | Voiced? | Hard to close | Who is near |
|---|---|---|---|---|---|
| 1 | **Nothing lost from collector to office.** Read JobXML, RW5, GSI, FBK, RINEX and others into one open record. Keep raw readings, edits and the reason for each edit. | High | Yes: 16 statements on formats and lost raw data, 10 of them in neutral threads | Medium. Formats are known; Trimble's schema and stylesheets are public. Leica DBX and Trimble T02 stay closed | TBC reads the most raw formats we found, inside a desktop program |
| 2 | **Check the finished plat** against field data, record and standard: closure from the printed calls, label against line, drawing against legal description, ALTA precision, Table A list, required notes. | High. In the Canadian study, checks take about 12 hours a job beside 23 of drafting | Partly: "The time killers can be reviews and edits" | Low to medium for geometry and rules; medium for reading PDFs | LineWork checks sheets and record; we saw no check against observations. TPC turns CAD lines and labels back into survey data for checking, inside its own program |
| 3 | **An engine without a screen**: COGO, adjustment, datum work and descriptions behind one tested API. | Low for users today. It is the base for all other rows | No | Medium | STAR\*NET Ultimate (command line, $10,725), survey3d (two months old), BoundaryLogic (deeds only) |
| 4 | **Plat drafting to a state's rules**: sheet, labels, tables, notes, certificates, and one source for the plat and the legal description. | High. Drafting is the largest single task | Yes, on labour. State rules: 3 statements, one thread | High. Label placement and 50 sets of rules, plus counties | LineWork ("Soon"), LandSurv.ai (claims), Plat Mapper (right-of-way exhibits), SurveySuite |
| 5 | **Datum and uncertainty carried through**: frame, epoch, geoid, grid/ground factor and covariance on every point, up to the label. | Medium, but one mistake can be very costly | Rarely: 8 statements, 1 neutral | Medium. Cheap if done from the first day, expensive later | Esri Parcel Fabric, for parcel points only |
| 6 | **A record of the boundary decision**: evidence found, what was held, what was rejected and why, for the licensee to sign off. | Medium. It matters in disputes and for the next job | No | Low to build. The habit is hard to change | Nobody found |
| 7 | **Planning the survey**: control choice, layout, sessions, and expected accuracy before going out. | Unknown | No statement found | Medium. Data and mathematics are public | STAR\*NET, JAG3D and MOVE3 test a layout the user supplies |
| 8 | **Linework from uncoded points or scans.** | High in topographic work | Yes: coding pain, wish for reliable extraction | Very high | Mach9 ($49 million raised), AirWorks, Trimble, Topcon |

### What this means for the order of work

1. **First: rows 1, 2 and 3 as one product.** A firm sends its field files and its finished plat, and gets a list of what does not agree, with the source of each number. It needs no change of CAD. It fits what surveyors accept from AI today. It also forces the data layer to be right before anything is drawn.
2. **Build row 5 into the data model from the start.** The new US frames are coming, and old jobs stay in NAD 83. The ALTA limit (2 cm plus 50 ppm at 95%) can only be proved if covariance is kept.
3. **Second: row 4, for one state and one survey type.** Keep the rules as packages. rmDATA in Austria sells one module per type of official plan (EUR 40 a month), which is a working model of this. Mark every label the program is unsure of, and keep all of it editable.
4. **Row 6 comes almost free** with rows 1 and 2, because each check needs a place for the surveyor's answer.
5. **Test row 7 with users before building it.** It is part of the owner's idea, but we found no user asking for it. A cheap trial: take a site outline, find NGS marks and CORS stations, propose a layout, run the pre-analysis and return a schedule.
6. **Stay out of row 8.** Accept its output as input.

### How the licensed surveyor stays in charge

- The program computes and checks. The surveyor decides which corner holds. The ALTA standard itself warns that precision does not make a corner legally right.
- Never force a result. Users praise STAR\*NET because "When it doesn't there is no RUN button to force it to."
- Use fixed, tested code for the geometry, and AI only to read documents and to explain. BoundaryLogic and MetesParser both state this rule.
- Texas allows AI as a tool if the licensee reviews the output, stays responsible and protects client data ([opinion 71](https://www.pels.texas.gov/nm/2024/pao-71-response.pdf)). Other states were not checked here.
- Publish an accuracy test on real records. We found none from anybody, so it would stand out.

### Where the incumbents are strong: do not compete there at first

| Area | Why not |
|---|---|
| Field software and instrument control | Tied to the hardware, sold and repaired by dealers, no open interface. Read its files instead |
| CAD editing | Clients and engineers expect DWG ‡. Write DXF, then DWG, into the CAD the firm has |
| Trust in adjustment | STAR\*NET is well liked. Match its numbers and import its files. Do not claim to be better |
| GNSS baseline processing | OPUS is free and TBC is mature. Use RTKLIB-EX or import vectors |
| Point clouds and photos | Funded firms and large vendors. Import the result |
| Road and site design | Civil 3D and OpenRoads. Not a surveyor's plat problem |
| Deed plotting alone | Cheap and crowded. Include it, but do not build the firm on it |

### Risks

- **LineWork ships drafting first.** It has buyers, record data and the same direction. Raw observations, adjustment and an open API are where we could be ahead.
- **Trimble extends its assistant.** The assistant in Trimble Business Center (beta) can already run some workflows, on top of field data and adjustment it already holds. We saw no sign of US plat drafting.
- **The engine can be copied.** Two very small open source projects built much of one within months. Tested correctness, state rules and links to existing tools are harder to copy.
- **The market may be too small for seat prices.** 1,000 firms with two seats at $2,000 a year is $4 million a year. A price per checked or finished plat may have more room: LineWork charges about $3.60 to $5 a sheet for checks, and one drafting service lists $1,500 to $3,000 for an ALTA drawing.

## Appendix A. All statements by users

Theme codes are explained in section 3.

| # | Quote (verbatim) | Thread | Forum | Year | Tool | Theme(s) | Search |
|---|---|---|---|---|---|---|---|
| C1 | "for Simple stuff stay away from C3D... even for the hard stuff." | [Best software for simple survey work](https://rpls.com/forums/software-cad-mapping/what-is-the-best-software-for-simple-survey-work/) | RPLS.com | 2013 | Civil 3D | OVER | neutral |
| C2 | "Downside is bubkis in the support department." | [Best software for simple survey work](https://rpls.com/forums/software-cad-mapping/what-is-the-best-software-for-simple-survey-work/) | RPLS.com | 2013 | not clear from extract | SUPPORT | neutral |
| C3 | "For CAD standards to work it has to be easier to use them than to not." | [What are your CAD standards](https://rpls.com/forums/software-cad-mapping/what-are-your-cad-standards/) | RPLS.com | 2026 | CAD in general | UX | neutral |
| C4 | "We only have one copy of Starnet and I am the only person capable of using it." | [Potential transition from Civil 3D and Star*Net to Carlson](https://rpls.com/forums/software-cad-mapping/carlson-survey-potential-transition-from-civil3d-and-starnet/) | RPLS.com | 2021 | Star*Net | LSQ, COST, LEARN | neutral |
| C5 | "Point scaling and semi-annotative blocks annoy me in Carlson." | [Potential transition from Civil 3D and Star*Net to Carlson](https://rpls.com/forums/software-cad-mapping/carlson-survey-potential-transition-from-civil3d-and-starnet/) | RPLS.com | 2021 | Carlson | DRAFT, UX | neutral |
| C6 | "He got extremely discouraged trying to learn how to use it." | [Potential transition from Civil 3D and Star*Net to Carlson](https://rpls.com/forums/software-cad-mapping/carlson-survey-potential-transition-from-civil3d-and-starnet/) | RPLS.com | 2021 | Carlson | LEARN | neutral |
| C7 | "I find their SurvNet program rather clunky and not nearly as capable as the user manual says it is." | [Potential transition from Civil 3D and Star*Net to Carlson](https://rpls.com/forums/software-cad-mapping/carlson-survey-potential-transition-from-civil3d-and-starnet/) | RPLS.com | 2021 | Carlson SurvNet | LSQ, UX | neutral |
| C8 | "Civil3D seems too complicated for what I do." | [Potential transition from Civil 3D and Star*Net to Carlson](https://rpls.com/forums/software-cad-mapping/carlson-survey-potential-transition-from-civil3d-and-starnet/) | RPLS.com | 2021 | Civil 3D | OVER, LEARN | neutral |
| C9 | "I've been using Civil 3D for about a year now and it seems to take me longer to produce a drawing from start to finish." | [Honest answer of Civil 3D](https://rpls.com/forums/software-cad-mapping/honest-answer-of-civil-3d/) | RPLS.com | 2011 | Civil 3D | HOURS, DRAFT | neutral |
| C10 | "It crashes, it's slow, and I spend too much time getting a drawing out the door." | [Honest answer of Civil 3D](https://rpls.com/forums/software-cad-mapping/honest-answer-of-civil-3d/) | RPLS.com | 2011 | Civil 3D | BUGS, HOURS | neutral |
| C11 | "Vanilla C3D has no business being used or marketed as survey software." | [Honest answer of Civil 3D](https://rpls.com/forums/software-cad-mapping/honest-answer-of-civil-3d/) | RPLS.com | 2011 | Civil 3D | OVER | neutral |
| C12 | "the software can be rather expensive and unproductive if the work force allocated to the software is transient." | [Honest answer of Civil 3D](https://rpls.com/forums/software-cad-mapping/honest-answer-of-civil-3d/) | RPLS.com | 2011 | Civil 3D | COST, STAFF | neutral |
| C13 | "My ultimate goal is to get back into "field to finish" like I had with my dearly departed Eagle Point." | [Training preference: Civil 3D or TBC](https://rpls.com/forums/software-cad-mapping/training-preference-civil-3d-or-tbc/) | RPLS.com | 2016 | TBC, Civil 3D | F2F | neutral |
| C14 | "Those two, even when combined, are hardly field-to-finish." | [Training preference: Civil 3D or TBC](https://rpls.com/forums/software-cad-mapping/training-preference-civil-3d-or-tbc/) | RPLS.com | 2016 | TBC, Civil 3D | F2F | neutral |
| C15 | "if my project units are set to US Feet then I want EVERYTHING exported and reported in US Feet." | [Training preference: Civil 3D or TBC](https://rpls.com/forums/software-cad-mapping/training-preference-civil-3d-or-tbc/) | RPLS.com | 2016 | TBC | DATUM | neutral |
| C16 | "I spend a lot more time checking, writing numbers down on paper to make sure nothing gets changed." | [Training preference: Civil 3D or TBC](https://rpls.com/forums/software-cad-mapping/training-preference-civil-3d-or-tbc/) | RPLS.com | 2016 | TBC | BUGS | neutral |
| C17 | "I'm looking for something that is a lot cheaper considering i won't be using it all the much or often." | [Newbie looking for software](https://rpls.com/forums/software-cad-mapping/newbie-looking-for-software/) | RPLS.com | 2022 | layout software | COST | neutral |
| C18 | "I have had issues trying to get their required .fbk exports from Trimble Access to work properly on Civil 3D" | [Office software for Trimble & Carlson needs](https://rpls.com/forums/software-cad-mapping/office-software-for-trimble-carlson-needs/) | RPLS.com | 2022 | Trimble Access, Civil 3D | LOCK, F2F | neutral |
| C19 | "I can rotate an object 20 different ways with civil3d but draw from a code in points nope." | [Office software for Trimble & Carlson needs](https://rpls.com/forums/software-cad-mapping/office-software-for-trimble-carlson-needs/) | RPLS.com | 2022 | Civil 3D | F2F | neutral |
| C20 | "the typical "Survey Report" that has way too much info and is difficult to read." | [Office software for Trimble & Carlson needs](https://rpls.com/forums/software-cad-mapping/office-software-for-trimble-carlson-needs/) | RPLS.com | 2022 | Trimble Access | UX | neutral |
| C21 | "the all too common practice of just downloading coordinates straight from the dc into a CAD drawing" | [Data management](https://rpls.com/forums/strictly-surveying/data-management/) | RPLS.com | 2024 | workflow | XFER | neutral |
| C22 | "Unfortunately cad programs don't like alpha numerical point names." | [Data management](https://rpls.com/forums/strictly-surveying/data-management/) | RPLS.com | 2024 | Civil 3D, CAD | LOCK | neutral |
| C23 | "I have been shocked time and time again by office surveyors who had no oversight of the raw" | [Data management](https://rpls.com/forums/strictly-surveying/data-management/) | RPLS.com | 2024 | workflow | XFER | neutral |
| C24 | "Nothing worse than having to worry about what release different clients were on" | [C3D 2024](https://rpls.com/forums/software-cad-mapping/c3d-2024/) | RPLS.com | 2024 | Civil 3D | LOCK | neutral |
| C25 | "Historically the releases on even years are quite "buggy"." | [C3D 2024](https://rpls.com/forums/software-cad-mapping/c3d-2024/) | RPLS.com | 2024 | Civil 3D | BUGS | neutral |
| C26 | "still raking in massive money from subscription requirements" | [C3D 2024](https://rpls.com/forums/software-cad-mapping/c3d-2024/) | RPLS.com | 2024 | Civil 3D | COST | neutral |
| C27 | "there's no learning everything that C3D can do...it's the ultimate onion of all" | [Software beginner](https://rpls.com/forums/software-cad-mapping/software-beginner/) | RPLS.com | 2023 | Civil 3D | LEARN | neutral |
| C28 | "When I asked for support their response wasn't upto the expected level." | [Carlson Survey vs Liscad 2022](https://rpls.com/forums/software-cad-mapping/carlson-survey-vs-liscad-2022/) | RPLS.com | 2023 | Liscad | SUPPORT, F2F | neutral |
| C29 | "My opinion was that it really lacked as a CAD drafting platform." | [Carlson Survey vs Liscad 2022](https://rpls.com/forums/software-cad-mapping/carlson-survey-vs-liscad-2022/) | RPLS.com | 2023 | Liscad | DRAFT | neutral |
| C30 | "My only exposure to ICAD was in it's first offering withe Carlson, and it was terrible." | [Carlson Survey vs Liscad 2022](https://rpls.com/forums/software-cad-mapping/carlson-survey-vs-liscad-2022/) | RPLS.com | 2023 | Carlson on IntelliCAD | BUGS | neutral |
| C31 | "I found it buggy and had problems exporting out my raw files correctly." | [Field software poll](https://rpls.com/forums/software-cad-mapping/field-software-poll/) | RPLS.com | 2017 | Topcon Magnet | BUGS, LOCK | neutral |
| C32 | "I find FG rather slow at times to load and work with jobs once over 500 points." | [Field software poll](https://rpls.com/forums/software-cad-mapping/field-software-poll/) | RPLS.com | 2017 | FieldGenius | BUGS, COST | neutral |
| C33 | "Magnet could use better help documents." | [Field software poll](https://rpls.com/forums/software-cad-mapping/field-software-poll/) | RPLS.com | 2017 | Topcon Magnet | SUPPORT, LEARN | neutral |
| C34 | "I think dealership don't support it very well." | [Field software poll](https://rpls.com/forums/software-cad-mapping/field-software-poll/) | RPLS.com | 2017 | Topcon Magnet | SUPPORT | neutral |
| C35 | "I sure would hate to have to use TBC for network adjustments." | [Your personal choice of instrument, collector, software](https://rpls.com/forums/strictly-surveying/your-personal-choice-of-instrument-data-collector-and-data-collection-survey-software-please/) | RPLS.com | 2018 | TBC | LSQ | neutral |
| C36 | "it's great if you like command line driven software that looks like it was written in 1989." | [Your personal choice of instrument, collector, software](https://rpls.com/forums/strictly-surveying/your-personal-choice-of-instrument-data-collector-and-data-collection-survey-software-please/) | RPLS.com | 2018 | Star*Net | UX | neutral |
| C37 | "I used Civil 3D early on, and found it to be extremely hardware/resource and CAD standard intensive." | [AutoCAD Civil vs Carlson IntelliCAD](https://rpls.com/forums/software-cad-mapping/autocad-civil-vs-carlson-intelicad/) | RPLS.com | 2022 | Civil 3D | OVER, LEARN | neutral |
| C38 | "frankly if the prices were in anywhere in the same ballpark, I'd be back on Civil." | [AutoCAD Civil vs Carlson IntelliCAD](https://rpls.com/forums/software-cad-mapping/autocad-civil-vs-carlson-intelicad/) | RPLS.com | 2022 | Civil 3D vs Carlson | COST | neutral |
| C39 | "while we can somewhat annotate GIS data in AutoCAD Map, it feels "hacky" and unstable for long term data storage." | [Surveying and GIS for the practical surveyor](https://rpls.com/forums/strictly-surveying/surveying-and-gis-for-the-practical-and-efficient-surveyor/) | RPLS.com | 2016 | AutoCAD Map | LOCK | neutral |
| C40 | "I really don't want to pay the monthly fees that seem to be the wave of things." | [Project management software](https://rpls.com/forums/strictly-surveying/project-management-software/) | RPLS.com | 2012 | project tracking tools | COST | neutral |
| C41 | "It is a very powerful program but not easy to learn or use." | [Project management software](https://rpls.com/forums/strictly-surveying/project-management-software/) | RPLS.com | 2012 | project management tool | LEARN | neutral |
| C42 | "my current survey software which whilst very good for cadastral work crashes too often." | [Surveying software used in Europe](https://rpls.com/forums/software-cad-mapping/surveying-software-used-in-europe/) | RPLS.com | 2015 | not named | BUGS | neutral |
| C43 | "I'm also not a fan of the way the Carlson software handles file structure." | [Transitioning from Survey Pro to Carlson](https://rpls.com/forums/software-cad-mapping/transitioning-from-survey-pro-to-carlson/) | RPLS.com | 2016 | Carlson | LOCK, UX | neutral |
| C44 | "there have been what I consider to be some serious bugs with SurvCE" | [Transitioning from Survey Pro to Carlson](https://rpls.com/forums/software-cad-mapping/transitioning-from-survey-pro-to-carlson/) | RPLS.com | 2016 | Carlson SurvCE | BUGS, SUPPORT | neutral |
| C45 | "Does anyone have a solution that's simple and works?" | [Sending field data back to office](https://rpls.com/forums/strictly-surveying/sending-field-data-back-to-office/) | RPLS.com | 2019 | data collector e-mail | XFER | neutral |
| C46 | "ActiveSync and Mobile device center are very unstable and slow." | [Sending field data back to office](https://rpls.com/forums/strictly-surveying/sending-field-data-back-to-office/) | RPLS.com | 2019 | Windows Mobile collectors | XFER, BUGS | neutral |
| C47 | "I have passed this request along to them multiple times, but it is never addressed." | [Star*Net annoying behavior](https://rpls.com/forums/software-cad-mapping/starnet-annoying-behavior-please-help-lobby-them/) | RPLS.com | 2026 | Star*Net | SUPPORT, UX | theme |
| C48 | "After 30+ years of using the program these prompts are merely an annoyance to me." | [Star*Net annoying behavior](https://rpls.com/forums/software-cad-mapping/starnet-annoying-behavior-please-help-lobby-them/) | RPLS.com | 2026 | Star*Net | UX | theme |
| C49 | "I have complained to MicroSurvey but they have never changed this behavior." | [Adjustment software, considering Star*Net](https://rpls.com/forums/software-cad-mapping/adjustment-software-considering-starnet/) | RPLS.com | 2023 | Star*Net | SUPPORT, UX | theme |
| C50 | "Now that BricsCAD is owned by Octave, they seem to be moving closer to the SaaS model (sigh)." | [BricsCAD maintenance renewal](https://rpls.com/forums/software-cad-mapping/bricscad-maintenance-renewal/) | RPLS.com | 2026 | BricsCAD | COST | theme |
| C51 | "when we had more experience than the support person, it was time to rethink and drop support and software upgrades." | [BricsCAD maintenance renewal](https://rpls.com/forums/software-cad-mapping/bricscad-maintenance-renewal/) | RPLS.com | 2026 | CAD in general | SUPPORT, COST | theme |
| C52 | "the Desktop Subscription is significantly more expensive than the traditional perpetual license" | [Autodesk end of perpetual license](https://rpls.com/forums/software-cad-mapping/autodesk-end-of-perpetual-license/) | RPLS.com | 2015 | AutoCAD | COST, LOCK | theme |
| C53 | "after 4 years of rental it will cost $1500 more per year for the rental than the perpetual." | [Autodesk end of perpetual license](https://rpls.com/forums/software-cad-mapping/autodesk-end-of-perpetual-license/) | RPLS.com | 2015 | AutoCAD | COST | theme |
| C54 | "starting with the 2015 release our license expires after three years." | [Autodesk end of perpetual license](https://rpls.com/forums/software-cad-mapping/autodesk-end-of-perpetual-license/) | RPLS.com | 2015 | AutoCAD | COST | theme |
| C55 | "we were told that the cost of maintenance will increase to the point that it no longer makes sense" | [Trimble TBC subscription packages](https://rpls.com/forums/software-cad-mapping/trimble-tbc-subscription-packages-and-what-is-included/) | RPLS.com | 2026 | TBC | COST | theme |
| C56 | "I think I paid $3800 for it 3 years ago so yeah I think I'm already getting priced out of Trimble stuff." | [Trimble TBC subscription packages](https://rpls.com/forums/software-cad-mapping/trimble-tbc-subscription-packages-and-what-is-included/) | RPLS.com | 2026 | TBC | COST | theme |
| C57 | "There are alternatives, and the costs of yellow paint is getting rather expensive." | [Trimble TBC subscription packages](https://rpls.com/forums/software-cad-mapping/trimble-tbc-subscription-packages-and-what-is-included/) | RPLS.com | 2026 | Trimble | COST | theme |
| C58 | "I do have a problem paying a triple the cost penalty (eg $895) when/if you are late." | [FieldGenius/MicroSurvey pricing practices](https://rpls.com/forums/software-cad-mapping/fieldgenius-microsurvey-punative-pricing-practices/) | RPLS.com | 2018 | FieldGenius | COST | theme |
| C59 | "One really should get a maintenance discount IMO if they have more than one MicroSurvey product" | [FieldGenius/MicroSurvey pricing practices](https://rpls.com/forums/software-cad-mapping/fieldgenius-microsurvey-punative-pricing-practices/) | RPLS.com | 2018 | MicroSurvey | COST | theme |
| C60 | "I estimate that for every hour spent in the field, 2.5 hours will be spent in the office" | [How long does it take?](https://rpls.com/forums/software-cad-mapping/how-long-does-it-take/) | RPLS.com | 2023 | whole job | HOURS | theme |
| C61 | "My starting point is an hour of office time for every hour of field." | [How long does it take?](https://rpls.com/forums/software-cad-mapping/how-long-does-it-take/) | RPLS.com | 2023 | whole job | HOURS | theme |
| C62 | "I am basically teaching myself the civil 3d and its not fun at all." | [How long does it take?](https://rpls.com/forums/software-cad-mapping/how-long-does-it-take/) | RPLS.com | 2023 | Civil 3D | LEARN | theme |
| C63 | "The time killers can be reviews and edits, or a client not knowing what they actually want." | [How long does it take?](https://rpls.com/forums/software-cad-mapping/how-long-does-it-take/) | RPLS.com | 2023 | workflow | HOURS | theme |
| C64 | "I remember some frustration with them being linked to the Survey Database and trying to edit them" | [Field to finish](https://rpls.com/forums/software-cad-mapping/field-to-finish-2/) | RPLS.com | 2024 | Civil 3D survey figures | F2F, DRAFT | theme |
| C65 | "I had to carry crib sheets with me because I couldn't remember the numbers." | [Field to finish, Civil 3D](https://rpls.com/forums/software-cad-mapping/field-to-finish-civil-3d/) | RPLS.com | 2014 | numeric field codes | F2F | theme |
| C66 | "make your descriptor codes a little shorter or else you will spend all day" | [Field to finish, Civil 3D](https://rpls.com/forums/software-cad-mapping/field-to-finish-civil-3d/) | RPLS.com | 2014 | field codes | F2F | theme |
| C67 | "it took several months to get all of the field crews on the same page" | [Civil 3D point description coding](https://rpls.com/forums/software-cad-mapping/civil-3d-point-description-coding/) | RPLS.com | 2021 | Civil 3D codes | F2F, STAFF | theme |
| C68 | "For the record, C3d is poor survey software, but fine mapping software." | [Civil 3D point description coding](https://rpls.com/forums/software-cad-mapping/civil-3d-point-description-coding/) | RPLS.com | 2021 | Civil 3D | OVER | theme |
| C69 | "C3D line generation will take more time and provide a generally lower quality than Access or SurvCE." | [Civil 3D point description coding](https://rpls.com/forums/software-cad-mapping/civil-3d-point-description-coding/) | RPLS.com | 2021 | Civil 3D | F2F | theme |
| C70 | "We have never gotten the software to handle Grid to Ground conversions in a reliable manner." | [Magnet Tools (again)](https://rpls.com/forums/software-cad-mapping/magnet-tools-again/) | RPLS.com | 2015 | Topcon Magnet | DATUM, BUGS | theme |
| C71 | "Topcon support is difficult to get to." | [Magnet Tools (again)](https://rpls.com/forums/software-cad-mapping/magnet-tools-again/) | RPLS.com | 2015 | Topcon Magnet | SUPPORT | theme |
| C72 | "It would add some hundredths or even feet to the northing." | [Trimble Survey Controller grid to ground](https://rpls.com/forums/strictly-surveying/trimble-survey-controller-grid-to-ground/) | RPLS.com | 2019 | Trimble Access | DATUM, BUGS | theme |
| C73 | "Problem is they calibrated in a fairly straight line only a few points" | [Has anyone had this problem arise before](https://rpls.com/forums/software-cad-mapping/has-anyone-had-this-problem-arise-before/) | RPLS.com | 2025 | GNSS site calibration | DATUM | theme |
| C74 | "We had a similar nightmare a few years ago...which only further reaffirmed my desire to avoid calibrations at all costs." | [Has anyone had this problem arise before](https://rpls.com/forums/software-cad-mapping/has-anyone-had-this-problem-arise-before/) | RPLS.com | 2025 | GNSS site calibration | DATUM | theme |
| C75 | "A new fancy scanner is much less exciting to me than finally cracking the code to reliable automatic feature extraction." | [Innovation in the industry?](https://rpls.com/forums/strictly-surveying/innovation-in-the-industry/) | RPLS.com | 2024 | scanning | DRAFT, HOURS | theme |
| C76 | "it is a mistake to say or imply that one can use least squares adjustment on non-redundant data." | [Least squares on non-redundant measurements](https://rpls.com/forums/strictly-surveying/using-least-squares-adjustment-on-non-redundant-measurements/) | RPLS.com | 2014 | least squares | LSQ | theme |
| C77 | "If you have to adjust ALL of your field work, then you are doing it wrong." | [Getting started with least squares](https://rpls.com/forums/strictly-surveying/getting-started-with-least-squares/) | RPLS.com | 2015 | least squares | LSQ | theme |
| C78 | "Overweighting some measurements means it partially ignores the information in others." | [Getting started with least squares](https://rpls.com/forums/strictly-surveying/getting-started-with-least-squares/) | RPLS.com | 2015 | least squares | LSQ | theme |
| C79 | "One county I work in frequently has the images poorly scanned / compressed" | [Illegible plat](https://rpls.com/forums/strictly-surveying/illegible-plat/) | RPLS.com | 2017 | county records | REC | theme |
| C80 | "I wish the county had kept the paper originals" | [Illegible plat](https://rpls.com/forums/strictly-surveying/illegible-plat/) | RPLS.com | 2017 | county records | REC | theme |
| C81 | "i'm confused as heck on the mapping standards and size requirements." | [North Carolina questions](https://rpls.com/forums/strictly-surveying/north-carolina-questions/) | RPLS.com | 2022 | NC plat rules | STATE | theme |
| C82 | "NC's admin rules are needlessly confusing in regards to platting." | [North Carolina questions](https://rpls.com/forums/strictly-surveying/north-carolina-questions/) | RPLS.com | 2022 | NC plat rules | STATE | theme |
| C83 | "Some want paper copies & others want mylar." | [North Carolina questions](https://rpls.com/forums/strictly-surveying/north-carolina-questions/) | RPLS.com | 2022 | NC county recording | STATE | theme |
| C84 | "So finding good help will be damned difficult." | [My take on solo surveying](https://rpls.com/forums/strictly-surveying/my-take-on-solo-surveying/) | RPLS.com | 2018 | staff | STAFF | theme |
| C85 | "There is a huge shortage of good help" | [My take on solo surveying](https://rpls.com/forums/strictly-surveying/my-take-on-solo-surveying/) | RPLS.com | 2018 | staff | STAFF | theme |
| C86 | "it always falls to the folks who actually do have that 10+ years' worth of experience to fix those new-hire screwups" | [Survey career progression model](https://rpls.com/forums/business-finance-legal/survey-career-progression-model/) | RPLS.com | 2022 | staff | STAFF | theme |
| C87 | "I wish I could get tbc to plot the same look as our cad because I have so much ability to finish the job right in TBC." | [Trimble community launch / TBC trial](https://rpls.com/forums/trimble/community-launch-invitation-to-a-21-day-free-tbc-trial/) | RPLS.com | 2026 | TBC | DRAFT | theme |
| C88 | "TBC tries to do too much, they should get out of the drafting business IMO." | [Trimble community launch / TBC trial](https://rpls.com/forums/trimble/community-launch-invitation-to-a-21-day-free-tbc-trial/) | RPLS.com | 2026 | TBC | DRAFT, OVER | theme |
| C89 | "substandard linework that generates lots that won't close" | [Engineers preparing subdivision plats](https://rpls.com/forums/strictly-surveying/engineers-preparing-subdivision-plats/) | RPLS.com | 2017 | CAD plats | REC, DRAFT | theme |
| C90 | "I ran back and forth and changed some of those plats a hundred times I bet." | [Engineers preparing subdivision plats](https://rpls.com/forums/strictly-surveying/engineers-preparing-subdivision-plats/) | RPLS.com | 2017 | CAD plats | HOURS, DRAFT | theme |
| C91 | "that still requires me to stop, go back, check its results, and make changes manually." | [Deed Reader Pro](https://rpls.com/forums/deed-reader-pro/deed-reader-pro-plot-deeds-in-seconds/) | RPLS.com | 2023 | Deed Reader Pro | AIDIS, COST | theme |
| C92 | "I'm curious at how it handles faint text, and hard to read text." | [Deed Reader Pro](https://rpls.com/forums/deed-reader-pro/deed-reader-pro-plot-deeds-in-seconds/) | RPLS.com | 2023 | Deed Reader Pro | AIDIS | theme |
| C93 | "Trimble doesn't seem to respect raw data the same way other survey software does." | [Carlson Survey and Trimble Access](https://rpls.com/forums/software-cad-mapping/carlson-survey-and-trimble-access/) | RPLS.com | 2013 | Trimble Access, Carlson | LOCK, XFER | theme |
| C94 | "Beware that Trimble "does not play well with others"." | [Carlson Survey and Trimble Access](https://rpls.com/forums/software-cad-mapping/carlson-survey-and-trimble-access/) | RPLS.com | 2013 | Trimble | LOCK | theme |
| C95 | "we loathe the required Autodesk tax and upgrading our software every 3 years just to satisfy their stockholders." | [Carlson to Civil 3D](https://rpls.com/forums/software-cad-mapping/carlson-to-civil-3d-2/) | RPLS.com | 2020 | Civil 3D | COST | theme |
| C96 | "Be forewarned, there will definitely be a lot of setup time involved, especially with styles." | [Carlson to Civil 3D](https://rpls.com/forums/software-cad-mapping/carlson-to-civil-3d-2/) | RPLS.com | 2020 | Civil 3D | LEARN | theme |
| C97 | "Any chance Trimble could fix this before a decade has passed?" | [Loading graphics for plan view slowdown](https://community.trimble.com/discussion/what-is-this-loading-graphics-for-plan-view-slowdown-anybody-else-411) | Trimble Community | 2024 | TBC | BUGS, SUPPORT | theme |
| C98 | "It's so bad we are thinking about moving away from TBC on several work flows" | [Loading graphics for plan view slowdown](https://community.trimble.com/discussion/what-is-this-loading-graphics-for-plan-view-slowdown-anybody-else-411) | Trimble Community | 2025 | TBC | BUGS | theme |
| C99 | "over time it just seems to be getting clunkier and clunkier, with the cost ever increasing" | [TBC taking forever to open](https://community.trimble.com/discussion/tbc-taking-forever-to-open) | Trimble Community | 2025 | TBC | BUGS, COST | theme |
| C100 | "The all-around slowness of TBC is very frustrating." | [TBC taking forever to open](https://community.trimble.com/discussion/tbc-taking-forever-to-open) | Trimble Community | 2025 | TBC | BUGS | theme |
| C101 | "The issue is when I go to export this to a dwg. or dxf. the lines and points are not coming across." | [Export issue](https://community.trimble.com/discussion/export-issue) | Trimble Community | 2019 | TBC | LOCK, BUGS | theme |
| C102 | "Linework, points and other data simply disappear" | [Export issue](https://community.trimble.com/discussion/export-issue) | Trimble Community | 2024 | TBC | LOCK, BUGS | theme |
| C103 | "I propose that there is a third option that includes linework functions for a single payment." | [Meet the Emlid Flow app](https://community.emlid.com/t/meet-the-emlid-flow-app-with-the-linework-coding-and-more/32862) | Emlid Community | 2022 | Emlid Flow | COST | theme |
| C104 | "the CSV export option no longer includes the height datum in the 'CS Name' column." | [Meet the Emlid Flow app](https://community.emlid.com/t/meet-the-emlid-flow-app-with-the-linework-coding-and-more/32862) | Emlid Community | 2022 | Emlid Flow | DATUM, LOCK | theme |
| C105 | "It seems to me like that should be a standard feature and nor require a manual workaround." | [Texas State Plane systems in Flow 360](https://community.emlid.com/t/texas-stateplane-coordinate-reference-systems-in-flow360/43986) | Emlid Community | 2026 | Emlid Flow 360 | DATUM | theme |
| C106 | "I am putting all my trust in one point that may or may not have been cross-checked or level-looped." | [Ground datum use](https://community.emlid.com/t/ground-datum-use/12666) | Emlid Community | 2019 | Emlid ReachView | DATUM | theme |
| C107 | "I am only using 30% of its features and so is working out to be very expensive." | [Software for UK surveyor, Civil 3D is overkill](https://landsurveyorsunited.com/forum/topics/what-software-for-uk-surveyor-as-civil-3d-is-overkill-for-my-need) | Land Surveyors United | 2019 | Civil 3D (UK user) | OVER, COST | theme |
| C108 | "using AI probably would not allow me to examine the very minute subtlies that sometimes lead to further investigation." | [Using AI in your survey workflow](https://rpls.com/forums/strictly-surveying/using-ai-in-your-survey-workflow/) | RPLS.com | 2026 | AI | AIDIS | theme |
| C109 | "Also bear in mind that AI has been known to dream up data which it thinks is missing." | [Using AI in your survey workflow](https://rpls.com/forums/strictly-surveying/using-ai-in-your-survey-workflow/) | RPLS.com | 2026 | AI | AIDIS | theme |
| C110 | "I would not recommend for anything requiring an educated/experienced determination." | [Using AI in your survey workflow](https://rpls.com/forums/strictly-surveying/using-ai-in-your-survey-workflow/) | RPLS.com | 2026 | AI | AIDIS | theme |

## Appendix B. What we could not confirm

**Prices**
- Current US prices for Leica Infinity bundles, LISCAD, Neo, 12d Model, GEOgraf, SCC, TPC perpetual and Carlson SurvCE.
- Current Trimble list prices. The best list is from 2023-24.
- Civil 3D and BricsCAD Pro on the makers' own pages. The Autodesk pages refused reading; the BricsCAD prices did not load.
- FieldGenius (search results only), DJI Terra Standard and Flagship (a blog), Cyclone on Leica's shop (refused), PIX4Dengine, Mach9, LandSurv.ai, Survey XYZ and SurveyOps.
- A GSA price for Leica Infinity: the price list exists, but its names and prices do not line up, so none is given.
- The ODA Civil extension: $10,000 on the web page, $20,000 in the 2026 PDF.

**Products**
- LandSurv.ai: plats from field data, founder, users, API detail.
- LineWork: funding amount, plans for an API, date for drafting, accuracy.
- Whether the Trimble Business Center assistant can draft, or can be called from outside.
- Any interface of Carlson beyond the coordinate file functions; any API for Infinity, MAGNET Office, TPC, LISCAD or OpenRoads survey.
- Whether pre-analysis exists in Trimble Business Center, Infinity and SurvNET.
- Whether any tool carries uncertainty into plat labels. None said so on the pages read.
- Whether STAR\*NET command line use still needs Ultimate in version 15. The help article is about versions 9.1 to 14.
- A permitted way to send OPUS jobs by program. Ask NGS.
- Whether Hexagon and Esri offer further official agent servers.

**Users and workflow**
- What Reddit users, large firms and Leica, Esri or Bentley users say.
- Whether old complaints still hold. About half are from before 2022.
- Any US time study or state society survey of hours; hours for topographic surveys; national ALTA price or turnaround.
- How often plats are rejected by a recorder, and why.
- The cost of lost metadata. Our list of losses is mostly reasoned, not measured.

**Market**
- Census tables at the source. Firm counts come from secondary copies. Two receipts figures ($8.9 and $11.0 billion) disagree without explanation.
- The average age of licensees nationwide. The only firm figure is Texas in 2018.
- Software share among survey firms; survey-only revenue at Trimble; totals for the UK, Canada and Europe.

**Datums and standards**
- A firm adoption date for the new US datums from NGS itself (September 2027 is a projection reported by others), and release dates of OPUS 6.0 and 6.1.
- The 2021 ALTA/NSPS text. Changes are taken from one trade article.

**Open source**
- Contributor counts marked "n/r" (request limit reached). The current licence file of GNU Gama. The CERN LGC licence. The full VDatum terms.
- The quality of ACadSharp, LibreDWG, DynAdjust, GoSurvey and the very young projects. Nothing was run.
