# A field data collector that guides, drives the instrument and finds blunders (unit R7)

State of 2026-12-25. For the owner's decision and for the design unit that follows. All web pages were read on this date unless a line says otherwise. Not legal advice; a licensed surveyor reviews part 4 before a product relies on it.

**How to read it**
- **[read]**: the page or document was opened. **[extract]**: seen only in the extract of a search engine; the page itself was not opened. **[ours]**: from a document of this project. **[derived]**: worked out here. **[practice]**: a custom, no source read. **[memory]**: common knowledge of programmers, not confirmed by a source here.
- "Not found" means that we looked and found nothing, not that it does not exist.
- Sources stand at the statement; the list of closed or unread ones is in part 7.

## The short version

1. **Three open streams carry GNSS** without asking anybody: NMEA out, RTCM and NTRIP corrections in. They bring position, sigma and fix state. They do not set up a receiver.
2. **No maker of robotic total stations that we checked lets a product turn its robots without its yes.** Leica needs a licence on the instrument or in the program. Trimble needs a signed contract. For Topcon and Sokkia we found no public command set for motors.
3. **Start with Leica total stations over GeoCOM, first with the basic commands only** (angles, distance, tilt, prism), then the motors once Leica has agreed. It is the only full command set for a robot that we could read. If Leica says no, start with Emlid receivers over NMEA (part 6).
4. **The blunder checks are the product, not the remote control.** Most mistakes of a set-up can be found before the first new point is shot, if the program insists on a distance to the backsight and a third known point.
5. **An adjustment after every shot is feasible with the core as it is**: adjust the whole job again. What is missing is around it: readers, the job record, one call that adds a shot and answers with what changed.
6. Some mistakes cannot be found on the spot at all: a wrong height on a point measured once, a deed read wrongly, a mark that is not the mark.

---

# 1. Driving the instrument

## 1.1 Three different questions

"Published" is not "allowed". For each family there are three questions: can the commands be read; may a sold program use them; does the instrument obey without a key. The table answers them apart.

