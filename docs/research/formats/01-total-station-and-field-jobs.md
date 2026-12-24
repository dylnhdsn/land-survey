# 1. Total station and field job files

**State: in progress.** Entries still to come: Nikon, other Leica formats, digital levels, other adjustment formats, NGS Bluebook, field codes, smaller makers.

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
| `AtmosphereRecord` | Pressure, Temperature, PPM, ApplyEarthCurvatureCorrection, ApplyRefractionCorrection, RefractionCoefficient, PressureInputMethod, ApplyPPMToRawDistances? | raw + flags |
| `StationRecord` | StationName, TheodoliteHeight, RawTheodoliteHeight {MeasurementMethod (TrueHeight, BottomNotch, SXNotch), MeasuredHeight, HorizontalOffset, VerticalOffset}, InstrumentID, AtmosphereID, NumberOfBacksightMeasurements, NumberOfBacksightPoints, ScaleFactor, ScaleType (Fixed, Free), ScaleFactorStandardError, StationType (StationSetup, StationSetupPlus, StandardResection, HelmertResection, ReflineStationSetup, StationElevationSetup, ScanStation, ObjectOriented, Unknown), Method?, RotationX/Y/Z? | raw height; scale reduced |
| `BackBearingRecord` | StationRecordID, Station, BackSight, Face1HorizontalCircle, Face2HorizontalCircle, OrientationCorrection, OrientationCorrectionStandardError | circles raw, correction reduced: azimuth = circle + OrientationCorrection |
| `TargetRecord` | PrismType, PrismConstant (m), PrismOffset?, TargetHeight, RawTargetHeight (as above), RemoteTargetID? | raw. Written again after every change, also after an edit in the office of the crew |
| `StationResiduals` | `ResidualsRecord`*: ObservationID, PointName, ObservationUsedInSolutionFor, GridResidual, AngleResidual {HorizontalCircle, VerticalCircle, SlopeDistance} | reduced |
| `StartRoundsRecord`, `StartRoundRecord`, `EndRoundRecord`, `EndRoundsRecord` | limits of rounds of angles | meta |
| `CorrectionsRecord` | SouthAzimuth, GridOrientation (IncreasingNorthEast, ...SouthWest, ...NorthWest, ...SouthEast), MagneticDeclination, Distances, ApplySeaLevelCorrection, NeighbourhoodAdjustment, LevelInstrument?, ReferenceAzimuth | meta; read it before any azimuth or coordinate |

`PointRecord` is the record for every point and observation:

- Always: `Name`, `Code`, `Description1?`, `Description2?`, `Method` (how the position arose), `SurveyMethod`, `Classification`, `Deleted`.
- `Classification`: None, Check, BackSight, Stakeout, Construction, Normal, MTA, Adjusted, Averaged, Control, ForeSight, SideShot, NetworkAdjusted.
- `SurveyMethod`: KeyedIn, Autonomous, Float, Fix, Copied, Code, WAAS, Inertial, NetworkFloat, NetworkFix, SingleWireLeveling, ThreeWireLeveling, ElectronicLevel, TrigLeveling, OmniSTARHP, OmniSTARVBS, xFillFloat, xFillFix, RTK, NetworkRTK, RTKxFill, RTX, RTXFast, Leveling, xFillX.

