# California: rules, public control, and the terms of both

State of 2026-12-24. Research draft, not legal advice: a surveyor licensed in California and counsel review it before a product relies on it. The rules one by one, with a source each, are in [california.rules.json](california.rules.json) (128 rules); the fields are explained in [README.md](README.md). What [01, section 7](../01-land-surveying.md) already says on California is not repeated here.

**How to read it.** "Text" is the law's own wording. "Our reading" is ours. Sources:

- **Act**: Professional Land Surveyors' Act, Business and Professions Code (B&P), [the Board's PDF](https://www.bpelsg.ca.gov/laws/pls_act.pdf), effective 2026-01-01.
- **Board Rules**: 16 CCR 400 to 476, [the Board's PDF](https://www.bpelsg.ca.gov/laws/boardrules.pdf), 2026.
- **PRC, Gov. Code, CCP**: read in a **private copy**, california.public.law, checked by its publisher on 2026-12-14 or 2026-12-21. The official site bars all programs in its robots.txt, so somebody must compare these sections with it by hand.

## The points that matter most for the program

1. **The corner record is a fixed form.** The Board says: ["You cannot develop your own version of the form and it cannot contain any additional information"](https://www.bpelsg.ca.gov/pubs/forms/corner_record_instructions.pdf). The program fills in the Board's PDF and draws only into its sketch area.
2. **The foot follows the system.** US survey foot for CCS27 and CCS83, international foot for CCS2022 ([PRC 8810](https://california.public.law/codes/public_resources_code_section_8810)). The [form](https://www.bpelsg.ca.gov/pubs/forms/corner_record.pdf) offers only "Metric" and "U.S. Survey Foot", so CCS2022 values in feet have no box on it.
3. **A coordinate on a map brings duties with it**: control scheme, tag and epoch, two reference stations since 2023, their values and accuracies, and mapping angle, combined factor and elevation at one point (section 1.4).
4. **The current public epoch is 2025.00, not 2010.00.** NGS and CSRC values for one station differ. The program never mixes epochs without a transformation ([PRC 8815.3](https://california.public.law/codes/public_resources_code_section_8815.3)).
5. **The order of deed calls is a fallback**, for doubtful descriptions only (section 3). The program shows it and does not decide.
6. **Of the 128 rules a program can decide 76**, prepare 29, and must leave 23 to a person. That split is our judgement.

## 1. Coordinate systems

### 1.1 CCS83

Six zones, Lambert conformal conic on GRS 1980, each with northing 500,000 m and easting 2,000,000 m at its point of control ([PRC 8802](https://california.public.law/codes/public_resources_code_section_8802)). The values per zone are in PRC 8803 to 8808. They agree with [NOAA SP 13, appendix A](https://geodesy.noaa.gov/library/pdfs/NOAA_SP_NOS_NGS_0013_v01_2018-03-06.pdf) in all six zones.

| Zone | NGS code | Standard parallels N | Origin N | Central meridian W | Counties |
|---|---|---|---|---|---|
| 1 | 0401 | 40°00', 41°40' | 39°20' | 122°00' | Del Norte, Humboldt, Lassen, Modoc, Plumas, Shasta, Siskiyou, Tehama, Trinity |
| 2 | 0402 | 38°20', 39°50' | 37°40' | 122°00' | Alpine, Amador, Butte, Colusa, El Dorado, Glenn, Lake, Mendocino, Napa, Nevada, Placer, Sacramento, Sierra, Solano, Sonoma, Sutter, Yolo, Yuba |
| 3 | 0403 | 37°04', 38°26' | 36°30' | 120°30' | Alameda, Calaveras, Contra Costa, Madera, Marin, Mariposa, Merced, Mono, San Francisco, San Joaquin, San Mateo, Santa Clara, Santa Cruz, Stanislaus, Tuolumne |
| 4 | 0404 | 36°00', 37°15' | 35°20' | 119°00' | Fresno, Inyo, Kings, Monterey, San Benito, Tulare |
| 5 | 0405 | 34°02', 35°28' | 33°30' | 118°00' | Kern, Los Angeles, San Bernardino, San Luis Obispo, Santa Barbara, Ventura |
| 6 | 0406 | 32°47', 33°53' | 32°10' | 116°15' | Imperial, Orange, Riverside, San Diego |

**Islands break the county rule.** San Clemente and Santa Catalina (Los Angeles County), Santa Barbara Island and San Nicholas (the statute's spelling) are in zone 6, although their counties are in zone 5 (PRC 8802). A county name alone is not enough there. CCS27 had a zone 7 for Los Angeles County; it went into zone 5 (PRC 8802, [8809](https://california.public.law/codes/public_resources_code_section_8809)).

A survey across a zone line may use either zone, and the title names it ([PRC 8811](https://california.public.law/codes/public_resources_code_section_8811)).

### 1.2 CCS2022

The law takes the zones "as established by NGS" ([PRC 8801(d)](https://california.public.law/codes/public_resources_code_section_8801)). NGS lists nine for California on its [beta page](https://beta.ngs.noaa.gov/SPCS/zone-definitions.shtml): one statewide (CA), six that cover the state (CA_1 to CA_6), and two partial ones designed by the state (CA_LA, CA_SF). Lane B4 read that page; the constants are in its file `crates/geodesy/data/spcs2022.tsv`. They are beta values.

New projects **may** use CCS2022 "After January 1 2025" ([PRC 8817](https://california.public.law/codes/public_resources_code_section_8817)). Our reading: allowed by state law, but not sensible before NGS releases the system.

The statutes name the frames unevenly. PRC 8815 and 8852 accept NATRF2022 and PATRF2022; the station requirements in [8856](https://california.public.law/codes/public_resources_code_section_8856) and [8857](https://california.public.law/codes/public_resources_code_section_8857) name only NAD83 or NATRF2022.

### 1.3 Tags and epochs

| Name | Published by | Standing |
|---|---|---|
| NAD83 (1992) epoch 1991.35 | NGS or CSRC | oldest allowed for surveys after 1999 ([PRC 8815.2](https://california.public.law/codes/public_resources_code_section_8815.2)) |
| CCS83 (NSRS) epoch 2007.00, CCS83 (2011) epoch 2010.00 | the section does not say | examples in [PRC 8815.1](https://california.public.law/codes/public_resources_code_section_8815.1) |
| CSRS Epoch 2017.50 (NAD83) | CSRC | [published 2018](https://sopac-csrc.ucsd.edu/index.php/epoch2017/), now replaced |
| CSRN Epoch 2025.00 NAD83(2011) | CSRC | [published 2025-07-31](https://sopac-csrc.ucsd.edu/index.php/csrn-epoch-2025-00/), 1068 stations, heights with GEOID18 |

The epoch of a survey is the published one of a controlling station, by NGS **or** CSRC (PRC 8815.2). So both 2010.00 and 2025.00 can be right, and the note on the map decides. The CSRC table changes several times a year (V12 on 2026-12-01; the news of 2026-06-02 corrected a height bias of 0.065 m in Caltrans stations, [CRTN page](https://sopac-csrc.ucsd.edu/index.php/crtn/)). The program stores the version of the table with every value.

### 1.4 What a map with coordinates must show

Rules `ca.coord.*`. In short: the control scheme (B&P 8771.5; without it the map "may not be recorded"); tag and epoch with two decimals (8815.1); [two or more stations](https://california.public.law/codes/public_resources_code_section_8813.1) when values are established since 2023-01-01; [the stations with values and accuracies](https://california.public.law/codes/public_resources_code_section_8813.3); [mapping angle, combined grid factor and its elevation](https://california.public.law/codes/public_resources_code_section_8815.5) for one point; and, if an accuracy is claimed, [the written proof](https://california.public.law/codes/public_resources_code_section_8813.2). Using state plane coordinates is itself [optional](https://california.public.law/codes/public_resources_code_section_8816).

Heights on NAVD 88 under the state's chapter are "COH88". In feet they are in [US survey feet](https://california.public.law/codes/public_resources_code_section_8893).

## 2. Record of Survey, Corner Record, subdivision maps

The lists are in the rule file: record of survey 54 rules (8 of them guideline), corner record 30, final map 12, parcel map 14. Points that a list does not show:

- **What to show is limited by purpose.** B&P 8764(a) asks for "the applicable provisions of the following consistent with the purpose of the survey". A missing item is therefore a question to the surveyor, not always a fault.
- **The filing reason is on the map** (8764(b)). The program can keep the answers to the five questions of 8762(b) and print the note.
- **The statements are fixed text**, and other statements are not allowed on the face of the map (8764.5, "Amended by Ch.592, Stats. 2025"). Old templates may be out of date.
- **An unsigned draft is marked** "preliminary" or "for examination only" (8761(c)). This fits everything the program prints before a surveyor signs.
- **8771.6** (repair of weak monuments used as control) ends on 2029-01-01.
- **Two texts differ on corner records.** Board Rule 464(c) says "found, reset, or used as control"; B&P 8773(a) and Rule 464(d) also say "set". Our reading: the Act counts.
- **Subdivision maps are an outlook.** Local ordinances and the tentative map conditions add to the list, and they are not in the file.

## 3. Order of conflicting deed calls

**First the condition.** [CCP 2077](https://california.public.law/codes/code_of_civil_procedure_section_2077) applies "when the construction is doubtful and there are no other sufficient circumstances to determine it".

| Rank | Element | Text | Cases |
|---|---|---|---|
| 1 | Permanent and visible or ascertained boundaries or monuments | "the boundaries or monuments are paramount" (Two) | [*Howard v. Cunningham*, 171 P. 976 (Cal. Ct. App. 1918)](https://hallapproved.com/ca/cases/appeals/1918/3288189/): "This is the unquestioned rule of construction of deeds". [*Kaiser v. Dalto*, 73 P. 828 (Cal. 1903)](https://hallapproved.com/ca/cases/supreme/1903/3302502/): "the lines as actually run on the surface of the earth ... must control" |
| 2 | Lines (our reading: distances) | "that of lines paramount to both" (Three) | none read |
| 3 | Angles (our reading: bearings) | "that of angles is paramount to that of surfaces" (Three) | none read |
| 4 | Surfaces (our reading: area) | as rank 3 | none read |

**Distance ranks above bearing here**, the reverse of Texas (01, section 5.2).

Rules beside the ranks:

- **Certain before uncertain:** definite particulars are not defeated by indefinite, unknown or false ones (One).
- **Roads and streams:** to the middle or thread, unless held under another title (Four). **Tide water:** ordinary high-water mark; **navigable lake without tide:** low-water mark (Five).
- **Maps:** the map controls if the parties acted with reference to it; otherwise it is subordinate to other definite particulars (Six).
- **Lost evidence:** a destroyed monument may be proved by parol evidence (*Howard*). Witness objects nearest the corner are "stronger evidence than objects more remote" ([*Reynier v. Elton*, 65 P. 743 (Cal. 1901)](https://hallapproved.com/ca/cases/supreme/1901/3308620/)).
- **Field notes and plat:** "the plat must give way to the field-notes" ([*Harrington v. Boehmer*, 66 P. 214 (Cal. 1901)](https://hallapproved.com/ca/cases/supreme/1901/3308496/)).
- **Meander lines:** the actual low water line controls, "not the calls" ([*Marks v. Whitney*, 6 Cal.3d 251 (1971)](https://scocal.stanford.edu/opinion/marks-v-whitney-30094/)).
- **Monuments the seller set on the ground** may prevail over a differing description: the doctrine of "practical location", described in [*French v. Brinkman*, 60 Cal.2d 547 (1963)](https://scocal.stanford.edu/opinion/french-v-brinkman-27199/).
- **Agreed boundary:** not where legal records give a reasonable basis for the line and no agreement out of uncertainty is shown ([*Bryant v. Blevins*, 9 Cal.4th 47 (1994)](https://scocal.stanford.edu/opinion/bryant-v-blevins-31622/)).

For senior rights and shortages among lots see 01, section 5.2 (*Bloxham*, *Brumley*). Those two were read there on a server that bars programs; no open copy was found, so they are not in the rule file.

These opinions were searched for the passage cited, not read in full. No citator was used.

## 4. What a county surveyor checks

**The legal limit.** Within 20 working days: mathematical accuracy and substantial compliance with 8764; compliance with 8762.5, 8763, 8764.5, 8771.5 and 8772 (B&P 8766(a)). The examination may not require a change of methods, nor a field survey (8766(b)). The county may add notes with its opinion (8766(c)). For corner records: 8765(d), 8773, 8773.1 and 8773.4 (8773.2(a)). The [guide of the county engineers](https://www.ceaccounties.org/wp-content/uploads/2026/02/RSCR_Guide-as-of-12-5-2025-Final.pdf) says the county has no authority to examine for 8771.6.

**One check sheet for the state.** That guide (7th edition, 2025-12-05) has the common record of survey check sheet, "NOT to be construed as representing one method". Its numbers: loop closures under 0.02 ft or 1/10,000 or the local requirement; curve data at least delta, radius and arc length.

**Five counties.** We took the five largest by population on 2026-01-01 ([Department of Finance, E-1](https://dof.ca.gov/media/docs/forecasting/Demographics/estimates/E-1_2026_Press_Release.pdf)); no count of filed maps by county was found.

| County | Population | What it publishes | Own points |
|---|---|---|---|
| Los Angeles | 9,837,286 | [Templates and guides](https://dpw.lacounty.gov/smpm/landrecords/Templatesguides.aspx): [record of survey](https://dpw.lacounty.gov/smpm/landrecords/docs/RS_checklist.pdf) and [corner record](https://dpw.lacounty.gov/smpm/landrecords/docs/CR_checklist.pdf) check lists, templates, abbreviations | Uses the engineers' sheet, with loop closure "less than 0.02 ft" and no ratio |
| San Diego | 3,344,322 | [Manual for records of survey and corner records](https://www.sandiegocounty.gov/content/dam/sdc/dpw/COUNTY_SURVEYOR/ROS%20AND%20CR%20GUIDELINES%20WITH%20APPENDIX.pdf), February 2025, with its own check sheet | Closure under 0.02 ft or 1:10,000, whichever is greater; landscape sheet, title upper right; film at least 3 mil; parcel numbers and coordinate index lower right; wording for the basis of bearings; recommended monument sizes |
| Orange | 3,163,696 | [Downloads](https://pwds.oc.gov/service-areas/oc-development-services/oc-survey-map-checks-right-way/downloadable-documents): [corner record check list](https://pwds.oc.gov/service-areas/oc-development-services/oc-survey-map-checks-right-way/downloadable-documents/corner), guideline (the engineers' guide, older edition), OC Survey Standards Manual (31 MB, **not read**) | [Ordinance 3809](https://pwds.oc.gov/service-areas/oc-development-services/oc-survey-map-checks-right-way/geodetic-control-ocrtn) has a basis of bearings requirement met by county control points |
| Riverside | 2,506,824 | [Map Preparation Manual](https://trans.rctlma.org/sites/g/files/aldnop401/files/migrated/Portals-7-documents-Map-Prep-Manual-Map-Preparation-Manual-Nov-2018.pdf), November 2018, with check lists (6.7, 9.3) | "All closures for the map, for both boundary and interior, shall be 0.01' or less"; letters at least 0.08 inch; 1:10,000 or better expected in the field |
| San Bernardino | 2,216,685 | [Parcel and tract map standards](https://dpw.sbcounty.gov/wp-content/uploads/sites/87/Surveyor/Map-Standards_Aug-17-2026-1.pdf), August 2026; [record of survey statements](https://dpw.sbcounty.gov/wp-content/uploads/sites/87/2025/01/RS-Statements.pdf); [submittal list](https://dpw.sbcounty.gov/surveyor/review-submittal-portal/) | Smallest letters 8 pt; vesting deed, chain of title and all references as PDF with a submittal |

For the design: the closure limit already differs among Los Angeles, San Diego and Riverside, the three where we read a number. County values need a layer of their own above the state file. The manuals were searched for these points, not read in full.

## 5. Public control and its terms

"No bar" means that no rule for all programs and none for AI agents by name covers what was read. The terms are for counsel to settle; we give the words.

| Source | Gives | Format | Terms, word for word | May a sold product fetch or ship it? | robots.txt |
|---|---|---|---|---|---|
| NGS data sheets, California file | passive marks: positions, heights, accuracies | text in ZIP (`CA.ZIP`, 45 MB), shapefile, JSON | none found | see [data 01](../data/01-public-data.md), "NGS datasheets and mark services": yes by inference | geodesy.noaa.gov: no bar on the archive; `/cgi-bin/` is barred |
| [CSRC, Epoch 2025.00](https://sopac-csrc.ucsd.edu/index.php/csrn-epoch-2025-00/) | 1068 stations: ITRF2020 and NAD83 positions, velocities, uncertainties, heights | XLSX, PDF report | none found on the page or in the report by a search for copyright, licence and warranty | **Unclear.** Ask CSRC before shipping. A single file on the user's request is the careful way | none exists (404) |
| [CRTN](https://sopac-csrc.ucsd.edu/index.php/crtn/) | real-time corrections, over 750 stations (its own count of August 2023) | RTCM 3 over NTRIP, account needed | ["Continuous (24/7) data retrieval from the network or a subset of the network is not acceptable."](https://sopac-csrc.ucsd.edu/index.php/crtn-disclaimer/) "UCSD accepts no liability or responsibility for the use of data and data products for any purpose." Publications "must make a credit reference" | Nothing to ship. The user's own account; one connection at a time; the program disconnects cleanly | as above; the stream has none |
| Caltrans districts | [survey project information "including survey control"](https://dot.ca.gov/programs/right-of-way/rw-maps-surveys-records) | on request at the district | none found | on request, by a person | none exists (404) |
| Los Angeles County | [bench marks, more than 9,000, in 33 areas](https://pw.lacounty.gov/sur/BenchMark/) | PDF per area | "provided at \"no cost\" as resources permit. We reserve the right to rescind this policy at anytime." [Site terms](https://dpw.lacounty.gov/explore-public-works/privacy-and-terms-of-use/): "expressly reserve all rights" | **Do not ship** without permission; the user downloads | no bar on this path |
| San Diego County | bench marks in the [Survey Records System](https://srs.sandiegocounty.gov/) ([notice](https://www.sandiegocounty.gov/content/dam/sdc/dpw/COUNTY_SURVEYOR/Benchmark%20Listing.pdf)) | not opened | none found on the county's policy page | unclear | www.sandiegocounty.gov: no bar; srs: not asked |
| Orange County | [about 2,700 horizontal stations and 1,700 bench marks](https://pwds.oc.gov/service-areas/oc-development-services/oc-survey-map-checks-right-way/geodetic-control-ocrtn); epochs 1991.35, 2007.00, 2017.5 | KMZ with data sheets; the file is on ocgis.com | none found | unclear | pwds.oc.gov: no bar; ocgis.com: not asked |
| Riverside County | [map viewer "Geodetic Control"](https://trans.rctlma.org/land-records) | ArcGIS web map, not opened | not read | unclear | trans.rctlma.org: no bar, but its page `/geodetic` refused us (403) |
| San Bernardino County | no published control found on the surveyor's pages | | | | dpw.sbcounty.gov: no bar |
| Cities | not searched, except that the city of Riverside has a bench mark PDF (seen in a search, not opened) | | | | |

**CRTN contradicts itself on cost.** The [usage page](https://sopac-csrc.ucsd.edu/index.php/crtn-disclaimer/) says "openly available and free of charge"; the [main page](https://sopac-csrc.ucsd.edu/index.php/crtn/) says "$100 processing fee; universities and schools are exempt". Orange County stopped its own stream in 2019 and points to CRTN.

Station values are not all alike: CRTN sends Epoch 2025.00, NGS sheets carry 2010.00, Orange County prints older epochs. Every import asks for tag and epoch and refuses to guess.

## 6. Where a licensed surveyor is needed

The base is [B&P 8725 and 8726](https://www.bpelsg.ca.gov/laws/pls_act.pdf). Practising includes determining a property line (8726(a)(3)), deciding what is shown on a map (a)(7), writing the description in a deed (a)(12), **creating or modifying electronic data in doing so** (a)(13), and stating the accuracy of survey data (a)(14). The licensee is in "responsible charge", with "independent control and direction" (8703). The steps below are our reading.

| Step | Without a licensee | Licensee needed for |
|---|---|---|
| Plan | software, tests with invented data, collecting public records | choosing the control and the method of a real boundary survey |
| Measure | nothing on a real boundary for others | direction of the field work; setting, resetting or removing a monument on land of others (8725); oaths (8760) |
| Process | computing, checking, reporting residuals | accepting the adjustment; any statement of accuracy (8726(a)(14)) |
| Boundary | showing evidence, conflicts and the default order of calls | **the decision where the line is** (8726(a)(3), (5)) |
| Draft | layout and automatic checks, marked "preliminary" (8761(c)) | what the map or description says (8726(a)(7), (12)) |
| File | preparing the package | signature, seal and date (8761(d)); the filing duty and its 90 days are personal (8762) |

**The first time:** before the first real field survey for somebody else, to take responsible charge. For the product itself, earlier: a surveyor should review the rule file and the templates before they are shown to a customer. Whether selling the program needs a licence was not found; 8726(a)(9), (10) and (13) are the lines counsel should read. A civil engineer counts as well if "authorized to practice land surveying"; the [guide](https://www.ceaccounties.org/wp-content/uploads/2026/02/RSCR_Guide-as-of-12-5-2025-Final.pdf) says that means licensed before 1982 (number 33965 and below).

## Not found, not read, not sure

**Not found**
- Which counties belong to which CCS2022 zone. Looked in PRC 8801 to 8819.
- A foot named for heights in NAPGD2022. Looked in the sections read of PRC 8850 to 8899.
- A California case read by us that ranks natural above artificial monuments, or distance above bearing. Searched hallapproved.com, scocal.stanford.edu and one general search.
- An open copy of *Bloxham v. Saldinger* and *Brumley v. Hall*. Searched hallapproved.com.
- Terms of use for the CSRC tables and for the control of San Diego and Orange counties.
- The number of maps filed per county.

**Not read**
- PRC 8873 to 8878, 8880, 8894 to 8898, 8900 to 8902 (coordinates and heights); Gov. Code 66426, 66439, 66440, 66442.5, 66443, 66444, 66447, 66468.1, 66469, 66499.35; B&P 6731; Civil Code 1070 and 1112. The copy answered "too many requests" (429) and was not asked again. The parcel and final map lists are therefore not complete.
- The OC Survey Standards Manual: 31 MB, over the limit of 25 MB without a yes.
- The SPCS2022 page of NGS: taken from lane B4.
- Local ordinances, the Coastal Act, tribal and federal land.

**Not sure**
- PRC, Gov. Code and CCP come from a private copy. Compare by hand.
- PRC 8803 to 8808 give the parallels for both CCS27 and CCS83; the check against NGS was made for CCS83 only.
- "Lines", "angles" and "surfaces" as distance, bearing and area is our reading.
- The split into `program`, `assist` and `person` is ours. A surveyor should confirm it.
- Whether a county accepts an electronic record of survey. B&P 8763 speaks of film.

## Servers and their robots.txt, read 2026-12-24

| Server | Result |
|---|---|
| www.bpelsg.ca.gov, california.public.law, sopac-csrc.ucsd.edu (none, 404), geodesy.noaa.gov, dot.ca.gov (none, 404), www.ceaccounties.org, dof.ca.gov | no bar on what was read |
| dpw.lacounty.gov, pw.lacounty.gov, www.sandiegocounty.gov, pwadmin.oc.gov, pwds.oc.gov, trans.rctlma.org, dpw.sbcounty.gov, main.sbcounty.gov, www.ocgov.com | no bar on what was read |
| hallapproved.com | AI agents allowed by name |
| scocal.stanford.edu | no bar, ten seconds between requests |
| leginfo.legislature.ca.gov, static.case.law | bar all programs: not read |
| www.courtlistener.com, govt.westlaw.com, www.casemine.com | refused robots.txt (403): not read |
| law.justia.com | robots.txt allows, but the first page refused us (403): not read |
| law.resource.org, www.gpsworld.com | name AI agents of Anthropic: not read |
| www.sandiego.gov | no bar by name in force; not needed, not read |
| ocds.ocpublicworks.com, www.ocpublicworks.com | certificate revoked: not read |

One page each of www.ocgov.com (disclaimer) and main.sbcounty.gov (policy) was read before their robots.txt. They were read afterwards, and neither bars the page. Nothing from the two pages is used above.