| Family | Commands readable? | Under which terms? | May a sold program use them? | Key, contract, fee |
|---|---|---|---|---|
| **Leica total stations** (GeoCOM) | **Yes**, a full reference manual, in copies held by others (1.2) | no licence text found in the manual; Leica gives documentation to partners | **Probably, after asking.** Leica invites remote control by partners; no text found that allows it without a contract | robot, imaging and scanning commands need a licence key; Leica must approve the order |
| **GeoMax** (Hexagon) | not found under its own name. A MicroSurvey guide of 2012 for the Zoom 80 asks for "extended GeoCOM" [extract] | not found | ask | licence, usually added by the dealer [extract] |
| **Trimble, Spectra total stations** | No. Kit only (TPSDK) | kit under contract | only with a signed contract and an approved application | kit and agreement free of cost; each end user needs a product licence |
| **Topcon total stations** | not found at Topcon. A forum quotes an "interface manual" for the GTS-6A [extract] | not found | not answered | not found |
| **Sokkia total stations** | **Partly**: basic set of the SET series, a Sokkia support paper of 2001 in a third party's copy. Newer manuals name a "Command Explanations" manual, to be asked of the dealer [extract] | none stated in the paper | not answered; ask | no key named in the paper |
| **Nikon** | no command manual looked for. The program EDM lists Nikon in "SET mode", which speaks Sokkia's commands [extract] | – | – | – |
| **Stonex total stations** | not found. A trade paper says that the R80 supports "SDK and external control protocol" [extract] | not found | ask | not found |
| **Emlid receivers** | **Yes**: NMEA output with its own sentences, on Emlid's site | open pages; no licence text seen | **Yes for the RX and RX2, by their own words**; ask for others | none named; for iPhone the maker whitelists the app |
| **Trimble, Spectra receivers** | **Partly**: NMEA and GSOF output on Trimble's help site; control through the TMM API or the TPSDK | help pages; developer terms for the interfaces | NMEA: no bar found. API and kit: after Trimble's yes | Application ID on request; fees possible |
| **Leica receivers** | OWI commands not found in public | – | ask | an "extended OWI" licence for the GR and GM reference receivers [extract]; GS series not settled |
| **Topcon, Javad receivers** | **Yes** for Javad (GREIS). Topcon's dialect only by asking | the GREIS manual may not be "used … without express written consent" | **not without asking** | not found |
| **Carlson, CHC, Stonex, South, Hi-Target receivers** | control commands or kit: not found (one search each; Carlson's site is closed to us) | – | ask; NMEA output is usual [practice] | not found |
| **Receiver boards** (Septentrio, Unicore; also inside other makers' housings) | **Yes**, full command references as PDF on the makers' sites [extract] | not read | not answered | not found |

## 1.2 Leica: GeoCOM

**Where we read it.** *Leica TPS1200+, TS30/TM30 GeoCOM Reference Manual, version 1.50*, in the copy of the open source project [OpenIndy](https://github.com/OpenIndy/docs/tree/master/GeoCom%20manuals) [read, in parts]. The copy is not Leica's. Two university addresses hold others: ETH Zurich did not answer, Arecibo's address answered 404. Newer manuals exist (Viva, Nova, FlexLine); none was read. The manual says that the interface "will be published with this document" (section 1.1). We found no copyright licence in it, so it may be read, and not copied into our repository.

**How it works** [read]: lines of ASCII over a serial link, one request, one answer.
`%R1Q,<number>:<parameters>` is answered by `%R1P,<link code>,<transaction>:<return code>,<values>`. One request at a time; a long movement is stopped with `c`.

| We want to | Commands (manual 1.50) | Needs the robotic key? |
|---|---|---|
| know the instrument, serial number, battery | `CSV_GetInstrumentNo`, `CSV_CheckPower` | not marked |
| read angles and tilt | `TMC_GetAngle1` (with both inclinations), `TMC_GetInclineSwitch` | not marked |
| measure a distance | `TMC_DoMeasure`, `BAP_MeasDistanceAngle`, `TMC_QuickDist` | not marked |
| read and set prism, constant, reflector height, air | `BAP_SetPrismType2`, `TMC_GetPrismCorr`, `TMC_SetHeight`, atmospheric settings | not marked |
| turn to a direction, change face | `AUT_MakePositioning` | **yes** |
| aim finely, search | `AUT_FineAdjust`, `AUT_Search`, `AUT_PS_SearchWindow` | **yes** |
| lock on and follow a prism | `AUS_SetUserLockState`, `AUT_LockIn` | **yes** for `AUT` |
| take a picture | `IMG_…` | yes, imaging key |

The rule: section 7.2, "Automation RPC's require valid GeoCOM robotic license key"; return code 27 says that the key is missing. "Not marked" is our reading of one old manual, to be tried on an instrument. MicroSurvey, a Hexagon company, says the same for newer ones: without authentication "you will have no trouble connecting to any Leica robot … you just won't be able to search etc." ([article, about April 2019](https://helpdesk.microsurvey.com/article/1501-leica-geocom-authentication)) [read].

**The key.**
- Price book of Leica Geosystems Inc., [August 2022](https://apps.des.wa.gov/contracting/KRLA1Pricebook.pdf) [read]: "GeoCom Robotics TS/MS … (approval process is needed to order this article)", likewise imaging, video streaming, scanning. For the TS13 another licence connects third-party software, which "must have the authentication dll".
- So there are two ways: a key on each instrument, or a program that Leica has authorised. MicroSurvey's programs do it the second way on most newer models. The word "dll" points to Windows; whether a form for Android or iPhone exists is **not known and decides our choice of device**.
- For the TPS1200, TS30 and TM30, Leica stopped selling the robotic key on 7 February 2019 (same MicroSurvey article). An old robot without a key stays without motors for us.
- Price: one dealer in Bosnia asks [1,010 € before tax](https://geoinfodoo.odoo.com/shop/leica-geocom-license-2087) [read; the page does not say for which model]. A US forum speaks of over $1,000 for a TS13 [extract]. No price of Leica's own was found.

**Leica's own offer.** The [Partner Network](https://leica-geosystems.com/about-us/partners/development-partner) [read] is "for developers … who want to create software … that connect with Leica Geosystems" instruments. It names remote control of total stations, "SDKs, APIs, documentation", and quotes a firm whose sold survey apps use GeoCOM and OWI. Entry is a form ("register interest"); we did not use it.

**Terms.** Leica's [Terms and Conditions for the Development of Software](https://leica-geosystems.com/global/terms-and-conditions-for-development-of-software) [read]: the kit is free of charge and may be used only for the agreed software; the developer supports its users, gives Leica the full software package free of charge before launch, and answers for infringement claims; 24 months, then notice of 3 months without cause; confidentiality; Swiss law. The annex speaks of the DISTO hand meters, so **whether the same text governs GeoCOM is open**. The notice period is a business risk: Leica could end the arrangement.

**Open libraries.** [GeoComPy](https://github.com/MrClock8163/GeoComPy) (MIT, Python) and [JGeoCOM](https://github.com/applied-geodesy/JGeoCOM) (GPL-3.0, Java; names the extended GeoCOM licence as a condition), [DMPACK](https://dabamos.de/dmpack/guide-2.0.0/geocom-api.html) (Fortran) [read]. GeoComPy can serve to compare; copy nothing from the GPL one.

## 1.3 Trimble and Spectra

- **TPSDK** drives total stations, receivers and scanners from .NET, for Windows, Android and iOS. It is free; developers get a timed licence, end users a perpetual product licence, and that needs "a signed TPSDK contract and approval" ([FAQ](https://developer.trimblegeospatial.com/tpsdk_windows/faq/), [partner page](https://geospatial.trimble.com/en/technology-partner-program)) [read].
- **TMM API**: configures Trimble and Spectra receivers and streams positions through Trimble's own app on the phone. It starts with an Application ID asked by mail; there is a GNSS emulator, also on request ([get started](https://developer.trimble.com/docs/mobile-manager/guides/integrate/)) [read].
- **Conflict to settle first.** The general [Developer Terms](https://www.trimble.com/en/legal/developer-terms), version 2.1 of 26 June 2026 [read], forbid solutions that "substantially replicate features of a Trimble Offering" (2.5 d) and any sale without a separate agreement or written approval (2.7.1). A data collector does what Trimble Access does. Whether the TPSDK contract keeps these clauses is unknown.
- **Output only:** receivers send NMEA and [GSOF](https://help.fieldsystems.trimble.com/r780/gsof-messages-overview.htm), which has a message with the covariance of the position (11) [read].

## 1.4 Topcon and Sokkia

- **Sokkia SET2100, 3100, 4100**: "Two way communication commands", Sokkia product support, 15 October 2001, in the [copy of an athletics officials' association](http://www.usatfne.org/officials/electronic/manuals/sokkia/sokkia-two-way-communications.pdf) [read]. One byte asks for angles (00h), one for a distance and angles (11h), one stops (12h). Others read the instrument's name, settings, heights, temperature, pressure, tilt in two axes (`Ee`), and write settings, station, backsight and azimuth. Answers can carry a checksum; the set answers ACK or NAK. **No command turns the instrument.** No terms of use are printed.
- Whether today's Sokkia and Topcon instruments still obey this set was not found. Command manuals for the robots (iX, SX, GT) were not found.
- **Receivers:** Javad's [GREIS manual](https://www.javad.com/wp-content/uploads/GREIS-4.3.00.pdf), version 4.3.00, is open to read, but its contents "may not be used, accessed, copied … without express written consent" [read]. UNAVCO sends users to Topcon for Topcon's own language [extract].

## 1.5 Emlid

- Emlid explains [how to build an app](https://docs.emlid.com/reachrx2/api-integration/api-integration-intro/) for the Reach RX2 [read]: classic Bluetooth on Android and iPhone, NMEA out, corrections in. For the App Store "we will whitelist your app" and give the accessory's number. No fee is named.
- [Sentences](https://docs.emlid.com/reachrs3/specifications/nmea-format/) [read]: GGA, GSA, GST, GSV, RMC, VTG, ZDA, and own ones for the base position (`EBP`) and tilt (`ETC`: state, heading, tilt, warnings such as "fast motion"). The RX2 page adds a trap: with tilt compensation on in Emlid Flow, `GST` stays at 1 m whenever the compensation is not active or there is no fix. Then the sigma does not describe the position.
- Raw logging, base mode and antenna height are set in Emlid's app or its browser page. A public interface for that was not found; forum answers of past years say there is none [extract].
- The [RS4 table](https://docs.emlid.com/reachrs4/integration/) [read] lists MicroSurvey FieldGenius and Carlson SurvPC as supported on Android or Windows and not on iPhone.

## 1.6 The open streams

| Stream | Standard | Terms | Enough for |
|---|---|---|---|
| NMEA 0183 | sold by NMEA; sentences openly described by makers [ours: [formats/02](formats/02-gnss.md)] | the standard's text was not read | position, fix state, sigmas, satellites, age of corrections |
| RTCM 3 | RTCM 10403.4 with amendment 1 (1 November 2024) | [sold to non-members, free to members](https://www.rtcm.org/publications) [read]; a fee for building it into a program: not found | passing corrections on needs no decoding |
| NTRIP | RTCM 10410.1 (version 2) | the same | fetching corrections over the phone's network |

Buying the two RTCM texts is proper before a product claims to follow them. Frame and epoch are in none of the streams: the program must ask ([formats/02](formats/02-gnss.md)).

## 1.7 What published commands alone can do

| Task | Total station | GNSS receiver |
|---|---|---|
| measure | Leica, and Sokkia SET: yes, a person aims | yes, by NMEA |
| read tilt and state | Leica, Sokkia SET: yes | Emlid: yes; others: fix state and sigmas |
| set prism, heights, air | Leica: yes; Sokkia SET: prism constant, heights, air | no; pole height is best kept in **our** program and the receiver's set to 0, checked on a known mark |
| turn, search, lock | Leica: described, but behind the key | does not apply |
| set up the receiver as base or rover | does not apply | no common way; boards inside have their own languages |
| log raw data | our program logs each answer | in the maker's app |

## 1.8 Protocols known only by listening

Command sets that somebody worked out by listening to an instrument, or by looking into a maker's program, are **not published** and are not recommended: no support, they may break with a firmware, and contracts forbid it (Trimble's terms, 2.5 e). We opened none. The open question of the owner's list on a library of this kind for scans is not touched here.

## 1.9 Motors and people

A program that turns an instrument moves a motor beside a person who may have an eye at the telescope, and can sweep a laser. The GeoCOM parts we read hold no safety chapter; the safety text stands in each instrument's user manual, not read for this unit. Until read, our own rules [derived]: no movement without a press on the screen or a running, visible sequence; a stop button always on the screen (`c` in GeoCOM); stop when the link drops; the red laser off after each use; no automatic turn while the operator is said to be at the eyepiece.

---

# 2. The device

## 2.1 What each platform lets an app do

| Link to the instrument | Android | iPhone, iPad | Windows tablet |
|---|---|---|---|
| **Classic Bluetooth, serial profile** (what survey instruments commonly speak [practice]) | yes: an app opens an RFCOMM socket to a paired device ([Android](https://developer.android.com/develop/connectivity/bluetooth/connect-bluetooth-devices)) [read] | **only to accessories made under Apple's MFi programme**; others are not even announced to the app ([Apple QA1657](https://developer.apple.com/library/archive/qa/qa1657/_index.html)) [read]. The accessory's maker must also accept the app, as Emlid describes (1.5) | yes, paired devices appear as serial ports [memory] |
| **Bluetooth low energy** | yes [memory] | yes, without MFi, by Core Bluetooth (the same Apple page) [read]. The instrument must offer it and its services must be known | yes [memory] |
| **Cable, USB or serial** | USB host mode since Android 3.1 ([Android](https://developer.android.com/develop/connectivity/usb/host)) [read]; the driver for the serial chip comes with the app [memory] | wired accessories fall under the same MFi rule in QA1657; newer rules for USB-C were not found | yes, the usual way of old instruments [practice] |
| **Wi-Fi** | plain network sockets [memory] | the same, with a permission for the local network [memory] | the same |

Apple's current [Core Bluetooth page](https://developer.apple.com/documentation/corebluetooth.md) [read] also names classic Bluetooth. We do not read this as opening the serial profile; to be tried with a real device.

**What follows.** An iPhone cannot be promised for total stations: we found no statement that any of them carries MFi. For receivers it goes maker by maker: Emlid RX2 yes; Carlson SurvPC and FieldGenius with an RS4 only on Android or Windows. **Android first; Windows second, since Leica's authentication may need it (1.2); iPhone later, for receivers and for viewing.**

## 2.2 Does our core run there?

Rust's own list ([platform support](https://doc.rust-lang.org/nightly/rustc/platform-support.html)) [read]: 64-bit Windows is tier 1; `aarch64-linux-android` and `aarch64-apple-ios` are tier 2 without host tools: built by the project, not tested by it on each change. So the language is no obstacle.

Our crates: the mathematics is Rust. `Cargo.lock` also names `libsqlite3-sys` and `openssl-sys`, that is C code to be built for each target, by the data layer and the fetching. **Nothing was built for a phone in this unit.** The first test: build `core`, `adjust`, `observations`, `cogo` for Android and time a job of 1 000 unknowns.

## 2.3 In the field

- **Without a network** the whole of version 1 must run: plan, checks, adjustment, record. Only NTRIP corrections need the network. The job lies on the device; it is given to the office later, never merged silently.
- **Sun and gloves.** Few firm numbers were found: one dealer lists a rugged tablet with 1 000 nit [extract]; Trimble only says "sunlight-readable" and keeps physical keys on its controllers ([data collectors](https://geospatial.trimble.com/en/products/hardware/data-collectors)) [read]. For the design unit: black on white, no meaning by colour alone, one main button in reach of a thumb, volume keys as "measure", large steps instead of small fields, sound and vibration for "good" and "stop".
- **Used today:** Trimble TSC710, TSC510, TSC7, TCU5, TDC6, T70 (6-inch, Android), T110 (the same page) [read]; Leica CS50, CS30, CC180, CC200 and "other Windows tablets" ([Captivate](https://leica-geosystems.com/products/total-stations/software/leica-captivate/new-features)) [read]. Prices were not found on open pages.

---

# 3. What field programs do today

Beyond [02, section 1.5](02-market.md); prices stand there in section 2.

| Program | How it guides | What it checks on the spot |
|---|---|---|
| **Trimble Access** | set-up in steps, then measure or stake | same point number outside a tolerance: discard, rename, overwrite, check, or store another for a mean; two faces against each other in a set-up; a new backsight orientation [extract of its help]. "Position compromised" when a static position moves by more than 3 sigma; tilt warnings ([help](https://help.fieldsystems.trimble.com/trimble-access/latest/en/gnss-survey-messages-and-warnings.htm)) [read]. **For Switzerland and Norway** it checks that each point was measured twice within the tolerance of its class, from an XML file of rules ([help](https://help.fieldsystems.trimble.com/trimble-access/latest/en/cadastral-point-tolerance-checks.htm), version 2026.20) [read] |
| **Leica Captivate** | apps with a 3D view | shows what is about to be stored so that it can be corrected; on the TS20 the kind of target is recognised and compared with the setting (the page of 2.3) [read]. That finds a wrong prism, at the shot |
| **FieldGenius** | map | least number of epochs, time, PDOP and quality before a position is taken [extract of its help] |
| **Emlid Flow** | coding, lines, staking | users ask on the forum for a bar on double point numbers [extract], so it seems not to have one |
| **Carlson SurvPC, MAGNET Field** | – | not read: Carlson's site is closed to us, nothing found for Topcon |

**Prices, new here:** Emlid lists the RX2 at $2,399, the RS4 at $3,899, the RS4 Pro at $4,599; Flow at $20 to $25 a month for each member ([Emlid](https://emlid.com/emlid-flow/)) [read].

**What users say they miss.** Little evidence. On Emlid's forum: ground distances, fields for attributes, a bar on double numbers [extract]. The surveyors' forum that [02](02-market.md) used bars our reader now, so it was not asked again. **We did not find surveyors asking for blunder checks.** The need is our reading of the trade, not a voice of the market; asking three crews comes before building an app.

**What we did not find in any of them:** the job adjusted as a whole after each shot; the size of a mistake that could still hide; the deed as a guide where to look; a mistake called by its name. Not found is not proven: the full manuals were not read.

---

# 4. Blunders, while they can still be mended

## 4.1 The tests

| Name here | Formula | Where | In our crates |
|---|---|---|---|
| **Known-value test** | $w=\dfrac{\ell-\ell_{known}}{\sqrt{\sigma_\ell^2+\sigma_{known}^2}}$ | [math/03](math/03-adjustment.md) A.4, C.5 | parts in `adjust`; no single call |
| **Pair test** (two measurements of one thing) | $\lvert d\rvert\le k\sqrt{\sigma_1^2+\sigma_2^2}$ | [math/02](math/02-observations.md) E.4 | `observations::gnss_weights::check_repeat` |
| **Two faces** | half the difference of the faces against the known axis errors; index error against its mean | math/02 A.1, A.4 | `instrument::{half_face_difference, two_face_zenith, index_outliers}` |
| **Snooping** | $w_i=\dfrac{\lvert v_i\rvert}{\sigma_{v_i}}$, or for a group of rows | math/03 F.3 | `testing::{observation_quality, group_test}` |
| **Hidden error** | $\nabla_{0}=\dfrac{4.132\,\sigma}{\sqrt{r}}$ (level 0.1 %, power 80 %) | math/03 F.6, F.7 | `observation_quality`, `group_detectable` |
| **Lone shot** | redundancy $r_i=0$: nothing can show | math/03 F.2 | the same |
| **Global test** | $v^TPv$ against $\chi^2$ | math/03 F.1 | `testing::global_test` |
| **Record fit** | figure of the deed on the found marks, leaving one out | [math/04](math/04-cogo.md) F.3 | `record_fit::{fit_record, leaving_one_out}` |
| **One wrong call** | the one change that closes the deed | math/04 F.5 | `blunder::find_blunder` |

**The limit $k$.** With $k=1.96$ one good pair in twenty is called bad: some ten false alarms on a day with 200 pairs, and nobody listens any more. Use $k=3.29$ (1 in 1000) for a stop and mention smaller ones quietly; math/03 F.5 gives the level for many tests [derived].

**What two measurements can do.** For two equal measurements $r=0.5$ each, so the smallest error found with 80 % power is $4.132\,\sigma\sqrt2=5.8\,\sigma$: with 3 mm, 18 mm. And two that disagree have the same $w$: **two say that something is wrong, only a third says which** [derived].

## 4.2 The list

"When" is the soonest moment: **0** before the shot counts, **1** from one shot, **2** from a second shot, **E** only at the end of a set-up or of the job, **–** not on the spot.

### Setting up a total station

| Mistake | How it shows | Test | When | What settles it |
|---|---|---|---|---|
| Wrong point sighted as backsight, or wrong coordinates for it | distance to the backsight differs from the computed one | known-value test on the distance | **1** | shoot another known point |
| Backsight by angle only | nothing shows | lone shot | **–** until a distance or a third point | demand a distance or a check point |
| Set-up on the wrong mark | distance to the backsight differs, unless the wrong mark is about as far away | known-value test | **1**, with a gap | a third known point, across the line |
| Small error of centring $e$ **along** the backsight line | distance off by $e$ | known-value test | **1** | centre again |
| Small error of centring $e$ **across** the line | distance changes by $e^2/2D$ only: 20 mm on 100 m gives 0.002 mm. The set-up shifts by $e$ and turns by $e/D$ | none from the backsight | **2** with a third known point off the line | the same |
| Wrong instrument height by $\Delta$ | every height of the set-up is off by $\Delta$, plan is untouched | heights of the known points: the same misfit at all | **1** if the backsight has a height | measure the height again, with a second method |
| Wrong height of the backsight target | height misfit at this one point only | the same, with two known heights | **2** | second known height |
| Instrument not level, tripod sinks or is knocked | tilt reading; backsight direction drifts | tilt limit; pair test of the backsight direction against the first | **0** tilt; **2** each return to the backsight | set up again; shots since the last good check are marked doubtful |
| Free station with bad geometry | large ellipse; low $r$ | precision and hidden error before accepting | **0** | another known point |

### Each shot

| Mistake | How it shows | Test | When | What settles it |
|---|---|---|---|---|
| Wrong prism constant by $\Delta c$ | all distances off by the same $\Delta c$, whatever their length | backsight distance; the misfit does not grow with length | **1** at the backsight, if it uses the **same** prism | measure a known line; read the setting back |
| Other prism on the rod than on the backsight | rod shots alone are off by $\Delta c$ | from one set-up none. Two set-ups on opposite sides differ by $2\Delta c$ | **2** from elsewhere | a rod check on a known point at the start |
| Wrong rod height | height of these points off by $\Delta$; plan untouched | none for a new point | **1** on a known height; **2** with another rod height or set-up | question at each change; check on a known mark |
| Wrong temperature or pressure | scale: about 1 ppm per °C or per 3 hPa (math/02 B.2) | misfit grows with length | **0** by a range check; long known lines | compare with a thermometer |
| Wrong target caught (reflector of a car, a leaf, a wall) | distance jumps; faces disagree | pair test on a repeat; two faces | **2** | second face |
| Pointing, collimation, index | faces differ by twice the error | two faces | **2** | a set in both faces for control |
| Wrong point number, existing one used again | the place is metres from the point of this number | pair test, very large $w$ | **1** | the person chooses: new number, or a repeat |
| Wrong point number, not used before | no number planned here, or the planned place is elsewhere | nearest planned point against the number typed | **1** with a plan, else **–** | person |
| Wrong code | odd neighbour: a kerb point 5 m off the line of its string, a tree in the road | rules of place, weak | **1** as a question, never a stop | photograph with the shot |

### GNSS

| Mistake | How it shows | Test | When | What settles it |
|---|---|---|---|---|
| Float taken as fixed | field 6 of GGA: 5 is float, 4 fixed | read the field, never the colour of an icon | **0** | wait, or move |
| Wrong fix, reported as fixed | position off by some 0.1 m to metres while the stated sigma stays small | pair test **after a new start of the ambiguities** | **2**, better later | a second occupation hours later (math/02 E.4, E.6) |
| Multipath under trees, at walls | jumps and slow waves; sigmas too small | spread over the occupation; pair test | **2**; the same place minutes later has the same reflections | other time of day, or total station |
| Averaging taken for checking | 180 epochs of one stop are few independent ones (math/03 H.8) | count occupations, not epochs | **0** | new occupation |
| Wrong antenna or pole height | heights off by $\Delta$ | none at a new point | **1** on a mark with known height | the same |
| Pole not plumb | shift $h\sin t$: 2 m and 1° give 35 mm | tilt sentence or level bubble; `pole_tilt` | **0** with a sensor | repeat turned by 180° |
| Base on the wrong mark, with wrong coordinates or height | all points of the session shift together; vectors and fixes look perfect | none without a known point | **1** on the first check mark | two known marks, before the work |
| Wrong mount point, frame or epoch of the network | shift of decimetres to 2 m, the same everywhere | the same | **1** on the first check mark | the network's own statement |
| Site calibration on a bad point | large residual, or none with too few points | snooping with redundancy | **0** before accepting | one more point |

### The job

| Mistake | How it shows | Test | When | What settles it |
|---|---|---|---|---|
| Too few checks | $r_i$ near 0; hidden error larger than the limit of the job | lone shot; hidden error | **E**, and after each set-up as a list | the sight that lowers it most |
| Survey foot against international foot | 2 ppm: 4 ft at a coordinate of 2 000 000 ft | known point from another source | **1** | ask; never guess |
| Grid distance against ground distance | scale of 50 to 400 ppm in many places [practice] | misfit grows with length | **1** on a long known line | the project's factor |
| Deed does not close | misclosure of the calls | one wrong call | **0**, in the office before | look where the corrected call leads |
| Found mark does not agree with the deed | residual at this mark, small elsewhere | record fit, leaving one out | **1** once three marks are found | dig further, photograph, a second mark. **Which one holds is for the surveyor** |

## 4.3 What cannot be found on the spot

1. A wrong height on points that are measured once and have no known height.
2. Any mistake that both measurements share: same pole, same wrong length; same base; same minute, same reflections.
3. A mark that is stable, well measured and **the wrong mark**, when nothing in the record speaks of it.
4. A code that is wrong and plausible.
5. Published coordinates that are wrong at all known points in the same way, for example a wrong frame: the site agrees with itself.
6. An error below about $5.8\,\sigma$ in a doubled measurement. The screen should give this in millimetres, as [09, 5.4](09-control-design.md) proposes.

So the program must never say "no mistakes". It says what was checked, and what nobody checked.

## 4.4 The adjustment after every shot

**What it needs.** After each shot: put it in, adjust, give back which observation fails, how far each point moved, which points are lone, how large an error could hide. In less time than the walk to the next point.

**Two ways**

| Way | For | Against |
|---|---|---|
| Update the last answer: `Estimate::with`, `without` (math/03 J.5) | tiny cost | the observations must share the same approximate values and must not be correlated with earlier ones (text of `crates/adjust/src/sequential.rs`). A new point is a new unknown; a corrected centring touches all sights of a set-up |
| **Adjust the whole job again** | simple, repeatable, same numbers as the office | cost grows with the job |

Take the second. Our own table (`crates/adjust/README.md`) has 0.2 s for 20 000 unknowns on the project's Windows computer; a day's job has perhaps 1 000 to 2 000. **A phone was not measured.** Keep `Estimate::with` for "what would this next sight bring?" (part 5).

**What exists and what lacks**

| Piece | State |
|---|---|
| Adjustment, snooping, reliability, ellipses, free station, repeats | in the crates `adjust` and `observations` |
| GNSS vectors, RTK positions with covariance | in `observations`; satellite geometry in `gnss` |
| Deed closure, wrong call, record fit | in `cogo`; commands `figure check`, `figure blunder` |
| **Known-value checks of a set-up as one call** | missing |
| **One call "add this shot, what changed?"** | missing; belongs above `adjust` |
| **A mistake of a whole set-up as a pattern** (instrument height, prism) | `group_test` tests groups; the patterns, and naming the mistake, are missing |
| Covariance between two points in the answers of the commands | missing (library only) |
| Keeping raw shots and an adjustment in the project | with the data layer, not finished |
| Readers for total station files; NMEA reader | missing or not checked |

**Naming the mistake.** The value is in the sentence, not in the $w$. "All three heights are 0.200 m too low: is the instrument height wrong?" comes from comparing the misfits with patterns: the same $\Delta$ in all heights is the instrument height; the same in all distances is the prism; growing with length is scale; a turn is the backsight. Fit each pattern to the misfits, and offer the one that explains them, as `find_blunder` does for a deed. If two explain them equally well, show both. Correct nothing alone.

---

# 5. Guiding the capture

A proposal, built on [09, part 5](09-control-design.md).

## 5.1 From the plan to the next step

The plan is a list of marks and planned sights with sigmas. The program keeps a state for each mark (planned, found, gone, unfit) and for each sight (open, done, failed, not possible with a reason). After each shot it asks one question: **which possible step brings most for its time?**

$$\text{gain}(s)=\frac{\sum_j\max(0,\,q_j-1)-\sum_j\max(0,\,q_j(s)-1)}{t_s},\qquad q_j=\frac{\text{value now}}{\text{limit}}$$

with one $q_j$ for each requirement $j$: the precision of a point or a pair, and the hidden error's effect on it; $q_j(s)$ after adding the sight $s$, which needs geometry and sigmas only (math/03 L, J.5; `Estimate::with`); $t_s$ the time, a new set-up being dearer than a sight [derived]. A lone point has no finite hidden error: give it a fixed large $q$.

Order of steps:
1. **Anything that spoils what follows:** a failed set-up check, a backsight that moved.
2. Checks due by time.
3. Sights possible from **this** set-up, best gain first.
4. The next set-up, proposed only when nothing from here brings much.
5. Second occupations by GNSS, when enough time has passed (math/02 E.6).

The person may always do something else. The program follows and plans again; it does not scold. "Cannot see it" is an answer that changes the plan.

## 5.2 When a point is enough

All four must hold; each is shown as done or open:

| Condition | Measure |
|---|---|
| fine enough | 95 % measure of the rule against its limit; for a lot by ALTA/NSPS for each **pair** ([09, 2.4](09-control-design.md)) |
| checked | at least two sights that do not share a set-up **or** a pole height, or two GNSS stops far apart in time |
| nothing large can hide | effect of the hidden error (math/03 F.8) below the limit. A choice, to be confirmed by a surveyor |
| nothing fails | no open alarm on the point |

A tree or a fence needs only the first and the last. So the class of the point comes with its code: corner, control, detail. Never repeat a detail shot for the sake of a green mark.

## 5.3 When the crew may leave

Three lists, shortest words, in this order:
1. **Wrong now:** alarms with the likely cause and the one step that settles it.
2. **Unchecked:** corners and control with a single sight, "a mistake here would not be seen".
3. **Not looked for:** marks of the deed, and the place where a corrected call would put one.

With empty lists it says: "All planned checks are done." Not "all is right" (4.3). The crew may leave with open lists. Then the reason is asked for once and stays in the record: "no time", "owner refused entry", "dark".

## 5.4 One record, field and office

- **The raw shot is never changed.** A corrected rod height is a new entry with who, when, why and the old value.
- What is kept for a shot: the instrument's answer word for word, time, set-up, target, prism and rod height **as set at that moment**, code, tilt, state of the fix, the checks that ran with their numbers, and what the person answered.
- Coordinates are results, not data: the office must get the same ones from the same shots. **The same core with the same version on both sides is the proof**; the record names the version.
- Several devices: each writes its own list of entries with names that cannot clash; joining lists loses nothing. A true conflict, such as one number for two places, is a question to a person.
- The project's data layer holds this for the office. Whether it can live on a phone is not tested.
- The office sends back: plan, known points with their source, deed and its possible readings, rule. The field never fetches a coordinate without its source.

---

# 6. A proposal

## 6.1 The family to start with: Leica total stations, by GeoCOM

| Reason | |
|---|---|
| Readable | the only complete command set of a robot that we could read, with angles, tilt, distance, prism, heights and motors |
| Useful without a yes | the basic commands are not marked as needing the key (1.2). A person aims, the program measures and checks. That is already the part we found nowhere in this form (part 3) |
| Way to the whole | a known way to the motors: Leica's partner network, a free kit, an approval. Others have gone it and sell their programs |
| Blunders | a total station gives angles, distance and tilt raw. A GNSS receiver gives a finished position, in which most mistakes are hidden already |
| Testable | lines of text, one question and one answer: a simulator of our own can answer them |

**Against it:** the terms for a sold program are not settled; Leica can say no, or stop later; the manual that we read is old; the authentication may exist for Windows only.

**If Leica says no:** Emlid receivers over NMEA. The maker describes the way and invites apps, no key is named, and the same reader serves other makers' receivers. The product is then "guide and check", not "drive". **This reader is small and is built in any case**, since crews work with both.

**Not first:** Trimble (its terms may bar a rival of Trimble Access, 1.3), Topcon and Sokkia (nothing public for motors).

## 6.2 Version 1: "the set-up that cannot go wrong"

For one crew with one Leica total station, on a lot of up to some 50 points. In: the plan or a list of known and wanted points, and the deed when there is one.

1. **Set-up in steps.** Which mark; height of the instrument, asked twice in two ways; backsight with a distance, always; a third known point, or the words "not checked" stay on every point of the set-up.
2. **Measure** at one press: angles, distance and tilt come over the link. Raw answers are kept word for word.
3. **After each shot:** number, code, prism and rod height against the plan; repeat against the first; the whole job adjusted again.
4. **Return to the backsight** when 30 minutes or 20 shots have passed (a setting) [practice].
5. **Before you leave:** the list of part 5: what fails, what is unchecked, what could be hidden and how large, where the deed says to look.
6. **Out:** the same record to the office, and a plain text of all raw shots.

**Works without any link, too.** Readings can be typed. So the checks are worth something with every instrument from the first day, and do not hang on any maker's answer.

**Left out of version 1:** motors, search and lock; imaging and scanning; roads, tunnels, machine control; staking out beyond "distance and direction to go"; base set-up of receivers; drawing linework; site calibration; correcting anything by itself; any statement that a boundary is right.

## 6.3 What must be built, in order

| Step | In the core | In the app | Proof without an instrument |
|---|---|---|---|
| 1 | record of raw shots, set-ups, heights, prisms, who and when (with the data layer) | – | round trip, nothing lost |
| 2 | checks of a set-up in one call; patterns of mistakes with names (4.4) | – | invented set-ups with one planted mistake of each kind: found, named, no false alarm |
| 3 | "add this shot, what changed?", whole job adjusted | – | equal to the office's answer; time on a real phone |
| 4 | a parser and writer for GeoCOM lines and one for NMEA, without any link in them | – | examples of the manual; recorded NMEA files that we have |
| 5 | an instrument simulator: speaks GeoCOM, stands in an invented lot, can make every mistake of part 4 | – | the program finds what the simulator does |
| 6 | "what next?" and "enough?" (part 5) | – | plans of [09](09-control-design.md) |
| 7 | – | screens, links by Bluetooth, typing by hand, work without a network | a test person with the simulator |
| 8 | – | **first day with a real instrument** | 6.4 |
| 9 | motors, search, lock | stop button, rules of 1.9 | only after Leica's yes |

Steps 1 to 6 need no maker, no purchase and no phone, and all of them serve the office product as well. **The decision about an app can wait until step 6 is done.**

## 6.4 What cannot be tested here

| Question | Simulator | Recorded session | Real instrument |
|---|---|---|---|
| Are lines read and written rightly? | yes | better | – |
| Do the checks find planted mistakes? | yes | – | – |
| How often do they cry wolf in real work? | **no** | **yes**, whole days with raw shots | yes |
| Which commands work without the key on a TS13, TS16, TS20? | **no** | no | **yes** |
| Delays, lost links, range of Bluetooth | poorly | no | **yes** |
| Searching and locking on a prism among trees and cars | **no** | no | **yes** |
| Is it usable with gloves, in the sun, by a crew in a hurry? | no | no | **yes**, with surveyors |
| How GNSS sigmas behave under trees | no | partly | yes, over known marks |

## 6.5 What the owner must decide, ask for or buy

Nothing of this was asked or bought.

**Decide**
1. Leica first, with Emlid as the way out, or the reverse.
2. Whether the project may write to makers, and under which name. Leica's form and Trimble's address both ask for a company.
3. Whether contracts with a maker are acceptable: confidentiality, end within 3 months, our program handed over before launch (1.2).

**Ask** (one letter each)
- *Leica:* the current GeoCOM manual; whether a sold program for Android, iPhone and Windows may use the basic commands without contract; how authentication works outside Windows; price of the robotic licence and who pays; whether the development terms cover GeoCOM; what they demand for safety.
- *Trimble:* whether a data collector is allowed under the TPSDK contract at all.
- *Topcon and Sokkia:* the present command manuals and their terms.
- *Emlid:* setting height, logging and base mode from our app; RS3 and RS4 on iPhone.

**Borrow or buy**
- One Leica robot of the present series for some days, with a surveyor who owns it; better than buying. A used TS30 or TPS1200 only if its licence screen shows the robotic key, since Leica no longer sells it.
- Two or three real days of raw data from one crew, with the notes on what went wrong. **This is worth more than an instrument** and costs only a question.
- One Emlid receiver, one phone or tablet with Android. The standards RTCM 10403.4 and 10410.1 before we claim to follow them.

---

# 7. Open points, licence rows, sources

## 7.1 Open

1. **May a sold program use GeoCOM's basic commands without a contract?** No text found. The first question to Leica.
2. **Which commands work without the key** on a present instrument: our reading of a manual for the TPS1200 and TS30, to be tried.
3. Leica's authentication outside Windows; whether the development terms of the DISTO annex govern total stations.
4. Trimble: does the TPSDK contract keep the bar on programs like Trimble Access?
5. Topcon, Sokkia robots, Carlson, CHC, South, Hi-Target, Stonex: one or two searches each; "not found" is weak there.
6. Terms of the command references of Septentrio and Unicore, and whether a receiver lets us reach the board inside.
7. RTCM, NTRIP, NMEA: a fee or right for building them in was not found; their texts were not bought.
8. Safety texts of the instruments' user manuals: not read (1.9).
9. Speed and battery of a whole adjustment on a phone: not measured.
10. The limits of part 5.2, the 30 minutes or 20 shots, and the times $t_s$ are choices without a source.
11. False alarms in real work: needs recorded days.
12. Whether crews want it: no voice found (part 3).
13. The formula in 5.1 was not run on an example.

**Closed to our reader, seen on 2026-12-25:** `web.carlsonsw.com` and `www.carlsonsw.com`, `rpls.com` (robots.txt bars ClaudeBot); `s3.us-east-1.amazonaws.com` (robots.txt refused, 403); `uksurveyingequipment.com` (robots.txt answered 508). Not reached: `geometh-data.ethz.ch` (no answer). Other project documents cite the first three; what was read there before stays, nothing more should be fetched.

## 7.2 Rows for `docs/dev/licences.tsv`

Shortened columns. Our reading, not legal advice.

| name | kind | licence or terms | may use | may ship | may fetch by itself | duties | open question |
|---|---|---|---|---|---|---|---|
| Leica GeoCOM Reference Manual 1.50 | document | maker's document, no licence text found; read in a copy by OpenIndy on GitHub | read only | no | no | – | right to the copy unknown; ask Leica for the current one |
| GeoCOM command set, basic part | interface | no terms found | **ask first** for a sold program | – | no | – | 7.1, 1 |
| GeoCOM robotic, imaging, scanning | interface | licence key on the instrument or authentication by Leica; approval | after Leica's yes | – | no | as agreed | price, platforms |
| Leica terms for the development of software | contract | free kit, single purpose, 24 months, then 3 months' notice | not entered | – | no | hand over the software before launch, support, confidentiality | scope beyond DISTO |
| Trimble TPSDK, TMM API | kit, interface | Trimble Developer Terms 2.1 (26 June 2026) and own contract | not without contract | no | no | approval before sale | bar on replicating Trimble products |
| Sokkia two-way commands (2001) | document | none printed; read in a third party's copy | read only | no | no | – | valid for present sets? terms? |
| Javad GREIS 4.3.00 | document | no use without written consent | **no** | no | no | – | ask, if ever needed |
| Emlid NMEA sentences, RX2 guide | interface | open pages; no licence text seen | yes, by the maker's guide | our own reader: yes | no | iPhone: ask to be whitelisted | terms of the site not read |
| RTCM 10403.4, RTCM 10410.1 | standard | sold by RTCM | after purchase | no text | no | – | right to implement |
| GeoComPy | library | MIT | yes, to compare | yes | no | keep the notice | – |
| JGeoCOM | library | GPL-3.0 | read only | **no** | no | – | – |

## 7.3 Sources

Links stand at the statements; opened on 2026-12-25 with a neutral client name, robots.txt first, one request at a time. The terms of the sites were not read, except Trimble's and Leica's developer terms; no page or file from them goes into the repository. **Two documents were read as copies of others:** the GeoCOM manual (OpenIndy) and the Sokkia paper (an athletics officials' association). Statements marked [extract] rest on a search engine's extract and need a look at the page before anybody relies on them; those marked [memory] have no source here.