| Child of `PointRecord` | Present when | Content | Class |
|---|---|---|---|
| `Circle` | terrestrial reading: Method AngleOnly, HorizontalAngleOnly, DirectReading, AverageMeasurements, AngleOffset, HorizontalAngleOffset, VerticalAngleOffset, DistanceOffset, DualPrismOffset, CircularObject, RemoteObject | HorizontalCircle, VerticalCircle (zenith angle), EDMDistance (slope), Face (Face1, Face2, FaceNull), three standard errors, EDMMeasurementMode?, RawVerticalCircle?, RawEDMDistance? | **raw**. For 360° prisms the instrument corrects the first pair; the `Raw…` pair is without that correction |
| `StationID`, `BackBearingID`, `TargetID` | with `Circle`, `MTA` | links | meta |
| `MTA` | Method MeanTurnedAngle | mean HorizontalCircle, VerticalCircle, EDMDistance, standard errors, three counts | reduced: skip it when its single readings are read |
| `AngleOffset`, `DistanceOffset`, `DualPrismOffset`, `RemoteObject`, `CircularObject` | offset methods | the raw `circleType` readings and the entered offsets (LeftRightOffset, InOutOffset, DownUpOffset; PrismConstantA/B, DistanceAB, DistanceBC) | raw. `Circle` then holds the *computed* reading to the offset point |
| `Grid` | the point has grid coordinates only (keyed in, cogo, resection, imported) | North, East, Elevation | coordinate |
| `ComputedGrid` | a grid position could be computed | North, East, Elevation | reduced |
| `WGS84`, `Local` | Latitude, Longitude, Height (ellipsoidal) | keyed-in, autonomous or copied points | coordinate |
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

**Constructed example** of the FieldBook chain (no public file with readable raw records was found; the elements follow the 6.30 schema):

```xml
<AtmosphereRecord ID="A1" TimeStamp="2026-01-05T08:00:00"><Pressure>1013</Pressure><Temperature>15</Temperature>
  <PPM>0</PPM><ApplyEarthCurvatureCorrection>true</ApplyEarthCurvatureCorrection>
  <ApplyRefractionCorrection>true</ApplyRefractionCorrection><RefractionCoefficient>0.142</RefractionCoefficient>
  <PressureInputMethod>…</PressureInputMethod></AtmosphereRecord>
<StationRecord ID="S1" TimeStamp="…"><StationName>101</StationName><TheodoliteHeight>1.55</TheodoliteHeight>…</StationRecord>
<BackBearingRecord ID="B1" TimeStamp="…"><StationRecordID>S1</StationRecordID><Station>101</Station><BackSight>100</BackSight>
  <Face1HorizontalCircle>10.5</Face1HorizontalCircle><Face2HorizontalCircle>190.501</Face2HorizontalCircle>
  <OrientationCorrection>34.5</OrientationCorrection>…</BackBearingRecord>
<TargetRecord ID="T1" TimeStamp="…"><PrismConstant>-0.034</PrismConstant><TargetHeight>1.8</TargetHeight>…</TargetRecord>
<PointRecord ID="P1" TimeStamp="…"><Name>102</Name><Code>IP</Code><Method>DirectReading</Method>
  <Classification>Normal</Classification><Deleted>false</Deleted>
  <Circle><HorizontalCircle>95.25</HorizontalCircle><VerticalCircle>89.9</VerticalCircle>
    <EDMDistance>152.337</EDMDistance><Face>Face1</Face></Circle>
  <StationID>S1</StationID><BackBearingID>B1</BackBearingID><TargetID>T1</TargetID></PointRecord>
```

The azimuth is 95.25 + 34.5 = 129.75°; the distance to adjust is 152.337 - 0.034 = 152.303 m.

