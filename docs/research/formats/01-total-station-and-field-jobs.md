# 1. Total station and field job files

Total station jobs, digital levels, adjustment input, field codes and plain point files. **Raw** = as the instrument read it; **reduced** = computed from readings; **coordinate** = a position. **[unverified]** marks a statement without a source read; **unknown** marks what no source told.

## Trimble JobXML (JXL)

**Verdict:** specified here

**1. Name, maker, versions.** Trimble Inc. Extension `.jxl` (also `.xml`). Written by Trimble Access and Survey Controller (export "JobXML"), Trimble Business Center (TBC), Survey Pro. `product` and `productVersion` on the root name the writer. Schema versions met in practice: 5.x (Survey Controller, older TBC exports) and 6.x (6.27 and 6.30 opened). Read by TBC, STAR*NET, FME, Carlson and others. **This is the lawful way into a Trimble `.job` file.**

**2. Specification.** Public: XML schemas [5.2](http://www.trimble.com/schema/JobXML/5_2/JobXMLSchema-5.2.xsd), [6.27](https://ww2.trimble.com/schema/JobXML/6_2/JobXMLSchema-6.27.xsd) and [6.30](https://ww2.trimble.com/schema/JobXML/6_2/JobXMLSchema-6.30.xsd), heavily commented (all read 2026-12-24; 6.35 and 6.40 gave 404). Every file names its schema in `xsi:schemaLocation`. The schema states no licence limit on readers. Trimble's [stylesheets](https://help.fieldsystems.trimble.com/trimble-access/latest/en/downloads-stylesheets.htm) show how Trimble itself computes from the file; their header allows use, copying, change and distribution for any purpose without fee if the notices stay.

**3. Container.** XML, UTF-8. Units never vary, whatever the job displayed:

| Quantity | Unit in the file |
|---|---|
| Distances, coordinates, heights | metres |
| Angles, latitude, longitude | decimal degrees |
| Areas, volumes | m², m³ |
| Pressure, temperature | hPa (mbar), °C |
| Time intervals | seconds; `TimeStamp` is xsd:dateTime; GPS time is `GPSWeek` + `Seconds` |

`UnitsRecord` and `Environment/DisplaySettings` hold display units only. They matter for one thing: `DistanceUnits` = `Metres`, `InternationalFeet` or `USSurveyFeet` tells which foot the crew worked in. "OrNull" types may be empty elements: empty is *not measured*, not zero.

Root: `<JOBFile jobName version product productVersion productDBVersion controllerSerialNumber originalProductVersion TimeStamp>` with three children:

- `FieldBook`: every record in the order of time. **The only source for adjustment.**
- `Reductions`: one `Point` per name with Trimble's chosen best coordinate (`ID` refers to the FieldBook record it came from).
- `Environment`: the last state of display settings, coordinate system, job settings and linked files.

**4. Record types.** FieldBook records carry `ID` and `TimeStamp` attributes; other records refer to those IDs (`StationID`, `TargetID`, `BackBearingID`, `AtmosphereID`, `InstrumentID`, `AntennaID`). Resolve references by ID, not by position. `?` = optional.

What the schema says about corrections, in its own header:

| Correction | In `Circle` (FieldBook) | In `Reductions` / `ComputedGrid` |
|---|---|---|
| Atmospheric ppm | not applied, **unless** the referenced `AtmosphereRecord/ApplyPPMToRawDistances` is `false`, which means already applied | applied |
| Prism constant | not applied | applied |
| Curvature, refraction | not applied to the vertical circle; the flags in `AtmosphereRecord` say whether the office must | applied by the flags |
| Orientation | not applied to the horizontal circle | applied |
| Station scale, sea level, neighbourhood adjustment | not applied | applied by the settings |

So: distance to adjust = `EDMDistance` × (1 + PPM·10⁻⁶ when `ApplyPPMToRawDistances` is not `false`) + `PrismConstant`.

Total station records:

| Record | Elements | Class |
|---|---|---|
| `InstrumentRecord` | Type, RefractiveIndex, CarrierWavelength, EDMMeasurementMode, SetHorizontalCircleMode, Servo, AnglesOnlyRate, TurnToZero, AverageMeasurements, HorizontalAnglePrecision, VerticalAnglePrecision, EDMPrecision, EDMppm, InstrumentPrecisionsSource (UserEntered, FromInstrument), CenteringError, BacksightCenteringError, Model?, Serial?, FirmwareVersion?, UserDefinedName?, InstrumentAppliedHorizontalCollimation?, InstrumentAppliedVerticalCollimation?, the same two for Autolock?, TrunionAxisTiltCorrection? (so spelled), InstrumentAppliedEDMConstant?, AtmosphericCorrectionCoefficient?, LevelAdditiveConstant? | meta. The precisions are the a priori weights; the collimations are **already applied** by the instrument |
| `AtmosphereRecord` | Pressure, Temperature, PPM, ApplyEarthCurvatureCorrection, ApplyRefractionCorrection, RefractionCoefficient (a number without unit, used only when ApplyRefractionCorrection is `true`), PressureInputMethod (where the pressure came from; `KeyedIn` by its name = typed in; the schema gives no text), ApplyPPMToRawDistances? | raw + flags |
| `StationRecord` | StationName, TheodoliteHeight, RawTheodoliteHeight {MeasurementMethod (TrueHeight, BottomNotch, SXNotch), MeasuredHeight, HorizontalOffset, VerticalOffset}, InstrumentID, AtmosphereID, NumberOfBacksightMeasurements, NumberOfBacksightPoints, ScaleFactor, ScaleType (Fixed, Free; by the names, scale given or solved for in the set-up; the schema only lists them), ScaleFactorStandardError, StationType (kind of set-up; the schema lists the names without text; the plain one is StationSetup, with one backsight in the excerpt: StationSetupPlus, StandardResection, HelmertResection, ReflineStationSetup, StationElevationSetup, ScanStation, ObjectOriented, Unknown), Method?, RotationX/Y/Z? | raw height; scale reduced |
| `BackBearingRecord` | StationRecordID, Station, BackSight, Face1HorizontalCircle, Face2HorizontalCircle, OrientationCorrection, OrientationCorrectionStandardError | circles raw, correction reduced: azimuth = circle + OrientationCorrection |
| `TargetRecord` | PrismType (name from Trimble's list; `CustomPrism` = not a Trimble model, by its name; the constant that counts is the next field), PrismConstant (m), PrismOffset?, TargetHeight, RawTargetHeight (as above), RemoteTargetID? | raw. Written again after every change, also after an edit in the office of the crew |
| `StationResiduals` | `ResidualsRecord`*: ObservationID, PointName, ObservationUsedInSolutionFor, GridResidual, AngleResidual {HorizontalCircle, VerticalCircle, SlopeDistance} | reduced |
| `StartRoundsRecord`, `StartRoundRecord`, `EndRoundRecord`, `EndRoundsRecord` | limits of rounds of angles | meta |
| `CorrectionsRecord` | SouthAzimuth, GridOrientation (IncreasingNorthEast, ...SouthWest, ...NorthWest, ...SouthEast), MagneticDeclination, Distances, ApplySeaLevelCorrection, NeighbourhoodAdjustment, LevelInstrument?, ReferenceAzimuth | meta; read it before any azimuth or coordinate |

`PointRecord` is the record for every point and observation:

- `Name`, `Code`, `Description1?`, `Description2?`, `Method` (how the position arose), `SurveyMethod`, `Classification`, `Deleted`.
- `Classification`: the role of the point or shot in the job. The schema lists names without text, so the exact meaning of each is **unknown**; `Normal` stands on ordinary shots and typed-in points. Values: None, Check, BackSight, Stakeout, Construction, Normal, MTA, Adjusted, Averaged, Control, ForeSight, SideShot, NetworkAdjusted.
- `SurveyMethod`: how the point was surveyed. The schema lists the names without text. For GNSS points `Fix` and `Float` name the kind of solution, by their names; what `Fix` means on a total station shot is **unknown** (all shots read carry it). Values: KeyedIn, Autonomous, Float, Fix, Copied, Code, WAAS, Inertial, NetworkFloat, NetworkFix, SingleWireLeveling, ThreeWireLeveling, ElectronicLevel, TrigLeveling, OmniSTARHP, OmniSTARVBS, xFillFloat, xFillFix, RTK, NetworkRTK, RTKxFill, RTX, RTXFast, Leveling, xFillX.

| Child of `PointRecord` | Present when | Content | Class |
|---|---|---|---|
| `Circle` | terrestrial reading: Method AngleOnly, HorizontalAngleOnly, DirectReading, AverageMeasurements, AngleOffset, HorizontalAngleOffset, VerticalAngleOffset, DistanceOffset, DualPrismOffset, CircularObject, RemoteObject | HorizontalCircle, VerticalCircle (zenith angle), EDMDistance (slope), Face (Face1, Face2, FaceNull), three standard errors, EDMMeasurementMode?, RawVerticalCircle?, RawEDMDistance? | **raw**, except with the offset methods, where it holds the computed reading (see below). For 360° prisms the instrument corrects the first pair; the `Raw…` pair is without that correction |
| `StationID`, `BackBearingID`, `TargetID` | with `Circle`, `MTA` | links | meta |
| `MTA` | Method MeanTurnedAngle | mean HorizontalCircle (**the angle turned from the backsight**, not a circle reading: 0.0005 in a real file where the circles read 90.0002), VerticalCircle, EDMDistance, standard errors (may be empty), three counts | reduced: skip it when its single readings are read |
| `AngleOffset`, `DistanceOffset`, `DualPrismOffset`, `RemoteObject`, `CircularObject` | offset methods | the raw `circleType` readings and the entered offsets (LeftRightOffset, InOutOffset, DownUpOffset; PrismConstantA/B, DistanceAB, DistanceBC) | raw. `Circle` then holds the *computed* reading to the offset point |
| `Grid` | the point has grid coordinates only (keyed in, cogo, resection, imported) | North, East, Elevation | coordinate |
| `ComputedGrid` | a grid position could be computed | North, East, Elevation | reduced |
| `WGS84`, `Local` | keyed-in, autonomous or copied points | Latitude, Longitude, Height (ellipsoidal) | coordinate |
| `ECEFDeltas` | RTK and other vectors | DeltaX, DeltaY, DeltaZ from `ReferenceRecordID` / `RTK_Base` | **raw** GNSS vector |
| `ECEF`, `RTXECEF` | network RTK; RTX | X, Y, Z | coordinate |
| `ITRFGround` | newer jobs | X, Y, Z, T (epoch), Realisation | coordinate |
| `Precision` | RTK | Horizontal (DRMS, about 65 %), Vertical (1 sigma), RawHorizontal?, RawVertical? | quality |
| `QualityControl1` | GNSS | satellites, DOPs, RMS in millicycles, positions used, start and end time, monitor status, message age | quality |
| `QualityControl2` | alternative to 3 | ErrorScale, VCVxx, VCVxy, VCVxz, VCVyy, VCVyz, VCVzz (ECEF, 1 sigma), UnitVariance | **covariance** |
| `QualityControl3` | alternative to 2 | SigmaNorth, SigmaEast, SigmaElevation, CovarianceNorthEast, ellipse, UnitVariance | quality |
| `AntennaID`, `ReferenceRecordID` | GNSS | links to `AntennaRecord`, `ReferenceRecord` | meta |
| `LevelData` | levels | LevelMethod, UpperWire?, CentreWire?, LowerWire?, StadiaConstant?, VerticalReading?, HorizontalDistance?, trig-level circles?, NumberOfMeasurements?, StandardDeviation? | raw |
| `Features/Feature/Attribute` | attributes stored | Name, Value, Type | attributes |
| `Stakeout`, `Polar`, `AverageResiduals`, tunnel, scanning and photo children | special work | see the schema | reduced or meta |

GNSS set-up: `GPSEquipmentRecord` (receiver type, serial, firmware; antenna type, serial, measurement method, tape adjustment, horizontal and vertical offset) and `AntennaRecord` (MeasuredHeight, MeasurementType `Raw` or `Corrected`, GPSEquipmentID, ReducedHeight). `ReferenceRecord` names the base. `InitialisationRecord` gives the initialisation.

Coordinate system: `CoordinateSystemRecord` (system, zone and datum names, Trimble IDs, EPSG codes in 6.x), `EllipsoidRecord`, `ProjectionRecord` (Projection + LocalSite with GroundScaleFactor and offsets), `DatumRecord` (NoDatum, ThreeParameter, SevenParameter, GridDatum, RTCMGrid; global frame and its epoch in 6.x), `HorizontalAdjustmentRecord` (plane: origin, translation, rotation, scale = site calibration), `VerticalAdjustmentRecord` (inclined plane and/or `GeoidName`). These can change within a job: the record in force is the last one before the observation.

Linework: `LineRecord`, `ArcRecord`, `PolylineRecord` (StartGrid, then LinePart/ArcPart), plus feature codes in `Code` interpreted by an [FXL library](#field-codes-and-linework-conventions).

Real excerpt ([MicroSurvey STAR*JobXML notes](https://s3.microsurvey.com/support/Knowledgebase/SN_Troubleshooter/StarJobXML.pdf), read 2026-12-24):

```xml
<Point>
  <ID>00000001</ID><Name>1</Name><Code>HUB</Code>
  <SurveyMethod>KeyedIn</SurveyMethod><Classification>Normal</Classification>
  <Grid><North>1000</North><East>1000</East><Elevation>100</Elevation></Grid>
</Point>
```

A keyed-in coordinate in `Reductions`: point 1, code HUB, N 1000 m, E 1000 m, elevation 100 m.

**Real excerpt** of the FieldBook chain (`APT_0321_V3.jxl`, see [tests](#tests-on-real-files); `…` marks elements left out):

```xml
<AtmosphereRecord ID="00000034" TimeStamp="2023-03-21T14:44:38"><Pressure>1014</Pressure><Temperature>16</Temperature>
  <PPM>-3.9908714953821</PPM><ApplyEarthCurvatureCorrection>false</ApplyEarthCurvatureCorrection>
  <ApplyRefractionCorrection>false</ApplyRefractionCorrection><RefractionCoefficient>0.13</RefractionCoefficient>
  <PressureInputMethod>KeyedIn</PressureInputMethod><ApplyPPMToRawDistances>true</ApplyPPMToRawDistances></AtmosphereRecord>
<StationRecord ID="00000035" TimeStamp="2023-03-21T14:44:38"><StationName>4</StationName><TheodoliteHeight>1.115</TheodoliteHeight>
  <InstrumentID>00000029</InstrumentID><AtmosphereID>00000034</AtmosphereID>…<ScaleFactor>1</ScaleFactor>
  <ScaleType>Fixed</ScaleType><StationType>StationSetup</StationType></StationRecord>
<BackBearingRecord ID="00000039" TimeStamp="2023-03-21T14:44:38"><StationRecordID>00000035</StationRecordID>
  <Station>4</Station><BackSight>103</BackSight><Face1HorizontalCircle>90</Face1HorizontalCircle><Face2HorizontalCircle />
  <OrientationCorrection>0</OrientationCorrection><OrientationCorrectionStandardError /></BackBearingRecord>
<TargetRecord ID="00000058" TimeStamp="2023-03-21T14:47:16"><PrismType>CustomPrism</PrismType>
  <PrismConstant>-0.03</PrismConstant><TargetHeight>1.075</TargetHeight>…</TargetRecord>
<PointRecord ID="00000059" TimeStamp="2023-03-21T14:47:16"><Name>3</Name><Code>APT</Code>
  <Method>AverageMeasurements</Method><SurveyMethod>Fix</SurveyMethod><Classification>Normal</Classification><Deleted>false</Deleted>
  <Circle><HorizontalCircle>90.0002394</HorizontalCircle><VerticalCircle>89.7529962</VerticalCircle>
    <EDMDistance>281.14719</EDMDistance><Face>Face1</Face>…</Circle>
  <StationID>00000035</StationID><BackBearingID>00000039</BackBearingID><TargetID>00000058</TargetID>…
  <ComputedGrid><North>4999.9949230102</North><East>781.11411263579</East><Elevation>11.243376672169</Elevation></ComputedGrid></PointRecord>
```

`AverageMeasurements` (method of the point): the shot is a mean of measurements taken by the instrument or the program; how many is not in the excerpt: **unknown**.

Azimuth 90.0002394 + 0 = 90.0002394°. Distance 281.14719 × (1 - 3.9909·10⁻⁶) - 0.03 = 281.11607 m. From station 4 (N 4999.99610, E 500.00066, elevation 9.99148 in `Reductions`): N 4999.9949, E 781.1141, elevation 9.99148 + 281.11607 × cos 89.7529962° + 1.115 - 1.075 = 11.2434, as in `ComputedGrid`. The backsight has no face 2 reading here: the element is empty.

**The rules above for ppm, prism constant and orientation are proven by this file** (curvature, refraction and scale are not: the flags are false and the scale is 1): for all 197 shots with a distance they give Trimble's horizontal distance and elevation to 0.1 mm; without the prism constant (-0.030 or -0.035 m in this file) they miss by about that amount, without the ppm by up to 1.8 mm. For face 2 take 360° - zenith and circle + 180°. Azimuths agree to 0.4" for 90 % and 3" at worst (short sights; backsight orientation is stored per set-up). `SurveyMethod` is `Fix` on total station shots too: tell the kind of a point by its children (`Circle` or `ECEFDeltas`), never by `SurveyMethod`. How `ScaleFactor` other than 1 and the curvature and refraction flags enter Trimble's result was not tested; the formulas are in the stylesheets. Angle precisions are taken as decimal degrees like all angles, `EDMppm` as ppm. The time zone of `TimeStamp` is not stated. Tested only with `ApplyPPMToRawDistances` = `true`, curvature and refraction off and scale 1.

**5. Lost or ambiguous.**
- Records with `<Deleted>true</Deleted>` stay in the file: skip them, keep the count.
- A point name repeats: single readings, an MTA and a check shot can all be point 102. Adjust the single readings only.
- `QualityControl2` and `QualityControl3` are optional in the field settings; when both are absent only `Precision` remains, and its two numbers have different confidence levels.
- With network RTK there may be an `ECEF` position but no base vector.
- The antenna height may be measured to a slant mark; use `ReducedHeight` together with the offsets, not `MeasuredHeight`.
- `SouthAzimuth` and `GridOrientation` change the meaning of azimuths and axes (South Africa and others).
- 5.x to 6.x: many elements added (EPSG codes, ITRFGround, tilt); treat unknown elements as warnings, never as errors.
- TBC can export a JXL as well; Trimble recommends the `.job` itself when TBC reads it ([TBC help](https://help.fieldsystems.trimble.com/tbc/9946.htm), not opened).
- The unit of the VCV values is not stated in the schema; the other lengths are metres, so m². **Proven** with 13 real static vectors: √(VCVxx + VCVyy + VCVzz) = √(Horizontal² + Vertical²) of `Precision`, ratio 1.000 in all (`UnitVariance` was 1 there).

**6. Mapping.** StationRecord → station setup. BackBearingRecord → backsight. PointRecord with Circle → direction, zenith angle, slope distance (face, target, atmosphere by link). LevelData → level observation. ECEFDeltas + QualityControl2 → GNSS vector with covariance. ECEF/WGS84 + precision → GNSS position. Grid with Classification Control → proposed as control coordinate, by the name of the value; let the user confirm (no uncertainty given). Code + Features → point with code and attributes. Line, Arc, Polyline → linework. ImageRecord, ScanningRecord → image, scan (links to files). Tunnel, road, monitoring and stakeout results do not fit: keep as metadata.

**7. Open readers.** [jxl2txt](https://pypi.org/project/jxl2txt/) (Python; applies Trimble stylesheets; not opened). [joddla](https://github.com/davidpettersson/joddla) (JXL points to DXF, Apache 2.0; code not opened). [KubaSzostak/JobXML](https://github.com/KubaSzostak/JobXML) (C#, MIT; code not opened). No complete open reader found.

**8. Samples.** Three real files in open projects, parsed, see [tests](#tests-on-real-files): [JXL-to-GSI](https://github.com/vargiattila/JXL-to-GSI) (GPL-3.0; total station), [KubaSzostak/JobXML](https://github.com/KubaSzostak/JobXML) (MIT; RTK and static GNSS), [joddla](https://github.com/davidpettersson/joddla) (Apache 2.0; coordinates only). Still missing: resections, rounds records, offsets, levels.

**9. Sources.** The links above, read 2026-12-24 unless marked.

## Trimble .job, DC v10, other Access exports, TDEF

**Verdict:** `.job` closed: use export "JobXML". DC partly specified. Access exports specified by their stylesheets.

**1.** `.job` is the database of Survey Controller and Access; `.dc` the older Trimble data collector text file (v10.0, v10.7; also "SC Exchange", which adds the raw data for transfer between controllers). [Access 2026.20](https://help.fieldsystems.trimble.com/trimble-access/latest/en/job-export-file-formats.htm) (read 2026-12-24) exports among others: CSV with attributes, DXF, shapefiles, GDM area, GDM job, JobXML, LAS, M5 coordinates, SC Exchange, SDR33 DC, Trimble DC v10.7, comma delimited CSV/TXT.

**2.** `.job`: no public specification found; its layout is **unknown**. DC: no public specification found; the predefined DC stylesheet ships with Access and is not on the public page. Access exports are XSLT stylesheets over JobXML, so [each public one](https://help.fieldsystems.trimble.com/trimble-access/latest/en/downloads-stylesheets.htm) is an exact, freely usable definition of its output: Carlson RW5, TDS RW5, FBK, GDM job, M5 observations, DiNi elevations, Nikon raw, STAR*NET traverse, SDMS, KOF, LandXML, GNSS Vector Exchange, Trimble Data Exchange Format (TDEF; its stylesheet was not laid out here, so order and units of its vectors and covariances are not checked).

**3-5.** DC: text, fixed columns, related to the SDR layout (a TSC1 could act as an SDR33, says [Maptek](https://help.maptek.com/vulcan/2026/topics/Appendices/Survey_Appendix_C/Appendices_SOKKIA.HTM)); record types above the SDR set **unknown**. No DC reader should be written from this entry.

**6.** As JobXML after conversion. **Lawful way in:** open the job in Trimble Access or TBC and export JobXML; that keeps raw circles, distances, atmosphere, vectors and covariance. SC Exchange and DC keep raw data too, but have no public layout. CSV, DXF, SHP and M5 coordinates lose the observations.

**7-8.** No open reader, no public licensed sample found. **9.** Links above, read 2026-12-24.

## Leica GSI-8 and GSI-16

**Verdict:** specified here

**1. Name, maker, versions.** Geo Serial Interface, Wild/Leica. GSI-8 (8 data characters per word) and GSI-16 (16 characters). Extension `.gsi`, also `.raw`, `.txt`. Written by TPS100/300/700/1000/1100 instruments, by newer Leica instruments and software through format files, by DNA levels, and by GeoMax. Read by nearly every package.

**2. Specification.** Public: Leica *GSI Online* manual for TPS and DNA ([mirror, Univ. Lisbon](https://fenix.ciencias.ulisboa.pt/downloadFile/281612415671916/gsi_manual.pdf)) and the [word table of Total Open Station](https://totalopenstation-beta-doc.readthedocs.io/en/latest/_sources/input_formats/if_leica_gsi.rst.txt) (both read 2026-12-24). The Leica manual was read in the Lisbon copy only: not checked against the publisher's copy; the word table and the real files are the second witness. No restriction on readers found.

**3. Container.** ASCII, one block per line; CR, CR LF and LF alone all occur in real files, also several CR in a row. A block is a run of words separated by one blank. A GSI-16 line usually begins with `*`: strip it (all 343 lines of a real GSI-16 file have it); decide the width by the word length, not by the asterisk.

| Position | GSI-8 | GSI-16 | Meaning |
|---|---|---|---|
| Word index | 1-2 (3) | 1-2 (3) | two digits; a third digit for 3-digit indexes such as 531 |
| Info | 3-6 | 3-6 | see below; in words 11 and 41 positions 3-6 hold the running block number |
| Sign | 7 | 7 | `+` or `-` |
| Data | 8-15 | 8-23 | right-justified, filled with zeros |
| Separator | 16 | 24 | blank |

| Position | Values |
|---|---|
| 4 (angles) | 0 tilt compensation (automatic index) off; 1 and 3 operating |
| 5 (measured data) | 0 original measured value; 1 typed in; 2 measured, horizontal correction on; 3 measured, horizontal correction off; 4 result of a special function |
| 6 (unit) | 0 metre, last digit 1 mm; 1 foot, last digit 1/1000 ft; 2 gon (400); 3 degrees decimal; 4 degrees sexagesimal; 5 mil (6400); 6 metre, 1/10 mm; 7 foot, 1/10000 ft; 8 metre, 1/100 mm |

`.` in an info position means "no information". The data is an integer; the unit code places the decimal point: divide by 10³ (0, 1), 10⁴ (6, 7), 10⁵ (8). Angles have five decimals, mil angles four: `17920860` with unit 2 is 179.20860 gon; sexagesimal is `DDDMMSSs`: `08748240` with unit 4 is 87°48'24.0". (The table in one source prints 179.086 for the first; the digits say 179.2086.) The unit is given word by word, so a file may mix units. The foot is not named as US survey or international: ask.

**4. Words.** Every measured line starts with 11, every code line with 41.

| WI | Content | Class |
|---|---|---|
| 11 | Point number (positions 3-6 block number) | meta |
| 12, 13 | Instrument serial number, instrument type | meta |
| 16 | Station point number | meta |
| 17, 18, 19 | Date DDMMYYYY; year, second; month, day, hour, minute | meta |
| 21 | Horizontal circle reading | **raw** |
| 22 | Vertical angle (zenith by default; the instrument can be set to horizon or percent, and the file does not tell) | **raw** |
| 25 | Horizontal circle difference Hz0 - Hz | reduced |
| 31 | Slope distance | **raw, but with ppm and prism constant applied** (see 5) |
| 32, 33 | Horizontal distance, height difference | reduced |
| 41 | Code number (block type "code") | code |
| 42-49 | Information 1-8 of the code block | attributes |
| 51 | ppm and prism constant in mm: two signed values in one data field (`+0220+002`; in GSI-16 `+000000000017+000`, so take the last four characters as sign and constant) | meta |
| 52, 53 | Number of measurements and standard deviation; signal strength | quality |
| 58 | Prism constant, last digit 1/10 mm (`58..16+00000020` = 2 mm) | meta |
| 59 | ppm (`59..16+02200000` = 220) | meta |
| 71-79 | Remarks 1-9 (71 is usually the point code) | attributes |
| 81, 82, 83 | Target **easting, northing**, elevation | coordinate |
| 84, 85, 86 | Station easting, northing, elevation | coordinate |
| 87, 88 | Reflector height, instrument height | raw |
| 531, 538 | Air pressure; refraction coefficient | meta |
| 560, 561, 562 | Time hhmmss; date mmdd; year | meta |
| 590-595 | Software versions | meta |
| 913, 914 | Job, operator | meta |

Digital levels (DNA) use the same word structure with 32 for the distance, 83 for the height and 3-digit words in the 300 range for the staff readings; see [Digital level files](#digital-level-files).

Excerpt ([Carlson manual](https://files.carlsonsw.com/mirror/manuals/Carlson_2022/source/Survey/Survey/EditProcess_Raw_Data_File/EditProcess_Raw_Data_File.htm), read 2026-12-24; lines re-joined):

```text
410001+000000SB 42....+00000000 43....+00000000 44....+00000000 45....+00000000
110002+00000002 21.124+35959590 22.104+08748240 31...1+00000000 51..0.+0012+000
110004+00000004 21.124+00420390 22.104+08702570 31...1+00168234 51..0.+0012+000
```

- Line 1: code block 1, code `SB`, four empty information words.
- Line 3: block 4, point 4. `21.124`: compensator on (1), horizontal correction on (2), sexagesimal (4); digits `00420390` split as DDD MM SS s = 004°20'39.0". `22.104`: as measured (0): 087°02'57.0" zenith. `31...1`: feet, 1/1000: 168.234 ft. `51..0.`: ppm +12, prism constant 0 mm.

**5. Lost or ambiguous.**
- **No header.** Vertical angle type, foot type, coordinate system and scale are not recorded.
- Slope distance word 31 is what the instrument displays, that is with ppm and prism constant applied (common practice; the sources read do not say it, and the test files have a constant of 0 or no word 32 to compare: **not proven**). Words 51, 58, 59 are then a record, not an instruction.
- The recording mask decides what exists: a file with only 11, 81, 82, 83 has no observations.
- Station setup is not a record of its own. Station data comes from 84-88, from word 16, or from code blocks by the user's own convention. The importer must let the user map code numbers.
- Which shot is the backsight is not marked. Face 2 is seen only from a zenith angle above 180° (200 gon); word 32 stays positive there (nine such shots in a real file).
- A station usually appears as a line of its own (Total Open Station describes the same pattern): point name of the station in 11, orientation in 25, coordinates in 84-86, heights in 87, 88, without 21, 22, 31 (real file, `STAZLIB3`).
- 8 characters cut long point names.

**6. Mapping.** 11 + 21, 22, 31 → direction, zenith angle, slope distance. 84-86, 88 → station setup. 87 → target height. 81-83 → point; 41-49 and 71-79 → code, attributes, linework commands. 51, 58, 59, 531, 538 → metadata. Backsight: by rule or question.

**7. Open readers.** [Total Open Station](https://github.com/totalopenstation/totalopenstation) (Python, GPL; reads and documents GSI). [mjf2gsi8](https://github.com/pas-by/mjf2gsi8) writes GSI-8 (Java).

**8. Samples.** Total Open Station carries GSI samples in its `sample_data` folder (GPL project); three were parsed, see [tests](#tests-on-real-files). The Leica manual prints blocks.

**9. Sources.** Links above, read 2026-12-24.

## Other Leica: DBX, HeXML, Format Manager output, IDEX

**Verdict:** DBX closed: use export HeXML or GSI-16 through a format file. HeXML partly specified. Format Manager output has no fixed layout. IDEX partly specified in Leica's older manuals, not read here.

**1.** `DBX` is the job database of System 1200, Viva and Captivate (a folder of files with one job name; extensions `.X00` and following are reported by users; no Leica page read names them: **unknown**). HeXML is Leica's extension of LandXML. **Format Manager** `*.FRT` files (`*.XSL` for newer HeXML-based exports) define a customer's own text output. IDEX is an older Leica text exchange format.

**2.** DBX: no published layout found. HeXML: a [Leica instrument manual](https://www.manualslib.com/manual/1512949/Leica-Ts03.html?page=166) (search extract read 2026-12-24, page not opened) calls it LandXML with added information; no public schema was found. Format files: [GSI Format Manager manual](https://fenix.ciencias.ulisboa.pt/downloadFile/1688987299228279/GSIFormatManagerManual.pdf) (read 2026-12-24).

**3-4.** HeXML: read it as LandXML 1.2 (see [03](03-exchange-and-cad.md)) and keep every element in the Hexagon namespace as unmapped metadata. Text made through a format file can look like anything: the user must give the `.FRT`/`.XSL` or a column description.

**5.** Ask for these settings of the export: whether raw observations are included, both faces or means, and GNSS covariance. Plain ASCII exports usually hold coordinates only.

**6. Lawful way in, best first:** (a) from Captivate or Infinity, HeXML/LandXML with observations; (b) GSI-16 with words 21, 22, 31, 51, 87, 88 (raw circle readings, slope distance, ppm and prism constant, heights); (c) RINEX for raw GNSS. Menu names differ by version and were not looked up.

**IDEX** (*Independent Data Exchange Format*), point by point: 1, versions: not found. 2: no public layout found (searched 2026-12-24); [FME's page](https://docs.safe.com/fme/2018.1/html/FME_Desktop_Documentation/FME_ReadersWriters/idex/idex.htm) names only the parts DATABASE, CODES, ATTRIBUTES and THEMINFO and assumes the reader knows the format. 3 to 6: **unknown** without a layout. 7: FME (commercial); no open reader found. 8: no sample found. Way in: GSI-16 or HeXML.

**7-8.** No open DBX reader found; no public DBX sample looked for, since the layout is closed. **9.** Links above.

## Topcon GTS-7 and GTS-7+ raw

**Verdict:** specified here

**1. Name, maker, versions.** Topcon. Text written by GTS-700/GPT-7000 instruments, TopSURV, MAGNET and Topcon Link. GTS-7+ adds calculated coordinates of side shots. Extensions are not named in the sources read (`.gt7`, `.gts`, `.raw` are met): recognise the file by its first line and record words. Read by Topcon tools, Carlson, Vulcan and others.

**2. Specification.** Public: [Topcon Link Reference Manual, P/N 7010-0522, appendix C, pp. C-6 to C-9; a copy on a USDA server, not from the issuer](https://infosys.ars.usda.gov/svn/code/spare_parts/linear_rail/RTK_GPS/Documentation/TpcnLnk_rm.pdf) and [Maptek's description](https://help.maptek.com/vulcan/2026/topics/Appendices/Survey_Appendix_C/Appendices_TOPCON.HTM) (both read 2026-12-24). No restriction on readers stated.

**3. Container.** ASCII lines. Columns 1-8 hold the record word, from column 9 the fields, separated by commas. Parse tolerantly: word, white space, rest. Angles are packed `DDD.MMSSs` when the unit is degrees (`322.33160` = 322°33'16.0") and may be negative; decimal gon when it is gon. `UNITS` declares metre or feet and degree or gon; which foot is not said. No coordinate system.

**4. Records.**

| Word | Fields | Class |
|---|---|---|
| `GTS-700` (or the writer's name, e.g. `TTools v1.0`) | version; first line | meta |
| JOB | job name, description | meta |
| DATE | date, time | meta |
| NAME | surveyor | meta |
| INST | instrument ID | meta |
| UNITS | `M` or `F` (metre, feet), `D` or `G` (degree, gon) | meta |
| SCALE | grid factor, scale factor, elevation | meta |
| ATMOS (`TEMP` in one printed sample) | temperature, pressure | meta |
| STN | point, instrument height, station ID (code) | raw height |
| XYZ | easting, northing, elevation by the text; **northing, easting, elevation in the sample** (see 5) | coordinate |
| BKB | backsight point, backsight bearing, backsight circle angle | bearing reduced, angle raw |
| BS | point [, target height] | raw height |
| FS | point, target height, code [, string number] | raw height, code |
| SS | point, target height, code [, string number] | raw height, code |
| CTL | control code [, code 2 [, string 2]] | linework |
| HV | horizontal angle, zenith angle | **raw** |
| SD | horizontal angle, zenith angle, slope distance | **raw** |
| HD | horizontal angle, horizontal distance, vertical distance | reduced |
| OFFSET | radial, tangential, vertical offset | raw |
| NOTE | comment | meta |

Order rules: XYZ after STN gives the station's coordinates; BKB follows STN (or its XYZ); CTL follows its FS or SS; HV, SD or HD must follow a BS, FS or SS (after CTL); OFFSET follows an SD or HD. In GTS-7+ (and in Topcon Link output) an XYZ after an SD gives the coordinates of the point just measured.

Excerpt (Topcon manual, p. C-8):

```text
STN  ST1-1,1.52000,STAT
BKB  MARK1,0.0000,142.33160
XYZ  10.03300,9.97500,-0.95900
BS   MARK1,1.60000
SD   142.33160,97.20510,4.85400
SS   ST2-1,1.60000,STAT
SD   74.07150,100.10080,3.78000
XYZ  14.87400,10.62500,-1.00500
```

Station `ST1-1`, instrument height 1.520, code `STAT`. Backsight `MARK1`, bearing 0, circle 142°33'16.0". Backsight shot, target 1.600: circle 142°33'16.0", zenith 97°20'51.0", slope distance 4.854. Side shot `ST2-1`: circle 74°07'15.0", zenith 100°10'08.0", 3.780 m; its position **N 14.874, E 10.625**, elevation -1.005. The XYZ after this BKB is the position of `MARK1` (N 10.033, E 9.975), not of the station: **an XYZ belongs to the point named last**. The manual's Topcon XML sample holds the same job with named axes: `ST2-1` has Northing 48.79921 ft = 14.8740 m and Easting 34.85892 ft = 10.6250 m, so **Topcon Link writes northing first**. Second proof: the manual lists ST1-1 at N 13.856, E 7.047, and the azimuth from there to N 10.033, E 9.975 is 142°33', equal to the circle reading; with the axes swapped it is not. The side shot confirms it: 3.780 m at zenith 100°10'08" and azimuth 74°07'15" from ST1-1 (elevation -0.258) gives 14.8740, 10.6256, -1.0054, as printed. The circle is already an azimuth here, although BKB prints the bearing 0: **check whether the circle or the bearing in BKB fits the coordinates before turning anything.**

**5. Lost or ambiguous.**
- **The manual's first sample (p. C-7) is shifted by one line**: the word column and the value column are out of step, because the first line has no value. Do not write a test from it.
- **Conflicting axis order**: both descriptions say easting, northing, but the manual's own sample writes northing first (proofs above). Files of Topcon Link (first line `TTools`) are settled: northing first. For any other writer run this test on each file:
  1. Take a station with an XYZ and two or more points sighted from it that have an XYZ of their own **not calculated from these readings** (an XYZ after an SD is calculated by the writer, and tests only the writer's own order; that is enough here).
  2. For each pair compute the clockwise angle from the readings, a = HA2 - HA1, and from the coordinates with the first value as north, b = azimuth 2 - azimuth 1 (modulo a full circle).
  3. b = a within 0.1° (or what the distances allow): northing first. b = -a: easting first. The orientation of the circle does not matter.
  4. Not conclusive when a is within 1° of 0 or 180°, when fewer than two such points exist, or when pairs disagree. Then import the readings, keep the XYZ values as text, and ask the user for the order; do not guess.
  On the printed job (ST1-1 to MARK1 and ST2-1) a = 291.566°, b = 291.566°; with the axes swapped b = 68.434°.
- Face is seen only from the zenith angle. No ppm or prism constant record: whether the distance is corrected is **unknown** from the file; ask, or take it as corrected by the instrument.
- No standard deviations, no covariance, no GNSS.

**6. Mapping.** STN → station setup; BKB → backsight; HV/SD → direction, zenith, slope distance with target height from BS/FS/SS; HD → reduced observation; XYZ → coordinate; code, string number, CTL → code and linework; SCALE, ATMOS, INST → metadata.

**7-8.** No open reader confirmed. The manual prints a full job (C-7 to C-9). No real file was found: searched 2026-12-24 by record words on the web and in public repositories; Total Open Station has only GTS-6 files. Test so far: the printed excerpt by arithmetic. **9.** Links above.

## Topcon GTS-6 / FC-5 raw

**Verdict:** partly specified

**1-2.** Older Topcon string format from GTS-6 instruments and FC-4/FC-5 collectors. The Topcon Link manual prints a sample (p. C-5) and refers to a "GTS-6 interface manual" that was not found in public. **3.** ASCII without fixed lines: records run on, are marked by a lead character and `_` separators, and are wrapped in serial transfer into blocks: STX, 128 characters, one digit block number (0-9, repeating), three digits block check, ETX. **The check is the XOR of the 128 characters and the block digit, written in decimal** (worked out from a real GTS-229 file: right for the 7 blocks tested). Remove the frame and join the 128-character parts before parsing: records run across blocks.

**4.** From the printed sample:

```text
_'MARK_(STAT_)1.52000_+ST1_ W+000049020m09757060-03726440d+0000138560...***+0000+000000_*STAT_,1.60000
_+1_ ?+00003448m0781803+0910223d+00003376***+00+00000_*TREE_,1.60000
```

| Mark | Meaning (inferred by comparing with the same job in GTS-7 on pp. C-7, C-8) |
|---|---|
| `'` | station point name |
| `(` | station code |
| `)` | instrument height |
| `+` after `_` | observed point name |
| `?` | reading: slope distance ±8 digits in 1/1000 (`+00003448` = 3.448), `m` unit, zenith DDDMMSS (`0781803` = 78°18'03"), horizontal ±DDDMMSS (`+0910223` = 91°02'23"), `d` unit, horizontal distance ±8 digits (3.376), one character (`d` in this print, `t` in a real file), `**`, two signed groups, meaning **unknown**. The horizontal unit `g` means gon with four decimals (`m0970930+1317260g` = 97.0930, 131.7260); zenith and horizontal then have no sexagesimal digits |
| `W` | the same with more digits: distance ±9 digits in 1/10000 (`+000049020` = 4.9020), zenith and horizontal with tenths of seconds, horizontal and vertical distance ±10 digits in 1/10000 |
| `*` | point code |
| `,` | target height |

Slope distance and angles are raw; horizontal and vertical distance reduced. Real excerpt (GTS-229, frame removed): `_+1_ ?+00043575m0970930+1317260g+00043530t**+00+00111_*_,1.500`: point 1, slope 43.575 m, zenith 97.0930 gon, circle 131.7260 gon, horizontal 43.530 m (= 43.575 × sin 97.0930 gon), no code, target 1.500. The last group changes from shot to shot between 99 and 111, so it is not a ppm setting.

Missing: 1, versions and extension: not named in the Topcon Link manual. 2, terms and full layout: only in the GTS-6 interface manual, not found in public. 3, units: only the marks `m`, `d`, `g` inside the readings; foot marks **unknown**; no coordinate system.

**5.** Other lead characters exist and are unknown here. **6.** As GTS-7. **7.** None confirmed. **8.** `topcon_gts_229` of Total Open Station, see [tests](#tests-on-real-files). **Better way:** export GTS-7 or LandXML from Topcon Link or MAGNET. **9.** As above.

## Topcon TopSURV .tsj, MAGNET .mjf, Topcon XML

**Verdict:** `.tsj` closed: use export GTS-7 or LandXML. `.mjf` partly specified. Topcon XML partly specified.

**1.** `.tsj` TopSURV job; `.mjf` MAGNET Field job; Topcon XML from Topcon Link/TopSURV. **2.** No published layout for the two job files. An open project shows that [an `.mjf` file is a SQLite 3 database](https://github.com/pas-by/mjf2gsi8/blob/master/gtTsRaw.java) (read 2026-12-24; made with a GT-1000), so its tables can be listed with any SQLite tool; the schema is unpublished and may change. Tables used by that project: `tblTsOccups` (keyTsOccupations, fkeySoPoint, InstrumentHt), `tblSoPoints` (keySoPoint, Name), `tblTsShots` (fkeyTsOccupations, fkeyTargetStation, HAngle, VAngle, SDistance, TargetAntHeight), `tblCodesToPts`, `tblCodeDefs`. Angles are not sexagesimal (the project converts them); it **adds the prism constant itself**, so SDistance seems to be without it. Units and other tables: **unknown**. `.tsj` layout **unknown**.

**3.** `.mjf`: SQLite, units and coordinate system **unknown** (schema unpublished). `.tsj`: **unknown**. Topcon XML: XML 1.0 text, units named by its two indicators, no coordinate system.

**4. Topcon XML** (sample on pp. C-9 to C-11 of the Topcon Link manual): root `data`; `Point` {PointNumber, Code, Northing, Easting, Height}; `Project` {JobName, DistanceUnitIndicator (`Feet`), AngleUnitIndicator (`DMS`), GridFactor, Scale, Elevation}; `Station` {StationPoint, StationCode, InstrumentHeight, `Observation`*, `BacksightPoint`}. `Observation` {AngleUnitIndicator, DistanceUnitIndicator, PointNumber, Code1, ObsType (`Backsight`, `Shotsight`), PrismHeight, HorizontalAngle, SlopeDistance, HorizontalDistance, VerticalAngle, VerticalDistance, and for some points Northing, Easting, Height}. `BacksightPoint` {PointNumber, BacksightBearing, Code1, BacksightAngle, coordinates}. Angles packed `DDD.MMSSs`. HorizontalAngle, VerticalAngle and SlopeDistance are raw, the other distances reduced. `Feet` is the **international foot** in the sample (4.902 m in the GTS-7 print of the same shot is 16.08268 ft). Other values of the two unit indicators are **unknown**. HorizontalAngle may be negative. VerticalDistance is slope distance × cos(zenith angle), without the two heights. A point may have no coordinates. The manual is read from a copy on a USDA server, not from Topcon. No schema was found, so other elements may exist.

**5.** Prism constant, ppm and standard deviations are absent from the XML sample. **6.** As GTS-7. **Lawful way in:** in MAGNET Field, MAGNET Office or Topcon Link export GTS-7 (raw angles and distances) or LandXML; for GNSS vectors GTS-7 is not enough. **7.** mjf2gsi8 (Java, reads station and angle tables; licence not checked). **8.** None confirmed. **9.** Links above.

## Sokkia SDR20 / SDR2x and SDR33

**Verdict:** specified here

**1. Name, maker, versions.** Sokkia (earlier Lietz) Electronic Field Book formats. `SDR2x` (version text `SDR20 V03-05`, 4-digit numeric point numbers; written by SDR2, 20, 22, 24 and by an SDR33 job set to "Numeric (4)") and `SDR33` (`SDR33 V04-xx`, 16-column alphanumeric point names, 14 used). Extensions `.sdr`, `.raw`, `.dat`, `.txt`. Also written by Sokkia SET instruments and by Nikon/Spectra instruments ("SDR2x", "SDR33" download) and by Trimble Access ("SDR33 DC" export). Read by nearly every office package.

**2. Specification.** Public in effect: *Interfacing with the SOKKIA SDR Electronic Field Book, Software Version 04-04.xx*, Sokkia Technology, October 1999, mirrored in an [open project](https://github.com/Geo-Linux-Calculations/sokkia_sdr33_manual) (read 2026-12-24; not checked against the publisher's copy, but against real files). The document exists to let others write receiving programs; it states no licence restriction, only that Sokkia may change the layout. No patent or SDK terms found. The Nikon variant is in the [NPL-322+ manual, pp. 165-171](https://shop.frontierprecision.com/wp-content/uploads/2025/07/C273_En5_TotalStationNPL-322.pdf).

**3. Container.** ASCII 0x20-0x7F, fixed columns, one record per line, CR LF. A serial capture may start with a line `STX` (0x02) and end with `ETX` (0x03) + 5 digits: the sum of all data bytes including trailing spaces, without CR, LF, STX and ETX, modulo 65536; `00000` means "not checked". This rule is **not proven**: the one real file with an ETX line stores 58903, but its bytes give 52909 (it was probably trimmed later). Do not reject a file for a wrong sum. Files saved to disk often lack both. Trailing spaces may be cut: pad every line to its full length before slicing.

- Columns 1-2: type code. Columns 3-4: derivation code (where the value came from).
- Integer field: digits with leading zeros; all spaces = null. Real field: left-justified, optional minus, padded with spaces; all spaces = null (Nikon also writes the literal `<null>`); all `9` without a point = infinite, grades only. Text field: left-justified; all spaces = empty.
- **Units come from the 00 record.** Angle: 1 degrees, 2 gon, 3 mil (6400) (the Nikon manual gives 4 for mil: accept both). Distance: 1 metre, 2 foot. Pressure: 1 mmHg, 2 inHg, 3 mbar. Temperature: 1 °C, 2 °F. Coordinate option: 1 N-E-Elev, 2 E-N-Elev.
- **Which foot?** Header value 2 cannot tell. A note `13DU3:US Feet:` directly after the header means US survey feet (`13DU1:Meters:`, `13DU2:Feet:` also exist). Without it "feet" means international feet by the document, but older writers did not know the note: ask the user.
- **Angles are decimal degrees, not DDD.MMSS**: 4 decimals in SDR2x (0.36" resolution), 8 in SDR33.
- The coordinate option is a display and prompt choice. The layout tables always put northing before easting; confirm on a known point when a non-Sokkia writer made the file.
- No datum, zone, epoch or geoid in total station jobs. The scale factor is in record 06. Record 97 can name a transformation file and a datum/zone as free text.

**4. Record types.** Every field follows the previous one without a gap, starting at column 5. Widths: `P` point name 4 (SDR2x) / 16 (SDR33); `R` real 10 / 16; `R16` real 16 in both; `A16` text 16; `I6` integer 6; `O` option 1; `G17` grade 17. Columns for the records that matter most:

| Type | Name | Fields with columns (SDR2x ; SDR33) | Class |
|---|---|---|---|
| 00 | Header | version 5-20; serial 21-24; date time 25-40; angle unit 41; distance unit 42; pressure unit 43; temperature unit 44; coordinate option 45; 46: always `1` in SDR2x, angles left/right option in SDR33 (same columns in both) | meta |
| 01 | Instrument | EDM type 5; EDM description 6-21; EDM serial 22-27; theodolite description 28-43; theodolite serial 44-49; mounting 50; vertical angle option 51; EDM offset 52-61 ; 52-67; reflector offset 62-71 ; 68-83; prism constant in **mm** 72-81 ; 84-99 | meta |
| 02 | Station | point 5-8 ; 5-20; northing 9-18 ; 21-36; easting 19-28 ; 37-52; elevation 29-38 ; 53-68; instrument height 39-48 ; 69-84; description 49-64 ; 85-100 | coordinate + raw height |
| 03 | Target | target height 5-14 ; 5-20 | raw |
| 04 | Collimation | vertical 5-14 ; 5-20; horizontal 15-24 ; 21-36 | meta |
| 05 | Atmosphere | pressure 5-14 ; 5-20; temperature 15-24 ; 21-36 | meta |
| 06 | Scale | scale factor 5-14 ; 5-20 | meta |
| 07 | Back bearing | station 5-8 ; 5-20; backsight 9-12 ; 21-36; azimuth 13-22 ; 37-52; horizontal reading 23-32 ; 53-68 | azimuth reduced, reading raw |
| 08 | Position | point 5-8 ; 5-20; northing 9-18 ; 21-36; easting 19-28 ; 37-52; elevation 29-38 ; 53-68; description 39-54 ; 69-84 | coordinate |
| 09 F1/F2/MD | Observation | from 5-8 ; 5-20; to 9-12 ; 21-36; slope distance 13-22 ; 37-52; vertical reading 23-32 ; 53-68; horizontal reading 33-42 ; 69-84; description 43-58 ; 85-100 | **raw** |
| 09 MC | Corrected observation | same columns; the vertical field is a corrected angle, the horizontal field an **azimuth** | reduced |
| 10 | Job | name 5-20; SDR33 only: point name type 21 (1 = 14 characters), elevation recorded 22, atmospheric correction 23, curvature and refraction 24, refraction constant 25 (1 = 0.14, 2 = 0.20), sea level correction 26 | meta |
| 11 | Reduced | from 5-8 ; 5-20; to 9-12 ; 21-36; azimuth 13-22 ; 37-52; horizontal distance 23-32 ; 53-68; vertical distance 33-42 ; 69-84; description 43-58 ; 85-100 | reduced |
| 12 | Set | station 5-8 ; 5-20; number of points 9-11 ; 21-23; SDR33 only: set number 24-26, bad mark 27 (1 good, 2 bad), return sight 28 (1 no, 2 yes), order 29 (1 = 123..321, 2 = 123..123) | meta |
| 13 | Note | text 5-64 | meta |

Yes/no options are 1 = no, 2 = yes. Vertical angle option: 1 zenith, 2 from horizontal; it applies to F1, F2 and MD readings. Mounting: 1 telescope, 2 standards, 3 not applicable.

Remaining records (field sequence; columns follow from the widths):

| Type | Name | Fields |
|---|---|---|
| 14 RK | GPS instrument (43 columns in both) | model O (1 GSR, 2 manual, 3 Radian); text A16; serial I6; mode O (1 base, 2 rover, 3 receiver, 4 SDR); base period O; DBEN period I3; elevation mask I2; antenna type O; measuring method O (1 slant, 2 vertical); vertical offset mm I3; radius mm I3; raw stored O |
| 15 RK | GPS station | P; N, E, elevation R; offset horizontal distance, angle, height R; antenna height R; A16; quality O; method O |
| 16 RK | GPS observation in polar form | from P; to P; slope distance, vertical angle, horizontal angle, antenna height R; A16; quality O; method O |
| 17 RK | GPS reduced | from P; to P; azimuth, horizontal distance, vertical distance R; A16; quality O; method O |
| 18 RK | GPS position | P; N, E, elevation R; A16; quality O; method O |
| 19 RK | Projection | method O (1 plane); latitude, longitude R16; origin height, N, E, elevation, scale, orientation 1 and 2 R |
| 21 RK | Vertical adjustment | type O (1 inclined plane); origin N, E, height constant R; slope N, slope E R16 |
| 24 KM/KP/NM | GPS position | P; latitude, longitude R16; elevation R; A16 |
| 25 RO | Road station | as 02, then station R, offset R, road name A16 |
| 26 RO | Road position | as 08, then station R, offset R |
| 27 RO | Road check | P; station, offset, elevation, their three deltas R; A16 |
| 28 | Road name | A16; SDR33 adds point name type O |
| 29 | Horizontal alignment start | station, azimuth, N, E R |
| 30 / 31 | Horizontal point / straight | N, E R / azimuth, distance R |
| 32 / 33 | Arc / spiral | distance, radius R |
| 34 | Vertical alignment start | station, elevation R |
| 35 / 36 / 37 | Circular curve / parabola / vertical point | station and elevation of intersection, radius R / the same, length R / station, elevation R |
| 38 | Cross section | station R; left template A16; right template A16 |
| 39 | Template | A16; SDR33 adds point name type O |
| 40 / 41 / 42 | Template offset / grade / side slope | offset, height difference R / grade, distance R / cut grade, fill grade R |
| 44 (V04-03) | Apply superelevation | station R16; left, right G17; left, right widening R16; pivot O (1 left, 2 centre, 3 right) |
| 45 (V04-03) | Define superelevation | start, end station R16 |
| 46 (V04-03) | Template element | grade G17; horizontal, vertical distance, offset, height difference R16; superelevation O; widening O; A16 |
| 47 (V04-03) | Template side slope | cut G17; fill G17 |
| 50 RK | Horizontal adjustment | origin N, E, translation N, E R; rotation R16; scale R16 |
| 57 RK | GPS antenna height | R |
| 60 LV | Level instrument | type O (`A` manual, `B` NA2000/3000); A16; serial I6; stadia factor R |
| 61 LV | Benchmark | P; A16; elevation R |
| 62 LV | Level station | station number I5; backsight P; turning point count I5 |
| 63 LV | Level reading, one wire | P; distance R; middle wire R; A16; station number I5; is backsight I5; is turning point I5; offset R |
| 64 LV | Level reading, three wires | as 63, then upper wire R, lower wire R |
| 65 LV | Level offset | R |
| 66 | GPS raw occupation | P; A16; begin A8, end A8 (HH:MM:SS); epochs I8; rate I5; latitude, longitude R16; height R; method O |
| 96 XF | Latitude/longitude station | P; latitude, longitude R16; height, collection height R; A16; quality O; method O |
| 97 XF | Transformation | file A20; description A20; datum/zone A20; initial coordinates O (0 arbitrary, 1 known) |
| 98 / 99 XF | WGS 84 / local latitude, longitude | P; latitude, longitude R16; height R; A16; quality O; method O |

A `G17` grade is one modifier (0 horizontal, 1 vertical up, 2 vertical down, 3 percent, 4 percent shown as ratio, 5 null) plus 16 columns of value. GPS quality: 1 = total RMS up to 0.025, 2 to 0.050, 3 to 0.100, 4 to 0.250, 5 worse (the document names no unit). GPS method: 1 old position, 2 user input, 3 point position, 4 code differential, 5 float, 6 fixed, 7 static, 8 kinematic. The document's printed byte totals for some GPS and level records do not match its own column tables; the columns win.

Derivation codes: AC arcs, AR areas, AT feature attribute, **AJ adjusted by traverse**, BF building face, CA calculator, CC curvature correction, CG cogo, CJ control job, CL collimation, CO coordinates, **CP correction parameter**, DO distance and offset, **DU distance unit**, D2 distance between points, FC feature code, **F1 / F2 uncorrected face 1 / face 2**, IN inverse, IX intersection, JS job settings, **KI keyed in**, KM / KP kinematic GPS low / high accuracy, LN lines, LV levelling, **MC corrected**, MD multiple distances, NM none, OO output options, OS offset note, PC prism constant, PJ projection, PT pressure and temperature, RE remote elevation, RK real time GPS, RO roading, RS resection, RT road topography, SC set collection, SK static/kinematic, SO setting out, SR slope reduction, SS road surface, ST system time, TA taping, TP topography, TS time stamp, TV traverse, US user sorted codes, XD external, XF transformation. The header derivation may also be ED.

EDM types a parser may meet: 1 manual, 3 SET5A, 4 DT4/5/5A/20, 5 DT5, 6-9 SDM3 series, `:` older SET, `=` newer SET with two-way communication, `N`-`V` Wild T1000 to TC600, `v` Nikon D50, `w` Nikon A series, `g` Geodimeter 400/500, others for Topcon, Pentax, Zeiss and laser finders. The scan of this table is misaligned for the Topcon and Pentax letters: use the text in 6-21 instead.

Annotated excerpt, SDR33 ([Total Open Station](https://tops.iosa.it/2014/03/08/sdr33-format.html), read 2026-12-24):

```text
00NMSDR33 V04-04.02     00-000-00 00:00 211111
10NMJOB3            121111
06NM1.00000000
01NM:SET5F V01-00    020078                      31                                0.00000000
13PCP.C. mm Applied:-30.000
02TP        00000031509.97000000    937.27400000    20.05300000     1.50500000      11
03NM1.60000000
08TP        00000009510.50400000    908.83800000    19.69900000     11
```

- `00`: version `SDR33 V04-04.02`, serial blank, no date, then `2` gon, `1` metre, `1` mmHg, `1` °C, `1` N-E-Elev, `1`.
- `10`: job `JOB3`; long names; elevations recorded; no atmospheric, no curvature and refraction, constant 0.14, no sea level correction.
- `01`: EDM type `:`; `SET5F V01-00`; serial 020078; theodolite text and serial blank; mounting 3; vertical angle 1 (zenith); both offsets null; prism constant field 0.
- `13PC`: **the distances already contain -30 mm**, although the `01` record says 0.
- `02`: station `00000031`, N 509.970, E 937.274, elevation 20.053, instrument height 1.505, description `11`. `03`: target height 1.600. `08`: point `00000009`, N 510.504, E 908.838, elevation 19.699.

Raw observations, SDR2x (from [Carlson's manual](https://files.carlsonsw.com/mirror/manuals/Carlson_2022/source/Survey/Survey/EditProcess_Raw_Data_File/EditProcess_Raw_Data_File.htm), read 2026-12-24):

```text
07TP0001000390.00000000.00000000
09F100010003193.10000092.40416660.00000000MN-SET
```

`07`: from 0001 to 0003, azimuth `90.0000000`, circle reading `0.00000000`. `09F1`: from 0001 to 0003, slope distance `193.100000`, zenith `92.4041666` = 92°24'15", horizontal reading `0.00000000`, code `MN-SET`.

**5. Lost or ambiguous.**
- One job can be sent in different views. If a file has `08TP` or `11` records where `09F1` would be expected, the raw data was not exported: ask for a new download with "Output record views" set to OBS.
- Coordinates sent in POS view are calculated at the moment of sending, so an `08TP` may contain a later station adjustment.
- The order of `12` and the readings differs: in SDR33 files the set record comes before the raw readings; in SDR2x files of V04-02 and later it comes before the MC records only.
- The same point may occur many times. The SDR's own rule: the latest coordinate wins, and a POS view wins over an OBS view. Keep every occurrence.
- Prism constant: `01` field, `13PC` note and instrument setting may disagree. F1 and F2 are "uncorrected", yet `13PC ... Applied` says that the constant is in the distance. Never apply it twice.
- Atmospheric, curvature and refraction, and sea level corrections: SDR2x tells them only in `13CP` notes (`13CPSea level crn: N`), SDR33 in `10` columns 23-26. They concern reduced views; F1/F2 are uncorrected.
- No standard deviation or covariance except the GPS quality class.
- Nikon dialect: `02KI`, `07KI`, `08KI` with a space-separated look in print; observation records appear as `09MC` in its table but as `13F1`/`13F2` in its printed example; the refraction option 1 is given as 0.132. Accept `13F1` and `13F2` with the `09` layout.

**6. Mapping.** 02 + following 07 → station setup and backsight. 03 → target height, valid for all later readings. 09F1/F2/MD → direction, zenith angle, slope distance with face. 12 → direction set. 09MC, 11 → reduced observations, kept but never adjusted with their raw parents. 08KI → control coordinate without uncertainty; 08TP and others → point with code. 08AJ → adjusted coordinate. 14-21, 50, 57 → GNSS setup and calibration metadata; 16/18 → GNSS position with a quality class only. 60-65 → level observations. 28-47 → alignment and templates (design). 01, 04, 05, 06, 10, 13 → metadata. No place in the model: superelevation records.

**7. Open readers.** [Total Open Station](https://github.com/totalopenstation/totalopenstation) (Python, GPL; `TP` coordinate records only, no raw readings). [python-sdr33triangle](https://github.com/Geo-Linux-Calculations/python-sdr33triangle) (Python 2, licence file in the repository; reads 02, 07, 08, 09 with the SDR2x columns above; dormant). No complete reader found.

**8. Samples.** [example.sdr](https://github.com/Geo-Linux-Calculations/python-sdr33triangle/blob/master/example.sdr) in that repository (raw observations). The interface document's chapter 4 prints one SDR2x and one SDR33 job of the same survey. The Nikon manual, pp. 170-171, prints an SDR2x raw and a coordinate file.

**9. Sources.** All links above, read 2026-12-24, plus [MicroSurvey: SDR20 vs SDR33](https://helpdesk.microsurvey.com/article/74-sdr-20-vs-sdr-33-format).

## Carlson RW5, TDS / Survey Pro RAW and RW5, FieldGenius RAW

**Verdict:** specified here

**1. Name, maker, versions.** The record language comes from Tripod Data Systems (TDS, now Trimble/Spectra). Dialects: **TDS / Survey Pro** `.raw`, `.rw5`; **Carlson** SurvCE, SurvPC, Survey `.rw5`; **MicroSurvey FieldGenius** `.raw`. Trimble Access can write both a Carlson and a TDS file. Read by Carlson Survey, STAR*NET, MicroSurvey CAD, TBC and others. How common it is was not researched.

**2. Specification.** Public: [Carlson manual, "Format of the raw data file"](https://files.carlsonsw.com/mirror/manuals/Carlson_2022/source/Survey/Survey/EditProcess_Raw_Data_File/EditProcess_Raw_Data_File.htm); the [TDS record list](https://totalopenstation-beta-doc.readthedocs.io/en/latest/_sources/input_formats/tds.rst.txt) kept by Total Open Station; [FieldGenius record types](https://s3.microsurvey.com/fieldgenius/Help/Content/Raw_File_Record_Types.htm); Trimble's [Carlson RW5 stylesheet](https://help.fieldsystems.trimble.com/trimble-access-downloads/Stylesheets/GeneralSurvey/Carlson%20RW5%20file.xsl) (all read 2026-12-24). Carlson's own [PDF "Raw File Records 3.03"](https://web.carlsonsw.com/files/knowledgebase/kbase_attach/223/Raw%20File%20Records_3.03.pdf) exists but refused automated reading (403): a person should open it. No restriction on readers found.

**3. Container.** ASCII, one record per line. Grammar:

```text
line    = record | comment
record  = TYPE *( "," field )
field   = HEADER value          HEADER = 2 characters; "N " and "E " include the blank
last    = ",--" free text       (description; may itself contain commas)
comment = "--" free text
```

Split at commas only up to the first `,--`; everything after it is the description. A value follows its header without a separator. Field order should not be relied on. One published example has two records on one line (`BK,... LS,...`): accept it with a warning.

- **Angles are packed `DDD.MMSSss`** (`86.0133` = 86°01'33"), also latitude and longitude (`42.214630920` = 42°21'46.30920"). With `AU1` they are gon. A bearing value is `N123.4500W`.
- Units: `MO` field `UN` 0 = feet (international), 1 = metre, 2 = US survey feet. Trimble's stylesheet notes that Carlson's documentation of the time listed only 0 and 1, so **a `UN0` file may be in US survey feet**.
- GPS ellipsoid heights in Carlson `GPS` records are always **metres**, whatever `UN` says.
- **Latitude and longitude can be decimal degrees.** Carlson and TDS write packed values; a file of a South controller ("Cube-a", `EP`, `BP`, `BL`) writes decimal degrees. Test every file, in this order, until one step decides:
  1. Any value whose minutes or seconds would be 60 or more as packed (`LA45.70582088`: 70 minutes): decimal degrees, for the whole file.
  2. Two points that have both latitude/longitude (`GPS`, `EP`, `BP`) and local coordinates (`--GS`, `GS`, or the `SP` of the same name), 1 m to 10 km apart: compute their distance on the ellipsoid in both readings and divide by the grid distance in metres. The right reading gives 1 within 1 %; the wrong one is off by a factor of up to 2.78 (100/36). Use the median of several pairs; pairs of equal coordinates say nothing.
  3. A vector (`BL`, `G1`) between two positions: its length against the distance in both readings, same rule.
  4. Not conclusive (one position only, or no reading within 1 %, or pairs disagree): import the local coordinates, keep latitude and longitude as text, and ask the user which it is. The writer's name in the comments is only a hint.
  Result on real files: `commented_gs_gt.rw5` packed 1.0002, decimal 0.362: packed. `south_cube_ep_bl_gs.rw5` packed 2.77 to 2.78, decimal 1.0002 on three pairs: decimal; step 1 finds it too.
- Coordinate system: Carlson writes it in comments; TDS writes CS, ES, DT, PJ/PE, HA, VA, ST records.

**4. Records.** Setup and conventional records:

| Type | Fields | Meaning | Class |
|---|---|---|---|
| `JB` | NM name, DT MM-DD-YYYY, TM HH:MM:SS | job | meta |
| `MO` | AD (0 north, 1 south azimuth), UN, SF scale factor, EC (0/1 earth curvature), EO EDM offset (inch), AU (0 degree, 1 gon) | mode; may be repeated when changed | meta |
| `OC` | OP point, `N `, `E `, EL, -- | occupied point | coordinate |
| `BK` | OP, BP back point, BS backsight azimuth, BC back circle reading | backsight | BS reduced, BC raw |
| `LS` | HI instrument height, HR rod height; either may be missing | valid until the next LS | raw |
| `TR`, `SS`, `OB` | OP, FP, one of AZ, BR, AR, AL, DR, DL; one of ZE, VA, CE; one of SD, HD; -- | traverse shot, side shot, observation | AR + ZE + SD raw; AZ, BR, CE, HD reduced |
| `BD`, `BR`, `FD`, `FR` | as `SS` | Carlson sets: backsight direct and reverse, foresight direct and reverse | **raw** |
| `RB`, `RF` | OP, BP or FP, AR, ZE, SD, HR, -- | FieldGenius/TDS repeat backsight, foresight | **raw** |
| `RD` | BD, FD, BV, FV, ZD or ZV, as `set:angle` | TDS repeated directions | raw |
| `MD` | SD `set:distance` | multiple distances | raw |
| `OF` | AR, ZE, SD of the real shot; then lines with ZE, OL, HD, LR or VD | off-centre shot | raw + offset |
| `RE` | OP, FE, ZE, SD, `--Remote elev` | remote elevation | raw |
| `RS` | PN, CR circle reading, ZE, SD | resection sight | raw |
| `SP` | PN, `N `, `E `, EL, -- | stored point | coordinate |
| `AP` | as SP | adjusted point | coordinate |
| `DL` | PN, HD, VD, AZ, -- | point by relative location | reduced |
| `DP` | PN | deleted point | meta |
| `AT` | TN name, TV value | attribute of the preceding point | attribute |
| `FC` | PN, FN | feature code | code |
| `SK`, `SD`, `DE`, `CF`, `SL`, `SR`, `OE` | stakeout reading (as SS); deltas ND, ED, LD; design point; cut sheet; slope staking | stakeout | reduced, SK raw |
| `SU` | GH, DE, SM, DT, TM, LA, LO, angles | sun shot | raw |
| `DZ` | PN, DZ depth; FieldGenius also WE water level, `QA=` quality, `Bat=` battery | depth sounder | raw |
| `NAME` | text | Carlson: starts a named traverse | meta |

AR is the angle right from the backsight circle. BD/FD readings are circle readings (the backsight reads about 0, `BR` about 180); the horizontal angle is foresight minus backsight on the same face.

GNSS records:

| Type | Fields | Class |
|---|---|---|
| Carlson `GPS` | PN, LA, LN (west negative), EL ellipsoid height in metres, -- | position |
| Carlson `--GS` | PN, `N `, `E `, EL, -- (a comment line on purpose) | coordinate (localised grid) |
| Carlson `BP` | base point name, latitude, longitude, height, description | position |
| Carlson `G0`, `G1`, `G2`, `G3` | vector comment; deltas X, Y, Z; variances; covariances (the manual names them without headers; an [open project's test file](https://github.com/OpenRoLand/rw5/tree/master/tests/fixtures) shows `G1,DX,DY,DZ`, `G2,VX,VY,VZ`, `G3,XY,XZ,YZ`; units not stated) | GNSS vector with covariance |
| TDS `BP` | PN, LA, LN, HT, SG setup group | position |
| TDS `AH` | DC, MA measured, ME method, RA reduced to phase centre | raw |
| TDS `BL` | DC, PN, DX, DY, DZ, --, GM, CL, HP, VP | **GNSS vector** |
| TDS `CV` | DC, SV, SC error scale, XX, XY, XZ, YY, YZ, ZZ | **covariance** of the vector |
| TDS `EP` | TM, LA, LN, HT, RH, RV, DH, DV, GM, CL | position + quality |
| TDS `GS`, `GR` | PN, `N `, `E `, EL, -- | coordinate; `GR` adjusted |
| TDS `EQ`, `RX` | receiver and antenna type, serials, offsets; recording file | meta |
| TDS `CS`, `ES`, `DT`, `PJ`, `PE`, `DG`, `ST` | system names; ellipsoid RD, IF; datum shift OX OY OZ LX LY LZ SP(ppm); projection; grid file; site scale | meta |
| TDS `HA`, `VA`, `CT`, `RP` | horizontal and vertical calibration, calibration points and residuals | meta |

Enumerated values of the TDS fields (TDS record list):

| Field | Values |
|---|---|
| DC derivation | 1 base, 2 rover, 3 get base, 4 static. Another program writes the word `ROVER` |
| GM method | 0 unknown, 1 user input, 2 autonomous, 3 RTK float, 4 RTK fixed, 5 copied, 6 code differential, 7 WAAS |
| CL class | 0 unknown, 1 normal, 2 control, 3 as built, 4 check, 5 backsight; 6-10 = 1-5 **deleted** |
| ME antenna height | 0 unknown, 1 true, 2 uncorrected |
| PT point type | 1 control, 2 check, 3 data collection, 4 offset, 5 remote elevation, 6 post-processed, 7 user input |
| PV vertical adjustment | 1 inclined plane, 2 geoid model, 3 combined |
| CO coordinate system | 1 none, 2 scale only, 3 keyed in, 4 from library |
| DA datum | 513 Molodensky, 514 multiple regression, 515 seven parameters, 516 grid, 517 WGS 84 |
| GF flags | bit 0 base, 1 horizontal control, 2 vertical control, 3 control, 4 old map plane origin, 5 base coordinate invalid |
| GO, AO, AF | grid 1 NE, 2 SW, 3 NW, 4 SE; azimuth from 1 north, 2 south; azimuth 0 geodetic, 1 grid |
| DM calibration | 1 none, 2 vertical, 3 horizontal, 4 both, 5 any |
| TP projection | 2049 Albers, 2050 Cassini, 2051 Krovak, 2052 Lambert one parallel, 2053 Mercator, 2054 New Zealand map grid, 2055 oblique conformal conic, 2056 oblique Mercator (azimuth), 2057 oblique stereographic, 2058 plane, 2059 stereographic, 2060 RD, 2062 transverse Mercator, 2063 UK national grid, 2064 Denmark, 2065 Hungarian EOV, 2066 Lambert two parallels, 2067 oblique Mercator (two points), 2068 double stereographic, 2069 grid |
| OD, CF | offset 0 centre, 1 right, 2 left; 0 cut, 1 fill |

In `EP`, RH and RV are horizontal and vertical RMS, DH and DV the HDOP and VDOP; TM is `HHMMSS`, in `JB` `HH:MM:SS`. In `SU` it is decimal hours UTC.

Excerpt (Carlson manual):

```text
OC,OP1,N 5000.00000,E 5000.00000,EL100.000,--CP
BK,OP1,BP2,BS315.0000,BC0.0044
LS,HI5.000000,HR6.000000
BD,OP1,FP2,AR0.0055,ZE86.0126,SD10.320000,--CP
BR,OP1,FP2,AR180.0037,ZE273.5826,SD10.315000,--CP
FD,OP1,FP3,AR57.1630,ZE89.4305,SD7.393000,--CP
FR,OP1,FP3,AR237.1612,ZE270.1548,SD7.395000,--CP
GPS,PN701,LA42.214630920,LN-71.081409184,EL-21.8459,--C
```

Point 1 at N 5000, E 5000, elevation 100. Backsight 2 at azimuth 315°00'00", circle 0°00'44". HI 5.0, rod 6.0. Direct backsight: 0°00'55", zenith 86°01'26", 10.320. Reverse: 180°00'37", 273°58'26". Foresight 3 direct 57°16'30", reverse 237°16'12". The turned angle is 57°15'35" both ways, on each face. The GPS point: latitude 42°21'46.3092" N, longitude 71°08'14.09184" W, ellipsoid height -21.8459 m.

**5. Lost or ambiguous.**
- **Prism constant and ppm** have no field. Trimble's export adds the comments `--P.C. mm Applied: -34.0` and `--Atmosphere Correction Applied: 12.0ppm`. Without such a comment take the distance as corrected in the collector and tell the user.
- `EC1` states a setting of the reduction, not that the zenith angle was changed.
- **GPS heights** may refer to the phase centre or to the antenna reference point, depending on the receiver make (Carlson's own note). HR is then the antenna height.
- **A record behind `--` may be data that the writer switched off**: a real file holds `--SS`, `--LS`, `--SP` and `--JB` lines, and `--SP104` repeats a point with other elevations. Keep them as comments, never import them silently.
- `BS` may be empty (`BK,OP104,BP103,BS,BC0.0000`): compute the azimuth from the coordinates.
- Leica's converter writes `N 16556174.237` and `EL 16.404` with a blank after the header: trim every value. Blank lines occur.
- `BR` is a record type (backsight reverse), a field header (bearing) and, in older files, both on one line. `SD`, `DE`, `DT`, `BP`, `OF` are likewise both record types and headers: decide by position.
- The BP record is the base receiver, but the `BP` header is the back point.
- Carlson keeps localisation, geoid and projection in comments: preserve every comment line in order.
- Processed files: Carlson can write adjusted values back into an RW5 ("Update Raw from Points", "Reduce Direct-Reverse"). Nothing marks such a file as no longer raw.
- No standard deviations for conventional readings.

**6. Mapping.** OC + BK + LS → station setup, backsight. BD/BR/FD/FR, RB/RF, RD → direction set by face. TR/SS → angle, zenith angle, slope distance. RS → direction and distance of a resection. OF → observation + offset. BL + CV, G1 + G2 + G3 → GNSS vector with covariance. EP, GPS → GNSS position. SP/GS → point with code; AT/FC → attributes. HA, VA, CS → calibration metadata. Stakeout records do not fit: metadata.

**7. Open readers.** [Total Open Station](https://github.com/totalopenstation/totalopenstation) (Python, GPL): OC, BP, LS, SS and sets, incomplete by its own account. [OpenRoLand/rw5](https://github.com/OpenRoLand/rw5) (MIT; code not opened). Trimble's stylesheets are exact open *writers* (free use with notice).

**8. Samples.** Total Open Station's `sample_data/carlson_rw5` (GPL project), both files parsed, see [tests](#tests-on-real-files). Printed examples in the Carlson and FieldGenius pages.

**9. Sources.** Links above, read 2026-12-24.

## Nikon raw data format V2.00

**Verdict:** specified here

**1.** Nikon (instruments later sold by Spectra Geospatial, some under Trimble and other names). Text downloaded from DTM, NPL, NPR and Nivo instruments; extensions `.raw`, `.txt`; other extensions are **unknown**: recognise it by the first line `CO,Nikon RAW data format V2.00`. The same instruments also write SDR2x and SDR33 (see that entry). Trimble Access has a [Nikon raw stylesheet](https://help.fieldsystems.trimble.com/trimble-access-downloads/Stylesheets/GeneralSurvey/Nikon%20raw%20format.xsl).

**2.** Public: [NPL-322+ instruction manual](https://shop.frontierprecision.com/wp-content/uploads/2025/07/C273_En5_TotalStationNPL-322.pdf), pp. 162-164 and 169, and [Total Open Station's description](https://totalopenstation.readthedocs.io/en/latest/input_formats/if_nikon_raw_v200.html) (read 2026-12-24). No limit on readers stated.

**3. Container.** ASCII, comma separated, one record per line. Point names up to 20 characters. The header is a set of `CO` lines in plain words, and these **are** the metadata: `Dist Units`, `Angle Units` (e.g. `DDDMMSS`), `Zero azimuth` (North/South), `Zero VA` (Zenith/Horizon), `Coord Order` (NEZ/ENZ), `HA Raw data` (Azimuth or angle from zero), `Tilt Correction`. No coordinate system.

**4. Records.** Fields in round brackets are identifiers and usually empty, but their commas stay.

| Type | Fields | Class |
|---|---|---|
| `CO` | free text: header, notes, temperature, pressure, prism constant, height changes, COGO results | meta |
| `UP`, `MP`, `CC`, `RE` | pt, (id), N, E, Z, code: uploaded, manual input, calculated, resection point | coordinate |
| `MC` | as `MP`; used for the station in the manual's sample, not in its table | coordinate |
| `ST` | station pt, (id), backsight pt, (id), instrument height, backsight azimuth, backsight circle reading | height raw, azimuth reduced, circle raw |
| `CP` | pt, (id), target height, SD, HA, VA, time, code: control or backsight shot | **raw** |
| `SS` | pt, target height, SD, HA, VA, time, code: side shot. **The time can be missing with its comma** (`SS,1002,3.610,7.34,69.3716,102.932,SPIGOLO`): recognise it by its colons | **raw** |
| `*SS` | as `SS`; in a real file point 2 appears as `*SS` without distance and again as `SS`: taken as a record deleted or replaced on the instrument (our reading, no source). Do not import, report it | - |
| `SO` | pt, (staked pt), target height, SD, HA, VA, time: stakeout | raw |
| `F1`, `F2` | pt, target height, SD, HA, VA, time: face 1, face 2 | **raw** |

Zero or empty SD means angles only. Coordinate order N, E can be swapped by `Coord Order`.

Excerpt (manual, p. 169):

```text
MC,1,,100.000,200.000,10.000,
CO,Temp:20C Press:760mmHg Prism:0 22-JUL-2007 07:11:34
ST,1,,,,1.400,55.4500,55.4500
F1,,,,0.0000,90.0000,8:27:58
SS,3,1.200,330.706,326.027,20.320,07:13:46,SIGN
SO,1003,,1.240,331.220,326.783,19.998,07:18:17,
```

Point 1 at N 100, E 200, Z 10. 20 °C, 760 mmHg, prism 0. Station 1, height 1.400, no backsight point, azimuth and circle 55.4500. Face 1 zero check without target or distance. Side shot 3: target 1.200, slope distance 330.706, HA 326.027, VA 20.320, 07:13:46, code SIGN. Stakeout record 1003.

**5. Lost or ambiguous.**
- **The manual's sample contradicts its own header.** It says `DDDMMSS`, but `19.998` has 99 in the minutes place, so those angles must be decimal. Other examples in the same manual (`90.30150`) are packed. Test every angle: minutes or seconds of 60 or more prove that packed reading is wrong, and then stop and ask. In a real DTM-330 file with `DDDMMSS` all angles are packed `DDD.MMSS`, and in three files with `Gons` they are decimal, so the header can be trusted there.
- With `HA Raw data: Azimuth` the HA is already oriented; otherwise subtract the backsight circle and add the azimuth.
- `Zero VA` decides whether VA is a zenith angle or an elevation angle.
- Prism constant and weather sit only in `CO` text. Whether SD includes them is not stated: **unknown**; the instrument normally applies them.
- Height changes within a station may be only a `CO` line (`HI changed at ST:9012 Old HI= 1.345m`).
- Two-prism and offset shots store a computed SS; the real readings follow in `CO` lines. Keep those lines (real: `CO,O/S MSR:3 29.613 329.1444 89.1807` under `SS,3,1.800,29.613,329.1428,…`). A height changed later gives `CO,HT changed at PT=56 Old HT=1.500m` and `CO,OLD=56 X… Y… Z…`. A file may end with the byte 0x1A.
- No standard deviations.

**6. Mapping.** ST → station setup and backsight; F1/F2, CP → direction set by face; SS → direction, zenith angle, slope distance; UP/MP → control or point; CC/RE → computed coordinate; CO → metadata.

**7.** Total Open Station (Python, GPL) reads ST and SS. **8.** Its repository has Nikon samples (GPL project), four parsed, see [tests](#tests-on-real-files); the manual prints one job. **9.** Links above.

## Digital level files

Common to all: the raw facts are **staff reading** and **distance** per sight, plus the order of sights. Heights in the file are reduced. Turning points often have no name, or a counter that repeats: identify a sight by its line, never by its point name.

### Leica digital level GSI (NA2002, NA3003, DNA, LS)

**Verdict:** specified here (with the [GSI entry](#leica-gsi-8-and-gsi-16))

Same word structure as GSI-8/16. Sources: [Total Open Station, GSI, DNA section](https://github.com/totalopenstation/totalopenstation) and [STAR*DNA manual](https://s3.microsurvey.com/support/Knowledgebase/SN_Troubleshooter/StarDNA.pdf) (read 2026-12-24).

| Word | Meaning | Class |
|---|---|---|
| 11 | point | - |
| 32 | horizontal distance to the staff | **raw** |
| 330 | staff reading, measure only | raw |
| 331, 335 | backsight (B1), second backsight (B2) | **raw** |
| 332, 336 | foresight (F1), second foresight (F2) | **raw** |
| 333, 334 | intermediate sight, setting-out sight | raw |
| 83 | ground height | reduced |
| 390, 391, 392 | number of repeats, standard deviation of a single reading, spread | **quality** |
| 571, 572, 573, 574 | station difference, cumulative difference, distance balance, total distance | reduced |
| 374, 35 | setting-out differences | reduced |
| 95 | instrument temperature, °C | meta |
| 12, 13, 17, 19, 560, 561, 562, 599 | serial, type, date and time, software | meta |
| 41, 42-49 | code block or start of line; information 1-8 | code |
| 71 | remark | - |

Position 5: 0 measured, 1 entered by hand (both without earth curvature correction), 2 and 5 the same **with** the correction. Position 6: 0 = 0.001 m, 1 = 0.001 ft, 6 = 0.0001 m, 7 = 0.0001 ft, 8 = 0.00001 m. `41…+?......1` starts a level line; the last digit names the method (1 = BF in these samples, others not in the sources: **unknown**).

Excerpt (STAR*DNA manual):

```text
410001+?......1
110003+00000101 32..01+00172640 331101+00004574
110004+00000001 32..01+00172110 332101+00005532 83..01+00007564
```

New line. Backsight on 101: distance 172.640 ft, staff 4.574 ft. Foresight on 1: 172.110 ft, staff 5.532 ft; height 7.564 ft. Check: 4.574 - 5.532 = -0.958, so point 101 is at 8.522, which is the height the same manual gives for 101. Recomputing all printed runs of the manual: 13 foresight heights agree within 0.001; three others stand in excerpts that the manual shows with lines edited or renumbered and do not agree.

Missing of the nine points (points 5 to 8: see "Common points" at the end of this family): 1, versions: the word list names the instruments, no source gives versions of the layout. 3, coordinate system: none, heights only; the height datum is never in the file.

### Trimble/Zeiss DiNi: M5 and REC-500

**Verdict:** M5 (= "Rec E") and Rec 500 specified here

Source: [Zeiss/Trimble DiNi 12, 12 T, 22 User Guide, ch. 6](https://geodesy.noaa.gov/pub/corbin/Training/Leveling/precise-leveling-workshop/Equipment/Trimble_Zeiss/Print%20Trimble%20DiNi%2012%2012T%2022%20User%20Guide%20571703071%20ver0400%20EN.pdf) on an NGS server, pp. 6-16 to 6-36; [STAR*DiNi manual](https://s3.microsurvey.com/support/Knowledgebase/SN_Troubleshooter/StarDiNi.pdf); Trimble's [M5 observations stylesheet](https://help.fieldsystems.trimble.com/trimble-access-downloads/Stylesheets/GeneralSurvey/M5%20observations.xsl) (read 2026-12-24). Files `.dat`, `.raw`, `.m5`. "Rec E" is the instrument's menu name for M5.

An **M5** line has 121 bytes with CR LF; blanks count. Blocks are closed by `|`:

| Columns | Content |
|---|---|
| 1-6 | `For M5` |
| 8-10, 12-16 | `Adr`, memory address (1 to 99999) |
| 18-20 | type of the information block: `PI1` … `PI0` point data by marking (1 to 10), `TI`, `TO`, `TG`, `TP`, `TN` text; `KD1` … in newer DiNi files |
| 22-48 | information, 27 characters |
| 50-51, 53-66, 68-71 | value 1: name, value (14, right-aligned), unit (4) |
| 73-74, 76-89, 91-94 | value 2 |
| 96-97, 99-112, 114-117 | value 3 |
| 119 | blank or internal code |

DiNi information block, marking 1: point number 1-8, code 9-13, time 15-22, number of measurements 23, line number 24-27 (all right-aligned); marking 2 has the number of instrument stations in 15-17 in place of the time and is used at the end of a line. **Other instruments split the 27 characters in their own way**: a real Elta R55 file has the point number right-aligned at character 19 and code or text from 20. Let the user confirm the split.

Because each value carries its own name and unit, reading by `|`, then name, number, unit is safest. Units: `gon`, `DEG`, `DMS`, `mil`, `grad`/`grd`, `%`, `m`, `ft`, `TORR`, `hPa`, `inHg`, `C`, `F`.

**Rec 500** is an 80-byte line with CR LF, **without units and without a type for the information**:

| Columns | Content |
|---|---|
| 1-3 | blank |
| 4-7 | memory address |
| 9-35 | point: number 9-22 (numeric), further information 23-35 |
| 37-38, 39-50 | value 1: name, value (12) |
| 52-53, 54-66 | value 2: name, value (13) |
| 68-69, 70-78 | value 3: name, value (9) |

The older R4 and R5 layouts (`For R4|`, `For R5|`) are M5 with 4-digit addresses, 7 characters of information and values of 11.

| Name | Meaning | Class |
|---|---|---|
| `Rb`, `Rf`, `Rz`, `R` | staff reading back, fore, intermediate, single | **raw** |
| `HD` | horizontal distance to the staff | **raw** |
| `sR` | standard deviation of the mean staff reading | **quality** |
| `Z` | height: start height, height of a foresight or intermediate point, or closing height, by its place in the line | control or reduced |
| `dz` | closing difference or setting-out difference, **nominal minus actual** | reduced |
| `Db`, `Df` | sums of backsight and foresight distances of the line | reduced |
| `dR`, `dh`, `Ri` | station difference, height difference, minimum sighting height | reduced |
| `c_`, `rk`, `Of`, `Lx` | line of sight error, refraction coefficient, staff offset, staff length constant | meta |
| `Hz`, `V1`, `SD`, `Y`, `X`, `ih`, `th` | total station M5: circle, zenith, slope distance, coordinates, heights | raw / coordinate |

Order of a level line: `Start-Line` with `BF` or `BFFB`; the start height `Z`; per station `Rb`, `Rf` (BFFB: `Rb`, `Rf`, `Rf`, `Rb`), then a line with the foresight height `Z`; at the end a line `dz` + nominal `Z`, a line `Db`, `Df` + actual `Z`, and `End-Line`. Text lines announce a repeated measurement or station **before** the new readings: the readings before it must then be dropped. "Inverse measurement" (staff upside down) and "refraction ON / earth curvature ON" are also only text lines and act on what follows.

```text
For M5|Adr  1|TO  Start-Line              BF     10|                 |                 |                 |
For M5|Adr  2|KD1 BM757 1                     2  10|Rb       0.50 ft |HD     234.42 ft |                 |
For M5|Adr  4|KD1  10                         2  10|Rf       7.51 ft |HD     128.48 ft |                 |
```

(Shortened and re-spaced from the STAR*DiNi manual; its next foresight, 12.10 ft, gives 850.47 + 0.50 - 12.10 = 838.87 ft, the printed `Z`.) Line 1 starts a level line with method BF, line number 10. Line 2: backsight on BM757, staff 0.50 ft, distance 234.42 ft. Line 4: foresight on 10, 7.51 ft, 128.48 ft. `Start-Line`, `End-Line` and `Cont-Line` texts are written in the language of the instrument; the guide prints "Repeat measurement", "Repeat station" as well. Match them by a table of languages and warn at an unknown text.

Real Rec 500 and M5 lines of an Elta R55 total station ([Total Open Station samples](https://github.com/totalopenstation/totalopenstation/tree/main/sample_data/zeiss_elta_r55), GPL project; coordinates only):

```text
   0007                 508 0863    X       77.688 Y       -91.484 Z   156.261 
For M5|Adr 00008|PI1                1100CONTR   |X          21.259 m   |Y          59.620 m   |Z          11.256 m   | 
```

Rec 500: address 7, point 508, code 0863, X 77.688, Y -91.484, Z 156.261, unit not told. M5: address 8, point 1100, text `CONTR`, X 21.259 m, Y 59.620 m, Z 11.256 m. In the Zeiss convention **X is north, Y is east**; ask, since the instrument can be set otherwise.

Missing of the nine points (5 to 8: "Common points"): 2, terms: the guide states none for readers. 3, coordinate system: none, heights only.

### Topcon DL

**Verdict:** partly specified (no maker's specification; two sources that agree)

Sources: [STAR*TopDL manual](https://s3.microsurvey.com/support/Knowledgebase/SN_Troubleshooter/StarTopDL.pdf) (prints two loops and their converted result) and the open reader [DL100FileReader.java of JAG3D](https://github.com/applied-geodesy/jag3d) (GPL-3.0; both read 2026-12-24). Comma separated text, one letter per line; extensions `.lev` (STAR*TopDL), `.l`, `.top` (JAG3D). The letter may be a capital.

| Line | Fields after the letter | Class |
|---|---|---|
| `b` | mode and unit code, survey name, start point, start height (unit H), date-time `YYMMDDhhmm`, start height again with one digit less | start |
| `c` | start of another method (double readings by JAG3D's comment); start point is field 18, height 19, date-time 20, counted from 1 after the letter | start |
| `g`, `h` | code, staff reading (unit H), distance (unit D), height of instrument (unit H), 2 fields empty in the STAR sample (JAG3D's comment shows `3,0`: **unknown**), point sighted, start point of the survey (JAG3D's comment shows `1`), time `hhmm`. `g` = first, `h` = second backsight | **raw** + reduced |
| `i`, `j` | as `g`, field 4 = ground height. `i` = first, `j` = second foresight | **raw** + reduced |
| `k` | as `i`: side shot from the backsight before it. **Do not use its height**: the one printed is 414211 where backsight and foresight give 277109 | **raw** |
| `v` | change point: code, start, point, date-time, difference, difference from the start, distance, total distance, height, new name | reduced |
| `y` | descriptor text of the point before it; may be its real name | code |
| `t`, `w`, `z` | end of survey (`w`, `z` only by JAG3D: treated like `b`, `c`, `t`, meaning **unknown**) | meta |

**The unit is the second character of the code** (JAG3D). The first character is **unknown**. All values are integers:

| Second character | Staff and height unit H | Distance unit D |
|---|---|---|
| `1` | 0.001 m | 0.01 m |
| `2`, `7` | 0.0001 m | 0.01 m |
| `3`, `8` | 0.00001 m | 0.001 m |
| `4` | 0.00001 ft | 0.00001 ft |
| `5`, `9` | 0.000001 ft | 0.00001 ft |
| `6`, `A` | 0.0000001 ft | 0.00001 ft |

Only `8` is proven on a sample. The rows for feet are as JAG3D codes them and look odd (JAG3D reads typed heights for some codes with other factors): test them on a known height first. The foot is 0.3048 m there.

```text
b,18,03066-1,468,1000200,0305010856,100020,,
g,18,73120,45305,1073320,,,468,468,0906
i,18,252775,47023,820545,,,1,468,0909
```

Code `18`: unit `8`. Start on 468 at **10.00200 m**. Backsight 0.73120 m, distance 45.305 m, instrument height 10.73320 (= 10.00200 + 0.73120). Foresight on 1: 2.52775 m, distance 47.023 m, height 8.20545 (= 10.73320 - 2.52775). STAR*TopDL converts the same file to 468 = 10.0020 m and to a first difference of -6.97015 m over 414 m, which proves the scale. All 38 lines of the example recompute within one unit, except the height in `k`.

Missing of the nine points (5 to 8: "Common points"): 1, versions: neither source names instrument versions (JAG3D says DL-100). 2: no maker's specification found (searched 2026-12-24), so no terms. 3, coordinate system: none, heights only. 8: STAR*TopDL prints the only sample.

### Sokkia SDL

**Verdict:** partly specified

The instrument sends a job as `CSV` or `SDR2X` (Sokkia's [SDL Tool workflow](http://www.geotrade.bg/uploads/downloads/5/SDL%20Tool%20Workflow-BV.pdf), a copy on a dealer's site; made for SDL30; read 2026-12-24); CSV may be framed by STX and ETX. The layout is in Sokkia's *Output Formats and Command Explanations (SDL Edition)*, which was not found in public (searched twice 2026-12-24). For SDR2X the level records 60 to 65 of the [SDR entry](#sokkia-sdr20--sdr2x-and-sdr33) are to be expected: **not confirmed on a file**. The CSV as described by an [open project](https://github.com/Mjankor/SokkiaSDLProcessor) for an SDL50 (no licence stated; its data file was not fetched; read 2026-12-24):

```text
SDL50,3310,002050,ANG020420,0,95,,,
0001,0001,1,1,1,23.60,1.5111,100.0000,
```

First line: instrument type, then fields of **unknown** meaning; the fourth looks like the job name. Then one line per sight: index 0001, point 0001, two **unknown** fields, kind (1 backsight, 2 forward sight), distance 23.60, staff reading 1.5111 (both **raw**), height 100.0000 (reduced; 100 is the instrument's own assumed start). A forward sight before a backsight is a foresight, one before another forward sight an intermediate sight. The unit is not named: **unknown**, ask.

**Common points 5 to 8.** Lost: staff calibration, collimation (two-peg) values, staff temperature, whether curvature is corrected (only Leica marks it). Mapping: level observation (back, fore, distance, repeats, standard deviation), height → computed value; code → point code. Open readers: Total Open Station for GSI words. Samples: the three MicroSurvey manuals above, shown in print; no licensed sample file confirmed.

## STAR*NET .dat input and .gps vectors

**Verdict:** specified here (`.dat` and `.gps`); `.lst` partly specified

**1.** MicroSurvey (earlier Starplus). `.dat` input, `.gps` imported vectors (same line language), `.lst` listing. Typed by hand or written by STAR*NET's converters; Trimble publishes a [STAR*NET stylesheet](https://help.fieldsystems.trimble.com/trimble-access-downloads/Stylesheets/GeneralSurvey/Traverse%20Format%20StarNet.xsl).

**2.** Public quick reference: [Summary of input data types and inline options](https://helpdesk.microsurvey.com/article/1120/35) (read 2026-12-24); it defers to the program's Help for full rules. No limit on readers stated.

**3. Container.** ASCII, one observation per line, fields separated by blanks. First field is the code. `#` starts a comment, `'` starts the description, `-` joins station names (`At-From-To`; another separator can be set). Lines starting with `.` are options and act on all lines after them. Angles `DDD-MM-SS.s`; latitude and longitude also as packed `DD.MMSSsss`; bearings `N45-30-40W`.

**The project file, not the `.dat`, holds the defaults**: linear unit, 2D/3D, coordinate system, coordinate order, angle station order, default standard errors, refraction. Ask for the project settings or the `.lst`, and never assume them.

**4. Lines.** `[ ]` = optional; `HI/HT` = instrument/target height; standard errors come directly after the observations, one for each, in the same order.

| Code | Fields | Class |
|---|---|---|
| `C`, `CH` | station N E [elevation] [std errs]; `CH` ellipsoid height | coordinate + uncertainty |
| `P`, `PH` | station latitude longitude [elevation] [std errs]; `PH` ellipsoid height | coordinate + uncertainty |
| `E`, `EH` | station elevation [std err] | coordinate + uncertainty |
| `A` | At-From-To angle | raw |
| `D` | From-To slope distance [HI/HT], or horizontal distance | raw / reduced |
| `V` | From-To zenith [HI/HT], or elevation difference | raw / reduced |
| `B` | From-To bearing or azimuth | reduced, or raw if observed |
| `M` | At-From-To angle, distance, zenith [std errs] [HI/HT]; or angle, horizontal distance, elevation difference; 2D: angle, distance | raw / reduced |
| `BM` | From-To bearing, then as `M` | mixed |
| `DV` | From-To slope distance zenith; or horizontal distance, elevation difference | raw / reduced |
| `SS` | as `M`, without standard errors: side shot, not adjusted | raw |
| `DB`, `DN`, `DM`, `DE` | begin set at station; target direction; target direction + distance [+ zenith in 3D]; end | **raw direction set** |
| `TB`, `T`, `TE` | backsight station or bearing; At angle distance [zenith]; end station [closing angle, station] | raw |
| `L` | From-To elevation difference, then length or number of turns [std err] | level observation |
| `G0` | `'` vector identification | meta |
| `G1` | From-To DX DY DZ (ECEF) | **GNSS vector** |
| `G2`, `G3` | XX YY ZZ ; XY XZ YZ | covariance, or sigmas and correlations |
| `G4` | azimuth, slope distance, zenith: offset | raw |

Slope or horizontal form is chosen by `.DELTA OFF` / `.DELTA ON` or the project, **not by the line**. **G1-G3 are always in metres**, whatever the project unit. `.GPS WEIGHT COVARIANCE` or `.GPS WEIGHT STDERRCORR` says what G2 and G3 mean.

Standard error symbols: none or `&` = instrument default; `!` = fixed; `*` = free, no weight; number = one sigma. They may be written together (`!!*`, `&&*`).

| Option | Effect |
|---|---|
| `.2D`, `.3D`, `.3R` | data shape; `.3R` reduces to horizontal |
| `.ORDER NE` / `EN`, `.ORDER ATFROMTO` / `FROMATTO` | coordinate order; station order in angles |
| `.UNITS METERS` / `FEETINT` / `FEETUS`; `DMS` / `GONS`; `CSECONDS` / `MGONS` | linear unit; angular unit; unit of angular standard errors (centesimal seconds, milligons), all for the lines that follow. |
| `.MULTIPLIER` | older way to scale input values |
| `.SCALE [k]` | average scale factor in local projects; empty = project value |
| `.PELEV` | default elevation in 2D jobs |
| `.SEPARATOR` | the character between station names in place of `-` |
| `.LONG NEG` / `.LONG` | west negative / west positive |
| `.DELTA OFF` / `ON` | slope distance and zenith / horizontal distance and elevation difference |
| `.CURVE ON` (default) / `OFF`, `.REF n`, `.REF 0`, `.REF` | curvature and refraction corrected by the program / already corrected by the user; coefficient, none, project value |
| `.ELEV ELLIP` / `ORTHO` | older way to say which height is meant |
| `.BASE`, `.COPY`, `.ELLIPSE` | base point and antenna height of a raw vector file; listing; plot list |
| `.PRISM a [b]`, `OFF`, `ON`, `CLEAR` | constant in mm added to distances (a, or a - b) |
| `.GRID`, `.MEASURED` + any of BEA, DIST, ANG, DIR | whether bearings, distances, angles, directions are grid or measured (geodetic); `.GRID DIST=ELLIP` = ellipsoidal distances |
| `.INST name` | weights from the instrument library (outside the file) |
| `.ADDC ON` / `OFF`, `.EDM ADDITIVE` (default) / `PROPOGATED` (so spelled) | σ inflated by centring or not; constant + ppm, or √(constant² + ppm²) |
| `.LWEIGHT v [TURNS]`, `.LWEIGHT` | level standard error by length or by turn, project value; `.VLEVEL` is an older form |
| `.MAP ON [ANG]` / `OFF` | the angle field of traverse lines holds bearings; `ANG` also adds the closing angles |
| `.REL`, `.PTOL` + pairs, `/OBS`, `/CON[=group]`, `/EVERY`; `.LOSTSTATIONS` | output only: relative ellipses, tolerance checks, stations not drawn |
| `.DATA OFF` / `ON`, `.INCLUDE` | skip lines; insert a file |
| `.ALIAS NAME`, `PREFIX`, `SUFFIX`, `ADDITIVE`, each also with `ON`, `OFF`, `CLEAR` | other names for the same station: resolve before building the network |
| `.GPS WEIGHT COVARIANCE` / `STDERRCORR` | meaning of `G2`, `G3` |
| `.GPS FACTOR a [VERT b]`, `FREE`, `IGNORE` | factor on the **standard errors** of vectors with `G2`, `G3`; no weight; left out |
| `.GPS DEFAULT s ppm [VERT s ppm]`, `FREE`, `IGNORE` | weight for vectors without `G2`, `G3`; no weight; left out |
| `.GPS USE s ppm [VERT s ppm]`, `FREE`, `IGNORE`, `OFF` | weight in place of the supplied one; `OFF` returns to it |
| `.GPS CENTER h [VERT v]`, `.GPS ADDHIHT a b` | centring; antenna offsets at base and rover |
| `.GPS FREE`, `.GPS IGNORE` + list; `.GPS SS` / `NETWORK` | named vectors without weight or left out; following vectors solved after or inside the adjustment |

This is every option of the quick reference; the program's Help may hold more. Report any unknown option as an error, because it may change what follows.

Excerpts (from the same page):

```text
M 1-2-104 80-00-00 123.456 90-00-00 &&* 1.23/1.45 'Description
```

At 1, from 2 to 104: angle 80°00'00", slope distance 123.456, zenith 90°00'00"; angle and distance with default weight, zenith free; HI 1.23, HT 1.45.

```text
.GPS WEIGHT COVARIANCE
G0 'V532 Day134(3) 01:15 12346643.SSF
G1 0036-0040 4861.328134 -348.097034 2463.249801
G2 4.35804625082312E-008 2.00368296412947E-007 1.23348139662277E-007
G3 1.29776877121456E-008 -4.73073036591065E-009 -7.87018453390485E-008
```

Vector 0036 to 0040, metres, ECEF; variances XX, YY, ZZ, then covariances XY, XZ, YZ in m².

**5. Lost or ambiguous.** Everything held by the project file. Face, single repetitions, ppm, serial numbers and times are gone. A distance may already contain the prism constant. Negative angles occur in traverses (angle to the left). GNSS frame and epoch are not in the lines.

**6. Mapping.** DB..DE → direction set; A, M → angle, distance, zenith; TB/T/TE → the same with backsight; L → level observation; G1-G3 → GNSS vector with covariance; C, P, E → control with uncertainty (`!` = fixed). Weights in the instrument library do not fit without the project.

**7-8.** No open reader confirmed. The quick reference prints short examples. No real `.dat` with terms was found (public repositories and web searched 2026-12-24). MicroSurvey's manual of its [SDR converter](https://s3.microsurvey.com/support/Knowledgebase/SN_Troubleshooter/StarSDR.pdf) prints a longer output of a real job: its 27 `M` and `DV` lines were parsed with the table above, none left over; the nine lines measured both ways agree within 0.008 ft in horizontal distance and 0.016 ft in height difference with `HI/HT` applied, which confirms the order of the fields. In such output one station pair repeats, and `.Sep` is written for `.SEPARATOR`. **9.** Links above. `.lst` is a report for people; its layout is not published in the sources read: use `.dat`.

## Plain ASCII point files (PNEZD and permutations)

**Verdict:** specified here (as a detection procedure)

**1-2.** No maker and no standard. Written by every collector and CAD package; extensions `.txt`, `.csv`, `.pnt`, `.asc`, `.nez`. Free to read.

**3. Container.** One point per line; comma, tab, semicolon or blanks. Encoding is not declared. Fields: P point, N northing, E easting, Z elevation, D description. Usual orders: PNEZD, PENZD, PNEZ, NEZD, ENZD, PNED (no elevation). **Nothing in the file states units, order, datum, zone, epoch, geoid, or grid or ground.** All values are coordinates; there are no observations.

**4. Reading.**
1. Decode as UTF-8 (drop a BOM), else Windows-1252. Skip blank lines; keep `#`, `;`, `//` lines as comments.
2. Take the delimiter that gives the same field count on most lines. Split at most 4 times for PNEZD: the description may contain the delimiter. Honour double quotes. With `;` or tab, a decimal comma is possible.
3. A first line with no numeric coordinate fields is a header: map its names.
4. P is the first field if it is unique per line, often an integer or alphanumeric. Never convert it to a number: `007` and `7` differ.
5. Z is the numeric column with the smaller range and size. Empty, `0.000`, `-9999` and similar may mean "no elevation": ask.
6. **N or E first cannot be proved from the numbers alone.** Use evidence in this order: a header; two or more control points of the job; the valid range of the stated zone; the user. Always show the points on a map before accepting.
7. Units: compare with control. International and US survey foot differ by 2 ppm: about 4 ft at a coordinate of 2,000,000 ft, and nothing visible at 5,000. Ask, never guess.

Excerpt ([Topcon Link manual](https://infosys.ars.usda.gov/svn/code/spare_parts/linear_rail/RTK_GPS/Documentation/TpcnLnk_rm.pdf), p. C-4, "Name, N, E, Z, Code"; the code is empty here):

```text
MARK1,10.03300,9.97500,-0.95900
ST1-1,13.85600,7.04700,-0.25800
```

Point `MARK1`: N 10.033, E 9.975, Z -0.959. The same manual (p. C-3) lists the same point as `MARK1,9.97500,10.03300,-0.95900` in E, N order: the two files look alike and only outside knowledge tells them apart.

**5.** Lost: everything except position and description. Duplicate point numbers occur: keep both and warn. **6.** → point with code; control coordinate only if the user says so. Descriptions may hold linework codes. **7.** Any CSV library. **8.** Examples in the manual above. **9.** Link above, read 2026-12-24; the procedure itself is engineering judgement, not a published rule.

## GNU Gama local network XML

**Verdict:** specified here

**1-2.** GNU project; program `gama-local`, extension `.gkf` or `.xml`. Public: [GNU Gama manual 1.9.01e, chapter 2](https://ftp4.gwdg.de/pub/gnu/www/savannah-checkouts/gnu/gama/manual/pdf/gama.pdf) (read 2026-12-24); [schema `gama-local.xsd`](https://github.com/GitMirroring/gama/blob/master/xml/gama-local.xsd) in the source (read 2026-12-24 from a mirror; the attributes below agree with it). Free to implement; the program is GPL.

**3.** XML. Root `gama-local` (older `gama-xml`) > `network` (`axes-xy` = ne, sw, es, wn, en, nw, se, ws, default ne; `angles` = left-handed (default, **clockwise**) or right-handed, `epoch`) > `description`, `parameters`, `points-observations`. **Metres and gons.** An angle written `57-32-28.428` is degrees. Standard deviations: mm for distances, centesimal seconds (0.0001 gon) for gon angles, arc seconds for degree angles. No map projection.

**4.**

| Element | Attributes | Class |
|---|---|---|
| `parameters` | sigma-apr (10), conf-pr (0.95), tol-abs (1000 mm), sigma-act, algorithm, latitude, ellipsoid, cov-band (`angles` and `angular` = 400 or 360: output unit) | settings |
| `points-observations` | default stdevs: direction, angle, zenith-angle, azimuth; distance `a b c` = a + b·D^c, D in km | weights |
| `point` | id, x, y, z, `fix`, `adj` (lower case free, **upper case constrained**) | coordinate |
| `obs` | `from`; one set shares one orientation unknown | set |
| `direction` | to, val, stdev, from_dh, to_dh | **raw** |
| `distance` | from, to, val (horizontal), stdev, from_dh, to_dh | reduced |
| `angle` | from, bs, fs, val, stdev, from_dh, bs_dh, fs_dh | raw |
| `s-distance`, `z-angle` | from, to, val, stdev, from_dh, to_dh | **raw** |
| `azimuth` | from, to, val, stdev, from_dh, to_dh | raw |
| `height-differences` > `dh` | from, to, val, stdev or `dist` (km: σ = m0·√D) | level |
| `coordinates` > `point` | known coordinates with `cov-mat` | coordinate + covariance |
| `vectors` > `vec` | from, to, dx, dy, dz, with `cov-mat` | vector + covariance |
| `cov-mat` | dim, band; upper triangle row by row | **covariance** |

```xml
<obs from="418">
  <direction to="2"   val="0.0000"   stdev="10.0" />
  <direction to="416" val="63.9347"  stdev="10.0" />
  <distance  to="420" val="246.594"  stdev="5.0" />
</obs>
```

At 418 one direction set: to 2, 0.0000 gon; to 416, 63.9347 gon, each ±0.0010 gon; horizontal distance to 420, 246.594 m ± 5 mm.

**5.** The manual says both metres and kilometres for `dist`: the formula and the examples need kilometres. Weights are the user's a priori values. **6.** Fits the neutral model directly. **7.** GNU Gama itself (GPL). **8.** Its [test collection](https://github.com/GitMirroring/gama/tree/master/tests/gama-local/input) (GPL-3.0); three files parsed, see [tests](#tests-on-real-files). **9.** Link above.

## DynAdjust DynaML and DNA text

**Verdict:** specified here, both

**1-2.** Geoscience Australia and ICSM, Apache licence. Public: schema [DynaML.xsd](https://raw.githubusercontent.com/icsm-au/DynAdjust/master/sampleData/DynaML.xsd); [DynAdjust Users Guide](https://github.com/GeoscienceAustralia/DynAdjust/blob/master/resources/DynAdjust%20Users%20Guide.pdf), Appendix B.1 for DNA 3.01; column constants of versions 1.00, 3.00, 3.01 and 3.02 in the [reader source](https://github.com/GeoscienceAustralia/DynAdjust/blob/master/dynadjust/include/io/dnaiodnatypes.hpp) (all read 2026-12-24).

**3.** XML, root `DnaXmlFormat` with `type` = Measurement File, Station File or Combined File; `referenceframe` (default GDA2020), `epoch` (default 01.01.2020). All values are strings in the schema.

**4.** `DnaStation`: Name, Constraints, Type, `StationCoord` {Name, XAxis, YAxis, Height, HemisphereZone?}, Description?. `DnaMeasurement`: Type, Ignore?, ReferenceFrame?, Epoch?, EpochOfObservation?, First, Second, Third, Value, StdDev, InstHeight, TargHeight, Total, `Directions` {Ignore, Target, Value, StdDev}, Vscale, Hscale?, Lscale?, Pscale?, `GPSBaseline` {X, Y, Z, SigmaXX, SigmaXY, SigmaXZ, SigmaYY, SigmaYZ, SigmaZZ, `GPSCovariance`* {m11..m33}}, `Clusterpoint` (same, with `PointCovariance`), Coords, Source?, MeasurementID?, ClusterID?. The `Sigma..` and `m11`..`m33` values are **variances and covariances** in m² although named Sigma: real files hold negative `SigmaXY` (below), and the guide calls the same elements the variance matrix. They come *before* scaling by `Vscale` (whole matrix), `Pscale` (north-south), `Lscale` (east-west), `Hscale` (vertical).

Measurement types (guide, table 3.2; the same letters in DNA text):

| Letter | Kind | Class |
|---|---|---|
| A | horizontal angle: at First, from Second to Third | raw |
| D | direction set, clockwise from the reference direction | **raw** |
| S | slope distance, with instrument and target height | **raw** |
| V / Z | **V = zenith distance, Z = vertical angle** (not the other way round), with heights | **raw** |
| L | orthometric height difference, height of Second minus height of First (three lines of `urban-network` agree with its station heights within 3 mm) | level observation |
| H, R | orthometric, ellipsoid height | control with σ |
| G | single GNSS baseline | **GNSS vector + covariance** |
| X | GNSS baseline cluster, correlated | vectors + full covariance |
| Y | GNSS point cluster, correlated | positions + full covariance |
| B, K | geodetic, astronomic azimuth | reduced / raw |
| C, E, M | ellipsoid chord, ellipsoid arc, mean sea level arc | reduced |
| P, Q, I, J | geodetic latitude, longitude; astronomic latitude, longitude | control / raw |

Real excerpt, `sa-gnss-msr.xml` of the project (cluster type X, first vector; shortened):

```xml
<Vscale>26.334</Vscale> <Total>2</Total> <First>5145/ 1020</First> <Second>ALIC</Second>
<GPSBaseline><X>-265741.1992</X><Y>-75254.6860</Y><Z>267691.6337</Z>
  <SigmaXX>3.1692911215074e-06</SigmaXX><SigmaXY>-3.0189295562249e-06</SigmaXY>…
  <GPSCovariance><m11>1.9785693970757e-06</m11><m12>…</m12>…</GPSCovariance></GPSBaseline>
```

Vector 5145/ 1020 → ALIC in metres; σX = √(3.169·10⁻⁶ × 26.334) = 9.1 mm after scaling. The one `GPSCovariance` block is the 3 × 3 covariance with the *second* vector of the cluster: vector *i* of *n* carries *n - i* blocks, the last carries none. **Row = this vector (X, Y, Z), column = the later vector**: m12 is the covariance of this X with the later Y. The guide does not say it; DynAdjust's own code puts m11 to m33 so into the upper triangle ([dnaadjust.cpp](https://github.com/GeoscienceAustralia/DynAdjust/blob/master/dynadjust/dynadjust/dnaadjust/dnaadjust.cpp), `LoadVarianceMatrix_X`, read 2026-12-24). m12 and m21 differ, so a transposed block is a real error. `Total` is the number of vectors in the cluster. `Pscale`, `Lscale`, `Hscale` scale the latitude, longitude and height parts, so the matrix must be turned to local axes first. Order in the same code: `Vscale` on the whole Cartesian matrix, covariance blocks included; then, if a part scale is not 1, turn to local axes at the first station of each vector, scale, turn back. For angles the guide asks for packed degrees (`dd.mmssss`); the one real XML file read holds only vectors in metres.

**DNA text** (`.stn`, `.msr`, `.geo`, `.ren`). ASCII, fixed columns; values may stand anywhere inside their field; `*` in column 1 starts a comment. Metres. Coordinates in degrees are packed `ddd.mmssssss`; angles in measurements are three separate fields.

Header line: 1-6 `!#=DNA`; 7-12 version; 13-15 `STN`, `MSR`, `GEO`, `REN`; 16-29 date; 30-43 default frame or geoid model; 44-57 default epoch or version; 58-67 count of stations or measurements (a cluster counts as one). Missing frame: GDA2020. **The version decides the columns.** A `.geo` file may lack the header (seen in a real file).

| File | Field | 3.01, 3.02 | 3.00 | 1.00 |
|---|---|---|---|---|
| stn | name | 1-20 | 1-20 | 1-10 |
| stn | constraints, `F` free / `C` constrained, in the order of the coordinates | 21-23 | 21-23 | 11-13 |
| stn | type: `LLH` (**orthometric** height), `LLh` (**ellipsoidal** height), `UTM`, `XYZ` | 25-27 | 25-27 | 15-17 |
| stn | latitude, easting or X | 28-47 | 28-41 | 18-31 |
| stn | longitude, northing or Y | 48-67 | 42-55 | 32-45 |
| stn | height or Z | 68-87 | 56-69 | 46-59 |
| stn | hemisphere and zone (UTM; `S` when blank) | 88-90 | 70-72 | 60-62 |
| stn | description | 92- | 74- | 64- |
| msr | type; `*` = ignored | 1; 2 | 1; 2 | 1; 2 |
| msr | station 1, 2, 3 | 3-22, 23-42, 43-62 | the same | 3-12, 13-22, 23-32 |
| msr | linear value | 63-76 | 63-76 | 33-46 |
| msr | angle D, M, S | 77-80, 81-82, 83-90 | the same | 47-50, 51-54, 55-60 |
| msr | σ (metres, or seconds for angles) | 91-99 | 91-99 | 61-69 |
| msr | instrument, target height | 100-106, 107-113 | the same | 70-76, 77-83 |
| msr | GNSS value | 63-82 | 63-76 | 33-46 |
| msr | GNSS matrix columns 1, 2, 3 | 83-102, 103-122, 123-142 | 77-90, 91-104, 105-118 | 47-57, 58-68, 69-79 |
| msr | scales V, P, L, H | 63-72, 73-82, 83-92, 93-102 | 63-69, 70-76, 77-83, 84-90 | 33-46, 47-57, 58-68, 69-79 |
| msr | frame; epoch dd.mm.yyyy | 103-122; 123-142 | 91-104; 105-118 | 80-89; 90-99 |
| msr | measurement id, cluster id | 143-152, 153-162 | 119-128, 129-138 | 84-93, 94-103 |
| geo | name; N value (m); deflection NS; EW (seconds) | 1-20; 41-50; 60-69; 70-79 | | |

Version 3.02 (measurement files only; the program still writes station files as 3.01) adds the epoch of observation in **163-182**, by the constants of the reader source; no 3.02 file was met. In 1.00 the ids (84-103) overlap frame and epoch (80-99) in the same constants: on a GNSS line of a 1.00 file take 80-99 as frame and epoch and leave the ids unread; which one real files hold is **unknown**.

- `D`: first line has station 1 = at, station 2 = reference target, 43-62 = **number of further directions**, then the reference direction and its σ. One line per direction follows with its target in 43-62.
- `G`: header line with the scales, frame, epoch; then three lines: X with XX; Y with YX, YY; Z with ZX, ZY, ZZ (**lower triangle**).
- `X`, `Y`: header with the count in 43-62 (`Y`: coordinate type `XYZ`, `LLH` in 23-42, no second station). Each member has the three lines above, then for every later member three lines with the full 3 × 3 covariance. For `LLH` clusters the value is packed degrees and the variances of latitude and longitude are in **radians²**, height in m². The guide says this for the cluster as such; whether XML `LLH` clusters do the same is **unknown** (none met): the size of the numbers shows it, since a σ of 1 cm is 10⁻⁴ m² but about 2.5·10⁻¹⁸ radians².
- `C`, `E`, `M`, `S`, `L`: linear value. `H`, `R`: linear value, one station. `P`, `Q`, `I`, `J`: packed degrees in 63-76.

Real excerpts (`skye-tutorial.msr`, `urban-network.msr`, DNA 3.01):

```text
G 302508300           302513640                                     1.00      1.00      1.00      1.00               GDA94          01.01.1994
                                                                          616.4983 3.6680000000000e-06
                                                                         -228.0147-1.6130000000000e-06 2.0090000000000e-06
                                                                         -822.3668 1.0050000000000e-06-1.4090000000000e-06 2.8430000000000e-06
V 1013                1014                                                   90 24 31.0000   20.000  1.545  0.125
```

Vector 302508300 → 302513640: 616.4983, -228.0147, -822.3668 m; σ 1.9, 1.4, 1.7 mm; cov(YX) -1.613·10⁻⁶ m². Fields can touch: never split at blanks. Zenith distance 1013 → 1014: 90°24'31.0" ± 20", instrument 1.545 m, target 0.125 m.

**5. Lost or ambiguous.** `LLH` and `LLh` differ by one letter and by the whole geoid height. A constrained station has no σ in the file (program default 0.001 mm; free 10 m). No faces, ppm, times, setups. The figures B.4 of the guide mix the letters V and Z; its tables and real files agree with the table above.

**6. Mapping.** `D` → direction set; `A`, `V`/`Z`, `S` → angle, zenith angle, slope distance; `L` → level observation; `G`, `X` → GNSS vectors with full covariance, frame and epoch; `Y` → GNSS positions with covariance; `H`, `R`, `P`, `Q`, `I`, `J`, → control or observed position with σ; constrained stations → control without σ (fixed; the program itself uses 0.001 mm); `B`, `K` → azimuth; `C`, `E`, `M` → distance reduced to the surface that the table names. With these the format fits without loss.

**7.** DynAdjust (C++, Apache 2.0). **8.** [`sampleData`](https://github.com/GeoscienceAustralia/DynAdjust/tree/master/sampleData) of the project (Apache 2.0); test record at the end of this file. **9.** Links above.

## NGS Bluebook: B-file and G-file

**Verdict:** G-file specified here; B-file partly specified (all record types, main layouts linked)

**1.** NOAA National Geodetic Survey. 80-column text for submitting surveys, input of ADJUST. B-file: project, occupations, terrestrial observations, control. G-file: GNSS vectors. D-file: descriptions. OPUS-Projects writes B- and G-files.

**2.** Public, US government: [Input Formats and Specifications, volume I](https://www.ngs.noaa.gov/FGCS/BlueBook/pdf/horizontal.pdf), [older full edition with Annex N, the G-file](https://www.ngs.noaa.gov/FGCS/BlueBook/OLD/NGS_BlueBook.pdf), [GNSS chapter 4](https://geodesy.noaa.gov/FGCS/BlueBook/pdf/Chapter%204.pdf) (read 2026-12-24). The volume on levelling is a scan without text and was not read.

**3.** ASCII, fixed columns, 80 characters. **Never collapse blanks** (the PDF's own examples have lost theirs). Metres, UTC in the G-file. Decimal points are implied. Stations are numbers (SSN, 4 digits), joined to names by the `*80*` record.

**4a. G-file.** The first character is the record type:

| Rec | Columns |
|---|---|
| `A` project | 2-3 job code; 4-11 start, 12-19 end (CCYYMMDD, local); 20-78 title |
| `B` session | 2-9 first date, 10-13 time; 14-21 last date, 22-25 time (UTC); 26-27 number of vectors; 28-42 software; 43-47 orbit source; 48-51 orbit accuracy (XX.xx m); 52-53 **coordinate system code**; 54-55 weather; 56-57 ionosphere; 58-59 time; 60 accuracy class; 61-66 agency; 67-74 processing date; 75-80 solution type |
| `C` vector | 2-5 from SSN; 6-9 to SSN; 10-20 dX, 21-25 σ; 26-36 dY, 37-41 σ; 42-52 dZ, 53-57 σ (all with 4 implied decimals, m); 58 `R` = rejected; 59-68 and 69-78 occupation identifiers `ADDDYSCCCC` |
| `D` correlation | five groups from column 2: row (3), column (3), correlation (9, 7 implied decimals) |
| `E` covariance | four groups from column 2: row (3), column (3), covariance (12, 8 implied decimals, m²) |
| `F` long vector | 2-5, 6-9 SSN; 10-22 dX, 23-27 σ; 28-40 dY, 41-45 σ; 46-58 dZ, 59-63 σ; 64 reject; 65-70, 71-76 occupations |
| `G` coordinate | 3 usage (1 = exact position used in processing); 6-9 SSN; 11-14 short name; 16-20 frame; 22-33 X, 35-46 Y, 48-59 Z (4 decimals); 61-64, 66-69, 71-74 σ |
| `H` station info | 2-5 SSN; 6-9 name; 10-17 four codes; 18-23 solution type; 24-78 comment |

Order: A once; then B, its C or F records, then D or E (never mixed). Matrix indices count components through the session: vector 1 = 1, 2, 3; vector 2 = 4, 5, 6. Only off-diagonal terms are given; the diagonal comes from the σ. The vectors are "to" minus "from", Earth-centred X, Y, Z in metres, in the frame of the coordinate system code; the σ are standard deviations in m, the `E` values covariances in m² ([math 05](../math/05-gnss.md), I.11, says the same and prefers `D`, because `E` resolves only 0.01 mm²). Codes 01-18 are in Annex N (04 WGS 84 broadcast from 1987, 15 ITRF94, 18 ITRF96); later codes are in the current [NGS list](https://geodesy.noaa.gov/) used for [02](02-gnss.md#ngs-g-file). Solution type: L1, L2, IF, WL..., then DD/TD/SD, then FX fixed, FL float, PF partly fixed.

Excerpt (Annex N, example 1, blanks restored by the table above):

```text
B19890622210419890623003201OMNI21JUL89    BDCST 200040101025NGS   19890919L1DDFX
C02860255   22818804  691  517712752 1665  621497962 1259 M1739APACIM1739AK60A
```

Session 1989-06-22 21:04 to 1989-06-23 00:32 UTC, 1 vector, software OMNI21JUL89, broadcast orbit good to 2.00 m, coordinate system 04, default weather model, no ionosphere correction, time parameters solved, class 5, NGS, processed 1989-09-19, L1 double difference fixed. Vector from 0286 to 0255: dX 2281.8804 m ± 0.0691, dY 51771.2752 ± 0.1665, dZ 62149.7962 ± 0.1259. Both occupations on day 173 of 1989. (The PDF text runs `200040101025` together; split by the table it is 200, 04, 01, 01, 02, 5.)

**4b. B-file.** Columns 1-6 sequence number, 7-10 record code between asterisks.

| Codes | Content | Class |
|---|---|---|
| `*10*`-`*13*` | title, project information, datum and ellipsoid | meta |
| `*20*`, `*22*` | horizontal direction set: first and further directions; sets counted, height of instrument and target, date, time, weather, instrument, repeats, rejection limit, σ | **raw means** |
| `*25*`-`*29*` | GNSS occupation: header, comment, measurement (antenna height, weather), clock | raw |
| `*30*`, `*32*` | horizontal angle set | raw means |
| `*40*`, `*42*` | vertical angle or zenith distance (`E`, `D`, `Z` in the angle code) | raw means |
| `*45*`, `*47*` | observed elevation difference, number of setups | level |
| `*50*`-`*54*` | taped, unreduced, reduced, long-line distances | raw or reduced by code |
| `*60*`, `*61*` | astronomic (Laplace), geodetic azimuth | raw / reduced |
| `*70*`, `*72*` | instrument, antenna | meta |
| `*80*`, `*81*` | control point: latitude and longitude, or UTM/state plane | coordinate |
| `*82*`, `*85*`, `*86*` | reference marks, deflection, heights (orthometric, geoid, ellipsoid) | height |
| `*90*`; `*91*`-`*93*` | fixed control; network and local accuracy, variance factor (newer edition) | accuracy |

`*22*` layout, as the pattern for `*32*` and `*42*`: 11-14 station; 15-16 set; 46-49 local time, 50 zone; 51-54 target; 55-58 target height (MMmm); 59 visibility; 60-61 repeats; 62-63 rejection limit; 64-72 clockwise direction DDDMMSSss; 73-76 internal, 77-80 external σ (SSss). `*20*` adds 17-22 book, 23-24 objects, 25-29 weather, 30-32 observer, 33-35 instrument, 36-39 height of instrument, 40-45 date YYMMDD. In `*42*` the angle is 64-71 and the angle code 72. 

| Record | Columns |
|---|---|
| `*51*` slant range | 11-14 station; 15-19 weather; 20-22 observer; 23-25 instrument; 26-29 height of instrument (MMmm); 35-40 date; 41-44 time, 45 zone; 46-49 target; 50-53 height of reflector (MMmm); 59 visibility; 60-61 repeats; 62-63 rejection limit (mm); **64-72 distance (MMMMMmmmm), instrument, reflector and refraction corrections already applied**; 73 `S`; 74-76 internal σ (mm, XXx); 77-80 external σ (ppm, XXXx) |
| `*52*` reduced distance | as `*51*`, but 26-29 geoid height (MMMm) and 30-34 elevation (MMMMm) of the station, 50-53 and 54-58 the same of the target; 73 = `G` to the geoid, `E` to the ellipsoid, `X` mark to mark |
| `*80*` control point | 11-14 station; 15-44 name; 45-55 latitude (DDMMSSsssss), 56 `N`/`S`; 57-68 longitude (DDDMMSSsssss), 69 `E`/`W`; 70-75 elevation (MMMMmm), 76 its code; 77-78 state or country; 79-80 order and type |
| `*86*` heights | 11-14 station; 17-23 orthometric height (MMMMmmm), 24 code, 25-26 order and class, 27 NGS indicator, 28-29 datum; 30-35 agency; 36-42 geoid height (MMMMmmm), 43 code; 46-52 ellipsoid height (MMMMmmm), 53 code, 54-55 order and class, 56 datum; 57-80 comment |

The other layouts are in the linked volume, pp. 2-43 to 2-86. No real B-file was tested. A sample exists, not opened here: `Ex4_bfile` in [noaa-ngs/htdp](https://github.com/noaa-ngs/htdp), which [file 05](05-gis-and-control.md) names.

**5.** Two-digit years in the B-file. Directions are means: faces are gone. Frame codes of old projects need the date to find the epoch. **6.** C/F + D/E → GNSS vector with full covariance; `*20*` → direction set; `*51*` → slope distance; `*80*`, `*86*` → control. **7.** NGS ADJUST (Fortran source public; not checked). **8.** Examples in Annex N. **9.** Links above.

## GeoLab IOB

**Verdict:** specified here (no real file could be had, see 8)

**1.** GeoLab network adjustment, first Microsearch, now GeoLab Solutions (Callon Dietz, Ontario). `.iob` ("input observations") is the input text; `.lst` the listing. Used mostly in Canada. The names of the records have been stable since the DOS versions; the pages read describe GeoLab 2020.

**2.** Public: [one page per record type](https://www.geolabsolutions.com/geolab-record-types-menu), all 83 pages read 2026-12-24. No limit on readers stated.

**3. Container.** ASCII, fixed columns, column 1 blank, record code in 2-5. A line that is not a valid record is a comment. `#include` inserts another file. `END` stops reading: data may follow it and is ignored.
- **Two layouts for most records**: column 10 blank = short names (12 characters); column 10 `*` = long names (31 characters). Test column 10 before slicing.
- Units: `LUNT` gives the default linear unit (7-8 name, 10-25 metres per unit); every record may name its own unit in its last field. Angles are degrees, minutes, seconds, or grads with `ANGT GRD` (7-9). Latitude and longitude are always DMS. Standard deviations of angles are seconds.
- Datum: `ELIP` holds an ellipsoid (name 7-22, semi-axes 24-36 and 38-50, shifts, rotations, scale). **No frame name and no epoch.** Map projections are declared by `TMER`, `XTMR`, `LAMB`, `XLAM`, `STER`, `XSTR`, `STGR`, `OMER`, each with a 7-character name (7-13) that coordinate records refer to; `QUAD` limits the area in which the next projection holds.

**4. Records.** Short layout first, long layout after the semicolon.

Coordinates. Columns 7, 8, 9 are flags that fix latitude, longitude, height: **0 or blank = free, any other character = fixed.** The same records give start values, or observations when they stand inside a `2DC`/`3DC` group.

| Code | Fields | Class |
|---|---|---|
| `PLH`, `PLO`, `PL` | station 11-22 ; 11-41. N/S 24 ; 43. Latitude D 25-27, M 29-30, S 32-40 ; 44-46, 48-49, 51-59. E/W 42 ; 61. Longitude D 43-45, M 47-48, S 50-58 ; 62-64, 66-67, 69-77. Height 60-71 ; 79-90 (`PLH` ellipsoidal, `PLO` orthometric, `PL` none). Unit 73-74 ; 92-93. Layer 76-81 ; 95-100. Description 83-133 ; 102-152. **A blank hemisphere means north or east** | coordinate |
| `NEH`, `NEO`, `NE` | station as above. Northing 24-39 ; 43-58. Easting 41-56 ; 60-75. Height 58-67 ; 77-86. Projection name 69-75 ; 88-94. Unit 77-78 ; 96-97 | coordinate |
| `XYZ`, `XY` | Earth-centred or plane coordinates; layout on the linked page | coordinate |
| `ASTR` | astronomic latitude and longitude, columns as `PL` | coordinate |
| `GEOI` | station; N/S deflection 24-40 ; 43-59; E/W deflection 42-58 ; 61-77 (sign, D, M, S each); undulation 60-71 ; 79-90; unit 73-74 ; 92-93 | geoid |
| `GFIL` | 7-70 name of a geoid file | geoid |

Conventional observations. Columns 7-9 name a `SIGM` record. From (or at) station 11-22 ; 11-41, to station 24-35 ; 43-73.

| Code | Value | σ | Class |
|---|---|---|---|
| `ANGL` | at 11-22, **from 24-35, to 37-48**, angle: sign 50, D 51-53, M 55-56, S 58-64 ; at 11-41, from 43-73, to 75-105, sign 107, D 108-110, M 112-113, S 115-121. Clockwise from *from* to *to* | 66-75 ; 123-132 | raw |
| `DSET` + `DIR` | one `DSET` (7-9 sigma id), then `DIR` lines of one station: sign 50, D 51-53, M 55-56, S 58-64 ; 75, 76-78, 80-81, 83-89 | 66-75 ; 91-100 | **raw direction set** |
| `AZIM`, `GAZI` | astronomic, geodetic azimuth; columns as `DIR`, but 50 ; 75 is `N` (or blank) or `S` for the zero direction | same | reduced or observed |
| `ZANG`, `VANG` | zenith angle, vertical angle about the plumb line; columns as `DIR`; refraction coefficient 77-86 ; 102-111 | same | **raw** |
| `GZAN`, `GVAN` | the same about the ellipsoid normal | same | reduced |
| `DIST` | mark-to-mark slope distance 50-64 ; 75-89; unit 77-78 ; 102-103 | 66-75 ; 91-100 | raw, reduced to the marks unless `HI`/`HT` are given |
| `EDIS` | distance on the ellipsoid, same columns | same | reduced |
| `OHDF`, `EHDF` | orthometric, ellipsoidal height difference 50-64 ; 75-89; length of the line 77-91 ; 102-116; unit 93-94 ; 118-119 | 66-75 ; 91-100 | level observation |
| `OHGT`, `EHGT` | height of one station 50-64; unit 77-78. The page prints the same columns for the long layout, although the other records shift: **not certain** | 66-75 | control |
| `HI`, `HT` | station 11-22 ; 11-41; height 24-33 ; 43-52; unit 35-36 ; 54-55. **Valid for that station until the next `HI`/`HT` for it; 0.0 resets it** | - | raw |

Refraction coefficients below 0.03 mean "no correction"; above 0.23 the program uses 0.23.

Coordinate and vector groups: header `2DC`, `2DD`, `3DC` or `3DD` (7-9 sigma id), the coordinate records, one matrix header, `ELEM` lines.

| Code | Fields | Class |
|---|---|---|
| `DXYZ` (in `3DD`) | from 11-22 ; 11-41, to 24-35 ; 43-73, dX 37-49 ; 75-87, dY 51-63 ; 89-101, dZ 65-77 ; 103-115, unit 79-80 ; 117-118 | **GNSS vector** |
| `COV`, `CORR`, `WGT`, `GENC` | 7-8 `CT` (X, Y, Z) or `LG` (**north, east, up**); 10-13 `UPPR` or `DIAG`; then modifiers: 15-24 constant and 26-35 factor for the whole matrix, 37-46 constant, 48-57 factor and 59-68 ppm for the diagonal, 70-79 constant and 81-90 factor for height or Z, 92-93 unit | covariance, correlation, weight, or simulated |
| `ELEM` | up to three elements: 7-29, 31-53, 55-77; unit 79-80. Upper triangle row by row; **every row starts on a new `ELEM` line**. After a `CORR` matrix the standard deviations follow in the same way | **covariance** |

In a `2DD`/`3DD` group with coordinates in place of `DXYZ`, the first station is subtracted from the others. Additions are made before factors, directly to the variances (not squared); only the ppm value is a standard deviation.

Weights and settings: `SIGM` (id 7-9; σ 11-20; ppm 22-31; centring at 33-42, from 44-53, to 55-64; auxiliary parameter 66-77 ; 66-96; unit 79-80 ; 98-99) is **added** to the σ of the observation. `VSCA` and `VSGL` (factor 7-22) scale the *variances* of everything after them. `AUX`/`AUXO` declare unknown scale, constant, rotation or shift parameters for a group. `4PAR`, `7PAR` transform the coordinate records after them until a blank one. `SSS` … `SSE` enclose side shots, which are not adjusted. `GRP`, `TITL` are names. Others (`ADEC`, `CDEC`, `LDEC`, `CLEV`, `COMP`, `CONF`, `CONV`, `CORR`, `FCOV`, `HCLV`, `HCMP`, `HIST`, `MAXI`, `PADJ`, `PGEO`, `PMIS`, `PREL`, `PRES`, `PSOL`, `RTST`, `VARF`) only steer the program; `SFMC` is output.

**Constructed** example from the tables (ruler in the first line):

```text
123456789012345678901234567890123456789012345678901234567890123456789012345678901234
 3DD
 DXYZ     A            B              1234.5678      -234.5678       345.6789 m
 COV  CT UPPR
 ELEM  4.0000000000000E-06    -1.0000000000000E-06     2.0000000000000E-06
 ELEM  5.0000000000000E-06    -1.5000000000000E-06
 ELEM  6.0000000000000E-06
```

Vector A to B in metres; variances XX, YY, ZZ 4, 5, 6 mm², covariances XY -1, XZ 2, YZ -1.5 mm².

**5. Lost or ambiguous.** Frame and epoch. The effective σ needs `SIGM`, `VSCA`, `VSGL`, centring and the matrix modifiers together. A misaligned line is silently a comment: report every line that begins with a known code but does not parse. Program options in a separate file can override the records.

**6. Mapping.** `DSET`/`DIR` → direction set; `ANGL` → angle; `ZANG`/`VANG` → zenith angle; `DIST` → slope distance; `OHDF` → level observation; `3DD` → GNSS vectors with full covariance (also between vectors); `3DC` → GNSS position with covariance; fixed `PLO`/`NEO` → control. `AUX`, `4PAR`, `7PAR` have no place in the model: metadata, and warn. Setup, faces, ppm are not in the file.

**7.** No open reader found. **8.** The ITRF local tie reports print GeoLab input ([Wuhan 2003](https://itrf.ign.fr/docs/local-ties/reports/Wuhan%20Colocation%20Survey%20v7.pdf), seen in a search result; the address answers 404 on 2026-12-24); no `.iob` file with terms was found. **9.** Links above.

## Columbus (Best-Fit Computing) text file

**Verdict:** specified here (examples of the maker's manual; its sample files come only with the program)

**1.** COLUMBUS network adjustment, version 3.8; the older name of the maker's current product is the same. Extension `.txt`. Written by the program ("Save as") and by hand.

**2.** Public: [Appendix A, ASCII input/output files, 2009-09-06](http://bestfit.com/legacy/Appendix_A.pdf), read in full 2026-12-24; [list of all chapters](http://bestfit.com/legacy/docum.shtml). Copyright notice only, no limit on readers.

**3. Container.** ASCII. Keywords start with `$`, in capitals. **No columns.** `!` at the start of a line, or `$BEG_SKIP` … `$END_SKIP` (can be nested), is comment. `$INCLUDE_FILE; name` inserts a file. Most records exist in two forms: keyword alone followed by one value group per line (fields split by blanks), and `_COMPACT` on one line split by `;`. Station names have up to 15 characters **and may contain blanks**.
- `$DATUM`: three lines: name (15), semi-major axis in metres, 1/f. No frame epoch. `$UNITS`: three lines: `M` metre, `I` international foot, `U` US survey foot, `C` chain; `D` degrees or `G` gon; `1` = DD.MMSSsssss, `2` = DDMMSS.sssss. **Both hold until repeated, and may change inside a file.** Without them the program's current settings apply: ask. `$OP_...` options are always in metres and DD.MMSS, whatever `$UNITS` says.
- Latitude north positive, longitude **east positive**. σ of angles in seconds.

**4. Records** (field order of the one-line form; the many-line form has the same fields unless noted).

| Keyword | Fields | Class |
|---|---|---|
| `$GEO_COMPACT` | station; lat; σ; long; σ; orthometric height; σ; geoid height; σ; ellipsoid height; σ; deflection NS; σ; EW; σ | coordinate |
| `$CART_COMPACT` | station; X; σ; Y; σ; Z; σ | coordinate |
| `$STATE_COMPACT`, `$UTM_COMPACT` | station; north; east (`..._ELEV_COMPACT` adds elevation) | coordinate |
| `$LOCAL_NEUE_COMPACT` | station; local north; east; up; elevation | coordinate |
| `$HEIGHT_COMPACT` | station; height; σ | coordinate |
| `$STA_DESC`, `$OBS_DESC` | station; text / text for the next observation | description |
| `$NET_1DFIX`, `2DFIX`, `3DFIX`, `1DCONS`, `2DCONS`, `3DCONS`, `$NET_IN_NET` | station: fixed, weighted by its σ, or free in the network | control |
| `$HOR_COMPACT` | **at; to; backsight**; angle right; σ; zenith; σ; slope distance; σ; HI; HT | **raw** |
| `$HORLEFT_COMPACT` | the same, angle to the left | raw |
| `$DIR_COMPACT` | at; to; direction; σ; zenith; σ; slope; σ; HI; HT; **set number** | **raw direction set** |
| `$AZ_COMPACT` | at; to; azimuth; σ; zenith; σ; slope; σ; HI; HT | mixed |
| `$BEAR_COMPACT` | at; to; bearing; σ; quadrant (NE, SE, SW, NW); horizontal distance; σ | reduced |
| `$GPS_COMPACT` | at; to; dX; dY; dZ; **XX; XY; YY; XZ; YZ; ZZ** | **GNSS vector + covariance** |
| `$GPS` (many lines) | dX XX XY XZ / dY YY YZ / dZ ZZ | the same, **other order** |
| `$NEU_COMPACT` | at; to; dN; σ; dE; σ; dU; σ | vector |
| `$HGTDIFF_COMPACT` | at; to; difference; σ, **or line length, or number of setups** (a program option decides) | level observation |
| `$SURF_COMPACT`, `$SURFCRD_COMPACT` | at; to; geodetic azimuth; σ; geodesic (or chord between the ellipsoid points); σ | reduced |
| `$AZIMUTH_ONLY`, `$DIRECTION_ONLY`, `$ZENITH_ONLY`, `$CHORD_ONLY` | at; to; value; σ; HI; HT (`DIRECTION`: + set number) | raw |
| `$HORIZ_ANGLE_ONLY`, `$HORIZ_ANGLELEFT_ONLY` | at; to; backsight; angle; σ; HI; HT | raw |
| `$BEARING_ONLY`; `$HORIZ_DIST_ONLY` | at; to; bearing; σ; quadrant / at; to; distance; σ | reduced |
| `$GEO_COORD_NEUCOV` | station; lat; long; height; NN; NE; EE; NU; EU; UU | GNSS position + covariance |
| `$GEO_COORD_ENUCOV` | the same with EE; EN; NN; EU; NU; UU | the same |

In the many-line form of `$DIR` the third line is `set number, HI, HT`; in `$HOR` and `$AZ` HI and HT stand on two lines at the end.

`NOOBS` in a value means "not measured". `$DISABLE_OBS_POS_1` … `_3` and `$DISABLE_OBS_SET` switch off parts of the next observation; the data stay in the file.

**State that acts on all later lines until changed:** scale of the values `$S_CRD`, `$S_HD`, `$S_HGTDIFF`, `$S_X`, `$S_Y`, `$S_Z`, `$S_N`, `$S_E`, `$S_UP`, `$S_GEODESIC`, `$S_GEOCRD`; scale of σ `$S_..._SD`; scale of a covariance matrix `$S_XYZ_COV`, `$S_GEO_COV`; a common σ in place of the written one `$G_..._SD`, `$G_..._VAR` (0 = off); centring `$CENTERING_HORANGSET_SD; at hor; at vert; to hor; to vert; bs hor` and its `AZSET`, `DIRSET`, `BEARSET`, `NEUSET`, `GPSSET`, `HGTDIFFSET` forms; `$PPM_CHORDDIST`, `$PPM_HORIZDIST` (added to σ, not to the distance). `$HGT_UPDATE` (`O`, `G`, `H`) says which of the three heights is computed from the two others; default `H`. `$STATION_TYPE_FOR_OBS` (`3D_GEO`, `2D_NE`, …) creates missing stations **with coordinates zero**.

Excerpts (**real**, printed in the manual, pp. A-24, A-25):

```text
$HOR_COMPACT; 5010; BENTLY; MACK; 7.2913; 1.7; 90.2738; 0.5; 42784.15; 0.05; 1.6; 1.2
$GPS_COMPACT; 12; 14; -3761.27; 1417.52; 446.34; 0.004; -0.001; 0.003; -0.002; 0.001; 0.005
```

At 5010, backsight MACK, to BENTLY: angle right 7°29'13" ± 1.7", zenith 90°27'38" ± 0.5", slope distance 42784.15 ± 0.05, HI 1.6, HT 1.2. Vector 12 to 14: XX 0.004, XY -0.001, YY 0.003, XZ -0.002, YZ 0.001, ZZ 0.005; the manual prints the same vector in the many-line form, which proves the two orders.

**5. Lost or ambiguous.** Station names with blanks forbid splitting at blanks in the many-line form. The meaning of the weight in `$HGTDIFF` and all missing settings live in the program. Correlations between vectors of one session cannot be written. No faces, ppm, times.

**6. Mapping.** `$DIR` by at + set number → direction set; `$HOR` → backsight, angle, zenith, slope distance; `$GPS` → GNSS vector with covariance; `$GEO_COORD_...` → GNSS position with covariance; `$HGTDIFF` → level observation; `$NET_...FIX/CONS` → control. Scales must be applied and also kept as metadata.

**7.** No open reader found. **8.** The manual prints whole files (Appendix A from p. A-42); the `*.TXT` demo files come only with the program, which was not downloaded. **9.** Links above.

## JAG3D, ADJUST output

**Verdict:** partly specified

| Format | What is known | Use instead |
|---|---|---|
| JAG3D | open source (GPL-3.0) Java program. It reads plain text files, **one file for each kind of observation** (levelling, direction, horizontal distance, slope distance, zenith angle, GNSS 1D, 2D, 3D) and for points; `#` starts a comment; lines that do not parse are dropped without a message. Fields split at blanks, decimal point; units are those set in the program. Terrestrial line: `from to value`, `from to value s`, `from to ih th value` or `from to ih th value s`; **`s` below 1 is the standard deviation, 1 or more is the distance used for weighting**. 3D GNSS vector: `from to dY dX dZ [σ…]`; 3D point: `name Y X Z [σ…]` (also split at `;`): **Y (east) before X (north)**. One σ serves all axes, two are plane and height, three are given one by one. No covariance. Sources: [readers](https://github.com/applied-geodesy/jag3d/tree/master/JAG3D/src/org/applied_geodesy/jag3d/ui/io/reader) and [rows](https://github.com/applied-geodesy/jag3d/tree/master/JAG3D/src/org/applied_geodesy/jag3d/ui/table/row) (read 2026-12-24; the 1D and 2D forms and the units were not followed further). It also has readers for GSI, M5, GKA, Z, DL-100, HeXML and JobXML: useful witnesses | GNU Gama, STAR*NET `.dat` |
| ADJUST output, STAR*NET `.lst` | reports for people | the input files |

Missing of the nine points for JAG3D: 1, versions: the row layouts were read from the present code, older ones not compared. 2: no document; the code is the specification (GPL-3.0: do not copy it, the layout may be read). 3: UTF-8 is not confirmed; units and coordinate system are settings of the program, never in the file. 5: point codes, faces, instrument data and covariances have no field. 6: line → observation with σ; point → coordinate; a value of `s` of 1 or more → distance for weighting, not σ. 7: JAG3D itself. 8: no licensed sample file looked for: the files are made by the user. 9: links in the table. ADJUST and `.lst` are reports: no point applies.

## Autodesk field book (FBK)

**Verdict:** specified here (observation and point commands)

**1-2.** Autodesk, for Civil 3D, Land Desktop and earlier; `.fbk` text in the "survey command language". Public: [point creation commands](https://help.autodesk.com/cloudhelp/2024/ENG/Civil3D-UserGuide/files/GUID-1C0AC1FD-6D40-4392-B38E-81D339FD5CDC.htm), [point location commands](https://help.autodesk.com/cloudhelp/2019/ENU/Civil3D-UserGuide/files/GUID-A839FDAE-0F26-4225-A4CF-D6332EC8B714.htm), [syntax](https://help.autodesk.com/cloudhelp/2015/ENU/Civil3D-UserGuide/files/GUID-345391C5-A9A8-4304-916C-E25A1256E51C.htm); Trimble's [FBK stylesheet](https://help.fieldsystems.trimble.com/trimble-access-downloads/Stylesheets/GeneralSurvey/FBK%20file.xsl) (read 2026-12-24).

**3.** ASCII, one command per line, separated by blanks. `[ ]` required, `( )` optional. Descriptions with blanks or digits stand in `"`. Angles `DDD.MMSS`. The comment sign is **unknown**: neither the three Autodesk pages nor Trimble's stylesheet show one (`!` is often named). A `UNITS` line gives length (`FOOT`, `USFOOT`, `METER`), angle (`DMS`, `DECDEG`, `GRAD`, `MILS`) and, in Trimble's output, `ANGLES RIGHT ZENITH`. Without it, ask.

**4.**

| Command | Fields | Class |
|---|---|---|
| `NEZ`, `NE`, `NE SS` | (pt) N E (level) (desc); `NE SS` not control | coordinate |
| `LAT LONG` | (pt) lat long (desc) | position |
| `STN` | pt (instrument height) (desc) | raw height |
| `AZ`, `B` | pt1 pt2 azimuth; bearing quadrant | reduced |
| `BS` | pt (orientation = circle reading) | raw |
| `PRISM` | height, valid until changed | raw |
| `AD`, `AD VA`, `AD VD` | (pt) angle distance [vertical angle or vertical distance] (desc) | raw / reduced |
| `F1`, `F1 VA`, `F1 VD`, `F2 ...` | as `AD`, by face | **raw** |
| `ZD`, `BD`, `DD` (+ `VA`, `VD`) | azimuth; bearing and quadrant; deflection angle | mixed |
| `STADIA` | angle, distance, staff, vertical angle | raw |
| `TP OFFSET`, `SKIP`, `AP ON/OFF` | offset point; numbering | meta |
| `BEG`, `C3`, `MCS`, `MCE`, `END`, ... | figures: begin, three-point curve, multi-point curve, end | linework |

**The distance is a slope distance only with `VA`; otherwise it is horizontal.** Autodesk's page names a quadrant field but not its values (1-4 = NE, SE, SW, NW is usual): check against a coordinate. Trimble also writes `JOB "name"`, `TEMP`, `PRESS`, `EDM OFFSET`, `CONT`, `CLOSE` and `VA` (vertical angle alone). `ATMOS ON/OFF`, `CR ON/OFF` (curvature and refraction), `PRISM CONSTANT`, `PRISM OFFSET`, EDM, COLLIMATION and SCALE FACTOR change how later lines are reduced: an unknown command must raise a warning.

```text
AD VA 5 67.5757 100.63 91.1546 IPF
```

Point 5: angle 67°57'57", slope distance 100.63, vertical angle 91°15'46" (a zenith angle by its size; the job sets the kind), description IPF (Autodesk's example).

**5-9.** Two faces survive; standard deviations are job settings. Maps to station, backsight, angle, slope distance, zenith, figure codes. No open reader confirmed; no licensed sample confirmed.

## Geodimeter / Trimble `.job`, `.are`, `.raw` (label = value)

**Verdict:** partly specified

Spectra Precision/Geodimeter instruments and Trimble 3600/5600. One `label=value` per line. Source: Trimble's [GDM job stylesheet](https://help.fieldsystems.trimble.com/trimble-access-downloads/Stylesheets/GeneralSurvey/GDM%20job.xsl) (read 2026-12-24). `.job` = observations, `.are` = coordinates (`5`, `4`, `37`, `38`, `39`), but a real `.are` file held set-ups and observations too: decide by the labels, not by the extension.

| Label | Meaning | Class |
|---|---|---|
| 0 | text | meta |
| 2, 3 | station, instrument height | raw |
| 4, 5, 6 | code, point, target height | raw |
| 7, 8 | horizontal and vertical angle, face 1 (vertical circle below 180°) | **raw** |
| 17, 18 | horizontal and vertical angle, face 2 | **raw** |
| 9 | slope distance | **raw** |
| 21, 62 | backsight circle or azimuth; backsight point | reduced / raw |
| 11 | in the real file 0.000 after the backsight circle; meaning **unknown** | - |
| 23 | units, four digits in Trimble's output: pressure (1, 4 mbar/hPa, 2 mmHg, 3 inHg), temperature (1 °C, 2 °F), distance (1 metre, 2 foot, **which foot is not said**), angle (1 gon, 2 `DDD.MMSS`, 3 decimal degrees, 4 mil). Can be missing | meta |
| 30, 33, 56, 74, 58, 59 | ppm, prism constant, temperature, pressure, earth radius, refraction | meta |
| 37, 38, 39 | north, east, elevation | coordinate |
| 40, 41, 42 | stake-out differences in N, E, elevation | reduced |
| 46 | a small positive number after coordinates computed at set-up (0.001 to 0.011), probably a standard deviation: **unknown** | - |
| 50, 51, 52, 55 | job, date, time, instrument serial | meta |
| 90-99 | user labels | attribute |

A value stays in force until its label comes again. **`37`-`39` belong to the point named last: after `2` to the station, after `62` to the backsight, after `5` to the point.**

Real excerpt (`BSG-08-11-19.are`, written one label per line, joined here):

```text
2=1000  37=498.875  38=490.567  39=-0.229
62=1  37=500.000  38=500.000  39=0.000  21=92.4461  11=0.000  3=1.650
5=3  4=FIX  6=0.000  7=107.1313  8=100.5089  9=9.111  37=497.857  38=499.622  39=1.348
```

Station 1000 at N 498.875, E 490.567, elevation -0.229, instrument height 1.650. Backsight point 1, circle 92.4461 gon, which equals the azimuth to N 500, E 500. Point 3, code `FIX`, target height 0: circle 107.1313 gon, zenith 100.5089 gon, slope distance 9.111 m. From these N 497.857, E 499.622 and elevation -0.229 + 1.650 - 0.073 = 1.348. The file has no `23`: the units follow from this agreement. For all 105 points the coordinates follow from the readings within 1.6 mm.

Missing of the nine points: 1, versions: the stylesheet names none. 2: no Geodimeter label list from the maker found in public; the stylesheet states no terms against readers. 3: text, one label per line; encoding not stated; units by label `23` or by the test above; no coordinate system. 5: which foot, whether `9` already holds the prism constant `33` and the ppm `30`: **unknown**; no standard deviations confirmed (`46`). 6: `2`, `3`, `62`, `21` → setup; `5`, `4`, `6`, `7`, `8`, `9`, `17`, `18` → raw readings; `37`-`39` → coordinate; `30`, `33`, `56`, `74` → metadata. 7: no open reader found. 8: one file of Total Open Station, see [tests](#tests-on-real-files). 9: link above.

## KOF (Norway)

**Verdict:** specified here

**1.** KOF (*Koordinat- og Observasjonsformat*), Norkart, since 1988; versions 1 and 2 (January 2005: new `01` line). Used across Norway for field data and points. Extension `.kof`. **2.** Public: Norkart, *KOF spesifikasjon*, version 2.00, 12.08.2005 (footer 26.09.2005). The [university address](https://home.hvl.no/ansatte/hny/GNSScad/KOF_Edit.pdf) answers 404; read from the [web archive's copy of 2026-06-09](https://web.archive.org/web/20260609200131/https://home.hvl.no/ansatte/hny/gnsscad/KOF_Edit.pdf), not from the issuer (read 2026-12-24; not checked against the publisher's copy). It addresses developers and may change without notice; no licence terms. Widths agree with Trimble's [KOF stylesheet](https://help.fieldsystems.trimble.com/trimble-access-downloads/Stylesheets/GeneralSurvey/KOF%20file.xsl) except `46`, see there.

**3. Container.** Text lines of at most 80 columns. Column 1: blank, or **`-` = the line is switched off** (do not import it). Columns 2-3: block number. From column 5: fields with one blank between; text left-justified, numbers right-justified (files in practice shift them inside the field: trim), missing = blank. `!` starts a comment at the end of some lines. Count characters, not UTF-8 bytes; the encoding is not stated. Files in practice also write `_` after the block number (`09_91`). Coordinate system: only a number or name in `01`; no list is given in the document (**unknown** codes: keep the text and ask).

**Units are in the `01` line**, columns 44-55: `$`, then digit 1 axis order (**1 = north first, 2 = east first**), digit 2 angles (**1 = gon, 2 = degrees of 360**), digit 3 distances (**1 = metre, 2 = feet**), the rest free. `$` is the mark of version 2: **without it the line is version 1** (job 5-16, date 18-29, road number 31-42, municipality 44-55, observer 57-68) and carries no units. Then, or without any `01` line:

- Angles: the document's own examples are all in gon. Test: any horizontal value of 360 or more, or level sights near 100 and face-2 sights near 300, mean gon; level sights near 90 and 270 mean degrees. With a station and two known targets, the angle from coordinates must equal the difference of the readings in the right unit. Not conclusive: ask, with gon as the proposal.
- Whether degrees are decimal or packed is **unknown** (the document does not say; no such file was met): check with two known targets, else ask.
- Axis order: compare one point with control, or with the usual size of eastings in the zone (a UTM easting has six digits before the point). A station with two known targets decides it too: the angle from coordinates has the sign of the reading in the right order and the opposite sign in the wrong one (the test of the [GTS-7 entry](#topcon-gts-7-and-gts-7-raw)). One known target is not enough. Not conclusive: ask.
- Coordinates, heights and distances have the same unit (the document names one digit for all lengths, called distance); without `01`: metre as proposal, checked against one distance between known points.

**4. Blocks** (columns; P = point 5-14, C = code 16-23, B = calculation code 59-60, N = note 62-68):

| Block | Fields | Class |
|---|---|---|
| `00` | free text | meta |
| `01` | job 5-16; date `DDMMYYYY` 18-25; version 27-29; coordinate system 31-37; municipality number 39-42 (`0000` = not given, by its look); units 44-55; observer 57-68. Stands above the data | meta |
| `02` station | P; C; instrument number 25-32; pressure mmHg 34-41; temperature °C 43-50; instrument height 52-57; B; N | raw |
| `03` observation | P; C; horizontal reading 25-32; vertical reading 34-41 (**zenith angle**: 100 gon is level); slope distance 43-50; target height 52-57; B; N | **raw** |
| `04` observation | as `03`, but 34-41 height difference, 43-50 horizontal distance | reduced |
| `05` coordinate | P; C; X 25-36; Y 38-48; orthometric height 50-57; B; N. X is the first axis named in `01` | coordinate |
| `06` profile | as `05`: profile number, offset, height | coordinate |
| `08` attribute | code 5-7, then up to 4 values, free format; stands **before** its point. `160` = quality: method, accuracy | attribute |
| `09` program | code 5-6 (below); point it connects to 8-17; free text 19-68 | linework |
| `11`, `12` | Telenor: administration; attributes as free text 5-74 | meta |
| `20` | ppm and addition constant (metre), free format. **Already applied to the distances**: information only, never apply it | meta |
| `31`, `41` | GNSS base: P; C; receiver number 25-32; antenna height 64-69; B 71-72; N 74-80 | raw |
| `32` / `35` | base / point: P; C; latitude 25-37; longitude 39-51; ellipsoid height 53-62; antenna height 64-69; B 71-72; N 74-80 | position |
| `33` | vector as differences of latitude, longitude, height; columns as `32` | **GNSS vector** |
| `42` / `45` | base / point, earth-centred: P; C; X 25-36; Y 38-49; Z 51-62; antenna height 64-69; B 71-72; N 74-80 | position |
| `43` | vector dX, dY, dZ in metres; columns as `42`; it runs from the last `41`/`42` to this point | **GNSS vector** |
| `44` | for the `43` or `45` before it: **standard deviations** x 5-12, y 14-21, z 23-30; correlations xx 32-38, xy 40-46, xz 48-54, yy 56-62, yz 64-70, zz 72-78 (xx, yy, zz = 1.0000) | **covariance** |
| `47` | for the `45` before it: variances xx 5-16, yy 18-29, zz 31-42; covariances xy 44-55, xz 57-68, yz 70-81 (one column beyond the document's own limit of 80: read to the end of the line); in m² | **covariance** |
| `46` | date `DDMMYYYY` 5-12; time UTC `HH:MM:SS` 14-21; satellites 23-24; PDOP 26-30; antenna height 32-37; positions averaged 39-41; method 43-45. Trimble writes other widths (satellites 3, PDOP 6, height 7, positions 4, method 4): split at blanks | meta |
| `50` | as `05` with ellipsoid height | coordinate |
| `51` | as `44`, for the `05` or `50` before it | **covariance** |
| `82` levelling start | P; C; instrument number 25-32; height 38-48; method 50-51 (1 BF, 2 BFFB, 3 BFBF, 4 BBFF); N 53-59 | reduced |
| `84` levelling | P; C; staff reading 25-35; distance 37-45; height 47-57; kind 59-60 (31 back 1, 32 fore 1, 33 intermediate, 35 back 2, 36 fore 2); note 62-66; repeat code, the kind repeated, after it | **raw** + reduced height |
| `85` height | P; C; height; B; N. The document's width list and its mask differ (47-57 or 38-48): split at blanks | coordinate |

Calculation codes: in `02` 30 traverse, 31 free station, 32 known station, 33 other; in `03` 34 auxiliary point, 35 control sight, 36 snap to an earlier point, 37 single point inside a line, 38 double measurement. Program codes of `09`: 39 start of single points (ends a set), 40 start of a set, 41 start of a half set with index correction, 62-64 ABC measurement, 72-79 and 82-89 start of 2 to 9 lines at once (the same order each time; reversed every other time), 91 line, 92 spline, 93 arc, 94 cloud of points, 96 end and close, 99 end. 50-59 belong to one program. Methods in `46` (SOSI): 91, 92 code, 93 static, 94 other phase (Trimble uses it for network fixed), 95 with inertial, 96 RTK fixed, 97 float.

Latitude and longitude in `32`/`35`: the document names no unit; its example `60.189423981` fits only decimal degrees (as packed it would hold 94 seconds). The datum is **unknown** from the file.

Real excerpts:

```text
 05 ÆØÅ1                6569635.303   624579.208   73.838
```

Columns 5-14 point, 16-23 code (empty), 25-36 first coordinate, 38-48 second, 50-57 height; count characters, not UTF-8 bytes. The file has no `01` line. North first follows here from the size: a UTM easting has six digits before the point, so 6569635.303 is north and 624579.208 east; height 73.838. Unit not stated in the file; metre, since the numbers are UTM.

```text
 01 EXP          24042023   2     210 0000 $22100000000           NN
 05 001        2430        83711.914 1193605.427    5.000
```

Job EXP, 24 April 2023, version 2, system number 210 (the file's comment says ETRS89 / NTM zone 10), units `$22100000000`: `2` east first, `2` = degrees, `1` = metre, rest free: point 001, code 2430, east 83711.914 m, north 1193605.427 m, height 5.000 m; observer NN.

Observations, printed in the document (section 4.1). The conversion of the PDF to text lost the blanks, so these lines were set again by a script from the column table above; the values are the document's. Units `$111`: north first, gon, metre. The document prints its two `05` lines with `-` in column 1 (switched off); shown here as active:

```text
 05 TP1        1000       222357.900  -14987.600  147.800
 05 TP3        1000       222410.100  -14820.600  123.300
 02 TP1        1000                                 1.500 32 KJENT O
 03 TP3                 106.2396
 03 HP2        HP.25    295.5929 100.0234   31.096  1.430 34
 02 HP2        HP.25                                1.430 32 KJENT O
 03 TP3                 104.6336
 03 TP1                  95.5930  99.9764   31.096  1.500
```

TP1: north 222357.900 m, east -14987.600 m, height 147.800 m, code 1000; TP3 likewise. Station TP1, instrument height 1.500 m, known station (32), note `KJENT O`. TP3 is sighted at 106.2396 gon for orientation only. HP2, code HP.25: circle 295.5929 gon, zenith 100.0234 gon, slope distance 31.096 m, target height 1.430 m, auxiliary point (34). Then station HP2, instrument height 1.430 m, with TP3 at 104.6336 gon and TP1 at 95.5930 gon, zenith 99.9764 gon, 31.096 m, target height 1.500 m.

**Tests.** Three real files, 145 `05` lines, none left over. The printed job recomputed (azimuth TP1 to TP3 from the coordinates, minus 106.2396, plus 295.5929 gives the azimuth to HP2, and with 31.096 m its position): at HP2 the angle between TP1 and TP3 follows from the coordinates and the readings at TP1 as 9.0445 gon; the printed readings give 9.0406 gon (0.6 mm on 10 m); with 360 degrees it would be 352. The printed levelling: 165.13700 + 1.49347 - 1.86922 = 164.76125, as printed. No real file with `02`, `03` or GNSS lines was found (searched 2026-12-24).

**5. Lost or ambiguous.** Face only from the zenith angle; no standard deviations for total station readings; prism constant and ppm are applied, their values only in `20`; units and axis order missing in version 1. **6. Mapping.** `02` → station setup; `03` → direction, zenith angle, slope distance; `04` → reduced; `05`, `50` + `51` → coordinate with covariance; `42` + `43` + `44` → GNSS vector with covariance (σ and correlations multiplied out); `82`, `84` → level observations; `09`, code, `08` → linework, code, attributes; rest metadata. **7.** [kof-parser](https://github.com/norwegian-geotechnical-institute/kof-parser) (Python, MIT; read 2026-12-24; only `01` and `05`). **8.** Its test folder (MIT), see [tests](#tests-on-real-files). **9.** Links above.

## AASHTO SDMS

**Verdict:** partly specified

US state highway departments. Text with two-letter tags, `TAG:value`. The [AASHTO technical guide](https://infostore.saiglobal.com/en-us/standards/AASHTO-SDMS-2000-808_SAIG_AASHTO_AASHTO_1751/) is sold, so it was not read; tags below are those written by Trimble's [SDMS stylesheet](https://help.fieldsystems.trimble.com/trimble-access-downloads/Stylesheets/GeneralSurvey/SDMS.xsl) (read 2026-12-24).

| Tag | Meaning in Trimble's output |
|---|---|
| `PR`, `NM`, `TK` | project (file name), name of the job, task (`COM`) |
| `AC` | activity: `PR` project header, `OS` occupied station, `BS` backsight, `SS` side shot or coordinate, `SR` resection shot |
| `UA`, `UL`, `UT`, `UP` | units: angle (`D` = DDD.MMSS, `G` gon), length (`M`, `F`), temperature (`C`, `F`), pressure (`B` mbar, `I` inHg) |
| `RE`, `OB` | recorder, observer (both filled with the operator) |
| `DT`, `TM` | date, time |
| `IT`, `SN`, `PM`, `PC` | instrument type, serial number, EDM ppm, prism constant |
| `TE`, `BP` | temperature, **barometric pressure** |
| `PN`, `FE`, `FC` | point number; feature code; **face, 1 or 2** (only in rounds) |
| `YC`, `XC`, `ZC` | **`YC` = north, `XC` = east**, elevation |
| `YY`, `XX`, `ZZ` | north, east, elevation of an RTK point |
| `IH`, `SH` | instrument height, target height |
| `HZ`, `VT`, `DS` | horizontal circle, vertical angle, slope distance (**raw**) |
| `SE` | number of the round |
| `RO`, `LO` | offset across, offset along the line of sight |
| `HD`, `CS`, `ZN`, `VD` | written only as "not set"; `CS` scale factor, `ZN` zone, `HD`, `VD` datums by their names: **not confirmed** |

The value -999999 means "not set".

Missing of the nine points: 1, versions: the guide is dated 2000 in its title; Trimble's stylesheet names none. File extension `.prj` ([Carlson](https://files.carlsonsw.com/mirror/manuals/Carlson_2022/source/Survey/Survey/Edit_Process_SDMS_File/Edit_Process_SDMS_File.html)). 2, terms: the guide is sold and was not bought, so its full tag list is **unknown** (state manuals searched twice 2026-12-24, none found). 3: text lines; encoding not stated; units by `UA`, `UL`; which foot **unknown**; zone only as free text in `ZN`. 4, excerpt: no public file found, and none is constructed because the maker's line rules were not read. 5: face only in rounds; no standard deviations among the tags. 6: `AC:OS` → station, `AC:BS` → backsight, `AC:SS`, `AC:SR` → raw readings or coordinate, by the tags that follow; `FE` → code; the rest metadata. 7: no open reader found. 8: none found. 9: links above.

## Survey Pro .job/.survey, SMI, CR5, Carlson .crd/.cgc, FieldGenius .dbf/.xml

| Format | Verdict | What is known | Lawful way in |
|---|---|---|---|
| Survey Pro `.job`, `.survey` | closed | binary job files of TDS/Spectra Survey Pro; no layout found | export `.raw`/`.rw5` (raw record) from the same program; it keeps angles, distances, vectors and covariance (`BL`, `CV`) |
| TDS `.cr5` | closed | binary coordinate file ([Carlson](https://files.carlsonsw.com/mirror/manuals/Carlson_2022/source/General/Points/Convert_CRD_to_TDS_CR5__TDS_CR5_to_CRD/Convert_CRD_to_TDS_CR5__TDS_CR5_to_CRD.htm)); FieldGenius writes a [sequential and a non-sequential kind](https://s3.microsurvey.com/fieldgenius/Help/Content/CR5_Export.htm) (search extract). Byte layout **unknown**: web searched 2026-12-24, no description, reader or sample found | export ASCII points |
| SMI `.raw` | partly specified | see below | read it as below, or convert to RW5 in Carlson |
| Carlson `.crd`, `.cgc`, `.crdb` | closed | binary coordinate files (`.crdb` is a SQLite database: Carlson's [manual](https://files.carlsonsw.com/mirror/manuals/Carlson_2022/source/GIS/GIS_Data/Point_GIS_Editor/Point_GIS_Editor.html), search extract 2026-12-24, names a coordinates table with fields P, N, E, Z, D and more); coordinates and description only | Carlson: export ASCII; use the RW5 for observations |
| FieldGenius `.dbf`, `.xml` | partly specified | dBase table of coordinates; project settings | the `.raw` file holds the observations |

Missing of the nine points: the layouts of the closed files (`.job`, `.survey`, `.cr5`, `.crd`, `.cgc`) are not published, so points 3 to 6 cannot be filled; no open reader and no licensed sample were found or, for `.crd` and `.cgc`, looked for. FieldGenius `.dbf`, `.xml`: no description of their fields on the maker's help pages read; a dBase table names its own columns, so map by name and ask for units.

### SMI raw

**Verdict:** partly specified (from two printed files, no specification)

Text of SMI collectors, extension `.raw`. Sources, read 2026-12-24: [STAR*SMI manual](https://s3.microsurvey.com/support/Knowledgebase/SN_Troubleshooter/StarSMI.pdf) and Carlson's raw data page linked above. A header line names the records: SS side shot, TR traverse, OC occupied coordinates, PC point coordinates, CM comment, OS occupied station, TS time stamp, `e` electronic, `m` manual.

```text
CM TS WED 03/29/95 01:33:17P
PC  1 5000.00000 5000.00000 227.2318
TR e HI:5.750 HR:5.250 SET CP
1   3       62 BAZ:359.22430            AR:183.19150 ZA:90.11050 SD:506.300
                                             183.19160
```

`CM TS`: weekday, date `MM/DD/YY`, time with `A` or `P`. `PC`: point, two coordinates (which is north is **unknown**), elevation. `TR` or `SS`: `e`/`m`, instrument height, rod height, description to the end of the line. Next line: **backsight, occupied point, foresight**, then BAZ azimuth to the backsight, AR angle right, ZA zenith angle, SD slope distance. A line with a number alone repeats the reading above it. **Observations are separated by a blank line.** Angles packed `DDD.MMSSs`. Distance unit: not in the lines shown; the manual speaks of units in a file header it does not print: **unknown**, ask. OC and OS lines are not printed: **unknown**.

Proof: 359°22'43" + 183°19'15.5" + 180° gives the next BAZ 2°41'58.5", as printed; the station after it gives 59°12'46.2" against 59°12'46.0". STAR*SMI averages the repeated angle to 183-19-15.50.

A description starting with `#` can be a STAR*SMI instruction (`#ALVIN IRON PIPE` renames the point): offer it, do not apply it silently. Lost: prism constant, ppm, standard deviations. Mapping: TR/SS → setup, backsight, angle, zenith, slope distance; PC → coordinate; CM → metadata. No open reader and no real file found (searched 2026-12-24).

Missing of the nine points: 1, versions: not named. 2: no specification found (searched 2026-12-24), so no terms. 3, coordinate system: none. 9: links above.

## Stonex, CHC, South, ComNav, GeoMax, Emlid

**Verdict:** closed or varying: use the named export

| Maker | Way in |
|---|---|
| Emlid Flow | CSV with header (below); RINEX and raw UBX for post-processing |
| GeoMax | GSI in instruments of the Leica family; X-PAD: a reseller page lists GSI, LandXML and SDR for **import**; its export list is **unknown** (one search 2026-12-24, no maker page found) |
| Stonex (Cube-a), CHC (LandStar), South (SurvStar, EGStar), ComNav (Survey Master) | custom CSV, DXF. RW5 files headed "Stonex Cube-a v6.3" (South receiver) and "Stonex SurvCE" exist in an [open project's tests](https://github.com/OpenRoLand/rw5/tree/master/tests/fixtures), with latitudes in decimal degrees in the first (see the RW5 entry); for CHC and ComNav **unknown**. Ask for RW5 where offered, else CSV with precision columns, plus RINEX for raw GNSS |

Emlid's "all columns" CSV, header as [posted by a user](https://community.sparkfun.com/t/request-for-a-sample-emlid-project-csv-file/66823), options in [Emlid's guide](https://docs.emlid.com/emlid-flow/export-projects/) (read 2026-12-24): Name, Code, Easting, Northing, Elevation, Description, Longitude, Latitude, Ellipsoidal height, Origin, Tilt angle, Easting RMS, Northing RMS, Elevation RMS, Lateral RMS, Antenna height, Antenna height units, Solution status, (Correction type), Averaging start, Averaging end, Samples, PDOP, GDOP, Base easting, Base northing, Base elevation, Base longitude, Base latitude, Base ellipsoidal height, Baseline, Mount point, CS name, satellite counts per system. **East comes first.** Columns differ by version: map by header name. RMS gives variances only; a vector to the base can be formed from the base and rover positions, but its covariance is not in the file.

Missing of the nine points: these are programs, not formats; their own job files are unpublished, so points 2 to 6 can be filled only for the exports, which are described in the entries they point to (RW5, GSI, LandXML). Emlid CSV: 2, no layout promise by the maker; 3, the coordinate system is only the name in `CS name`, height type by the column name; 5, no covariance; 6, → coordinate with quality, base and baseline as metadata; 7, any CSV reader; 8, a header posted by a user, no licensed file.

## Field codes and linework conventions

**Verdict:** specified here for the default codes; the code tables themselves are set by each office

A description holds one or more **feature codes**, an optional string number, and **control codes** for linework. All of it is text typed by a person. Import the raw text unchanged, then apply a code table chosen by the user.

| Action | Carlson (default) | Trimble action name | Civil 3D |
|---|---|---|---|
| start line | new number after the code (`EP1`) or start code | Start | `B` in Autodesk's example |
| end line | end code | End | set in the linework code set |
| start / end curve | `PC` / `PT`; `CTOG` toggles | Start Arc / End Arc (tangential); New Arc / End On Arc (not tangential) | code set |
| close | `CLO` | Close Line | code set |
| rectangle | `RECT` [width] | Start Rectangle (FXL 5 or later) | code set |
| circle | `CIR` [radius] | Start Circle Edge, Start Circle Center | code set |
| join to point | `JPN` + point | Join To Point | code set |
| break | `GAP` | No Join | - |
| offset | `OH`, `OV`, `OFL`, `OFB`, `OO` | horizontal and vertical offsets (FXL 6 or later) | code set |

More Carlson codes: `/` append description, `//` append the text of a field code, `///` replace, `\`, `\\` prefix, `|` end of coding, `MULT`, `AFIT`, `BFIT`, `SMO`, `NE` no elevation (the point is placed at zero), `YZ` keep the elevation, `ZO` elevation only, `NOS` not in the surface, `SZ` size, `ROT` rotate, `AZI` with `DIST` offset the point, `JOG`, `XSCT`, `NEAR`, `LTF`, `LTW`, `COLOR`, `LABEL`, `PHOTO`, `PARKING`, `RAMP`. **`NE`, `ZO`, `NOS`, `AZI`/`DIST`, `OH`/`OV` change geometry or surface use, so an importer that ignores them gives wrong terrain.** Every one of these codes can be renamed by the user.

```text
10, 500, 500, 100, EP OH2.5 OV-.5
11, 525, 527, 101, EP
```

Points 10 and 11 are joined by an edge-of-pavement line, with a second line 2.5 to the right and 0.5 lower (Carlson manual).

| Table file | Status |
|---|---|
| Carlson `.fld` | code, layer, symbol, size, line type and more; a forum post calls it `\|`-separated text; layout **unknown**: not in the Field to Finish manual or the file type list; web searched twice and public repositories once on 2026-12-24, no file and no reader found. Ask for the `.fcl` or CSV export |
| Carlson `.fcl` (collector) | comma separated: code, polyline (Y/N), 3D (Y/N), layer (up to 39 characters), full text (search extract of a Carlson PDF that refused automated reading) |
| Trimble `.fxl` | Trimble's [help](https://help.fieldsystems.trimble.com/trimble-access/latest/en/feature-libraries.htm) calls it a text file (search extract, 2026-12-24); XML is likely but **unknown**. Versioned: smooth curves need version 4, rectangles and circles 5, blocks 8. No schema and no public file found (searched 2026-12-24). Control code names are free, each tied to one action above |
| Civil 3D figure prefix `.fdb_xdef`, linework code set `.f2f_xdef` | saved as files; schema not published. Description keys live in the drawing: `EP*` matches by prefix with wildcard |
| MicroSurvey AutoMAP | `.csv`, 43 columns A to AQ, described by [MicroSurvey](https://helpdesk.microsurvey.com/article/1148-automap-key) (read 2026-12-24). For an importer: A `KEY` code (no blanks or hyphens), B `DESC TEXT` plotted text, C `DESC LAYER`, D `SYMBOL`, F `SYM LAYER`, **L `CONNECT` 1 = join the points**, M `LINE LAYER`, N `LINE TYPE`, O `COLOR` (AutoCAD index); H to K and AF to AJ are 0/1 switches, AK to AP label offsets, AQ label shape 0 to 3. Whether a header line is present, and the start and end codes of lines, are not on that page: **unknown** |

Civil 3D rule: field code `EP1 B` = feature EP, string 1, begin. The figure prefix `EP` matches the start of the code; the description key `EP*` styles the point.

Sources (read 2026-12-24): [Carlson Field to Finish](https://files.carlsonsw.com/mirror/manuals/Carlson_2022/source/Survey/Survey/Field_to_Finish/Field_to_Finish.htm), [Trimble line control codes](https://help.fieldsystems.trimble.com/tbc/23446.htm), [Trimble Access control codes](https://help.fieldsystems.trimble.com/trimble-access/latest/en/feature-libraries-control-codes.htm), [Autodesk field codes](https://help.autodesk.com/cloudhelp/2023/ENU/Civil3D-UserGuide/files/GUID-2DC2AA57-057B-41AC-BA2E-C893FF01A300.htm).

Missing of the nine points: this is a convention inside descriptions, not a file, so 1 (versions), 3 (units, coordinate system) and 8 (samples) do not apply to it. For the table files: 2 and 4 are in the table above where known; 7: no open reader found for `.fld`, `.fxl`, `.fdb_xdef`; `.fcl` and AutoMAP are CSV. 5: a renamed code cannot be recognised without the office's table. 6: → code, linework and attributes of a point.

## Index rows

| Format | Family | Maker | Text/binary | Spec status | Raw observations | Covariance/quality | Coordinate system | Open reader (licence) | Public samples | Verdict |
|---|---|---|---|---|---|---|---|---|---|---|
| Trimble JobXML | field | Trimble | text (XML) | public schema | yes | yes | yes | none confirmed | 3 | specified here |
| Trimble .job, DC v10 | field | Trimble | binary / text | unpublished | yes | yes | yes | none | 0 | closed: export JobXML from Trimble Access or TBC |
| Leica GSI-8/16 | field | Leica | text | public manual | yes | partly | no | Total Open Station (GPL) | see entry | specified here |
| Leica DBX | field | Leica | binary | unpublished | yes | yes | yes | none | 0 | closed: export HeXML or GSI-16 |
| Leica HeXML | field | Leica | text (XML) | base public, extension not | yes | partly | partly | as LandXML | 0 | partly specified |
| Leica format file output, IDEX | field | Leica | text | user defined / old manual | varies | varies | no | none | 0 | partly specified |
| Topcon GTS-7 | field | Topcon | text | public manual | yes | no | no | none confirmed | 1 printed | specified here |
| Topcon GTS-6, FC-5 | field | Topcon | text | sample only | yes | no | no | none | 1 | partly specified |
| Topcon TopSURV .tsj | field | Topcon | binary | unpublished | yes | unknown | unknown | none | 0 | closed: export GTS-7 or LandXML |
| Topcon MAGNET .mjf | field | Topcon | binary (SQLite) | unpublished | yes | unknown | unknown | mjf2gsi8 (licence not checked) | 0 | partly specified; export GTS-7 or LandXML |
| Topcon XML | field | Topcon | text (XML) | sample only | yes | no | no | none | 1 printed | partly specified |
| Sokkia SDR20/SDR2x, SDR33 | field | Sokkia | text | public manual | yes | no | no | Total Open Station (GPL) | see entry | specified here |
| Carlson RW5 | field | Carlson | text | public | yes | GNSS only | comments | Total Open Station (GPL) | see entry | specified here |
| TDS / Survey Pro RAW, RW5 | field | TDS, Trimble | text | public copy | yes | GNSS only | yes | none complete | printed | specified here |
| FieldGenius RAW | field | MicroSurvey | text | public | yes | GNSS only | yes | none | printed | specified here |
| Survey Pro .job/.survey | field | Trimble/Spectra | binary | unpublished | yes | yes | yes | none | 0 | closed: export RAW/RW5 |
| Carlson .crd/.cgc, TDS .cr5 | field | Carlson, TDS | binary | unpublished | no | no | no | none | 0 | closed: export ASCII points |
| SMI raw | field | SMI | text | not found | yes | no | no | none | 2 printed | partly specified |
| Nikon raw V2.00 | field | Nikon | text | public manual | yes | no | no | Total Open Station (GPL) | 4 | specified here |
| Geodimeter .job/.are | field | Geodimeter, Trimble | text | public stylesheet | yes | no | no | none | 1 | partly specified |
| Stonex, CHC, South, ComNav, GeoMax | field | various | varies | none found | varies | partly | partly | none | 0 | closed: export RW5 or CSV, and RINEX |
| Emlid Flow CSV | field | Emlid | text | header public | no | RMS | name | any CSV | 1 header | partly specified |
| Leica level GSI | levels | Leica | text | public | yes | repeats | no | Total Open Station (GPL) | 1 printed | specified here |
| DiNi M5 | levels | Zeiss, Trimble | text | public guide | yes | sR | no | JAG3D (GPL) | 1 tested (total station), 1 printed | specified here |
| DiNi REC-500, Rec E | levels | Zeiss, Trimble | text | public guide | yes | sR | no | none confirmed | 1 tested (total station) | specified here |
| Topcon DL | levels | Topcon | text | sample only | yes | no | no | JAG3D (GPL) | 1 printed | partly specified |
| Sokkia SDL | levels | Sokkia | text | not found | yes | no | no | none | 0 | partly specified |
| STAR*NET .dat, .gps | adjustment | MicroSurvey | text | public summary | yes | yes | project file | none confirmed | printed | specified here |
| STAR*NET .lst | adjustment | MicroSurvey | text | none | no | yes | yes | none | 0 | partly specified; use .dat |
| GNU Gama XML | adjustment | GNU | text (XML) | public | yes | yes | no | GNU Gama (GPL) | 3, more in its source | specified here |
| DynAdjust DynaML | adjustment | Geoscience Australia | text (XML) | public schema | yes | yes | frame, epoch | DynAdjust (Apache 2.0) | in its source | specified here |
| DynAdjust DNA text | adjustment | Geoscience Australia | text | public guide | yes | yes | frame, epoch | DynAdjust (Apache 2.0) | 7 tested | specified here |
| NGS G-file | adjustment | NOAA NGS | text | public | vectors | yes | frame code | none confirmed | printed | specified here |
| NGS B-file | adjustment | NOAA NGS | text | public | yes (means) | sigmas | yes | none confirmed | 1, not tested | partly specified |
| GeoLab .iob, Columbus, JAG3D | adjustment | various | text | public (GeoLab, Columbus), source (JAG3D) | yes | yes | ellipsoid only | JAG3D (GPL) | printed (Columbus) | GeoLab, Columbus specified here; JAG3D partly specified |
| ADJUST output | adjustment | NOAA NGS | text | not read | no | yes | yes | none | 0 | partly specified |
| Autodesk FBK | field | Autodesk | text | public help | yes | no | no | none | 0 | specified here |
| KOF | field | Norkart | text | public (archive copy) | yes | yes | yes | kof-parser (MIT) | 3 | specified here |
| AASHTO SDMS | field | AASHTO | text | sold | yes | no | partly | none | 0 | partly specified |
| Plain ASCII points (PNEZD) | points | none | text | none exists | no | no | no | any | printed | specified here |
| Field codes and linework | codes | various | text | public help | - | - | - | none | printed | specified here |
| Code tables .fld, .fcl, .fxl, .fdb_xdef, .f2f_xdef, AutoMAP | codes | Carlson, Trimble, Autodesk, MicroSurvey | mixed | unpublished | - | - | - | none | 0 | partly specified |

## Tests on real files

Files fetched 2026-12-24 from public repositories, not committed. DynAdjust: `https://raw.githubusercontent.com/GeoscienceAustralia/DynAdjust/master/sampleData/` (Apache 2.0). Total Open Station: `https://raw.githubusercontent.com/totalopenstation/totalopenstation/main/sample_data/` (GPL project).

| File | Bytes | SHA-256 | Result with the tables above |
|---|---|---|---|
| `gnss-network.msr` | 80347 | `b858dc88fff586ad7ee899dd574085bdd30c4cfce77f7f7dec5f43a114b3c4ba` | 131 of 131 measurements (G 129, X 1, Y 1), cluster blocks complete |
| `urban-network.msr` | 142792 | `22e7cfb12ac709184591703516784ea1fb2249f76f43526a8827d09b411db2b5` | 1112 of 1112 (A, B, G, H, K, L, M, S, V, Y, Z) |
| `skye-tutorial.msr` | 4966 | `86950da805f5575ff1cb05ef5a7f982582c633b6825149ff60b20c41b9fdee43` | 9 of 9 |
| `dsg.msr` | 38470 | `2f0eef043954ad4d1dc0ab301fb705be17fe09f1f1f447769b98ee3bf612d388` | 116 read (S, D, H, G) without error; the header says 43: **do not trust the count** |
| `gnss-network.stn` | 4857 | `4ee69ade4b3aad99b0e0d968b0e88e43091e7fcaebca7f3545b3b295d850df86` | 43 of 43 |
| `urban-network.stn` | 14699 | `e5c34533a3f2a79ffdae04efa1161f82aea54f1926439d062eae2146281e077f` | 149 of 149 |
| `skye-tutorial.stn` | 984 | `891a8216c9e16528d61172b37acccd96888480cbb6d4778d8b5a92392dfd5fbb` | 6 of 6 |
| `sa-gnss-msr.xml` | 8643 | `a0577a191b860e95b56752ceb53a9e76d920c50eefbeb457aaad8d3d237068ab` | read by eye, first cluster only |
| `zeiss_elta_r55/zeiss_elta_r55-R_E.tops` | 18001 | `bc1069365c951bde73d3bcdc35c4bd66fbce2da3a42024c701c0e7070f5bf8ad` | M5: 149 lines, all blocks at the columns given; last line is `END` |
| `zeiss_elta_r55/zeiss_elta_r55-REC_500.tops` | 10449 | `a550730ac85fcb7df2cfad1d86eb84f6af91023c34a4d1f8c5109ed80a176b18` | Rec 500: 128 lines, all values at the columns given; last line is `END`; lines have 79 characters before the line end |

| `APT_0321_V3.jxl` of [JXL-to-GSI](https://github.com/vargiattila/JXL-to-GSI) (GPL-3.0) | 536371 | `f0dbdb696dc609c7e6a979eaa3e268875070e927a290bcd59d5f8b4268813568` | JobXML 6.21: 227 points, 24 set-ups, both faces; every ID link resolves; 197 of 197 coordinates recomputed from raw readings to 0.1 mm in distance and height |
| `141108-KIERZKOWO.jxl` of [KubaSzostak/JobXML](https://github.com/KubaSzostak/JobXML) (MIT) | 917944 | `4f48c2ab0d9cd0a5627b6d200ff1fc9a9c393055e0fb0fdb66d8fa809b359338` | JobXML 5.3: 387 points, 18 of them deleted; 309 vectors `ECEFDeltas`, 13 with covariance; links to base and antenna resolve |
| `158.jxl` of [joddla](https://github.com/davidpettersson/joddla) (Apache 2.0) | 17652 | `5244f6e700c1bd9ca2488572b74de2e7f113620913b69c4ea7b7ab24e88b7155` | JobXML 5.58: 10 keyed-in points |
| `trimble/BSG-08-11-19.are` | 12689 | `ee7b92030a9e6ecbe51610099470299d3ce99c3533c0c6a597de8c2f9ac984d4` | Geodimeter labels: 105 points, coordinates recomputed from the readings within 1.6 mm in plane and 1.1 mm in height |
| `KOF_from_ArcGIS.kof` of [kof-parser](https://github.com/norwegian-geotechnical-institute/kof-parser) (MIT) | 9595 | `fa977826eb8bb839787948d04131a135ab8de6b7523daf5b2981d0dd61767e8d` | 132 `05` lines, east first as its `01` line says |
| `15-5-18-Fossegata_linux.kof` | 629 | `be142338ec7d7f412315d1ceeeefd377c89b71d388576e49e84be0bfa668711d` | 6 `05` lines, north first, no `01` |
| `test.kof` | 560 | `f2ce08f191389214657fedcc9636b95b01324532e98b5bf2c18149835fd82c61` | 7 `05` lines, the two orders mixed on purpose |
| `Ghilani16_1_Traverse.gkf` of [GNU Gama](https://github.com/GitMirroring/gama) (GPL-3.0) | 1313 | `ff0a1c3a099f09a22226212ece9d9f609b173c07f0f3a2c3368c6b3449a246f5` | Gama XML, degrees; angle at R (240°, clockwise from Q) and distance give the approximate U of the file: proves clockwise = left-handed |
| `Wolf_3D_Distance_fix.gkf` | 1240 | `a51cc32378985732edb845f19a689a41b7e4fa3052cf75a16e52d0ce0a34c865` | slope distances agree with the coordinates |
| `mikhail-7.4-cov.gkf` | 1170 | `3a9b671bd2cdc700f5787f27ab84521dfcc993bb7cf5495bfed4c5d7e5ace8d5` | 8 `dh` with `dist` in km (says a comment in the file) |
| `leica_gsi/RILIEVO.gsi` | 1910 | `0691068b213ac6264d8ec7e76a922c71a8c3fbe6d1b0e0646f8cc2a4bd345fb4` | GSI-8, gon: 115 words, none left over; word 32 = word 31 × sin(word 22) within 0.5 mm |
| `leica_gsi/leica_gsi8_ertola.gsi` | 123766 | `8c89be16827e0766139aec55e5a2cfeed6796586ab5051ff7328ce62ea710ea5` | GSI-8: 7648 words, none left over; the same distance check; 81 and 82 minus the ray (word 21, 32) give one station for 483 shots, which proves **81 = east, 82 = north** |
| `leica_gsi/leica_gsi16_gurob.gsi` | 58311 | `d1975b21c02576b0a437a4cffe532d09b2d5b961de4fc033df754ff4474ac949` | GSI-16, sexagesimal: 2401 words, none left over |
| `carlson_rw5/Trav_19leg.rw5` | 58920 | `b72b8009c1079d9a38e741d2cc4a428705258f266eedbc51fd1a26476833ecca` | 899 records; all angles valid as `DDD.MMSS`; SD × sin(ZE) equals the 42 horizontal distances that SurvCE wrote as comments, within 0.5 mm |
| `carlson_rw5/Leica1200.rw5` | 1171 | `dbabb598bb8fc9ed5f5a39725237e0e298e30cbe0868b3ef5baba3c903f970b7` | 24 records read; its values are not a plausible survey (zenith 0.0001), layout test only |
| `example.sdr` of [python-sdr33triangle](https://github.com/Geo-Linux-Calculations/python-sdr33triangle) (licence file in the repository) | 6509 | `cf4d4443330f5a150b86bece2d79bbcf4c1d441564cc233a9a7a5fc486c7acee` | SDR2x: 79 `09F1`, 5 `02`, 5 `07`, 5 `08`, read by the columns given. Slope distance × sin(zenith) differs from the distance between the coordinates by 0.012, 0.030, 0.039 and -0.021 m; the instrument's own `13TL` notes print 0.012, 0.030, 0.039, 0.020: this proves columns and decimal degrees. 74 readings have an empty distance (angles only) |
| `south_cube_ep_bl_gs.rw5` of [OpenRoLand/rw5](https://github.com/OpenRoLand/rw5) (MIT; test file, perhaps edited) | 1584 | `257d7ea6b3710567afbbeefd8291cd2bb559c99b83e513bf87589b2c1277b25a` | GNSS records read; first vector agrees with the positions in decimal degrees (126.045, 38.871, 191.964 m); a later one (`PN10`) agrees in neither reading |
| `sokkia_sdr33.tops` | 1425 | `e8c948a037396096e9a6133eebc66c93c5734f3c89ece02949a42cb190faf66b` | 18 records, coordinates only; lines have the lengths of the table; check sum differs |
| `nikon_raw_v200/nikon_raw_v200.tops` | 4561 | `2dc0fc251f8749cc8f84e94354dd4a608dccce79e9549f06b659f0999c24e5d2` | 85 records, all explained |
| `nikon_raw_v200/nikon_dtm.tops` | 1214 | `c7f2d6457cabd1ab4fcb6a3b227762c06cf5699bb5d47bcf39442d1d977f1a46` | 11 records, packed angles; `*SS` twice |
| `nikon_raw_v200/nikon_npl_350` | 1270 | `fd161d0df661f47017306a82a919643c5f4a622dac81eacabb7612e24aaa8c0a` | 14 records, one without time |
| `trimble/051012-1.RAW` | 9711 | `d0ddc8c452559e5894a1f420b1251e8f8449e6d16bd22cc62fbef64429f45b1a` | Nikon V2.00 written by a Trimble M3: 177 `SS`, no `ST` at all: a file can lack its station |
| `topcon_gts_229` | 3650 | `15139c37aca49b119e2d59c6a72fbe647f7335037ceca569c0663c010ccb43d2` | GTS-6 string: 53 of 53 readings; horizontal distance within 0.5 mm; block check 7 of 7 |

Further files kept in `research-samples/` for later importer tests; the path is the one in that folder:

| File | Source | Bytes | SHA-256 | Use so far |
|---|---|---|---|---|
| `rw5/commented_gs_gt.rw5` | [OpenRoLand/rw5](https://github.com/OpenRoLand/rw5) (MIT) | 1137 | `941ee3cca90c422ebe204d95b1d8a62b99591805832f84d8f76e5e2f94ce2ffe` | degree test: packed, 1.0002 on one pair; `--GS` lines read |
| `dna/sa-gnss-stn.xml` | DynAdjust (Apache 2.0) | 3967 | `063a553d03a6d3f2f6c35f8ad0c0f58e3b0d09eb431f21487eef0dea4146b235` | DynaML stations, read by eye |
| `dna/urban-network.geo` | DynAdjust (Apache 2.0) | 11938 | `afb5e93c3011430abb9ffaf7c5f46d6f73294d2176cb2337fb25c4d02ba45950` | no header line; columns of the table |
| `kof/import_template.kof` | kof-parser (MIT) | 599 | `b62b2db4f282b679be93243f9736a9561680f07cd6a74f65e39269867afe4abb` | not evaluated on its own |
| `jxl/test.jxl` | [KubaSzostak/JobXML](https://github.com/KubaSzostak/JobXML) (MIT) | 656 | `f360d0a7df355ca2d390bf3b1cea2b2b5e5d8aad2dbd43a24a1ac7a571b7e876` | not evaluated: 656 bytes, no survey data expected |
| `tops/leica_tcr_705` | Total Open Station (GPL) | 5273 | `c9378ed9d2ec730f7f133788c9bc52e550830804de5c3bdaf627fd0104f99161` | not evaluated |
| `tops/zeiss_elta_r55` | Total Open Station (GPL) | 640 | `8118360a13f75510edf38c558ea678a45c164d2462197efa439659561ebd8c78` | not evaluated |
| `tops/zeiss_elta_r55-R4.tops` | Total Open Station (GPL) | 11851 | `12d7aa94271627ef1b7f8890c7f5781f85b570dc8ed6fb66ba5ce59372220444` | not evaluated: the older R4 layout |
| `tops/zeiss_elta_r55-R5.tops` | Total Open Station (GPL) | 13201 | `3e113ec3d9f8a9ef0a4f03f7ce2f322e122dacb07a18d2701ab8d6fdec30dc0a` | not evaluated: the older R5 layout |

GTS-6 has two groups whose meaning stays unknown. `09` observation records were tested in the SDR2x width only, not in SDR33. No types C, E, I, J, P, Q, R of DNA occurred. The M5 and Rec 500 files come from a total station: no real level file (`Rb`, `Rf`) was tested.

## Weak spots

- Real files were parsed only for the formats listed under "Tests on real files". Elsewhere an excerpt is one printed in a manual, except the constructed ones, which say so. GTS-7 and STAR*NET `.dat` were tested on printed files only.
- DynaML: the `.ren` file is not worked out; `GPSCovariance` order comes from the program's code, not from a test; angles in XML not seen in a real file.
- KOF: only `01` and `05` tested on real files; observations only on the document's printed examples.
- Fresh readers who saw only the entry checked JobXML, KOF and DynAdjust, again after each correction, until none failed (2026-12-24). The other entries had no such reader.
- JobXML: tested without curvature and refraction, resections, rounds, offsets, levels.
- Topcon GTS-7: northing first is proven for files of Topcon Link; other writers need the test in the entry.
- Topcon DL: from a printed file and an open reader, not from a specification; only unit code `8` is proven.
- Nikon: the angles of the maker's printed job do not fit the unit it declares.
- RW5: record layouts come from public help pages and an open project's copy of the TDS list; Carlson's own PDF could not be opened.
- RW5 GNSS records: degree test proven on two files, vectors on one; the Carlson `G1`-`G3` headers come from a test file, not from Carlson.
- SDMS, Geodimeter and part of M5 are read from Trimble's export stylesheets: they show what Trimble writes, not everything another program may write.
- Short entries (GTS-6, levels, SDMS, Geodimeter, JAG3D, small makers, code tables, IDEX) now say for each missing point why it is missing; the layouts of SDMS, IDEX and Sokkia SDL are still not known in full.
- Not researched beyond a first look: GeoMax X-PAD. SMI rests on two printed files.