**5. Lost or ambiguous.**
- Records with `<Deleted>true</Deleted>` stay in the file: skip them, keep the count.
- A point name repeats: single readings, an MTA and a check shot can all be point 102. Adjust the single readings only.
- `QualityControl2` and `QualityControl3` are optional in the field settings; when both are absent only `Precision` remains, and its two numbers have different confidence levels.
- With network RTK there may be an `ECEF` position but no base vector.
- The antenna height may be measured to a slant mark; use `ReducedHeight` together with the offsets, not `MeasuredHeight`.
- `SouthAzimuth` and `GridOrientation` change the meaning of azimuths and axes (South Africa and others).
- 5.x to 6.x: many elements added (EPSG codes, ITRFGround, tilt); treat unknown elements as warnings, never as errors.
- TBC can export a JXL as well; Trimble recommends the `.job` itself when TBC reads it ([TBC help](https://help.fieldsystems.trimble.com/tbc/9946.htm), not opened).
- The unit of the VCV values is not stated in the schema; the other lengths are metres, so m² **[unverified]**.

**6. Mapping.** StationRecord → station setup. BackBearingRecord → backsight. PointRecord with Circle → direction, zenith angle, slope distance (face, target, atmosphere by link). LevelData → level observation. ECEFDeltas + QualityControl2 → GNSS vector with covariance. ECEF/WGS84 + precision → GNSS position. Grid with Classification Control → control coordinate (no uncertainty given). Code + Features → point with code and attributes. Line, Arc, Polyline → linework. ImageRecord, ScanningRecord → image, scan (links to files). Tunnel, road, monitoring and stakeout results do not fit: keep as metadata.

**7. Open readers.** [jxl2txt](https://pypi.org/project/jxl2txt/) (Python; applies Trimble stylesheets; not opened). [joddla](https://github.com/davidpettersson/joddla) (JXL points to DXF; not opened). No complete open reader found.

**8. Samples.** None confirmed with a licence. The schema and stylesheets are the only public ground truth found; ask the owner or a Trimble user for one real `.jxl` with resections, rounds, offsets and RTK.

**9. Sources.** The links above, read 2026-12-24 unless marked.

## Trimble .job, DC v10, other Access exports, TDEF

**Verdict:** `.job` closed: use export "JobXML". DC partly specified. Access exports specified by their stylesheets.

**1.** `.job` is the database of Survey Controller and Access; `.dc` the older Trimble data collector text file (v10.0, v10.7; also "SC Exchange", which adds the raw data for transfer between controllers). [Access 2026.20](https://help.fieldsystems.trimble.com/trimble-access/latest/en/job-export-file-formats.htm) (read 2026-12-24) exports among others: CSV with attributes, DXF, shapefiles, GDM area, GDM job, JobXML, LAS, M5 coordinates, SC Exchange, SDR33 DC, Trimble DC v10.7, comma delimited CSV/TXT.

**2.** `.job`: no public specification found; its layout is **unknown**. DC: no public specification found; the predefined DC stylesheet ships with Access and is not on the public page. Access exports are XSLT stylesheets over JobXML, so [each public one](https://help.fieldsystems.trimble.com/trimble-access/latest/en/downloads-stylesheets.htm) is an exact, freely usable definition of its output: Carlson RW5, TDS RW5, FBK, GDM job, M5 observations, DiNi elevations, Nikon raw, STAR*NET traverse, SDMS, KOF, LandXML, GNSS Vector Exchange, Trimble Data Exchange Format.

**3-5.** DC: text, fixed columns, related to the SDR layout (a TSC1 could act as an SDR33, says [Maptek](https://help.maptek.com/vulcan/2026/topics/Appendices/Survey_Appendix_C/Appendices_SOKKIA.HTM)); record types above the SDR set **unknown**. No DC reader should be written from this entry.

**6.** As JobXML after conversion. **Lawful way in:** open the job in Trimble Access or TBC and export JobXML; that keeps raw circles, distances, atmosphere, vectors and covariance. SC Exchange and DC keep raw data too, but have no public layout. CSV, DXF, SHP and M5 coordinates lose the observations.

**7-8.** No open reader, no public licensed sample found. **9.** Links above, read 2026-12-24.

## Leica GSI-8 and GSI-16

**Verdict:** specified here

**1. Name, maker, versions.** Geo Serial Interface, Wild/Leica. GSI-8 (8 data characters per word) and GSI-16 (16 characters). Extension `.gsi`, also `.raw`, `.txt`. Written by TPS100/300/700/1000/1100 instruments, by newer Leica instruments and software through format files, by DNA levels, and by GeoMax. Read by nearly every package.

**2. Specification.** Public: Leica *GSI Online* manual for TPS and DNA ([mirror, Univ. Lisbon](https://fenix.ciencias.ulisboa.pt/downloadFile/281612415671916/gsi_manual.pdf)) and the [word table of Total Open Station](https://totalopenstation-beta-doc.readthedocs.io/en/latest/_sources/input_formats/if_leica_gsi.rst.txt) (both read 2026-12-24). No restriction on readers found.

**3. Container.** ASCII, one block per line, CR or CR LF. A block is a run of words separated by one blank. A GSI-16 line usually begins with `*`: strip it **[the asterisk is unverified in the sources read]**; decide the width by the word length, not by the asterisk.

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

`.` in an info position means "no information". The data is an integer; the unit code places the decimal point: divide by 10³ (0, 1), 10⁴ (6, 7), 10⁵ (8). Angles have five decimals: `17920860` with unit 2 is 179.20860 gon; sexagesimal is `DDDMMSSs`: `08748240` with unit 4 is 87°48'24.0". (The table in one source prints 179.086 for the first; the digits say 179.2086.) The unit is given word by word, so a file may mix units. The foot is not named as US survey or international: ask.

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
| 51 | ppm and prism constant in mm: two signed values in one data field (`+0220+002`) | meta |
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
- Slope distance word 31 is what the instrument displays, that is with ppm and prism constant applied **[unverified in the sources read; confirmed practice]**. Words 51, 58, 59 are then a record, not an instruction.
- The recording mask decides what exists: a file with only 11, 81, 82, 83 has no observations.
- Station setup is not a record of its own. Station data comes from 84-88, from word 16, or from code blocks by the user's own convention. The importer must let the user map code numbers.
- Which shot is the backsight is not marked. Face 2 is seen only from a zenith angle above 180° (200 gon).
- 8 characters cut long point names.

**6. Mapping.** 11 + 21, 22, 31 → direction, zenith angle, slope distance. 84-86, 88 → station setup. 87 → target height. 81-83 → point; 41-49 and 71-79 → code, attributes, linework commands. 51, 58, 59, 531, 538 → metadata. Backsight: by rule or question.

**7. Open readers.** [Total Open Station](https://github.com/totalopenstation/totalopenstation) (Python, GPL; reads and documents GSI). [mjf2gsi8](https://github.com/pas-by/mjf2gsi8) writes GSI-8 (Java).

**8. Samples.** Total Open Station carries GSI samples in its `sample_data` folder (GPL project; folder not opened). The Leica manual prints blocks.

**9. Sources.** Links above, read 2026-12-24.

## Topcon GTS-7 and GTS-7+ raw

**Verdict:** specified here

**1. Name, maker, versions.** Topcon. Text written by GTS-700/GPT-7000 instruments, TopSURV, MAGNET and Topcon Link. GTS-7+ adds calculated coordinates of side shots. Extensions `.gt7`, `.gts`, `.raw` **[extensions unverified]**. Read by Topcon tools, Carlson, Vulcan and others.

**2. Specification.** Public: [Topcon Link Reference Manual, P/N 7010-0522, appendix C, pp. C-6 to C-9](https://infosys.ars.usda.gov/svn/code/spare_parts/linear_rail/RTK_GPS/Documentation/TpcnLnk_rm.pdf) and [Maptek's description](https://help.maptek.com/vulcan/2026/topics/Appendices/Survey_Appendix_C/Appendices_TOPCON.HTM) (both read 2026-12-24). No restriction on readers stated.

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

Station `ST1-1`, instrument height 1.520, code `STAT`. Backsight `MARK1`, bearing 0, circle 142°33'16.0". Backsight shot, target 1.600: circle 142°33'16.0", zenith 97°20'51.0", slope distance 4.854. Side shot `ST2-1`: circle 74°07'15.0", zenith 100°10'08.0", 3.780 m; its position **N 14.874, E 10.625**, elevation -1.005. The XYZ after this BKB is the position of `MARK1` (N 10.033, E 9.975), not of the station: **an XYZ belongs to the point named last**. Proof of the axis order: the manual lists ST1-1 at N 13.856, E 7.047, and the azimuth from there to N 10.033, E 9.975 is 142°33', equal to the circle reading; with the axes swapped it is not.

**5. Lost or ambiguous.**
- **The manual's first sample (p. C-7) is shifted by one line**: the word column and the value column are out of step, because the first line has no value. Do not write a test from it.
- **Conflicting axis order**: both descriptions say easting, northing, but the manual's own sample writes northing first (proof above). Real files may do either. Decide per file by comparing an azimuth from coordinates with BKB or a reading, and offer a swap.
- Face is seen only from the zenith angle. No ppm or prism constant record: whether the distance is corrected is **unknown** from the file; ask, or take it as corrected by the instrument.
- No standard deviations, no covariance, no GNSS.

**6. Mapping.** STN → station setup; BKB → backsight; HV/SD → direction, zenith, slope distance with target height from BS/FS/SS; HD → reduced observation; XYZ → coordinate; code, string number, CTL → code and linework; SCALE, ATMOS, INST → metadata.

**7-8.** No open reader confirmed. The manual prints a full job (C-7 to C-9). No other public licensed sample confirmed. **9.** Links above.

## Topcon GTS-6 / FC-5 raw

**Verdict:** partly specified

**1-2.** Older Topcon string format from GTS-6 instruments and FC-4/FC-5 collectors. The Topcon Link manual prints a sample (p. C-5) and refers to a "GTS-6 interface manual" that was not found in public. **3.** ASCII without fixed lines: records run on, are marked by a lead character and `_` separators, and are wrapped with a block check in serial transfer (the check rule is **unknown** from the sources read).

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
| `?` | reading: slope distance ±8 digits in 1/1000 (`+00003448` = 3.448), `m` unit, zenith DDDMMSS (`0781803` = 78°18'03"), horizontal ±DDDMMSS (`+0910223` = 91°02'23"), `d` unit, horizontal distance ±8 digits (3.376), `***`, two signed groups, meaning **unknown** |
| `W` | the same with more digits: distance ±9 digits in 1/10000 (`+000049020` = 4.9020), zenith and horizontal with tenths of seconds, horizontal and vertical distance ±10 digits in 1/10000 |
| `*` | point code |
| `,` | target height |

Slope distance and angles are raw; horizontal and vertical distance reduced. **5.** Other lead characters exist and are unknown here. **6.** As GTS-7. **7-8.** None confirmed. **Better way:** export GTS-7 or LandXML from Topcon Link or MAGNET. **9.** As above.

## Topcon TopSURV .tsj, MAGNET .mjf, Topcon XML

**Verdict:** `.tsj` closed: use export GTS-7 or LandXML. `.mjf` partly specified. Topcon XML partly specified.

**1.** `.tsj` TopSURV job; `.mjf` MAGNET Field job; Topcon XML from Topcon Link/TopSURV. **2.** No published layout for the two job files. An open project shows that [an `.mjf` file is a SQLite 3 database](https://github.com/pas-by/mjf2gsi8/blob/master/gtTsRaw.java) (read 2026-12-24; made with a GT-1000), so its tables can be listed with any SQLite tool; the schema is unpublished and may change. `.tsj` layout **unknown**.

**4. Topcon XML** (sample on pp. C-9 to C-11 of the Topcon Link manual): root `data`; `Point` {PointNumber, Code, Northing, Easting, Height}; `Project` {JobName, DistanceUnitIndicator (`Feet`), AngleUnitIndicator (`DMS`), GridFactor, Scale, Elevation}; `Station` {StationPoint, StationCode, InstrumentHeight, `Observation`*, `BacksightPoint`}. `Observation` {AngleUnitIndicator, DistanceUnitIndicator, PointNumber, Code1, ObsType (`Backsight`, `Shotsight`), PrismHeight, HorizontalAngle, SlopeDistance, HorizontalDistance, VerticalAngle, VerticalDistance, and for some points Northing, Easting, Height}. `BacksightPoint` {PointNumber, BacksightBearing, Code1, BacksightAngle, coordinates}. Angles packed `DDD.MMSSs`. HorizontalAngle, VerticalAngle and SlopeDistance are raw, the other distances reduced. No schema was found, so other elements may exist.

**5.** Prism constant, ppm and standard deviations are absent from the XML sample. **6.** As GTS-7. **Lawful way in:** in MAGNET Field, MAGNET Office or Topcon Link export GTS-7 (raw angles and distances) or LandXML; for GNSS vectors GTS-7 is not enough. **7.** mjf2gsi8 (Java, reads station and angle tables; licence not checked). **8.** None confirmed. **9.** Links above.

## Sokkia SDR20 / SDR2x and SDR33

**Verdict:** specified here

**1. Name, maker, versions.** Sokkia (earlier Lietz) Electronic Field Book formats. `SDR2x` (version text `SDR20 V03-05`, 4-digit numeric point numbers; written by SDR2, 20, 22, 24 and by an SDR33 job set to "Numeric (4)") and `SDR33` (`SDR33 V04-xx`, 16-column alphanumeric point names, 14 used). Extensions `.sdr`, `.raw`, `.dat`, `.txt`. Also written by Sokkia SET instruments and by Nikon/Spectra instruments ("SDR2x", "SDR33" download) and by Trimble Access ("SDR33 DC" export). Read by nearly every office package.

**2. Specification.** Public in effect: *Interfacing with the SOKKIA SDR Electronic Field Book, Software Version 04-04.xx*, Sokkia Technology, October 1999, mirrored in an [open project](https://github.com/Geo-Linux-Calculations/sokkia_sdr33_manual) (read 2026-12-24). The document exists to let others write receiving programs; it states no licence restriction, only that Sokkia may change the layout. No patent or SDK terms found. The Nikon variant is in the [NPL-322+ manual, pp. 165-171](https://shop.frontierprecision.com/wp-content/uploads/2025/07/C273_En5_TotalStationNPL-322.pdf).

**3. Container.** ASCII 0x20-0x7F, fixed columns, one record per line, CR LF. A serial capture may start with a line `STX` (0x02) and end with `ETX` (0x03) + 5 digits: the sum of all data bytes including trailing spaces, without CR, LF, STX and ETX, modulo 65536; `00000` means "not checked". Files saved to disk often lack both. Trailing spaces may be cut: pad every line to its full length before slicing.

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

**Verdict:** specified here (enumeration values of some GNSS fields are unknown and marked)

**1. Name, maker, versions.** The record language comes from Tripod Data Systems (TDS, now Trimble/Spectra). Dialects: **TDS / Survey Pro** `.raw`, `.rw5`; **Carlson** SurvCE, SurvPC, Survey `.rw5`; **MicroSurvey FieldGenius** `.raw`. Trimble Access can write both a Carlson and a TDS file. Read by Carlson Survey, STAR*NET, MicroSurvey CAD, TBC and others. The most common raw format among small US firms after JobXML **[unverified judgement]**.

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
| `DZ` | PN, DZ | depth sounder | raw |
| `NAME` | text | Carlson: starts a named traverse | meta |

AR is the angle right from the backsight circle. BD/FD readings are circle readings (the backsight reads about 0, `BR` about 180); the horizontal angle is foresight minus backsight on the same face.

GNSS records:

| Type | Fields | Class |
|---|---|---|
| Carlson `GPS` | PN, LA, LN (west negative), EL ellipsoid height in metres, -- | position |
| Carlson `--GS` | PN, `N `, `E `, EL, -- (a comment line on purpose) | coordinate (localised grid) |
| Carlson `BP` | base point name, latitude, longitude, height, description | position |
| Carlson `G0`, `G1`, `G2`, `G3` | vector comment; deltas X, Y, Z; variances; covariances (field headers not in the sources read: **unknown**) | GNSS vector with covariance |
| TDS `BP` | PN, LA, LN, HT, SG setup group | position |
| TDS `AH` | DC, MA measured, ME method, RA reduced to phase centre | raw |
| TDS `BL` | DC, PN, DX, DY, DZ, --, GM, CL, HP, VP | **GNSS vector** |
| TDS `CV` | DC, SV, SC error scale, XX, XY, XZ, YY, YZ, ZZ | **covariance** of the vector |
| TDS `EP` | TM, LA, LN, HT, RH, RV, DH, DV, GM, CL | position + quality |
| TDS `GS`, `GR` | PN, `N `, `E `, EL, -- | coordinate; `GR` adjusted |
| TDS `EQ`, `RX` | receiver and antenna type, serials, offsets; recording file | meta |
| TDS `CS`, `ES`, `DT`, `PJ`, `PE`, `DG`, `ST` | system names; ellipsoid RD, IF; datum shift OX OY OZ LX LY LZ SP(ppm); projection; grid file; site scale | meta |
| TDS `HA`, `VA`, `CT`, `RP` | horizontal and vertical calibration, calibration points and residuals | meta |

The enumerated values of DC, GM, CL, ME, TP, PV, CO, DA, GF, PT are not in the sources read: **unknown**; store them as given.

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
- `BR` is a record type (backsight reverse), a field header (bearing) and, in older files, both on one line. `SD`, `DE`, `DT`, `BP`, `OF` are likewise both record types and headers: decide by position.
- The BP record is the base receiver, but the `BP` header is the back point.
- Carlson keeps localisation, geoid and projection in comments: preserve every comment line in order.
- Processed files: Carlson can write adjusted values back into an RW5 ("Update Raw from Points", "Reduce Direct-Reverse"). Nothing marks such a file as no longer raw.
- No standard deviations for conventional readings.

**6. Mapping.** OC + BK + LS → station setup, backsight. BD/BR/FD/FR, RB/RF, RD → direction set by face. TR/SS → angle, zenith angle, slope distance. RS → direction and distance of a resection. OF → observation + offset. BL + CV, G1 + G2 + G3 → GNSS vector with covariance. EP, GPS → GNSS position. SP/GS → point with code; AT/FC → attributes. HA, VA, CS → calibration metadata. Stakeout records do not fit: metadata.

**7. Open readers.** [Total Open Station](https://github.com/totalopenstation/totalopenstation) (Python, GPL): OC, BP, LS, SS and sets, incomplete by its own account. Trimble's stylesheets are exact open *writers* (free use with notice).

**8. Samples.** Total Open Station's `sample_data/carlson_rw5` (GPL project; not opened). Printed examples in the Carlson and FieldGenius pages.

**9. Sources.** Links above, read 2026-12-24.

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
| `.UNITS` | input units (named by the source, values not listed there) |
| `.LONG NEG` / `.LONG` | west negative / west positive |
| `.DELTA`, `.CURVE`, `.REF n` | form of distances; curvature and refraction; coefficient |
| `.PRISM a [b]`, `OFF`, `ON`, `CLEAR` | constant in mm added to distances (a, or a - b) |
| `.GRID`, `.MEASURED` + BEA, DIST, ANG, DIR | whether values are grid or measured |
| `.INST name` | weights from the instrument library (outside the file) |
| `.ADDC`, `.EDM ADDITIVE` / `PROPOGATED` (so spelled) | centering; EDM error formula |
| `.LWEIGHT v [TURNS]` | level weight per length or per turn |
| `.MAP ON [ANG]` / `OFF` | traverse angles are bearings |
| `.DATA OFF` / `ON`, `.INCLUDE` | skip lines; insert a file |
| `.ALIAS ...` | other names for the same station |
| `.GPS CENTER, DEFAULT, FACTOR, USE, FREE, IGNORE, SS, NETWORK, ADDHIHT` | vector weighting and selection |

This is not the full option list: report any unknown option as an error, because it may change what follows.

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

**7-8.** No open reader confirmed. The quick reference prints the examples; no licensed public sample confirmed. **9.** Links above. `.lst` is a report for people; its layout is not published in the sources read: use `.dat`.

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

