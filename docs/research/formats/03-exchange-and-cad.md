# 03. Exchange, CAD and design formats

Conventions of this file. Every field is classed **raw** (an instrument reading), **reduced** (computed from readings), **coordinate** (position or geometry, including its uncertainty) or **meta**. Links were opened on 2026-12-24 unless marked "(not opened)". **[unverified]** marks a statement from general knowledge that was not checked against an opened source. Sources carry "read 2026-12-24". N, E, H = northing, easting, height.

Two warnings apply to the whole family:

1. Except for LandXML `Survey` data, these files hold results, not observations. A drawing or a GIS layer cannot be adjusted.
2. Axis order differs. LandXML text is **north, east, elevation**. DXF, DWG, DGN, Shapefile, GeoPackage, GeoJSON, KML and IFC map coordinates are **x/east first**. In GML the order depends on how `srsName` is written: the URN and `/def/crs/` forms follow the coordinate system's own definition, the short form `EPSG:4326` usually means x first.

## LandXML 1.0, 1.1, 1.2 and 2.0

**Verdict:** specified here (1.2 in full for survey, points, parcels, geometry, alignments, surfaces and plan features; 1.0, 1.1 and 2.0 as differences)

### 1. Name, versions, writers, readers

LandXML, by the LandXML.org industry consortium; `.xml`. Versions on the [specification page](http://www.landxml.org/Spec.aspx): 0.88 (July 10, 2000), 1.0 (June 7, 2002), 1.1 (July 21, 2006), 1.2 (July 29, 2008), 2.0 "Working Draft" (June 20, 2014). The [home page](http://www.landxml.org/) says 1.2 was ratified on August 15, 2008. The 2.0 schema file itself carries "Date Posted: 8/15/2022", so the draft was still edited after 2014, but it is still labelled a draft: read 1.2 first, accept 2.0.

Written by Autodesk Civil 3D and Land Desktop, Carlson, Bentley InRoads, Topocad, Vestra and others (all seen in the sample files of section 8), 12d, Leica instruments (the "LandXML Export" of FlexLine instruments; HeXML, see file 01), Trimble Business Center ([import help](https://help.fieldsystems.trimble.com/tbc/1009.htm)), and by cadastral agencies in Australia, New Zealand, Singapore and Japan. Topcon: only through file 01's evidence. That HeXML adds elements in a Leica namespace is **[unverified]**: a search for its namespace and schema (2026-12-24) found no public page; a reader that skips and keeps foreign namespaces handles it either way.

### 2. Status of the specification

Public XML schemas: [1.0](http://www.landxml.org/schema/LandXML-1.0/LandXML-1.0.xsd), [1.1](http://www.landxml.org/schema/LandXML-1.1/LandXML-1.1.xsd), [1.2](http://www.landxml.org/schema/LandXML-1.2/LandXML-1.2.xsd), [2.0 draft](http://www.landxml.org/schema/LandXML-2.0/LandXML-2.0.xsd). The site calls LandXML a "non-proprietary data standard"; no licence text for the schema was found (unknown). Any party may write a reader; no patent claim was found.

### 3. Container

- XML text; encoding from the XML declaration. Root element `LandXML`, namespace `http://www.landxml.org/schema/LandXML-1.2` (the version number changes with the version). Match elements by local name after checking that the namespace begins with `http://www.landxml.org/schema/LandXML-`.
- Elements of other namespaces are allowed at many places (`any(other ns)` below). Skip them but keep them.
- The children of the root and of `Survey` may come in any order and may repeat. Do not rely on order; read twice (first index names and ids, then resolve).
- **Coordinates are element text**, numbers separated by white space, in the order **northing easting [elevation]**. The schema says so in the documentation of `PointType`, `CgPoint` and `P`, and [Autodesk says the same](https://help.autodesk.com/cloudhelp/2023/ENU/Civil3D-UserGuide/files/GUID-4D10ABA5-5EA0-41A8-BB61-C3F446CE7C6B.htm). Profile text (`PVI`, `ProfSurf`) is **station elevation**; cross section text is **offset elevation**.
- A point is given by text, by `pntRef` (the `name` of another point element), or by both. With both, the text is the position and the reference only supplies attributes. An element may be empty of both: the point is then unknown, not at 0,0.
- Point names are strings and need not be unique across nested `CgPoints` groups. Civil 3D exports the point number as `name` when a point has no name (Autodesk page above).

**Units.** `Units` holds exactly one of `Metric` or `Imperial`. All lengths use `linearUnit`. `foot` is not further defined in the schema; `USSurveyFoot` is separate. Many United States files say `foot` for survey feet. The cause is known: in Civil 3D the unit written comes from a separate export setting ("Imperial Units" in the LandXML settings), and users [report](https://forums.autodesk.com/t5/civil-3d-ideas/need-to-fix-a-serious-flaw/idi-p/9459790) files marked international from drawings in US survey feet, without a warning. Warn when coordinates exceed about 100 000 and the coordinate system is a state plane zone (2 ppm = 0.2 ft at 100 000 ft).

**Angle units.** `angularUnit` governs attributes of type `angle` and `zenithAngle`; `directionUnit` governs type `direction`; `latLongAngularUnit` governs `latLongAngle` (default decimal degrees). Both of the first two **default to radians when absent**.

| Value | Meaning | Example for 45 deg 30 min 25 s |
|---|---|---|
| `radians` | radians | 0.794246 |
| `grads` | 400 to the circle | 50.563272 |
| `decimal degrees` | degrees | 45.506944 |
| `decimal dd.mm.ss` | **packed** degrees, minutes, seconds in one decimal number: DDD.MMSSss | `45.3025` |

Read packed values as text, not as a floating point number: pad the decimals with zeros to four digits, then digits 1-2 are minutes, 3-4 whole seconds, the rest decimals of seconds. `12.233` is 12 deg 23 min 30 s. A minus sign applies to the whole angle.

**Zero and sense of directions: three conventions are in use, and the file does not say which.** The schema documentation of `Units` says angles run counter-clockwise from east and that directions are "measured counter-clockwise from 0 degrees = north". Writers do as they like. Result of comparing `dir`, `dirStart` and `dirEnd` with the coordinates in the real files of section 8 (tolerance 0.0002 rad):

| Convention found | Written by (file) | Fit |
|---|---|---|
| clockwise from north | Bentley InRoads 2005 (`jan96down.xml`) | 42 of 42 lines, all curves and spirals |
| clockwise from north | Topocad 10.2 | 2 of 2 lines |
| clockwise from north | Forum8 UC-win/Road 6 | 10 of 10 curve ends; only one end of each spiral |
| **counter-clockwise from east** | Autodesk Civil 3D 2005 (`simple road.xml`) | 6 of 6 lines, all curves; values above 360 occur (`dirStart="382.14158354"`) |
| **counter-clockwise from east** | GeoMath (`export_1`, `export_2`) | 9 of 9 lines, all curves |
| **counter-clockwise from east** | CGS plus Plateia 2007 | 2 of 2 lines, all curves and spirals |
| **counter-clockwise from east**, in decimal degrees although the file declares no unit (default radians) | Carlson Precision 3D 2016 (`Olympus_Subdivision-2.0.xml`) | 311 of 311 lines; its curve directions follow another rule: only one of the two ends fits, counter-clockwise from north |
| counter-clockwise from north (the schema's words) | CECS (`Gracanica.xml`) | 26 of 26 lines |

In the survey part the picture is uniform: `Backsight@azimuth` is clockwise from north in Civil 3D 2008 (`Loop1.xml`: `azimuth="289.344"` = 289 deg 34 min 40 s, computed from the coordinates 289 deg 34 min 40 s) and in the Leica file quoted in 4.12 (315.9757 gon computed, `azimuth="315.975684"`). New Zealand's Landonline [states](https://www.linz.govt.nz/sites/default/files/lol_landxml-cadastral-survey-data-exchange-format_v3.0_20220301.pdf) that it expects 0 at north and positive clockwise, although the same document's table for `Curve` repeats "East = 0, counter clockwise". Rule for a reader:

1. **For geometry (`dir`, `dirStart`, `dirEnd`) assume nothing.** The coordinates are the geometry; the direction is only a check. For each `Line` with `dir`, `Start` and `End`, compute the azimuth from the coordinates and compare with (a) clockwise from north, (b) counter-clockwise from north, (c) counter-clockwise from east, each in radians, degrees, gon and packed degrees. Take the hypothesis that fits most lines, and report it. Reduce to one turn first.
2. **For survey elements (`azimuth`, `chordAzimuth`, `circleAzimuth`) assume clockwise from north**, and run the same test on every observation or backsight whose two points have coordinates.
3. If geometry has directions but no coordinates to test them, stop and ask the user.
4. `horizAngle` in a `RawObservation` is a circle reading or an angle from the backsight, clockwise positive (4.12), never an angle from east.
5. Do not expect one unit per file. Civil 3D 2008 (`omed1.xml`) declares `decimal dd.mm.ss` and writes `Curve@delta`, `dirStart`, `dirEnd` in **radians**; its two `dirStart` values are also half a circle away from the travel direction. Compare `delta` with `length / radius`.

The north that an azimuth refers to (grid, true, magnetic) is not recorded. A comment in the schema at `ReducedObservation` takes azimuth as true north and bearing as projection north, but there is only the one attribute.

**Coordinate system.** `CoordinateSystem` is optional and its attributes are free text; `epsgCode`, `ogcWktCode`, `horizontalDatum`, `verticalDatum` matter most. There is no field for epoch or geoid model at file level (only `gsModel` in `RedVerticalObservation`). Scale and sea level factors are in `SurveyHeader` (`scaleFactor`, `seaLevelCorrectionFactor`, `combinedFactor`, `applySeaLevelCorrection`, `applyAtmosphericCorrection`). When nothing is given, treat coordinates as an unknown local system.

### 4. Elements in full (LandXML 1.2)

The tables below were generated by script from the 1.2 schema file, so names (including the schema's own misspellings `localUncertainity`, `ellipsiodalHeight`) and types are exact. Notation of the content column: `?` optional, `*` any number, `+` one or more, `/` alternatives, `text:` the type of the element text.

#### 4.1 Base types

| Element | Content | Attributes (`!` = required, `=x` = default) |
|---|---|---|
| `PointType` | text: Point3dOpt | **coordinate:** `ellipsoidHeight` ellipsoidHeightType, `latitude` latLongAngle, `longitude` latLongAngle, `northingStdError` double, `eastingStdError` double, `elevationStdError` double<br>**meta:** `name` string, `desc` string, `code` string, `state` stateType, `pntRef` pointNameRef, `featureRef` featureNameRef, `pointGeometry` pointGeometryType, `DTMAttribute` DTMAttributeType, `timeStamp` dateTime, `role` surveyRoleType, `determinedTimeStamp` dateTime, `zone` string |
| `PointType3dReq` | text: Point3dReq | **meta:** `name` string, `desc` string, `code` string, `state` stateType, `pntRef` pointNameRef, `featureRef` featureNameRef, `pointGeometry` pointGeometryType, `DTMAttribute` DTMAttributeType, `timeStamp` dateTime, `role` surveyRoleType |
| `RawObservationType` | (TargetPoint, OffsetVals?, (FieldNote* / Feature*)*) | **raw:** `targetHeight` double, `horizAngle` angle, `slopeDistance` double, `zenithAngle` zenithAngle, `directFace` boolean, `upperStadia` double, `rod` double, `lowerStadia` double, `circlePositionSet` double<br>**reduced:** `horizDistance` double, `vertDistance` double, `azimuth` direction<br>**meta:** `setupID` IDREF, `targetSetupID` IDREF, `setID` string, `purpose` purposeType, `unused` boolean, `coordGeomRefs` coordGeomNameRefs, `timeStamp` dateTime, `alignRef` alignmentNameRef, `alignStationName` string, `alignOffset` offsetDistance, `status` observationStatusType |

`Point3dOpt` is a list of 0 to 3 doubles; `Point3dReq` in the schema also allows 0 to 3, despite its name; `Point2dReq` is exactly 2. `northingStdError` and its fellows are standard errors in linear units; there are no covariances between components.

#### 4.2 File level elements

| Element | Content | Attributes (`!` = required, `=x` = default) |
|---|---|---|
| `LandXML` | (Units / CoordinateSystem? / Project? / Application* / Alignments* / CgPoints* / Amendment* / GradeModel* / Monuments* / Parcels* / PlanFeatures* / PipeNetworks* / Roadways* / Surfaces* / Survey* / FeatureDictionary* / any(other ns)?)+ | **meta:** `date`! date, `time`! time, `version`! string, `language` string, `readOnly` boolean, `LandXMLId` int, `crc` integer |
| `Units` | (Metric / Imperial) | - |
| `Metric` |  | **meta:** `areaUnit`! metArea, `linearUnit`! metLinear, `volumeUnit`! metVolume, `temperatureUnit`! metTemperature, `pressureUnit`! metPressure, `diameterUnit` metDiameter, `widthUnit` metWidth, `heightUnit` metHeight, `velocityUnit` metVelocity, `flowUnit` metFlow, `angularUnit` angularType=radians, `directionUnit` angularType=radians, `latLongAngularUnit` latLongAngularType=decimal degrees, `elevationUnit` elevationType=meter |
| `Imperial` |  | **meta:** `areaUnit`! impArea, `linearUnit`! impLinear, `volumeUnit`! impVolume, `temperatureUnit`! impTemperature, `pressureUnit`! impPressure, `diameterUnit` impDiameter, `widthUnit` impWidth, `heightUnit` impHeight, `velocityUnit` impVelocity, `flowUnit` impFlow, `angularUnit` angularType=radians, `directionUnit` angularType=radians, `latLongAngularUnit` latLongAngularType=decimal degrees, `elevationUnit` elevationType=meter |
| `CoordinateSystem` | (Start?, FieldNote*, Feature*, any(other ns)?) | **meta:** `desc` string, `name` string, `epsgCode` string, `ogcWktCode` string, `horizontalDatum` string, `verticalDatum` string, `ellipsoidName` string, `horizontalCoordinateSystemName` string, `geocentricCoordinateSystemName` string, `fileLocation` anyURI, `rotationAngle` angle, `datum` string, `fittedCoordinateSystemName` string, `compoundCoordinateSystemName` string, `localCoordinateSystemName` string, `geographicCoordinateSystemName` string, `projectedCoordinateSystemName` string, `verticalCoordinateSystemName` string |
| `Project` | (Feature* / any(other ns)?)* | **meta:** `name`! string, `desc` string, `state` stateType |
| `Application` | ((Author* / any(other ns)?)) | **meta:** `name`! string, `desc` string, `manufacturer` string, `version` string, `manufacturerURL` string, `timeStamp` dateTime |
| `Author` | (any(other ns)?) | **meta:** `createdBy` string, `createdByEmail` string, `company` string, `companyURL` string, `timeStamp` dateTime |
| `Feature` | (Property*, DocFileRef*, Feature*) | **meta:** `name` string, `code` string, `source` string |
| `Property` |  | **meta:** `label`! string, `value`! string |
| `DocFileRef` |  | **meta:** `name`! string, `location`! anyURI, `fileType` string, `fileFormat` string |
| `FeatureDictionary` | (DocFileRef*) | **meta:** `name`! string, `version` string |
| `FieldNote` | (any(other ns)?)+ | - |
| `Amendment` | (AmendmentItem+) | **meta:** `dealingNumber` string, `amendmentDate` date, `comments` string |
| `AmendmentItem` |  | **meta:** `elementName` string, `oldName` string, `newName` string |

`Feature` with `Property label= value=` is the extension mechanism. Everything a maker could not fit is there (prism constants, atmospheric data, codes). Keep all of it. `Feature code` and `source` name the vocabulary.

#### 4.3 Points and monuments

| Element | Content | Attributes (`!` = required, `=x` = default) |
|---|---|---|
| `CgPoints` | (CgPoint*, CgPoints*, Feature*) | **meta:** `desc` string, `name` string, `state` stateType, `code` string, `zoneNumber` zoneNumberType, `DTMAttribute` DTMAttributeType |
| `CgPoint` | text: PointType | **coordinate:** `localUncertainity` double, `positionalUncertainity` double<br>**meta:** `oID` string, `surveyOrder` string, `pntSurv` survPntType, `zoneNumber` zoneNumberType, `surveyHorizontalOrder` string, `surveyVerticalOrder` string |
| `Monuments` | (Monument+, Feature*) | **meta:** `desc` string, `name` string, `state` stateType |
| `Monument` |  | **meta:** `name`! string, `pntRef` pointNameRef, `featureRef` featureNameRef, `desc` string, `state` monumentState, `type` monumentType, `condition` monumentCondition, `category` monumentCategory, `beacon` beaconType, `beaconProtection` beaconProtectionType, `oID` string, `reference` string, `originSurvey` string |

#### 4.4 Survey observations

| Element | Content | Attributes (`!` = required, `=x` = default) |
|---|---|---|
| `Survey` | (SurveyHeader, Equipment?, (SurveyMonument? / CgPoints? / InstrumentSetup? / LaserSetup? / GPSSetup? / TargetSetup? / GPSVector / GPSPosition / ObservationGroup / ControlChecks / FieldNote* / Feature*)*) | **meta:** `desc` string, `date` date, `startTime` dateTime, `endTime` dateTime, `state` stateType, `horizontalAccuracy` string, `verticalAccuracy` string |
| `SurveyHeader` | (Annotation* / AdministrativeArea* / AdministrativeDate* / CoordinateSystem? / Units? / MapPoint* / Personnel* / FieldNote* / Feature* / SurveyorCertificate* / PurposeOfSurvey* / HeadOfPower*)* | **raw:** `pressure` double, `temperature` double<br>**meta:** `name`! string, `desc` string, `purpose` purposeType, `startTime` dateTime, `endTime` dateTime, `surveyor` string, `surveyorFirm` string, `surveyorReference` string, `surveyorRegistration` string, `surveyPurpose` string, `type` surveyType, `class` string, `county` string, `applyAtmosphericCorrection` boolean, `applySeaLevelCorrection` boolean, `scaleFactor` double, `seaLevelCorrectionFactor` double, `combinedFactor` double, `jurisdiction` jurisdictionType, `submissionDate` date, `documentStatus` documentStatusType, `surveyFormat` surveyFormatType, `surveyStatus` surveyStatusType, `communityTitleSchemeNo` int, `communityTitleSchemeName` string, `fieldNoteFlag` boolean, `fieldNoteReference` string, `fieldReport` string |
| `HeadOfPower` |  | **meta:** `name`! headOfPowerType |
| `AdministrativeArea` |  | **meta:** `adminAreaType`! adminAreaTypeType, `adminAreaName` string, `adminAreaCode` string, `pclRef` parcelNameRefs |
| `AdministrativeDate` |  | **meta:** `adminDateType`! adminDateTypeType, `adminDate`! date |
| `Annotation` |  | **meta:** `type`! annotationType, `name` string, `desc` string, `pclRef` parcelNameRefs |
| `SurveyorCertificate` |  | **meta:** `name`! string, `certificateType` string, `textCertificate` string, `surveyDate` date |
| `PurposeOfSurvey` |  | **meta:** `name`! purpSurvType |
| `Personnel` |  | **meta:** `name` string, `role` surveyorRoleType, `regType` registrationType, `regNumber` string |
| `Equipment` | ((InstrumentDetails / LaserDetails / GPSReceiverDetails / GPSAntennaDetails), (FieldNote* / Feature*)*) | - |
| `InstrumentDetails` | (Corrections, (FieldNote* / Feature*)*) | **raw:** `edmVertOffset` double<br>**meta:** `id`! ID, `edmAccuracyConstant` double, `edmAccuracyppm` double, `horizAnglePrecision` double, `manufacturer` string, `model` string, `serialNumber` string, `zenithAnglePrecision` double, `carrierWavelength` double, `refractiveIndex` double, `horizCollimation` double, `vertCollimation` double, `stadiaFactor` double |
| `LaserDetails` | ((FieldNote* / Feature*)*) | **raw:** `laserVertOffset` double<br>**meta:** `id`! ID, `manufacturer` string, `model` string, `serialNumber` string |
| `GPSAntennaDetails` | ((Monument* / FieldNote* / Feature*)*) | **coordinate:** `latitude` double, `longitude` double, `altitude` double, `ellipsiodalHeight` double, `orthometricHeight` double<br>**meta:** `id`! ID, `manufacturer` string, `model` string, `serialNumber` string |
| `GPSReceiverDetails` | ((FieldNote* / Feature*)*) | **meta:** `id`! ID, `manufacturer` string, `model` string, `serialNumber` string |
| `Corrections` | ((FieldNote* / Feature*)*) | **meta:** `refractionCoefficient` double, `applyRefractionCoefficient` boolean, `sphericity` double, `prismEccentricity` double |
| `SurveyMonument` | (Feature*) | **meta:** `mntRef`! monumentNameRef, `purpose`! monumentPurpose, `state` monumentState, `adoptedSurvey` string, `disturbedMonument` string, `disturbedDate` date, `disturbedAnnotation` string, `replacedMonument` string, `replacedDate` date, `replacedAnnotation` string |
| `InstrumentSetup` | ((InstrumentPoint? / Backsight* / TargetSetup* / RawObservation* / ObservationGroup* / ControlChecks* / FieldNote* / Feature*)*) | **raw:** `instrumentHeight`! double<br>**reduced:** `orientationAzimuth` direction, `circleAzimuth` direction<br>**meta:** `id`! ID, `instrumentDetailsID` IDREF, `stationName`! string, `status` observationStatusType |
| `LaserSetup` | (InstrumentPoint? / Backsight? / TargetSetup* / RawObservation / FieldNote* / Feature*)* | **raw:** `instrumentHeight` double<br>**meta:** `id`! ID, `stationName`! string, `laserDetailsID` IDREF, `magDeclination` double |
| `GPSSetup` | ((TargetSetup* / GPSPosition / FieldNote* / Feature*)*) | **raw:** `antennaHeight`! double<br>**meta:** `id`! ID, `stationName`! string, `GPSAntennaDetailsID` IDREF, `GPSReceiverDetailsID` IDREF, `observationDataLink` string, `stationDescription` string, `startTime` GPSTime, `stopTime` GPSTime |
| `TargetSetup` | ((FieldNote* / Feature*)*) | **raw:** `targetHeight` double, `edmTargetVertOffset` double, `prismConstant` double<br>**meta:** `id` ID |
| `InstrumentPoint` | text and attributes of `PointType` | |
| `Backsight` | (BacksightPoint?, (FieldNote* / Feature*)) | **raw:** `targetHeight` double, `circle`! angle<br>**reduced:** `azimuth` direction<br>**meta:** `id` ID, `setupID` IDREF |
| `BacksightPoint` | text and attributes of `PointType` | |
| `RawObservation` | text: RawObservationType | - |
| `TestObservation` | text: RawObservationType | **raw:** `setup1RodA` double, `setup1RodB` double, `setup2RodA` double, `setup2RodB` double |
| `TargetPoint` | text and attributes of `PointType` | |
| `OffsetVals` |  | **raw:** `offsetInOut` double, `offsetLeftRight` double, `offsetUpDown` double |
| `ObservationGroup` | (TargetPoint?, (Backsight / RawObservation+ / ReducedObservation / RedHorizontalPosition? / ReducedArcObservation? / RedVerticalObservation? / FieldNote* / Feature*)*) | **meta:** `id`! ID, `purpose` purposeType, `setupID` IDREF, `targetSetupID` IDREF, `setID` string, `coordGeomRefs` coordGeomNameRefs, `alignRef` alignmentNameRef, `alignStationName` string, `alignOffset` offsetDistance |
| `ControlChecks` | ((TestObservation* / ObservationGroup* / PointResults* / FieldNote* / Feature*)*) | - |
| `PointResults` | (TargetPoint?, (FieldNote* / Feature*)*) | **reduced:** `meanHorizAngle` double, `horizStdDeviation` double, `meanzenithAngle` zenithAngle, `vertStdDeviation` double, `meanSlopeDistance` double, `slopeDistanceStdDeviation` double<br>**meta:** `setupID` IDREF, `targetSetupID` IDREF |
| `GPSVector` | (TargetPoint, GPSQCInfoLevel1?, GPSQCInfoLevel2?, (FieldNote* / Feature*)*) | **reduced:** `dX`! double, `dY`! double, `dZ`! double, `horizontalPrecision` double, `verticalPrecision` double<br>**meta:** `setupID_A`! IDREF, `setupID_B`! IDREF, `startTime` dateTime, `endTime` dateTime, `purpose` purposeType, `setID` string, `solutionDataLink` string, `coordGeomRefs` coordGeomNameRefs |
| `GPSPosition` | (TargetPoint, GPSQCInfoLevel1?, GPSQCInfoLevel2?, (FieldNote* / Feature*)*) | **coordinate:** `wgsHeight`! double, `wgsLatitude`! double, `wgsLongitude`! double<br>**meta:** `setupID` IDREF, `setID` string, `purpose` string, `coordGeomRefs` coordGeomNameRefs, `pntRef` pointNameRef |
| `GPSQCInfoLevel1` |  | **meta:** `GPSSolnType` GPSSolutionTypeEnum, `GPSSolnFreq` GPSSolutionFrequencyEnum, `nbrSatellites` integer, `RDOP` double |
| `GPSQCInfoLevel2` |  | **reduced:** `covarianceXX` double, `covarianceXY` double, `covarianceXZ` double, `covarianceYY` double, `covarianceYZ` double, `covarianceZZ` double, `RMS` double, `ratio` double, `referenceVariance` double<br>**meta:** `GPSSolnType` GPSSolutionTypeEnum, `GPSSolnFreq` GPSSolutionFrequencyEnum, `nbrSatellites` integer, `startTime` GPSTime, `stopTime` GPSTime |
| `ReducedObservation` | (TargetPoint?, OffsetVals?, (FieldNote* / Feature*)*) | **reduced:** `targetHeight` double, `azimuth` direction, `horizDistance` double, `vertDistance` double, `horizAngle` angle, `slopeDistance` double, `zenithAngle` zenithAngle, `azimuthAccuracy` double, `distanceAccuracy` double, `angleAccuracy` double, `MSLDistance` string, `spherDistance` string<br>**meta:** `purpose` purposeType, `setupID` IDREF, `targetSetupID` IDREF, `targetSetup2ID` IDREF, `setID` string, `equipmentUsed` equipmentType, `date` date, `distanceType` observationType, `azimuthType` observationType, `angleType` observationType, `adoptedAzimuthSurvey` string, `adoptedDistanceSurvey` string, `adoptedAngleSurvey` string, `distanceAccClass` string, `azimuthAccClass` string, `angleAccClass` string, `azimuthAdoptionFactor` double, `distanceAdoptionFactor` double, `name` string, `desc` string, `state` stateType, `oID` string, `coordGeomRefs` coordGeomNameRefs, `alignRef` alignmentNameRef, `alignStationName` string, `alignOffset` offsetDistance |
| `ReducedArcObservation` | (TargetPoint?, OffsetVals?, (FieldNote* / Feature*)*) | **reduced:** `chordAzimuth`! direction, `radius`! double, `length`! double, `arcAzimuthAccuracy` double, `arcLengthAccuracy` double<br>**meta:** `purpose` purposeType, `setupID` IDREF, `targetSetupID` IDREF, `setID` string, `rot`! clockwise, `equipmentUsed` equipmentType, `date` date, `arcType` string, `adoptedSurvey` string, `lengthAccClass` string, `azimuthAccClass` string, `azimuthAdoptionFactor` double, `lengthAdoptionFactor` double, `name` string, `desc` string, `state` stateType, `oID` string, `coordGeomRefs` coordGeomNameRefs, `alignRef` alignmentNameRef, `alignStationName` string, `alignOffset` offsetDistance |
| `RedHorizontalPosition` | (FieldNote* / Feature*)* | **coordinate:** `latitude` string, `longitude` string, `localUncertainity` double, `positionalUncertainity` double<br>**meta:** `desc` string, `name`! string, `state` string, `oID` string, `purpose` purposeType, `setupID` IDREF, `date` date, `equipmentUsed` equipmentType, `horizontalDatum` string, `horizontalAdjustment` string, `horizontalFix` string, `currencyDate` string, `class` string, `order` string |
| `RedVerticalObservation` | (FieldNote* / Feature*)* | **reduced:** `geosphoid` double<br>**coordinate:** `height` double, `localUncertainity` double, `positionalUncertainity` double<br>**meta:** `desc` string, `name`! string, `state` string, `oID` string, `purpose` purposeType, `setupID` IDREF, `date` date, `equipmentUsed` equipmentType, `verticalAdjustment` string, `verticalFix` string, `gsDatum` string, `gsModel` string, `gsMethod` string, `originMark` string, `verticalDatum` string, `class` string, `order` string |
| `MapPoint` | text and attributes of `PointType` | |

Meaning of the observation fields:

| Field | Class | Meaning |
|---|---|---|
| `InstrumentSetup@instrumentHeight` | raw | Height of the tilting axis above the station mark. |
| `InstrumentSetup@orientationAzimuth`, `circleAzimuth` | reduced | Not defined further in the schema. Writers use them differently: Leica writes 0 when readings are already oriented (4.12); Total Open Station [reads](https://totalopenstation.readthedocs.io/en/stable/input_formats/if_landxml.html) either as the azimuth of the zero of the circle. |
| `Backsight@azimuth` | reduced | Azimuth to the backsight point. |
| `Backsight@circle` | raw | Circle reading to the backsight (required). Orientation = `azimuth - circle`. |
| `RawObservation@horizAngle` | raw | Circle reading, or angle right from the backsight. Azimuth = `horizAngle + azimuth(backsight) - circle(backsight)`. If a `Backsight` has `circle="0"`, it is an angle from the backsight. |
| `@zenithAngle` | raw | 0 at the zenith, clockwise. Version 1.0 typed it as a plain `angle` without stating the zero. |
| `@slopeDistance` | raw | Whether the prism constant and the atmospheric correction are in it is **not flagged**. Look in `Feature`. |
| `@horizDistance`, `@vertDistance` | reduced | Computed. Do not use when slope and zenith are present. |
| `@directFace` | raw | `true` = face 1 (direct). Absent = unknown; decide from the zenith angle (over a half circle = face 2). |
| `@upperStadia`, `@rod`, `@lowerStadia` | raw | Level rod readings: upper wire, middle, lower wire. With `InstrumentDetails@stadiaFactor` they give the distance. |
| `TestObservation@setup1RodA` ... `setup2RodB` | raw | Two-peg test readings of a level. |
| `OffsetVals` | raw | Signs: in/out positive **away** from the instrument; left/right positive **right** seen from the instrument; up/down positive up. |
| `@purpose` | meta | See `purposeType` in 4.10. |
| `@status`, `@unused` | meta | `deleted` or `unused="true"`: import but do not adjust. |
| `InstrumentDetails@edmAccuracyConstant`, `edmAccuracyppm`, `horizAnglePrecision`, `zenithAnglePrecision` | meta | A priori instrument accuracy. Units not stated in the schema. |
| `GPSVector@dX dY dZ` | reduced | Vector from the setup `setupID_A` to `setupID_B`. Frame not stated; earth centred earth fixed is the sensible reading because of the names, but no attribute or comment in any of the four schema versions says so, and none of the 19 sample files contains a `GPSVector`. **[unverified]**: test it by rotating the vector between two points with known coordinates. |
| `GPSQCInfoLevel2@covarianceXX` ... `ZZ` | reduced | Covariance of the vector, upper triangle, units not stated. Try linear unit squared and check that sqrt(covarianceXX) is millimetres to centimetres. `referenceVariance` may or may not be applied. |
| `GPSPosition@wgsLatitude wgsLongitude wgsHeight` | coordinate | Plain doubles without a unit attribute type; expect decimal degrees, and test the range. |
| `GPSSetup@startTime`, `stopTime`, `GPSQCInfoLevel2@startTime` | meta | GPS week x 604800 + seconds of week, one number. |
| `ReducedObservation` | reduced | Bearing and distance as shown on a plan. `azimuthType`, `distanceType` = e.g. "Measured", "Adopted", jurisdiction lists. `azimuthAdoptionFactor`: rotation applied to an adopted plan. |
| `ReducedArcObservation` | reduced | Arc: chord azimuth, radius, arc length, sense. |

**Finding the setup of an observation.** `InstrumentSetup` may contain its observations directly, or `ObservationGroup` elements may stand beside it in `Survey`. Take the first that exists: (1) `RawObservation@setupID`, (2) `ObservationGroup@setupID`, (3) the enclosing `InstrumentSetup`, (4) **`Backsight@setupID` in the same group**. The fourth is not a rare case: in all five Civil 3D survey files tested (602 observations) it is the *only* link. The same `stationName` occurs in several setups, so never link by name. All observations to the same point in one `ObservationGroup` share an orientation and are meant to be averaged.

#### 4.5 Coordinate geometry

| Element | Content | Attributes (`!` = required, `=x` = default) |
|---|---|---|
| `CoordGeom` | ((Line* / IrregularLine* / Curve* / Spiral* / Chain*)+, Feature*) | **meta:** `desc` string, `name` string, `state` stateType, `oID` string |
| `Line` | (Start, End, Feature*) | **coordinate:** `dir` direction, `length` double<br>**meta:** `desc` string, `name` string, `staStart` double, `state` stateType, `oID` string, `note` string |
| `IrregularLine` | (Start, End, (PntList2D / PntList3D), Feature*) | **coordinate:** `dir` direction, `length` double<br>**meta:** `desc` string, `name` string, `staStart` double, `state` stateType, `oID` string, `source` string, `note` string |
| `Curve` | (Start / Center / End / PI? / Feature*){3,unbounded} | **coordinate:** `chord` double, `delta` angle, `dirEnd` direction, `dirStart` direction, `external` double, `length` double, `midOrd` double, `radius` double, `tangent` double<br>**meta:** `rot`! clockwise, `crvType` curveType, `desc` string, `name` string, `staStart` double, `state` stateType, `oID` string, `note` string |
| `Spiral` | ((Start / PI / End){3,3}, Feature*) | **coordinate:** `length`! double, `radiusEnd`! double, `radiusStart`! double, `chord` double, `constant` double, `dirEnd` direction, `dirStart` direction, `theta` angle, `totalY` double, `totalX` double, `tanLong` double, `tanShort` double<br>**meta:** `rot`! clockwise, `spiType`! spiralType, `desc` string, `name` string, `staStart` double, `state` stateType, `oID` string |
| `Chain` | text: ChainType | **meta:** `name` string, `desc` string, `code` string, `state` stateType, `pointGeometry` pointGeometryType, `DTMAttribute` DTMAttributeType, `timeStamp` dateTime, `role` surveyRoleType, `station` station, `zone` string, `status` observationStatusType |
| `Start` | text and attributes of `PointType` | |
| `End` | text and attributes of `PointType` | |
| `Center` | text and attributes of `PointType` | |
| `PI` | text and attributes of `PointType` | |
| `PntList2D` | text only | |
| `PntList3D` | text only | |

- `Line`: straight from `Start` to `End`. `dir` and `length` are derived; if they disagree with the coordinates by more than rounding, keep both (the plan figure and the coordinate figure).
- `Curve`: radius = distance `Start` to `Center`. `rot` is the sense on the map seen from above: `cw` or `ccw`. If `Center` is missing, use `radius`, `rot` and `delta`: with chord c from Start to End, half angle asin(c / 2R), centre right of the chord for `cw`, left for `ccw`, and on the other side when the arc is longer than a half circle. `crvType` is `arc` or `chord` definition.
- `Spiral`: `radiusStart` and `radiusEnd`; the text `INF` is a straight. Real files also write **`0`** (SDMS) and **`5.8979433558474924E+300`** (GeoMath) for a straight: treat `INF`, `-INF`, 0 and anything above about 1e7 as infinite. For a clothoid the change of direction is L/(2 R1) + L/(2 R2). `rot` gives its sense. `PI` is the intersection of the two end tangents.
- `Spiral` derived values, not explained in the schema, but settled by the Bentley sample (R 332, L 17.455: `constant="76.125291"`, `theta="0.026287651"`, `totalX="17.453794"`, `totalY="0.152943"`, `tanLong="11.637088"`, `tanShort="5.818716"`): `constant` is the clothoid parameter A = sqrt(R L); `theta` = L/(2R) in radians; `totalX` and `totalY` = L²/(6R) (first term) are measured along and across the tangent **at the straight end**, also when the spiral runs from curve to straight; `tanLong` is the tangent at the straight end, `tanShort` at the curve end. Forum8 writes `constant` and `theta` in the same way. Plateia writes `theta` of a counter-clockwise spiral as 2 pi - theta.
- `Chain`: text is a list of `CgPoint` names in order: linework by reference.
- `IrregularLine`: intermediate points, also including the two ends, as a list of 2 or 3 numbers per point. For parcels this is a natural boundary.

#### 4.6 Parcels

| Element | Content | Attributes (`!` = required, `=x` = default) |
|---|---|---|
| `Parcels` | (Parcel+, Feature*) | **meta:** `desc` string, `name` string, `state` stateType |
| `Parcel` | ((Center? / CoordGeom / VolumeGeom* / Parcels* / Title* / Exclusions* / LocationAddress*)+, Feature*) | **coordinate:** `area` double, `dirClosure` direction, `distClosure` double<br>**meta:** `name`! string, `oID` string, `desc` string, `owner` string, `parcelType` string, `setbackFront` double, `setbackRear` double, `setbackSide` double, `state` parcelStateType, `taxId` string, `class` parcelClass, `useOfParcel` useOfParcelType, `parcelFormat` parcelFormat, `buildingNo` string, `buildingLevelNo` string, `volume` string, `pclRef` parcelNameRef, `lotEntitlements` string, `liabilityApportionment` string |
| `VolumeGeom` | (CoordGeom){4,unbounded} | **meta:** `desc` string, `name`! string, `state` stateType, `oID` string |
| `Title` |  | **meta:** `name`! string, `titleType` anySimpleType |
| `Exclusions` |  | **coordinate:** `area`! double<br>**meta:** `exclusionType`! exclusType |
| `LocationAddress` | (ComplexName*, RoadName*, AdministrativeArea*, AddressPoint*) | **meta:** `addressType` addressTypeType, `flatType` flatTypeType, `flatNumber` string, `floorLevelType` floorLevelTypeType, `floorLevelNumber` string, `numberFirst` int, `numberSuffixFirst` string, `numberLast` int, `numberSuffixLast` string |
| `ComplexName` |  | **meta:** `desc` string, `priority` int |
| `RoadName` |  | **meta:** `roadNameType` roadNameTypeType, `roadName` string, `roadNameSuffix` roadNameSuffixType, `roadType` roadTypeType, `pclRef` parcelNameRefs |
| `AddressPoint` | text: PointType | **meta:** `addressPointType` addressPointTypeType |

`Parcel` geometry is a ring of `CoordGeom` pieces, each running Start to End; the schema does not require closure or a direction. Close it by coordinates, then report the misclosure. A parcel may hold several `CoordGeom` (parts, holes): the schema does not mark holes. A nested `Parcels` with `pclRef` composes a parcel of others. `area` is in `areaUnit`. `dirClosure`, `distClosure` give the misclosure stated by the writer.

#### 4.7 Alignments, profiles, cant and cross sections

| Element | Content | Attributes (`!` = required, `=x` = default) |
|---|---|---|
| `Alignments` | (Alignment+, Feature*) | **meta:** `desc` string, `name` string, `state` stateType |
| `Alignment` | ((Start? / CoordGeom / AlignPIs? / Cant?) / StaEquation* / Profile* / CrossSects? / Superelevation* / Feature*)+ | **coordinate:** `length`! double<br>**meta:** `name`! string, `staStart`! double, `desc` string, `oID` string, `state` stateType |
| `AlignPIs` | (AlignPI){2,unbounded} | - |
| `AlignPI` | (Station / PI / InSpiral? / Curve1? / ConnSpiral? / Curve2? / OutSpiral?)+ | - |
| `Station` | text and attributes of `xs:double` | |
| `InSpiral` | (Spiral) | - |
| `Curve1` | (Curve) | - |
| `ConnSpiral` | (Spiral) | - |
| `Curve2` | (Curve) | - |
| `OutSpiral` | (Spiral) | - |
| `StaEquation` | (Feature*) | **meta:** `staAhead`! double, `staBack` double, `staInternal`! double, `staIncrement` stationIncrementDirectionType, `desc` string |
| `Profile` | ((ProfSurf* / ProfAlign*)+, Feature*) | **meta:** `desc` string, `name` string, `staStart` double, `state` stateType |
| `ProfSurf` | (PntList2D+, Feature*) | **meta:** `name`! string, `desc` string, `state` stateType |
| `ProfAlign` | ((PVI* / ParaCurve* / UnsymParaCurve* / CircCurve*)+, Feature*) | **meta:** `name`! string, `desc` string, `state` stateType |
| `PVI` | text: Point2dReq | **meta:** `desc` string |
| `ParaCurve` | text: Point2dReq | **coordinate:** `length`! double<br>**meta:** `desc` string |
| `UnsymParaCurve` | text: Point2dReq | **meta:** `lengthIn`! double, `lengthOut`! double, `desc` string |
| `CircCurve` | text: Point | **coordinate:** `length`! double, `radius`! double<br>**meta:** `desc` string |
| `Superelevation` | (BeginRunoutSta* / BeginRunoffSta* / FullSuperSta* / FullSuperelev+ / RunoffSta* / StartofRunoutSta* / EndofRunoutSta* / AdverseSE* / Feature*)+ | **meta:** `staStart` station, `staEnd` station |
| `BeginRunoutSta` | text and attributes of `station` | |
| `BeginRunoffSta` | text and attributes of `station` | |
| `FullSuperSta` | text and attributes of `station` | |
| `FullSuperelev` | text and attributes of `slope` | |
| `RunoffSta` | text and attributes of `station` | |
| `StartofRunoutSta` | text and attributes of `station` | |
| `EndofRunoutSta` | text and attributes of `station` | |
| `AdverseSE` | text and attributes of `adverseSEType` | |
| `Cant` | ((CantStation* / SpeedStation*)+, Feature*) | **meta:** `name`! string, `desc` string, `state` stateType, `equilibriumConstant` double, `appliedCantConstant` double, `gauge`! double, `rotationPoint` string |
| `CantStation` |  | **meta:** `station`! double, `equilibriumCant` double, `appliedCant`! double, `cantDeficiency` double, `cantExcess` double, `rateOfChangeOfAppliedCantOverTime` double, `rateOfChangeOfAppliedCantOverLength` double, `rateOfChangeOfCantDeficiencyOverTime` double, `cantGradient` double, `speed` double, `transitionType` spiralType, `curvature`! clockwise, `adverse` boolean |
| `SpeedStation` |  | **meta:** `station`! double, `speed`! double |
| `CrossSects` | (CrossSect+, Feature*) | **meta:** `desc` string, `name` string, `state` stateType, `calcMethod` xsVolCalcMethodType, `curveCorrection` boolean, `swellFactor` double, `shrinkFactor` double |
| `CrossSect` | (CrossSectSurf*, DesignCrossSectSurf*, Feature*) | **meta:** `sta`! double, `name` string, `desc` string, `angleSkew` angle, `areaCut` crossSectSurfaceArea, `areaFill` crossSectSurfaceArea, `centroidCut` double, `centroidFill` double, `sectType` string, `volumeCut` crossSectSurfaceVolume, `volumeFill` crossSectSurfaceVolume |
| `CrossSectSurf` | (PntList2D+, Feature*) | **meta:** `name`! string, `desc` string, `state` stateType |
| `DesignCrossSectSurf` | (CrossSectPnt*, Feature*) | **coordinate:** `area` crossSectSurfaceArea<br>**meta:** `name` string, `desc` string, `state` stateType, `side` sideofRoadType, `material` string, `closedArea` boolean, `typicalThickness` double, `typicalWidth` double, `volume` crossSectSurfaceVolume |
| `CrossSectPnt` | text: PointType | **meta:** `dataFormat` dataFormatType=Offset Elevation, `alignRef` alignmentNameRef, `alignRefStation` station, `planFeatureRef` planFeatureNameRef, `planFeatureRefStation` station, `parcelRef` parcelNameRef, `parcelRefStation` station |

Station of a point = `staStart` + distance along `CoordGeom` (the internal station; all `station` attributes use it); `StaEquation` then renames stations: from internal station `staInternal` on, the displayed station is `staAhead`, counting up or down by `staIncrement`; `staBack` is the displayed station just before that point. Check for increasing stations: `staInternal` = previous `staInternal` + `staBack` - previous `staAhead`. Real, Topocad: 141001.764 + 141999.076 - 141000 = 142000.840, as written. Units by the schema's text: cant values in **millimetres or inches**, gauge in metres or feet, speeds in km/h or mph, `slope` (`FullSuperelev`) in percent. A gap in a surface profile or cross section is written as two or more `PntList2D` in one element: do not join them. `ParaCurve length` is centred on its PVI; the elevation at distance x from the start of the curve is `z0 + g1 x + (g2 - g1) x^2 / (2 L)`. In `UnsymParaCurve` the two halves join at the PVI. Offsets are positive to the right.

#### 4.8 Surfaces

| Element | Content | Attributes (`!` = required, `=x` = default) |
|---|---|---|
| `Surfaces` | (Surface+, SurfVolumes*, Feature*) | **meta:** `desc` string, `name` string, `state` stateType |
| `Surface` | ((SourceData? / Definition? / Watersheds?){1,3}, Feature*) | **meta:** `name`! string, `desc` string, `OID` string, `state` stateType |
| `SourceData` | ((Chain* / PointFiles* / Boundaries* / Breaklines* / Contours* / DataPoints*), Feature*)+ | - |
| `DataPoints` | (PntList3D*, Feature*)+ | **meta:** `name` string, `desc` string, `code` string, `state` stateType, `pntRef` pointNameRef, `pointGeometry` pointGeometryType, `DTMAttribute` DTMAttributeType |
| `PointFiles` | (PointFile+, Feature*) | - |
| `PointFile` |  | **meta:** `fileName`! string, `fileType`! string, `fileFormat`! string |
| `Boundaries` | (Boundary+, Feature*) | - |
| `Boundary` | ((PntList2D / PntList3D), Feature*) | **coordinate:** `area` double<br>**meta:** `bndType`! surfBndType, `edgeTrim`! boolean, `desc` string, `name` string, `state` stateType |
| `Breaklines` | (Breakline*, RetWall*, Feature*) | - |
| `Breakline` | ((PntList2D / PntList3D), Feature*) | **meta:** `brkType` breakLineType, `desc` string, `name` string, `state` stateType |
| `RetWall` | (RetWallPnt{2,unbounded}, Feature*) | **meta:** `desc` string, `name` string, `state` stateType |
| `RetWallPnt` | text: PointType3dReq | **coordinate:** `height`! double<br>**meta:** `offset`! double |
| `Contours` | (Contour+, Feature*) | - |
| `Contour` | (PntList2D, Feature*) | **coordinate:** `elev`! double |
| `Definition` | (Pnts, Faces+, Feature*) | **meta:** `surfType`! surfTypeEnum, `area2DSurf` double, `area3DSurf` double, `elevMax` double, `elevMin` double |
| `Pnts` | (P{3,unbounded}) | - |
| `P` | text: PointType | **meta:** `id`! positiveInteger |
| `Faces` | (F+, Feature*) | **meta:** `desc` string, `name` string, `state` stateType |
| `F` | text: FaceType | **meta:** `i` integer, `n` FaceType, `b` positiveInteger |
| `Watersheds` | (Watershed+, Feature*) | - |
| `Watershed` | ((PntList2D / PntList3D), Outlet*, Feature*) | **coordinate:** `area` double<br>**meta:** `name`! string, `desc` string |
| `Outlet` | text: PointType3dReq | **meta:** `refWS` waterShedNameRef |
| `SurfVolumes` | (SurfVolume+, Feature*) | **meta:** `desc` string, `name` string, `surfVolCalcMethod`! surfVolCMethodType |
| `SurfVolume` | (Feature*) | **meta:** `surfBase`! surfaceNameRef, `surfCompare`! surfaceNameRef, `volCut`! double, `volFill`! double, `volTotal`! double, `desc` string, `name` string |

- Tested on five surfaces in files of four writers (all points and faces): every id resolves; the summed horizontal area of the faces equals `area2DSurf` (9742293.95 and 2768515.77 in `subdivision.xml`); all faces but one run counter-clockwise seen from above. None of these files uses `F@i`, `F@n` or `F@b`, so those three rest on the schema text and the J-LandXML excerpt E alone.
- `P` is text north east elevation with a numeric `id`; `F` lists 3 ids (TIN) or 4 (grid). Ids need not be consecutive or start at 1.
- `F@i="1"`: the face is part of the triangulation but **invisible**; leave it out of contours and volumes. Skipping this attribute is the commonest surface import error.
- `F@n`: index (from 1, counting `F` elements) of the neighbour across each edge, 0 = none. `F@b`: bit mask 1, 2, 4 for breakline on side 1, 2, 3.
- `SourceData` holds the breaklines and points from which the surface was made: without a `Definition` the triangulation must be rebuilt.
- `RetWallPnt height` is positive when the point is at the bottom of the wall; `offset` negative left, positive right.

#### 4.9 Plan features

| Element | Content | Attributes (`!` = required, `=x` = default) |
|---|---|---|
| `PlanFeatures` | (PlanFeature+, Feature*) | **meta:** `desc` string, `name` string, `state` stateType |
| `PlanFeature` | (CoordGeom / Location* / FieldNote* / Feature*)* | **meta:** `desc` string, `name` string, `state` stateType |
| `Location` | text and attributes of `PointType` | |

Linework (kerbs, fences, buildings) as `CoordGeom`. Civil 3D writes a feature line when the `Feature` child has `code` and `source`, else a 3D polyline (Autodesk page above). Codes are in `name` and `desc`, without a common vocabulary.

#### 4.10 Enumerations

| Type | Values |
|---|---|
| `angularType` | radians\|grads\|decimal degrees\|decimal dd.mm.ss |
| `latLongAngularType` | radians\|grads\|decimal degrees\|decimal dd.mm.ss |
| `elevationType` | meter\|kilometer\|feet\|miles |
| `metLinear` | millimeter\|centimeter\|meter\|kilometer |
| `impLinear` | foot\|USSurveyFoot\|inch\|mile |
| `metArea` | hectare\|squareMeter\|squareMillimeter\|squareCentimeter |
| `impArea` | acre\|squareFoot\|squareInch\|squareMiles |
| `metVolume` | cubicMeter\|liter\|hectareMeter |
| `impVolume` | US_gallon\|IMP_gallon\|cubicInch\|cubicFeet\|cubicYard\|acreFeet |
| `metTemperature` | celsius\|kelvin |
| `impTemperature` | fahrenheit\|kelvin |
| `metPressure` | HPA\|milliBars\|mmHG\|millimeterHG |
| `impPressure` | inchHG\|inHG |
| `clockwise` | cw\|ccw |
| `curveType` | arc\|chord |
| `spiralType` | biquadratic\|bloss\|clothoid\|cosine\|cubic\|sinusoid\|revBiquadratic\|revBloss\|revCosine\|revSinusoid\|sineHalfWave\|biquadraticParabola\|cubicParabola\|japaneseCubic\|radioid\|weinerBogen |
| `purposeType` | normal\|check\|backsight\|foresight\|traverse\|sideshot\|resection\|levelLoop\|digitalLevel\|remoteElevation\|recipricalObservation\|topo\|cutSheets\|asbuilt |
| `surveyRoleType` | measured\|to stake out\|staked out\|calculated\|assistance point\|user entered point\|control point |
| `survPntType` | monument\|control\|sideshot\|boundary\|natural boundary\|traverse\|reference\|administrative |
| `observationStatusType` | modified\|deleted |
| `stateType` | abandoned\|destroyed\|existing\|proposed |
| `parcelStateType` | affected\|created\|encroached\|extinguished\|referenced\|proposed\|existing\|adjoining |
| `surveyType` | compiled\|computed\|surveyed |
| `DTMAttributeType` | determinebyfeature\|donotinclude\|spot\|spotandbreak\|void\|drapevoid\|breakvoid\|island\|boundary\|contour\|feature\|ground\|xsection\|user |
| `pointGeometryType` | point\|curve |
| `GPSSolutionTypeEnum` | Unknown\|Code\|Float\|Fixed\|Network Float\|Network Fixed\|WAAS Float\|WAAS Fixed |
| `GPSSolutionFrequencyEnum` | Unknown\|L1\|L2\|L2 Squared\|Wide Lane\|Narrow Lane\|Iono Free |
| `monumentCategory` | benchmark\|central\|reference\|rural\|standard traverse\|urban standard traverse |
| `beaconType` | cairn\|chimney\|large quadripod\|lighthouse\|marine beacon\|mast\|mast with targets\|no beacon\|other\|pillar\|post\|small quadripod\|tower\|tripod\|unknown |
| `beaconProtectionType` | cover\|cover and box\|fence enclosure\|marker post\|no protection\|other\|quadripod\|unknown |
| `breakLineType` | standard\|wall\|proximity\|nondestructive |
| `surfBndType` | outer\|void\|island |
| `surfTypeEnum` | TIN\|grid |
| `surfVolCMethodType` | grid\|composite |
| `xsVolCalcMethodType` | AverageEndArea\|Prismoidal |
| `dataFormatType` | Offset Elevation\|Slope Distance |
| `sideofRoadType` | right\|left\|both |
| `stationIncrementDirectionType` | increasing\|decreasing |
| `adverseSEType` | non-adverse\|adverse |

The types not listed here that end in lower-case names in the tables (`parcelClass`, `monumentType`, `equipmentType`, `observationType` and others) are free text in the schema; jurisdictions publish their own lists.

#### 4.11 Elements outside this entry

`PipeNetworks` (pipes, structures, flow), `GradeModel` (zones of a road body) and `Roadways` (lanes, speeds, crash data) are design data. A survey reader may skip them; pipe structures give useful points: `Struct` has a `Center` and inverts.

#### 4.12 Annotated excerpts

**A, observations.** Real lines of a file written by a Leica FlexLine instrument ("LandXML Export", version 2.50), posted by its owner on the [Notepad++ forum](https://community.notepad-plus-plus.org/topic/26548/search-and-replace-question-from-leica-xml-format-to-topcon-txt-format-for-surveying). The forum turned quotation marks into curly ones; they are restored here, and closing tags are added.

```xml
<Units><Metric linearUnit="meter" areaUnit="squareMeter" volumeUnit="cubicMeter" angularUnit="grads" temperatureUnit="celsius" pressureUnit="HPA"/></Units>
<InstrumentSetup id="TPSSetupID_S1_7" instrumentDetailsID="TPS_3338144" stationName="S1" instrumentHeight="1.490000" orientationAzimuth="0.000000">
<InstrumentPoint pntRef="S1@4" name="S1" timeStamp="2024-10-17T12:13:15">1000.000000 1000.000000 100.000000</InstrumentPoint>
<Backsight azimuth="315.975684" targetHeight="0.000000" circle="315.975684" setupID="TPSSetupID_S1_7">
<BacksightPoint name="S2" pntRef="S2@8">1004.603425 982.042372 103.549492</BacksightPoint></Backsight>
<RawObservation setupID="TPSSetupID_S1_7" purpose="backsight" targetHeight="1.765000" horizAngle="315.975684" zenithAngle="87.048171" horizDistance="18.538283" slopeDistance="18.928679" directFace="true" timeStamp="2024-10-17T12:15:54">
<TargetPoint name="S2" pntRef="S2@9">1004.603425 982.042372 103.549492</TargetPoint>
<Feature code="observationInfo"><Property label="EDMType" value="reflectorless"/><Property label="reflectorConstant" value="0.034400"/></Feature>
</RawObservation></InstrumentSetup>
```

Checked by computation from the tables above: zenith 87.048171 gon and slope 18.928679 m give a horizontal distance of 18.53829 m (file 18.538283); with azimuth 315.975684 gon the target is N 1004.603427, E 982.042362, H = 100 + 1.490 + 18.928679 cos z - 1.765 = 103.54947 (file 103.549492). What this file teaches:

- `directionUnit` is **missing**, so by the schema `azimuth` would be radians. It is in gon. When `directionUnit` is absent and a direction exceeds 2 pi, use `angularUnit`.
- `Backsight@targetHeight` is 0 while the observation has 1.765. Trust the `RawObservation`.
- `azimuth = circle` and `orientationAzimuth = 0`: the readings are already oriented; the true circle readings are lost.
- `horizCollimation` in its `InstrumentDetails` and a block of `Property` values under `Corrections` (ppm, reference radius) hold the settings; `TPSCorrectionRef` in the observation points to them. The prism constant is a `Property` in `Feature`, not a schema attribute.

**B, angles from the backsight in packed degrees.** Real, from a [Civil 3D textbook chapter](https://www.cengage.com/resource_uploads/downloads/1111137919_251017.pdf):

```xml
<RawObservation targetHeight="5.35" horizAngle="-3.5206" slopeDistance="10.6" zenithAngle="89.0604" directFace="true">
<TargetPoint name="1051" desc="TREE 2 CIR10">1000.715029044817 1010.574548710302 100.266292027833</TargetPoint>
```

`-3.5206` is minus 3 deg 52 min 06 s, `89.0604` is 89 deg 06 min 04 s. Negative angles occur. `desc` carries code and linework commands (feature code `TREE`, size `2`, linework `CIR10`).

**C, plan bearings.** Real, from an [APAS 2025 paper](https://www.apas.org.au/files/conferences/2025/Digital-Lines-LandXML-A-10-year-Vintage.pdf): the same boundary line in the New South Wales and the Victorian dialect.

```xml
<ReducedObservation name="21" desc="Boundary" setupID="IS31" targetSetupID="IS21" azimuth="254.4010" horizDistance="15.856"/>
<ReducedObservation name="21" purpose="normal" setupID="IS31" targetSetupID="IS21" azimuth="254.4010" horizDistance="15.856"/>
```

Azimuth 254 deg 40 min 10 s, 15.856 m, from setup IS31 to IS21, whose `InstrumentPoint` refers to the `CgPoint`.

**D, geometry.** Real, from the Japanese [J-LandXML schema description](https://www.mlit.go.jp/tec/content/J-LandXML_schema_v18.pdf):

```xml
<Line length="94.906"><Start name="BP">-134492.609300 -31243.259760</Start><End name="KA1-1">-134462.476634 -31153.264299</End></Line>
<Spiral length="37.5" radiusEnd="150." radiusStart="INF" rot="ccw" spiType="clothoid"><Start name="KA1-1">-134462.476634 -31153.264299</Start><PI>-134454.532630 -31129.538410</PI><End name="KE1-1">-134449.108977 -31118.255675</End></Spiral>
<Curve rot="ccw" radius="150."><Start name="KE1-1">-134449.108977 -31118.255675</Start><Center>-134313.917658 -31183.242652</Center><End name="KE1-2">-134408.933782 -31067.173982</End></Curve>
```

Checked: the line has length 94.906 and azimuth 71.488 deg; both radii are 150.000; the azimuth from centre to curve falls from 154.326 to 129.304 deg, that is counter-clockwise on the map; the spiral turns 37.5 / (2 x 150) rad = 7.162 deg, which equals 71.488 - (154.326 - 90).

**E, faces**, same source: `<F i="1">9120 9146 9121</F>` is an invisible triangle, `<F>9418 9124 9123</F>` a visible one.

**F, observations linked through the backsight.** Real, from `Loop1.xml` (Civil 3D 2008; see section 8), units foot and `decimal dd.mm.ss`:

```xml
<InstrumentSetup id="setup5" stationName="1" instrumentHeight="5.1"><InstrumentPoint pntRef="1"></InstrumentPoint></InstrumentSetup>
<ObservationGroup id="o5">
<Backsight azimuth="289.344" circle="0." setupID="setup5"><BacksightPoint name="999">5535.798175241175 3493.455156978541 1000.</BacksightPoint></Backsight>
<RawObservation targetHeight="5." horizAngle="40.2815" slopeDistance="1600." zenithAngle="92.03" directFace="true"><TargetPoint desc="STA" pntRef="2">6385.431629753646 4201.687153160014 942.865413879441</TargetPoint></RawObservation>
<RawObservation targetHeight="5." horizAngle="220.2814" slopeDistance="1600.01" zenithAngle="267.5701" directFace="false"><TargetPoint desc="STA" pntRef="2">6385.43665873882 4201.675308380769 942.872808266737</TargetPoint></RawObservation>
</ObservationGroup>
```

The group has no `setupID`; only the `Backsight` names the setup. Trailing zeros are dropped: `289.344` is 289 deg 34 min 40 s and `92.03` is 92 deg 03 min 00 s. Face 1: azimuth = 289-34-40 + 40-28-15 - 0 = 330-02-55, horizontal distance 1600 sin(92-03) = 1598.976, so N = 5000 + 1385.43, E = 5000 - 798.31, H = 1000 + 5.1 + 1600 cos(92-03) - 5 = 942.865: as in the file. Face 2: horizontal and zenith reading both turned by the half circle. The text of a `TargetPoint` is the position from this one pointing; the `CgPoint` named by `pntRef` is the adjusted or adopted one. They differ, so do not overwrite one with the other. Later groups of the file omit `Backsight@azimuth`: then compute it from the two points.

### 5. Lost, ambiguous, dialects

| Version step | Changes in the elements covered here (computed from the schema files) |
|---|---|
| 1.0 to 1.1 | Adds address elements, `AlignPIs`, `Cant`, `CrossSectPnt`, `DesignCrossSectSurf`, `RedHorizontalPosition`, `RedVerticalObservation`, `VolumeGeom`, `FeatureDictionary`, `epsgCode`, `ogcWktCode`, `latitude`, `longitude`, `latLongAngularUnit`, `elevationUnit`, `F@i`, `F@n`, `StaEquation@staIncrement`; `zenithAngle` gets its own type with zero at the zenith. |
| 1.1 to 1.2 | Adds `TestObservation`, `upperStadia`, `rod`, `lowerStadia`, `circlePositionSet`, `align*` attributes, `status`, `stadiaFactor`, `northingStdError`, `eastingStdError`, `elevationStdError`, `featureRef`, `zone`, `F@b`; renames `ellipsoidElev` to `ellipsoidHeight` and `ellipsiodnalHeight` to `ellipsiodalHeight`; moves `headOfPower` from an attribute to an element. |
| 1.2 to 2.0 draft | Removes no element. Adds `MaterialTable`, `SymbolTable`, `TextureImageTable`, typed pipe networks, an `m` attribute (material index), `Pond`, templates. Survey elements are unchanged: a 1.2 reader reads them. |

- Not representable or not flagged: whether ppm and prism constant are applied; covariance of coordinates; geoid model and epoch; antenna height type (slant, to the phase centre).
- Dialects: New South Wales, Victoria, New Zealand and Singapore add mandatory lists and give attributes local meaning. The [Victorian protocol](https://www.spear.land.vic.gov.au/spear/documents/eplan/Victorian_ePlan_Protocol_ver1.10.pdf) says its `CgPoint` coordinates "are used for rendering purposes only": the legal content is in the `ReducedObservation` elements. A parcel tool must prefer them there. The Queensland plan `IS185989_0.xml` shows why: between the same points, plan azimuth and coordinate azimuth differ by a constant 7 deg 36 min (setup 7 to 70: `azimuth="302.504"` = 302-50-40, by coordinates 310-26; 71 to 72: 359-51-20 against 7-26), while the distances agree (10.81 against 10.811). A constant rotation is a different basis of bearings, not a different direction convention.
- Invalid files are common (`time="9:00"`, curly quotes, swapped N and E from GIS tools). Do not validate against the schema before reading; read tolerantly and report. Seen in the sample files: decimal **commas** in point text (`3394639,42776972`, Vestra); `Definition@SurfType` with a capital S (Forum8); `Curve` with three empty `Start` elements and only `radius` and `rot` (SDMS); the root attribute `version="0"` (Australian plans); `version="1.0"` in the 1.1 namespace (SDMS): take the version from the namespace.

### 6. Mapping to the neutral model

| LandXML | Neutral model |
|---|---|
| `InstrumentSetup` + `InstrumentPoint` | station setup |
| `Backsight` | backsight |
| `RawObservation` (`horizAngle`, `directFace`) | direction/angle set |
| `RawObservation@zenithAngle`; `@slopeDistance` | zenith angle; slope distance |
| `RawObservation@rod` with stadia | level observation |
| `GPSVector` + `GPSQCInfoLevel2` | GNSS vector with covariance |
| `GPSPosition` | GNSS position with covariance |
| `CgPoint`, `Monument`, `TargetPoint` text | point with code and attributes; with standard errors or `role="control point"`: control coordinate with uncertainty |
| `PlanFeature`, `Chain`, `Breakline`, `Contour` | linework |
| `Surface` | surface |
| `Parcel` + `ReducedObservation` | parcel with record bearings and distances |
| `Equipment`, `Personnel`, `SurveyHeader`, `Application` | metadata |
| Alignments, cant, roadways, pipe networks | do not fit; keep as design objects |

### 7. Open readers and writers

- [Total Open Station](https://raw.githubusercontent.com/totalopenstation/totalopenstation/main/README.rst) (Python; GPL-3.0 by its repository): reads and writes part of `Survey`.
- [PerfectTIN](https://github.com/phma/perfecttin) (C++, LGPL-3.0 or later): writes surfaces.
- No complete open reader of the survey part was found.

### 8. Public sample files

The [LandXML.org sample page](http://www.landxml.org/webapps/LandXMLSamples.aspx) offers more than 60 files for download; it states **no licence or terms**, so use them for tests but do not redistribute them. Nineteen files were fetched on 2026-12-24 and parsed with the tables of section 4. Base address: `http://landxml.org/schema/`. Every element and attribute of every file was looked up in the 1.2 tables; the last column names what was not in them.

| File (under `LandXML-1.1/samples/` unless stated) | Writer | Bytes | SHA-256 | What the test showed |
|---|---|---|---|---|
| `AutoCAD Civil 3D 2008 Survey/Loop1.xml` | Civil 3D 2008 | 8559 | `c18e61d35da9882533cddfb9eafceee8a0f44c5970e3c5bbadc7c6a9ba0cb9e1` | 20 observations; targets recomputed, median difference 0.003 ft (up to 0.18 ft where the setup point was adjusted later); two faces |
| `AutoCAD Civil 3D 2008 Survey/sdr.xml` | Civil 3D 2008 | 12594 | `acb2cf92b26a4834b8b7ee8c3a585d9847e2c61d98a8046ad67fe4e84c344b38` | 32 observations, two faces; as above, up to 0.33 ft |
| `AutoCAD Civil 3D 2008 Survey/omed1.xml` | Civil 3D 2008 | 47485 | `332cb731d48b21d5e767d2fc532cc8d6b08722e3ef334c02f42af8246c1ff71b` | 92 of 96 observations complete, all recomputed to better than 1e-11 ft; curve angles in the wrong unit (section 3) |
| `Autodesk/Seaburg_Survey.xml` | Civil 3D 2007 | 53190 | `05b86ca51ed189104d0a1ac86dd4e35b94e0eb86b0bdb92552f411e36dcffdae` | 121 observations, all recomputed to better than 1e-11 ft; `directFace` absent |
| `Autodesk/PortsmouthHeights_Survey.xml` | Civil 3D 2007 | 106927 | `3a5e5f768c440ed39238dd565f35f0986e90e496672f72a440e71a1b4e9c43a2` | 332 of 333 complete, median below 1e-11 ft, largest 0.21 ft |
| `Autodesk/simple road.xml` | Civil 3D 2005 | 93537 | `d6a262651e903fdb8955752c818e739dfdd8e98b9aff48cd3fa5490fe24bf0a7` | alignments, profiles, surface; 1.0-era `DesignCrossSectSurfs`, `closedVolume`, `connectionType`, `designLocation` |
| `Autodesk Civil 3D 2007/subdivision.xml` | Land Desktop 2005 | 504597 | `950368801d784c12d21b37a8e7af0fdb54e5f13bbfedc906a53f505c715a867d` | 83 parcels, 73 parcel curves (`length` agrees to 0.007 ft), 2 surfaces |
| `Bentley/jan96down.xml` | InRoads 2005 | 233879 | `2f02498045f0e0294c2628860233e445bbbe95bf9271a493ae531b6d0a9c87c8` | rail alignment: 42 lines, 69 curves, 126 spirals, cant |
| `Australia ePlan/IS185989_0.xml` | Queensland | 22625 | `989bdfb6622637d96f8f792fdc6f4e6efcaa2c5b5373642e0aa21cb46d4daa34` | parcels by `pntRef`, reduced observations; 1.1 attribute `headOfPower` |
| `AASHTO SDMS/MntnRoad.xml` | SDMS | 7429 | `20ca3cd7a34e479b8beecdd4562608ab8eed605d87bcc55531dfdf5c9b6fd6ae` | alignment by PIs, radius 0 for a straight |
| `TopoCAD/Alignments and length table.xml` | Topocad 10.2 | 9368 | `1999ff82c29323770333e85a058d4492d6cd811424311816dcf9c4eeb2dd6f45` | 24 station equations; `CircCurve` profile |
| `CGSPLus/Sample_Plateia2007LandXML11.XML` | Plateia 2007 | 89494 | `61c2d97b49edfd8810fbc9a79b6a8b7d634154c4126a2b7b0923541943362ab5` | spirals with `theta`, cross sections |
| `GeoMath/export_1.xml`, `export_2.xml` | GeoMath | 6276, 9735 | `20e6fd234de7496442f3a2f8bfd8419bf193c0ab9190098e8d504a04ed3b642a`, `35486f85a29f9fbda5fbbd2ce893cc006a79398c8f868c448774c30fed7cdb63` | unsymmetrical vertical curves; 5.9e300 for a straight |
| `Forum8/city.xml` | UC-win/Road 6 | 109324 | `bab36f19529eeb04ac6340c4e562d2b94b23ce1ca92436378ee86082586eec54` | surface, `SurfType` misspelt |
| `Civil Engineering CAD Solution/Gracanica.xml` | CECS | 71956 | `7836cda8490845fbd6d3f675cd0b8d4c540cdaac45db3b4c77f05534a6a6562b` | directions counter-clockwise from north |
| `Vestra/Cross_Section_Points.xml` | Vestra | 9112 | `16d8fe7e5b54f322350ea33240737fe9c004b32947c645c99b1c68aabe68ac9d` | decimal commas |
| `LandXML-2.0/samples/Carlson Software/Olympus_Subdivision-2.0.xml` | Precision 3D 2016 | 941997 | `7ce1f25cbf37c0b5e2db1f68b8eed71acdb15dd627f3aea1ab9101286e167e9e` | 2.0 draft: 71 parcels, surface; `m`, `MaterialTable`, `SymbolTable`, `TextureImageTable` are the only additions met |
| [Total Open Station `sample_data/landxml.xml`](https://raw.githubusercontent.com/totalopenstation/totalopenstation/main/sample_data/landxml.xml) (GPL-3.0) | Total Open Station | 2480 | `6f2c19b7ba78ba0bd5146c568168e36bd9a3bee65d6cb685de4b63ebd939605c` | 1.2; no backsight, `azimuth="0.0"` in every observation: the target coordinates cannot be recomputed, so its orientation is unknown |

Not found in any sample: `GPSVector`, `GPSPosition`, level observations, standard errors on points. No Trimble or Topcon export with raw observations was found (searched the sample page, GitHub and the web).

### 9. Sources (read 2026-12-24)

The four schema files, home, specification and sample pages linked above; [Cumulative LandXML-1.2 Changes](http://www.landxml.org/schema/LandXML-1.2/Cumulative%20LandXML-1.2%20Changes.doc); [Transition curves in Road Design](http://www.landxml.org/schema/Documentation/Transition%20curves%20in%20Road%20Design.doc) (definitions of the spiral types); LINZ 3.0, Victorian protocol, APAS paper, J-LandXML v18, Autodesk help pages, forum post and textbook chapter linked above; [miniCAD LandXML notes](https://mapsoft.com.au/version_5/help/landxml.htm) (how one importer applies `azimuth - circle`).

## DXF, text and binary (survey subset)

**Verdict:** specified here (the entities, tables and header variables a survey reader needs; proxy graphics, ACIS solids and dynamic block parameters are not)

### 1. Name, versions, writers, readers

Drawing Interchange File, Autodesk; `.dxf` for both the text and the binary form. Written and read by nearly all CAD and survey office software and by field controllers for stake-out maps. The version is in header variable `$ACADVER` ([ezdxf source](https://raw.githubusercontent.com/mozman/ezdxf/master/src/ezdxf/lldxf/const.py)):

| `$ACADVER` | Release | String encoding | Binary group code |
|---|---|---|---|
| AC1004 / AC1006 | R9 / R10 | `$DWGCODEPAGE`, else cp1252 | text only / 1 byte |
| AC1009 | R11 and R12 | as above | 1 byte |
| AC1012, AC1014 | R13, R14 | as above; `\U+nnnn` for other characters | see "Binary" |
| AC1015, AC1018 | R2000, R2004 | as above | 2 bytes |
| AC1021, AC1024, AC1027, AC1032 | R2007, R2010, R2013, R2018 | UTF-8 | 2 bytes |

### 2. Status of the specification

Public. Autodesk's DXF reference is free to read ([2012 PDF](https://images.autodesk.com/adsk/files/autocad_2012_pdf_dxf-reference_enu.pdf), [2014 PDF](https://images.autodesk.com/adsk/files/autocad_2014_pdf_dxf_reference_enu.pdf); the tables below are from the 2014 edition). Third parties read and write DXF without a licence. Not documented: custom object classes, proxy graphics contents, solids.

### 3. Container

**Text form.** Pairs of lines: a group code (integer, often padded with blanks) and a value. Trim the code; trim only the line end of a string value. Points are three separate pairs: x in code 10-18, y in code + 10, z in code + 20. Code 999 is a comment.

| Group codes | Text value | Binary value |
|---|---|---|
| 0-9, 100, 102, 105, 300-309, 320-369, 390-399, 410-419, 430-439, 470-481, 1000-1003, 1005 | string (5, 105, 320-369, 390-399, 480-481, 1005: hexadecimal handle) | string ending with a 0 byte |
| 10-59, 110-149, 210-239, 460-469, 1010-1059 | decimal number | 8-byte IEEE double |
| 60-79, 170-179, 270-289, 370-389, 400-409, 1060-1070 | integer | 2-byte signed integer |
| 90-99, 420-429, 440-459, 1071 | integer | 4-byte signed integer |
| 160-169 | integer | 8-byte signed integer |
| 290-299 | 0 or 1 | 1 byte |
| 310-319, 1004 | hexadecimal digits | 1 length byte, then that many bytes |

Sources: [ezdxf tag table](https://ezdxf.readthedocs.io/en/stable/dxfinternals/dxftags.html), ezdxf [types](https://raw.githubusercontent.com/mozman/ezdxf/master/src/ezdxf/lldxf/types.py) and [tagger](https://raw.githubusercontent.com/mozman/ezdxf/master/src/ezdxf/lldxf/tagger.py) source.

**Binary form.** 22 bytes: `AutoCAD Binary DXF` CR LF 0x1A 0x00. Then pairs of code and value, all little-endian, no line ends. The code is 2 bytes; in files "prior to AutoCAD Release 14" (Autodesk's words) it is 1 byte, and then a code of 1000 or more is written as the byte 255 followed by the 2-byte code. ezdxf uses the 1-byte rule up to AC1009 only, so R13 is a contradiction between the sources. Do not depend on the version: the first pair is always (0, `SECTION`), so the bytes after the sentinel are `00 53` for 1-byte codes and `00 00 53` for 2-byte codes. Comments do not occur in binary files.

**File structure.** `0 SECTION`, `2 <name>`, content, `0 ENDSEC`, and at the end `0 EOF`. Sections in order: HEADER, CLASSES (R13+), TABLES, BLOCKS, ENTITIES, OBJECTS (R13+), THUMBNAILIMAGE, ACDSDATA (R2013+). An R12 file needs only ENTITIES.

- HEADER: `9 $NAME`, then one or more value pairs.
- TABLES: `0 TABLE`, `2 <table name>`, entries that start with `0 <table name>`, then `0 ENDTAB`.
- BLOCKS: `0 BLOCK`, its fields, entities, `0 ENDBLK`.
- ENTITIES: every `0 <type>` starts an entity, which runs to the next code 0.
- Within an entity, `100 <class name>` starts a subclass. The same code may mean different things in different subclasses, so keep the current subclass. `102 {NAME` ... `102 }` encloses application data: skip it (its 330 and 360 codes are not the entity's). `101 Embedded Object` (R2018) starts a nested object: stop reading codes for the outer entity there. Codes from 1001 on are extended data.
- Autodesk warns that the order of codes is not guaranteed. Read into a table by code, except for repeated codes (polyline vertices, hatches, splines), where order carries the meaning.

**Units.** Numbers are unitless. `$INSUNITS` (code 70) is the only hint:

| Value | Unit | Value | Unit | Value | Unit |
|---|---|---|---|---|---|
| 0 | unitless | 5 | centimetre | 14 / 15 / 16 | dm / dam / hm |
| 1 | inch | 6 | metre | 21 | US survey foot |
| 2 | foot (international) | 7 | kilometre | 22 | US survey inch |
| 3 | mile | 9 | mil | 23 | US survey yard |
| 4 | millimetre | 10 | yard | 24 | US survey mile |

Values 21 to 24 are in [ezdxf's units page](https://ezdxf.readthedocs.io/en/stable/concepts/units.html), not in the 2014 reference. `$INSUNITS` is often wrong: a drawing in survey feet usually says 2 or 0 **[unverified]**. Never convert without asking. `$LUNITS`, `$AUNITS` and `$MEASUREMENT` only affect display, line types and hatches. Stored angles are **degrees, counter-clockwise from the x axis** except where the tables say radians. To get an azimuth: `azimuth = 90 - angle`.

**Axes.** x = east, y = north, z = elevation by custom only. The user may have worked in a rotated or shifted system: read `$UCSORG`, `$UCSXDIR`, `$UCSYDIR` as information, but entities are stored in the world system (WCS), or in the object system (OCS), never in the user system.

**Coordinate system.** Only through a `GEODATA` object (R2009+), or an accompanying `.prj` file, which some GIS and drone programs write **[unverified]**.

### 4. Records

Everything geometric in DXF is a **coordinate**; everything else is **meta**. Text may hold record bearings, distances, point numbers and elevations: classify these as reduced values after parsing. DXF never holds raw observations.

#### 4.1 HEADER variables to read

| Variable | Code | Meaning |
|---|---|---|
| `$ACADVER` | 1 | version |
| `$DWGCODEPAGE` | 3 | code page: `ANSI_1252`, `ANSI_1251`, `ANSI_932` (cp932), `ANSI_936` (gbk), `ANSI_949`, `ANSI_950`, `ANSI_874`, `ANSI_1250` ... `1258` |
| `$INSUNITS`, `$MEASUREMENT` | 70 | unit; 0 English, 1 metric |
| `$LUNITS`, `$LUPREC`, `$AUNITS`, `$AUPREC` | 70 | display format and precision. `$AUNITS`: 0 decimal degrees, 1 deg/min/s, 2 grad, 3 radian, 4 surveyor's units (bearings) |
| `$ANGBASE`, `$ANGDIR` | 50, 70 | direction of angle 0; 1 = clockwise. Display and input only; stored angles do not follow them (ezdxf units page) |
| `$EXTMIN`, `$EXTMAX`, `$LIMMIN`, `$LIMMAX` | 10, 20, 30 | extents. Not reliable; recompute |
| `$INSBASE` | 10, 20, 30 | base point when the file is inserted in another |
| `$UCSNAME`, `$UCSORG`, `$UCSXDIR`, `$UCSYDIR` | 2; 10, 20, 30 | current user system in WCS |
| `$PDMODE`, `$PDSIZE`, `$LTSCALE`, `$DIMSCALE`, `$TEXTSIZE` | 70, 40 | display |
| `$TDCREATE`, `$TDUPDATE`, `$TDUCREATE`, `$TDUUPDATE` | 40 | local and universal times as Julian date with day fraction |

#### 4.2 Codes common to all entities

| Code | Meaning | Default |
|---|---|---|
| 0 | type | |
| 5 | handle (hexadecimal) | |
| 330 | owner | |
| 8 | layer | |
| 6 | line type name | BYLAYER |
| 62 | colour index: 0 by block, 256 by layer, negative = layer off | 256 |
| 420 | true colour 0x00RRGGBB | |
| 370 | line weight in 1/100 mm | |
| 48 | line type scale | 1 |
| 60 | 1 = invisible | 0 |
| 67 | 1 = paper space | 0 |
| 210, 220, 230 | extrusion direction (OCS z axis) | 0, 0, 1 |
| 39 | thickness | 0 |
| 92 or 160, 310 | proxy graphics size and data | |

#### 4.3 Tables

| Table | Codes |
|---|---|
| LAYER | 2 name; 70 flags (1 frozen, 2 frozen in new viewports, 4 locked, 16 from an xref); 62 colour (negative = off); 6 line type; 290 plot flag; 370 line weight |
| LTYPE | 2 name; 3 description; 73 number of elements; 40 pattern length; 49 dash (+), gap (-), dot (0), repeated; 74 element type (2 text, 4 shape), 9 text, 75 shape number, 46 scale, 50 rotation, 44/45 offset |
| STYLE | 2 name; 40 fixed height; 41 width factor; 50 oblique angle; 71 flags (2 mirrored in x, 4 upside down); 3 font file, 4 big font (blank if none) |
| BLOCK_RECORD | 2 name; 340 layout; 70 insertion units (as `$INSUNITS`); 5 handle, which `330` of the entities refers to |
| APPID | 2 name of an application that owns extended data |

#### 4.4 Entities

WCS or OCS says in which system the points are. "+" = repeated.

| Entity | Fields |
|---|---|
| POINT (WCS) | 10,20,30 position; 50 angle of the x axis of the user system |
| LINE (WCS) | 10,20,30 start; 11,21,31 end |
| LWPOLYLINE (OCS) | 90 number of vertices; 70 flags (1 closed, 128 line type continuous); 38 elevation (one for all); 43 constant width; then per vertex: 10, 20 position+, 40, 41 start and end width, 42 bulge, 91 identifier. A new code 10 starts a new vertex; 40, 41, 42 belong to the last 10 |
| POLYLINE + VERTEX+ + SEQEND | POLYLINE: 70 flags (1 closed, 2 curve-fit vertices added, 4 spline-fit added, 8 **3D polyline (WCS)**, 16 mesh, 32 mesh closed in N, 64 polyface); 30 elevation of a 2D polyline (OCS); 40, 41 default widths; 71, 72 mesh counts. VERTEX: 10,20,30 position; 42 bulge; 40, 41 widths; 70 flags (1 extra vertex from curve fitting, 8 from spline fitting, 16 spline frame control point, 32 3D vertex, 64 mesh vertex, 128 polyface); 71-74 vertex indices of a polyface face (from 1, negative = invisible edge). Ignore vertices with flag 16 when drawing the fitted curve |
| ARC (OCS) | 10,20,30 centre; 40 radius; 50, 51 start and end angle in degrees, always counter-clockwise from 50 to 51 in the OCS |
| CIRCLE (OCS) | 10,20,30 centre; 40 radius |
| ELLIPSE (WCS) | 10,20,30 centre; 11,21,31 end of the major axis relative to the centre; 40 axis ratio; 41, 42 start and end parameter in **radians** (not angles) |
| SPLINE (WCS) | 70 flags (1 closed, 2 periodic, 4 rational, 8 planar, 16 linear); 71 degree; 72, 73, 74 number of knots, control points, fit points; 40 knots+; 41 weights+; 10,20,30 control points+; 11,21,31 fit points+; 12.., 13.. tangents |
| TEXT (OCS) | 1 string; 10,20,30 first alignment point; 40 height; 50 rotation in degrees; 41 width factor; 51 oblique; 7 style; 71 mirror flags; 72 horizontal (0 left, 1 centre, 2 right, 3 aligned, 4 middle, 5 fit), 73 vertical (0 baseline, 1 bottom, 2 middle, 3 top); 11,21,31 second alignment point: **the position when 72 or 73 is not 0** |
| MTEXT | 3 text pieces+ of 250 characters, then 1 last piece: join in order; 10,20,30 position; 71 attachment (1-9, top left to bottom right by rows); 40 height; 41 box width; 11,21,31 direction of the text x axis (WCS; wins when both are present), or 50 rotation in **degrees**: the MTEXT table of the reference says radians, but its own general table of codes says that codes 50-58 are "output in degrees to DXF files", and the source of ezdxf (`mtext.py`) calls the radians an error in the reference; 7 style; 44 line spacing |
| INSERT (OCS) | 2 block; 10,20,30 position; 41, 42, 43 scales (default 1); 50 rotation in degrees; 70, 71, 44, 45 columns, rows and spacings; 66 = 1: ATTRIB entities follow, up to SEQEND |
| ATTRIB (OCS) | 2 tag; 1 value; 70 flags (1 invisible, 2 constant); 10, 11, 40, 50, 72 as TEXT; 74 vertical alignment |
| 3DFACE (WCS) | 10.., 11.., 12.., 13.. corners; triangle when the 4th equals the 3rd; 70 invisible edges (1, 2, 4, 8) |
| SOLID, TRACE (OCS) | 10.. to 13.. corners; fill order is 1, 2, **4, 3** (tested on `solid-vertex-ordering.dxf`, see 8); equal 3rd and 4th corner = triangle |
| HATCH (OCS) | 2 pattern; 70 solid; 91 number of paths; per path 92 type (bit 2 = polyline). Polyline path: 72 has bulge, 73 closed, 93 count, then 10, 20, 42. Edge path: 93 number of edges, per edge 72 type: 1 line (10,20 to 11,21), 2 arc (10,20 centre, 40 radius, 50, 51 angles, 73 counter-clockwise), 3 ellipse (10,20; 11,21; 40 ratio; 50, 51; 73), 4 spline (94 degree, 73, 74, 95 knots, 96 points, 40+, 10,20+, 42, 97 fit data). Then 97 number of source objects, 330+ |
| DIMENSION | 2 name of the block that holds the drawn picture; 1 text override (empty or `<>` = the measurement; one blank = no text; anything else is printed instead, so a record distance may stand here while 42 holds the computed one); 42 measurement; 70 type (0 linear, 1 aligned, 2 angular, 3 diameter, 4 radius, 5 three-point angular, 6 ordinate, + 32, 64, 128 flags); 13.. and 14.. ends of the measured line (WCS); 10.. line position; 11.. text middle (OCS); 50 rotation |
| LEADER | 76 count; 10,20,30 vertices+; 340 attached annotation |
| IMAGE + IMAGEDEF | IMAGE: 10.. insertion (lower left); 11.. and 12.. vector of one pixel along width and height; 13, 23 size in pixels; 340 handle of IMAGEDEF, whose code 1 is the file name |
| VIEWPORT | paper space window: 10.. centre, 40, 41 size on paper; 12, 22 view centre; 17.. target; 45 view height. 51 view twist angle; 16.. view direction; 68 status, 69 number (1 = the sheet itself, ignore). Plot scale = 41 / 45. North on the sheet is turned by the twist: read it before trusting the drawing's up direction |
| ACAD_PROXY_ENTITY and unknown types | keep type, layer, handle; see 5 |

#### 4.5 OCS to WCS

For OCS entities with an extrusion other than (0, 0, 1) ([arbitrary axis rule](https://ezdxf.readthedocs.io/en/stable/concepts/ocs.html)):

1. Az = unit vector of (210, 220, 230).
2. If |Az.x| < 1/64 and |Az.y| < 1/64: Ax = (0,1,0) x Az, else Ax = (0,0,1) x Az. Normalise.
3. Ay = Az x Ax, normalise.
4. WCS point = x Ax + y Ay + z Az, where z is code 30 or 38.

The usual case in survey drawings is (0, 0, -1), from mirroring: Ax = (-1, 0, 0), Ay = (0, 1, 0), so **x changes sign** and arcs turn over. A reader that ignores this throws such arcs to negative eastings.

#### 4.6 Bulge

Bulge b on vertex i describes the arc from vertex i to i+1 (the last vertex of a closed polyline: to the first). b = tan(theta/4), theta = included angle; b > 0 is counter-clockwise, b < 0 clockwise, 0 straight, 1 a half circle. With chord c:

| Quantity | Formula |
|---|---|
| included angle | theta = 4 atan(\|b\|) |
| radius | R = c (1 + b^2) / (4 \|b\|) |
| arc length | R theta |
| mid-ordinate | \|b\| c / 2 |
| centre | midpoint + n c (1 - b^2) / (4 b), n = unit vector to the **left** of the chord (-dy, dx)/c |
| bulge from R, c (minor arc) | \|b\| = x / (1 + sqrt(1 - x^2)), x = c / (2R) |

For \|b\| below about 1e-6 treat as straight. In an OCS with z = -1 compute in the OCS first, then transform.

#### 4.7 Blocks

Position of block content: p' = insertion + R(rotation) S(scales) (p - block base point 10,20,30 of BLOCK), in the OCS of the INSERT; nested inserts repeat it. No automatic unit conversion: scales are explicit. BLOCK flags (70): 1 anonymous, 4 external reference (code 1 = path; its content is **not in the file**). Blocks `*Model_Space` and `*Paper_Space` mirror the ENTITIES section; other layouts are in `*Paper_Space0`, `*Paper_Space1`. Entities on layer 0 in a block take the layer of the INSERT **[unverified]**.

#### 4.8 GEODATA (in OBJECTS)

| Code | Meaning |
|---|---|
| 90 | version: 1 = 2009, 2 = 2010 (3 = 2013 and later **[unverified]**) |
| 70 | 0 unknown, 1 local grid, 2 projected grid, 3 geographic |
| 10,20,30 / 11,21,31 | design point in WCS / same point in the coordinate system (local grid) |
| 12, 22 | north direction in the drawing |
| 40, 41 | horizontal and vertical factor to metres |
| 91, 92 | units |
| 95, 141 | scale method (1 none, 2 user factor, 3 grid scale at the point, 4 prismoidal), user scale factor |
| 294, 142, 143 | sea level correction flag, elevation, projection radius |
| 301 (after 303 pieces: join 303, 303, ..., 301 in order; the 303 pieces are in ezdxf's source, not in the 2014 reference) | coordinate system as XML; the EPSG code is in `<Alias id="27700" type="CoordinateSystem">` with `<Namespace>EPSG Code</Namespace>` |
| 93, 13/23, 14/24; 96, 97, 98, 99 | mesh points source and target (WGS 84); faces. ezdxf notes that version 1 objects use codes 12/22 and 13/23 for the two points |
| 92, 210-230, 302, 305-307 | vertical units; up direction; GeoRSS and observation tags |

Source: DXF reference and [ezdxf GeoData](https://ezdxf.readthedocs.io/en/stable/dxfobjects/geodata.html). It is evidence, not proof: the drawing may be at ground scale while GEODATA names a grid.

#### 4.9 Extended data and survey blocks

`1001 <application>` then 1000 string, 1002 `{` or `}`, 1003 layer, 1004 binary, 1005 handle, 1010/1020/1030 point, 1040 real, 1041 distance, 1042 scale, 1070 and 1071 integers, in meaningful order. Field and office software keeps point data there, undocumented.

Survey points in drawings are usually INSERTs with attributes. Tags seen: Carlson `PNTNO`, `PNTELEV`, `PNTDESC` ([Carlson manual](https://files.carlsonsw.com/mirror/manuals/Carlson_2022/source/General/Points/Points_Menu.htm)); block `SRVPNO1` with `PT#`, `DESC2` ([MicroSurvey help](https://helpdesk.microsurvey.com/article/339-reading-point-data-from-point-blocks)). The elevation is in the attribute; the INSERT z may be 0. Let the user map tags.

#### 4.10 Excerpts

**A, real:** part of an MTEXT from an AutoCAD 2018 file, printed in the [ezdxf documentation](https://ezdxf.readthedocs.io/en/stable/dxfinternals/dxftags.html); pairs shown as `code value`:

`100 AcDbMText`, `10 2762.148`, `20 2327.073`, `30 0.0` (position), `40 2.5` (height), `41 18.852` (box width), `46 0.0` (annotation height, not in the 2014 table: ignore), `71 1` (top left), `72 5` (direction by style), `1 {\fArial|b0|i0|c162|p34;CHANGE;\P\P\PTEXT}` (text), `73 1`, `44 1.0` (line spacing), `101 Embedded Object` (stop). In the text, `\f...;` sets the font, `\P` is a new line and braces group: plain text = "CHANGE;", two empty lines, "TEXT".

**B, constructed example:** a lot line with a curve.

`0 LWPOLYLINE`, `5 2F`, `100 AcDbEntity`, `8 V-PROP-LINE`, `100 AcDbPolyline`, `90 3`, `70 0`, `38 0.0`, `10 1000.0`, `20 5000.0`, `10 1100.0`, `20 5000.0`, `42 0.4142135624`, `10 1200.0`, `20 5100.0`

Segment 1: straight, 100 east. Segment 2: chord 141.421, b = tan(90/4 deg), so theta = 90 deg counter-clockwise, R = 141.421 x 1.171573 / 1.656854 = 100.000, factor (1 - b^2)/(4b) = 0.5, left normal (-0.7071, 0.7071), centre = (1150, 5050) + (-50, 50) = (1100, 5100), arc length 157.080.

**D, real**, the polyline of GDAL's `closed_polyline_with_bulge.dxf` (coordinates of a German zone-prefixed grid, no header), vertices 2 and 3:

`10 40585329.92564863`, `20 3433998.440817071`, `42 0.2621272319479089`, `10 40585297.73920335`, `20 3434017.254552271`

b = 0.262127 > 0: counter-clockwise from vertex 2 to 3; R = c (1 + b²)/(4b) = 38.000; centre (40585297.1220, 3433979.2596), to the left of the chord.

**C, constructed example, binary:** `00 00` `53 45 43 54 49 4F 4E 00` = (0, "SECTION") with 2-byte codes; `0A 00` `00 00 00 00 00 40 8F 40` = (10, 1000.0); `46 00` `01 00` = (70, 1).

### 5. Lost or ambiguous

- Lines computed from bearings and distances carry rounded coordinates; the record figures are only in text.
- Large coordinates: text DXF is written with up to 16 digits, but some writers give 6 decimals or fewer. Check before adjusting anything.
- 2D polylines lose elevation; contour elevation is in code 38 or 30.
- R12 has no LWPOLYLINE, MTEXT, GEODATA, or true colour: splines and ellipses arrive as polylines.
- Custom objects (Civil 3D points, surfaces, parcels, alignments) appear as their class name or as `ACAD_PROXY_ENTITY` with only a picture: 91 class, 92 size, 310 graphics. The meaning is gone (see DWG and Civil 3D below).
- Some old writers give LINE coordinates in the order 10, 11, 20, 21 (ezdxf source notes an old QCAD); the read-by-code rule handles it.
- Frozen or off layers often hold superseded work: import, but mark it.

### 6. Mapping

| DXF | Neutral model |
|---|---|
| POINT; INSERT with attributes | point with code (layer, block name, attributes) |
| LINE, ARC, polylines, ELLIPSE, SPLINE | linework |
| closed polylines on parcel layers | parcel (candidate, user confirms) |
| 3DFACE, polyface | surface |
| polylines with elevation | contours or breaklines for a surface |
| TEXT, MTEXT, DIMENSION, LEADER | annotation; bearings and distances as reduced values |
| IMAGE | image |
| GEODATA, HEADER | metadata |
| VIEWPORT, layouts, styles | do not fit; keep to redraw the plat |

**Reading rules that the samples forced.** A number can be followed by rubbish (`62` / `256QSW` in GDAL's `assorted.dxf`): take the leading digits and warn. Some files have no HEADER at all (`closed_polyline_with_bulge.dxf` has only ENTITIES): then version, code page and units are unknown, not default.

### 7. Open readers and writers

[ezdxf](https://raw.githubusercontent.com/mozman/ezdxf/master/README.md) (Python, MIT, 1.4.x, active; the most complete); [GDAL DXF driver](https://gdal.org/en/stable/drivers/vector/dxf.html) (C++, MIT; flattens to simple features); [LibreDWG](https://raw.githubusercontent.com/LibreDWG/libredwg/master/README) (C, GPLv3+).

### 8. Public sample files

[ezdxf `examples_dxf`](https://github.com/mozman/ezdxf/tree/master/examples_dxf) (repository licence MIT) and the [GDAL test files](https://github.com/OSGeo/gdal/tree/master/autotest/ogr/data/dxf) (`autotest/ogr/data/dxf`; GDAL is MIT, single test files carry no notice). Read on 2026-12-24 with a throwaway reader built only from the tables of section 3:

| File | Bytes | SHA-256 | What the test showed |
|---|---|---|---|
| GDAL `bin_dxf_r12.dxf` | 3761 | `1e7a904d67bc7036bd3f78a6273cdf28124ba7e8b731604c0593288182f2aa0e` | AC1009, 1-byte codes; 499 pairs, the reader ends exactly at the last byte |
| GDAL `bin_dxf_r2000.dxf` | 11564 | `bdbe44e042bc6f56fbf5bd4fde0053fa1b82dcf90305f21a521a7b70d2c37320` | AC1015, 2-byte codes; 1332 pairs, ends exactly at the last byte: the type table is right for every code in it |
| GDAL `closed_polyline_with_bulge.dxf` | 566 | `5863e2b676c227be5f5dc00e831657c5ea1ff2d88f9d53443e7519cff0773d6e` | excerpt D; arc points that GDAL's own test expects lie on the circle of section 4.6 to 1e-8 |
| GDAL `solid-vertex-ordering.dxf` | 299 | `ab65aa3823e385c52c1fde7f15e0deadc6f4c12f1cb26431111cd5ff977ec1da` | SOLID order 1, 2, 4, 3, as GDAL's test expects |
| GDAL `attrib.dxf` | 2393 | `fe75d29270b849df8981e4d41fdf546e5e86f49ede81eacabf2fbe74f894f2fc` | INSERT with 66 = 1, ATTRIB, SEQEND |
| GDAL `LWPOLYLINE-OCS.dxf` | 13323 | `b777275065c02e9afde9bbadc500f663095b72ed78f074c893a2f6ecf6b89201` | arbitrary axis rule of section 4.5: two polylines with tilted extrusions, (0.0246, -0.0263, 0.9994) and (-0.9268, -0.3755, 0), one with 4 bulges, transform to the world coordinates that GDAL's test expects, difference 0.000000 |
| ezdxf `text_oblique_rotate.dxf` | 127953 | `abbbb19a0bda300d1d56d9c845ca0dabb59eb737eb19f6dc6995e17e7f213862` | AC1027; 9716 pairs, all codes in the table |

GDAL's `utf-8.dxf` is, despite its name, an AC1018 file in `ANSI_1252`: the encoding rule of section 1 holds. No real *survey* drawing with point blocks was found with stated terms.

### 9. Sources (read 2026-12-24)

Autodesk DXF reference 2014 and 2012 PDF; ezdxf documentation: tags, [file structure](https://ezdxf.readthedocs.io/en/stable/dxfinternals/filestructure.html), [encoding](https://ezdxf.readthedocs.io/en/stable/dxfinternals/fileencoding.html), OCS, units, GeoData; ezdxf source: tagger, types, const, [bulge](https://raw.githubusercontent.com/mozman/ezdxf/master/src/ezdxf/math/bulge.py).

## DWG

**Verdict:** partly specified. Read it through a library, or use export X: in AutoCAD-based software save as **DXF, R2000 or later, 16 decimal places** (command `DXFOUT` **[unverified]**).

1. **Name.** Autodesk's drawing database, `.dwg` (templates `.dwt`). The first 6 bytes are the version, the same codes as `$ACADVER` in the DXF table above. Written by AutoCAD, Civil 3D, Map 3D, Carlson and many others.
2. **Specification.** Autodesk publishes none. The Open Design Alliance publishes a reverse-engineered [Open Design Specification for .dwg files, version 5.4.1](https://www.opendesign.com/files/guestdownloads/OpenDesign_Specification_for_.dwg_files.pdf) as a free PDF. It covers AC1012 to AC1032 by name in its text. Its notice: copyright ODA, all rights reserved, "for informational use only", no warranty (also none of non-infringement). It grants no explicit right to implement; implementing facts from a published document is common practice, but let counsel confirm. ODA's own SDK needs a membership (terms and prices not read).
   - Legal position, as [Wikipedia summarises it](https://en.wikipedia.org/wiki/.dwg): Autodesk sued ODA in 2006 over the "TrustedDWG" watermark, which contains the word Autodesk; ODA stopped writing it. In April 2010 they settled: ODA gave up its DWG trademarks. Autodesk's own [release](https://investors.autodesk.com/node/14936) (not opened, search result) says it does not prevent others from making software compatible with the format. Consequence: read freely, never write the watermark, do not use DWG as a brand.
3. **Container.** Binary, bit-packed, little-endian. AC1012 to AC1015: a file header with a locator table to header variables, classes, object map; AC1018 on: compressed, partly encrypted pages; AC1021 has its own layout. Units, axes and coordinate system: the same variables and objects as DXF.
   The start of an R13 to R2000 file, by the ODA document, checked on the first 128 bytes of a real R2000 file (little-endian):

| Offset | Type | Field | **Real**: LibreDWG `example_2000.dwg` |
|---|---|---|---|
| 0x00 | 6 characters | version | `AC1015` |
| 0x06 | 7 bytes | zeros (maintenance version in R14), then 1; other values occur | `00 00 00 00 00 0F 01` |
| 0x0D | int32 | address of the preview image | |
| 0x13 | int16 | code page number | 0x1E |
| 0x15 | int32 | number of section records | 6 |
| 0x19 | per record: 1 byte number, int32 address, int32 size | 0 header variables, 1 classes, 2 object map, 3 special table, further ones in later files | record 0 at 0x601B, size 0x242; record 1 starts at 0x625D = 0x601B + 0x242 |

   Version and code page are at the same offsets in AC1018 and AC1021 (checked on `example_2004.dwg` and `example_2007.dwg`), so a program can always name the release and ask for a DXF.
4. **Records.** The same object model as DXF: use the DXF tables above for meaning. The bit layout is some 250 pages in the ODA document and is not repeated here.
5. **Lost or ambiguous.** As DXF. Custom objects need the maker's code; else only proxy graphics remain.
6. **Mapping.** As DXF.
7. **Open readers.** [LibreDWG](https://raw.githubusercontent.com/LibreDWG/libredwg/master/README) (C, GNU GPL: linking it makes the whole program GPL; running its `dwg2dxf` or `dwgread` as a separate program is the usual way around, ask counsel); its README says it reads all DWG versions, that some objects are skipped, and that writing works for all versions. [GDAL CAD driver](https://gdal.org/en/stable/drivers/vector/cad.html) (libopencad, MIT; the page refers to the library's own documentation for the supported versions, which did not load: R2000 only is **[unverified]**); [GDAL DWG driver](https://gdal.org/en/stable/drivers/vector/dwg.html) needs the ODA library.
8. **Samples.** LibreDWG repository, folder [`test/test-data`](https://github.com/LibreDWG/libredwg/tree/master/test/test-data) (repository GPL-3.0): `example_2000.dwg` (582 572 bytes) and others up to 2018, with DXF twins. Only bytes 0-127 of three files were read (one range request each, status 206), so there is no SHA-256 of a whole file.
9. **Sources** (read 2026-12-24): linked above.

## Civil 3D objects inside DWG, and Carlson drawing conventions

**Verdict:** closed: use export X. From Civil 3D: **LandXML 1.2** (points, surfaces, parcels, alignments, survey database) plus a DXF from "Export to AutoCAD" for the drawing.

1. **What it is.** Civil 3D keeps points, surfaces, parcels, alignments, figures and survey data as custom objects (class names beginning `AECC_` **[unverified: two searches found no page that lists the DXF names]**) in the DWG, and survey observations in a separate survey database.
2. **Specification.** Not published. Only Autodesk's own API or the free Object Enabler reads them, and the [enabler](https://help.autodesk.com/cloudhelp/2026/ENU/Civil3D-ObjectEnabler/files/GUID-59033FCF-DAF7-4BCA-AC26-A35EABDF1930.htm) for 2026 installs only on AutoCAD 2026-based products.
3. **How they degrade.** Without the enabler, objects are proxies. [Autodesk](https://help.autodesk.com/cloudhelp/2015/ENU/Civil3D-UserGuide/files/GUID-6878D722-8E65-4FD2-95E5-004E06A86071.htm): with `PROXYGRAPHICS` = 1 at saving time the file keeps the **last viewed picture** of each object, for the current viewport only; with 0 no picture is stored. In DXF the picture is the code 310 data of the entity; [ezdxf](https://ezdxf.readthedocs.io/en/stable/dxfentities/acad_proxy_entity.html) can turn it into lines and text. A label that reads 123.45 is then only text at a place; the point number, raw description, surface triangles that were not displayed, and parcel topology are gone.
4. **Test for a reader.** If the CLASSES section or the entity list has `AECC_*` names or `ACAD_PROXY_ENTITY`, tell the user: "This drawing contains Civil 3D objects; please export LandXML."
5. **What Civil 3D exports to LandXML** ([list](https://help.autodesk.com/cloudhelp/2023/ENU/Civil3D-UserGuide/files/GUID-4D10ABA5-5EA0-41A8-BB61-C3F446CE7C6B.htm)): points by group, alignments, parcels, TIN and grid surfaces, pipe networks, 3D polylines and feature lines. Raw observations need the separate [survey LandXML export](https://help.autodesk.com/cloudhelp/2023/ENU/Civil3D-UserGuide/files/GUID-E432AAC0-30E6-4EF0-8D94-DF1CEB70F10A.htm) from the survey database.
6. **Carlson drawings.** Ordinary DWG/DXF objects. By the [Carlson manual](https://files.carlsonsw.com/mirror/manuals/Carlson_2022/source/General/Points/Points_Menu.htm) each point is three entities: an INSERT with attributes `PNTNO`, `PNTELEV`, `PNTDESC`; a POINT whose x, y, z are the position; and a symbol INSERT (`SPT0` = none). Extra data links each to its `.CRD` file (contents undocumented). Read the POINT for coordinates and the nearest INSERT for number and description. The coordinate file has the full data: ask for it.
7. **Mapping.** Points with attributes to point with code; the rest as DXF. **Raw or reduced data:** none.
8. **Open readers, samples.** None for Civil 3D objects. Samples: DWF and LandXML pairs on the LandXML sample page.
9. **Sources** (read 2026-12-24): linked above.

## DGN V7 and V8

**Verdict:** V7 partly specified (2D lines, strings, shapes, circles and text are enough for an importer; 3D, splines, tags and linkages are not); V8 closed: use export X = in MicroStation save as DXF, or as V7 DGN for old workflows.

1. **Name.** Intergraph / Bentley MicroStation design files, `.dgn`; cell libraries `.cel`. V7 covers all versions up to 7; V8 dates from 2000 with a different internal structure ([Library of Congress](https://loc.gov/preservation/digital/formats/fdd/fdd000603.shtml)). Common at transport departments.
2. **Specification.** V7: Intergraph's public ISFF document, with notes by Frank Warmerdam ([text](https://globec.whoi.edu/data/src/gdal-1.3.2/ogr/ogrsf_frmts/dgn/web/isff.txt), [annotated HTML](https://globec.whoi.edu/data/src/gdal-1.3.2/ogr/ogrsf_frmts/dgn/web/dgn.html)). V8: not public; read through Bentley or ODA libraries.
3. **Container (V7).** Binary, a sequence of elements in 16-bit words. Short integers little-endian; **32-bit integers middle-endian** (PDP-11: high word first, each word little-endian): value = b[2] + b[3]*2^8 + b[0]*2^16 + b[1]*2^24, signed. Floating point is VAX D-float.

| Bytes | Content |
|---|---|
| 0 | level in the low 6 bits; bit 0x80 = part of a complex element |
| 1 | element type in the low 7 bits; bit 0x80 = deleted |
| 2-3 | words to follow (element length = 4 + 2 x this) |
| 4-27 | range: xlow, ylow, zlow, xhigh, yhigh, zhigh as 32-bit integers with an offset: value - 2^31 = coordinate |
| 28-29 | graphic group |
| 30-31 | words from byte 32 to the attribute linkage: linkage starts at byte 32 + 2 x this |
| 32-33 | properties |
| 34, 35 | line style (low 3 bits) and weight (high 5 bits); colour index |
| 36- | element data, below |

   All offsets count from the start of the element. "pt" = 2 (2D) or 3 (3D) 32-bit integers; D = 8-byte VAX D-float, already in units of resolution; angles are 32-bit integers in 1/360000 degree, counter-clockwise from the x axis. In 3D files the single rotation angle is replaced by four 32-bit integers (a quaternion, scaled by 2^31).

| Type | 2D layout | 3D layout |
|---|---|---|
| 3 line | 36 pt, 44 pt | 36 pt, 48 pt |
| 4 line string, 6 shape, 11 curve, 21 poles | 36 count (16-bit), 38 pt+ | the same |
| 15 ellipse | 36 D first axis, 44 D second axis (half lengths), 52 rotation, 56 D centre x, 64 D centre y | 36, 44 the same; 52 quaternion; 68, 76, 84 D centre |
| 16 arc | 36 start angle, 40 sweep angle, 44, 52 D axes, 60 rotation, 64, 72 D centre | 36, 40, 44, 52 the same; 60 quaternion; 76, 84, 92 D centre |
| 17 text | 36 font, 37 justification, 38 and 42 length and height multiplier (x 6 / 1000 = size in units of resolution), 46 rotation, 50 pt origin (lower left), 58 number of characters, 60 characters | 46 quaternion (4 integers), 62 pt origin, 74 number of characters, 76 characters (offsets from GDAL's source). In both: characters that begin `FF FD` are 16-bit text |
| 2 cell header | 36 length in words, 38 name (RAD-50, 2 x 16 bits), 42 class, 44 levels, 52 range, 68 transformation (4 integers), 84 pt origin | origin at 112 |
| 7 text node | 44 font, 45 justification, 50, 54 multipliers, 58 rotation, 62 pt origin | origin at 74 |

   The sweep of an arc carries its sign in the top bit of its first word (bit 0x80 of byte 41; sign and magnitude, not two's complement); 0 = full circle (GDAL source). The file ends with the two bytes `FF FF`; rubbish may follow. Offsets: Intergraph document and GDAL source, checked on the sample in 8.

   Element types ([GDAL dgnlib.h](https://raw.githubusercontent.com/OSGeo/gdal/master/ogr/ogrsf_frmts/dgn/dgnlib.h)): 1 cell library, 2 cell header, 3 line, 4 line string, 5 group data, 6 shape, 7 text node, 9 TCB (design file header), 10 level symbology, 11 curve, 12 complex chain, 14 complex shape, 15 ellipse, 16 arc, 17 text, 18/19 surface and solid, 21-28 B-spline parts and 23 cone, 22 point string, 34/35 shared cell definition and use, 37 tag, 66 application element.

   Units: coordinates are integers in units of resolution. From the TCB (type 9): sub-units per master unit at byte 1112 and resolution per sub-unit at byte 1116 (32-bit), names of the master and sub-unit at bytes 1120 and 1122 (2 characters each), 3D flag = bit 0x40 of byte 1214, global origin x, y, z as D at bytes 1240, 1248, 1256 (in units of resolution, divide as the coordinates). Use the **first** TCB; later type 9 elements may hold zeros. Master coordinate = integer / (sub-units x resolution) - global origin ([GDAL dgnread.cpp](https://raw.githubusercontent.com/OSGeo/gdal/master/ogr/ogrsf_frmts/dgn/dgnread.cpp)). Resolution limits the stored precision and extent. x = east, y = north by custom. No coordinate system in the file.
4. **Classes.** All geometry **coordinate**; the rest **meta**. No observations.
5. **Lost.** Meaning is carried by level number (0-63 in V7), colour and weight: the user must supply the level table. Database links (attribute linkage) point outside.
6. **Mapping.** Lines, strings, arcs, shapes: linework; cells and text: points with code, annotation.
7. **Open readers.** [GDAL DGN driver](https://gdal.org/en/stable/drivers/vector/dgn.html) (V7, C++, MIT); [DGNv8 driver](https://gdal.org/en/stable/drivers/vector/dgnv8.html) needs ODA.
8. **Samples, tested.** GDAL [`smalltest.dgn`](https://github.com/OSGeo/gdal/tree/master/autotest/ogr/data/dgn) (10 752 bytes, SHA-256 `9d9faddb67216f9d56fc9a1027adc1a927c8c13529dfd3416b771b4dc4e9a284`; GDAL is MIT), 2D, 10 sub-units (`su`) per master unit (`mu`), resolution 1000. **Real** elements, read by the tables: text "Demo Text", font 3, at (0.7365, 4.2198); circle, centre (5.0082, 4.5835), radius 4.6796; shape with 5 points from (4.5355, 3.3170); line (2.5562, 5.7218) to (2.5242, 6.0709). Text and shape equal the values that GDAL's own test expects, and each range field equals the extent of its element. Not tested: 3D files, arcs, cells.
9. **Sources** (read 2026-12-24): linked above.

## IFC 4.3 (alignment and georeferencing)

**Verdict:** partly specified (georeferencing and alignment parameters; the general file grammar and geometry kernel are not)

1. **Name.** Industry Foundation Classes, buildingSMART; the documentation read is 4.3.2.0; `.ifc` (STEP text, ISO 10303-21), `.ifcxml`, `.ifczip`.
2. **Specification.** [Public HTML](https://ifc43-docs.standards.buildingsmart.org/IFC/RELEASE/IFC4x3/HTML/lexical/IfcMapConversion.htm); free to implement (licence of the text not read).
3. **Container.** Text lines `#id=IFCNAME(arg,arg,...);`, where `#id` is the number of the record and `#28` as an argument refers to record 28, with `$` for a missing value, `*` derived, `.ENUM.`, `'text'`, `(lists)`: read so in the samples below; the ISO text costs money and was not opened. A value whose type is a choice is wrapped: `IFCLENGTHMEASURE(0.)`. Units in `IfcUnitAssignment`. Local axes x, y, z; the map axes are east, north, height.

   `IfcMapConversion` has SourceCRS, TargetCRS, then:

| No. | Attribute | Class | Meaning |
|---|---|---|---|
| 3, 4, 5 | Eastings, Northings, OrthogonalHeight | coordinate | map position of the local origin |
| 6, 7 | XAxisAbscissa, XAxisOrdinate (optional) | coordinate | east and north part of the direction of the local x axis; theta = atan2(ordinate, abscissa) |
| 8 | Scale (optional, 1) | meta | **unit** conversion between project and map units |

   If 6 and 7 are missing, the documentation states no default; take (1, 0), no rotation, and say so.

   E = Scale (x cos theta - y sin theta) + Eastings; N = Scale (x sin theta + y cos theta) + Northings; H = Scale z + OrthogonalHeight. A grid scale factor belongs in [`IfcMapConversionScaled`](https://ifc43-docs.standards.buildingsmart.org/IFC/RELEASE/IFC4x3/HTML/lexical/IfcMapConversionScaled.htm) (three further attributes FactorX, FactorY, FactorZ), but writers put it in Scale: look at the value (0.3048 is a unit, 0.9998 a grid factor, 0.30474 their product). A grid factor placed in Scale also changes the heights by the formula above: warn. The documentation gives no formula for FactorX, FactorY, FactorZ. [`IfcProjectedCRS`](https://ifc43-docs.standards.buildingsmart.org/IFC/RELEASE/IFC4x3/HTML/lexical/IfcProjectedCRS.htm) names the system. Its seven values in order: Name (the EPSG code of the system), Description, GeodeticDatum, VerticalDatum, MapProjection, MapZone, MapUnit. The last four are its own: VerticalDatum, MapProjection, MapZone, MapUnit (the unit of Eastings and Northings when it differs from the project unit). In 4.3 a map conversion may only point to a projected system. In IFC 2x3 there is no map conversion; `IfcSite` latitude, longitude and elevation are only a hint.
4. **Alignment records** (all **coordinate**).
   - [Horizontal segment](https://ifc43-docs.standards.buildingsmart.org/IFC/RELEASE/IFC4x3/HTML/lexical/IfcAlignmentHorizontalSegment.htm): start point, start direction (from the x axis, counter-clockwise), signed start and end radius (positive = counter-clockwise, that is left; **0 = infinite**, a straight), length, optional gravity centre height (Viennese bend only), type. Types: LINE, CIRCULARARC, CLOTHOID, CUBIC, BLOSSCURVE, COSINECURVE, SINECURVE, HELMERTCURVE, VIENNESEBEND. Angles are in the plane angle unit of the project (`IfcUnitAssignment`): `IFCSIUNIT(*, .PLANEANGLEUNIT., $, .RADIAN.)` = dimensions (derived), kind of unit, SI prefix (none; `.MILLI.` would stand here), name; or degrees by `IFCCONVERSIONBASEDUNIT(#16, .PLANEANGLEUNIT., 'degree', #14)` = dimensions (#16, seven zeros: ignore), kind of unit, name, factor (#14 = 0.017453292519943295 radian). Both occur in the samples.
     Curvature k(t) = 1/R1 + (1/R2 - 1/R1) f(t), t = s / L, k positive to the left: CLOTHOID f = t; BLOSSCURVE f = 3t^2 - 2t^3; COSINECURVE f = (1 - cos(pi t)) / 2; SINECURVE f = t - sin(2 pi t) / (2 pi); HELMERTCURVE f = 2t^2 up to t = 0.5, then 1 - 2(1 - t)^2. Integrate the direction, then x and y. Each law reproduces the end point of the matching sample polyline (300 m to 1000 m, 100 m long) to 0.000001 m. CUBIC and VIENNESEBEND were not worked out.
   - Every segment record begins with two optional texts, StartTag and EndTag; the lists here start after them.
   - [Vertical segment](https://ifc43-docs.standards.buildingsmart.org/IFC/RELEASE/IFC4x3/HTML/lexical/IfcAlignmentVerticalSegment.htm): StartDistAlong, HorizontalLength, StartHeight, start and end gradient as a ratio (uphill positive), optional radius (positive = counter-clockwise, a **sag**; negative = a **crest**), type CONSTANTGRADIENT, PARABOLICARC, CIRCULARARC, CLOTHOID.
   - [Cant segment](https://ifc43-docs.standards.buildingsmart.org/IFC/RELEASE/IFC4x3/HTML/lexical/IfcAlignmentCantSegment.htm), in this order: StartDistAlong, HorizontalLength, StartCantLeft, EndCantLeft (optional), StartCantRight, EndCantRight (optional), type.
5. **Lost.** Survey quality; many files have no map conversion at all.
6. **Mapping.** Alignment and site geometry are design objects; `IfcMapConversion` is metadata. No raw observations.
7. **Open readers.** [IfcOpenShell](https://raw.githubusercontent.com/IfcOpenShell/IfcOpenShell/v0.8.0/README.md) (C++/Python, LGPL, active).
   Beside the map conversion, a system can in 4.3 also be placed by `IfcRigidOperation` (SourceCRS, TargetCRS, FirstCoordinate, SecondCoordinate, Height: a shift without rotation or scale), the target of this one may be an `IfcGeographicCRS`, and `IfcWellKnownText` can carry the WKT, with an epoch.
8. **Samples, tested.** [buildingSMART IFC4.x-IF](https://github.com/buildingSMART/IFC4.x-IF) (public repository; its README states **no licence**):
   - `GENERATED__INDEXEDPOLYCURVE__HorizontalAlignment_Clothoid_100.0_300_1000_1_Meter.ifc` (12 675 bytes, SHA-256 `e17054c69ed9dbc2d1d80fca046dc23d114a973dbe03a0045e28d17df78c0f98`). **Real** record: `IFCALIGNMENTHORIZONTALSEGMENT($, $, #28, 0., 300., 1000., 100., $, .CLOTHOID.)` = no tags, start point #28 = (0, 0), direction 0, start radius 300 m, end radius 1000 m, length 100 m, no gravity centre height, clothoid. Integrating the curvature, linear from 1/300 to 1/1000, gives the end point (98.986926, 12.719159); the file's own polyline ends at (98.986926, 12.719159). y > 0 confirms **positive = left**; the twin file with -300, -1000 gives y = -12.719159. The constant is A = sqrt(L / |1/R1 - 1/R2|) = 207.0197 and stands in the geometry as `IFCCLOTHOID(#46, -207.019667802706)`, with the axis placement #46. The sign of the stored constant is that of 1/R2 - 1/R1 (here negative): signed curvature at length s from the inflection is s / (A |A|), and the segment runs from s = -142.857 (1/300) to -42.857 (1/1000).
   - `CircularArc_100.0_10.0_-0.5_-1.0_1_Meter.ifc` (2 534 bytes, `4ae495eed1cf87fc73f90e9e67cf333ab5bd5608f6dbcab80a307bb5e265eede`): `IFCALIGNMENTVERTICALSEGMENT($, $, 0., 100., 10., -5.E-1, -1., $, .CIRCULARARC.)` = from 0, horizontal length 100, height 10, gradients -0.5 and -1.0. The optional radius is empty: compute it, R = L / (sin(atan g2) - sin(atan g1)) = 100 / (-0.70711 + 0.44721) = -384.77, a crest.
   - `BlossCurve_100.0_300_inf_1_Meter.ifc` (2 843 bytes, `d7614ad5196ab3ac1fa502c60df90d546088aadf7c23dbd98d75ea7e947a1633`): a radius "inf" of the file name is written as `0.`; `IFCALIGNMENTCANT('1FNFyDAJeHwv87wDZHIYI7', $, $, $, $, $, $, 1.5)` = global id, owner history, name, description, object type, placement, representation (all six empty), rail head distance 1.5 m (between the contact points of the wheels, not the gauge).
   - Georeferencing: `Georeferencing_PROJCS,VERTCS(EPSG)-MC.ifc` (4 266 bytes, `d6a90f19dbfe07e52a98a77eba1fe71282b93b7802744f17adf238a2bdda0a8a`): `IFCMAPCONVERSION(#21, #101, 4468005.,5334600., 515., 1., 0., 1.)` = origin at E 4468005, N 5334600, H 515, x axis due east, scale 1; `IFCPROJECTEDCRS('EPSG:5834', 'DB_REF [...] + DHHN92 height', 'EPSG:5684', 'EPSG:5783', 'Gauss-Kruger', '4', #12)` = name, description, geodetic datum, vertical datum, projection, zone, unit (#12, metre). #21 is the local engineering system, #101 this record. `Georeferencing_GEOGCS(EPSG)-RO.ifc` (4 242 bytes, `6cfe93a05c629f84b14a7b777e9f93652ebc0f76a0c594a196071909c40d9eba`): `IFCRIGIDOPERATION(#21, #301, IFCPLANEANGLEMEASURE(14.0902217), IFCPLANEANGLEMEASURE(46.3623297), 475.)` with #301 = `IFCGEOGRAPHICCRS('EPSG:4258', 'ETRS89', 'EPSG:6258', 'EPSG:8901', #15, #12)` (name, description, geodetic datum, prime meridian, angle unit = degree, height unit = metre), whose own order is latitude first; 475 = height in metres: here **longitude stands first**, against the order of the system. The file defines the degree as a conversion-based unit, and the numbers are degrees. So the order of the system would swap this file. Never decide silently: show both positions on a map and let the user choose.
   - Curve laws: the matching files `..._BlossCurve_...` (12 701 bytes, SHA-256 `86981fa880481e056deaee9587a7f35590942a74bfb313f3123c51875422d62e`), `..._CosineCurve_...` (12 490, `2a7df4b0e82445657790afd6c88ad25c6cf210dd8662dd3ddede7a97ab59bca8`), `..._SineCurve_...` (12 524, `d03cee0089b250c52ea28af7de37cfbbb37e6e71a341b14577b91f45cdd3696b`), `..._HelmertCurve_...` (20 891, `6989a2387861c5fc7958236dbad0aad0413f24c0e795704990c213fa2e61e81c`), all `100.0_300_1000_1_Meter`. End points x, y: Bloss 98.934200, 13.104121; cosine 98.929887, 13.134625; sine 98.905611, 13.304108; Helmert 98.920480, 13.200314.
   No file with a rotated map conversion or `IfcMapConversionScaled` was tested.
9. **Sources** (read 2026-12-24): linked above.

## InfraGML and LandInfra; CityGML in short

**Verdict:** partly specified (described only; hardly any survey software writes them)

1. **Name.** LandInfra is an OGC concept standard ([15-111r1](https://docs.ogc.org/is/15-111r1/15-111r1.html)); InfraGML 1.0 is its GML encoding in parts, among them [part 6, survey (16-106r2)](https://docs.ogc.org/is/16-106r2/16-106r2.html) and [part 7, land division and condominium (16-107r2)](https://docs.ogc.org/is/16-107r2/16-107r2.html). That it was meant to replace LandXML 1.2 is often said **[unverified: the LandInfra text is over the download limit, part 6 does not mention LandXML]**. CityGML 3.0 concept model: [20-010](https://docs.ogc.org/is/20-010/20-010.html).
2. **Specification.** Public, free to implement under the OGC notice.
3. **Container.** XML with GML 3 geometry. Coordinate system by `srsName`; axis order depends on how it is written, see [GML](#gml).
4. **Records.** Part 6 (survey) uses four namespaces; element names below were read from the standard's text and examples (16-106r2):

| Element | Content | Class |
|---|---|---|
| `lis:Survey` ... `lis:setup`, `lis:SurveyProcess` | the survey, its setups and processing | meta |
| `liso:Setup` | `instrumentHeight` (uom), `validTime`, `instrumentPoint`, `observations`, `setupObservations` (backsight or orientation) | raw height |
| `liso:SurveyObservation` | `resultTime`, `type`, `bInstrumentPoint`, and one of the observations below | meta |
| `liso:TpsObservation` | `reflectorHeight`, `directFace` (true = face 1), `meanFace`, `horizontalAngle` + `hzAngleQuality`, `verticalAngle` + `vAngleQuality`, `slopeDistance` + `sDistanceQuality`; also `azimuth` + `azQuality`, `horizontalDistance` + `hDistanceQuality`, `inclinationLength`, `inclinationCross` with quality | **raw** with quality; azimuth and horizontal distance reduced |
| `liso:AngularObservation`, `liso:DistanceObservation` | `angularType`, `angle`, `angularQuality`; `distanceType`, `distance`, `distanceQuality` | raw |
| `liso:LevelObservation` | `deltaHeight` | level |
| `liso:GnssObservation` | `antennaHeight`, with RTK and satellite information; no vector | meta |
| `liso:ImageObservation`, `liso:PointCloudObservation` | references to files | raw |
| `lise:SurveySensor` (`Tps`, `EDM`, `Level`, `GNSS`, `Camera`, `LaserScanner`), `Antenna`, `staff` | type, manufacturer, model, serial number, accuracies, `horizzontalOffset`, `verticallOffset` (so spelled) | meta |
| `lise:ObservationCorrections` > `Correction` | `DistanceCorrection` (individual scale, projection distortion), `Offset`, `AngularCorrection`, `Transformation` | meta |
| `lisr:SurveyResult` | geometry, `isComplete`, quality `PointQuality` {meanError, qxx, qxy, qxz, qyy, qyz, qzz}; Average, Stakeout, TargetPoint, DesignPoint | coordinate + **covariance** |

   Every value carries `uom`, so units are never in doubt. Example from the standard: `<liso:horizontalAngle uom="deg">254.123</liso:horizontalAngle>` with `<liso:hzAngleQuality uom="deg">0.0001</liso:hzAngleQuality>` = a circle reading of 254.123° ± 0.0001°. 

   Order and multiplicity, from the [schema](http://schemas.opengis.net/infragml/part6/1.0/observations.xsd) (`?` optional, `*` any number):
   - `Setup`: instrumentHeight?, instrumentPoint?, validTime?, observations*, setupObservations*, panoImage?
   - every observation first: phenomenonTime?, resultTime, type?, bInstrumentPoint, image*, panoImage?
   - `TpsObservation`: reflectorHeight, directFace, meanFace, horizontalAngle, hzAngleQuality?, verticalAngle, vAngleQuality?, slopeDistance?, sDistanceQuality?, azimuth?, azQuality?, horizontalDistance?, hDistanceQuality?, inclinationLength?, inclLengthQuality?, inclinationCross?, inclCrossQuality?
   - `LevelObservation`: deltaHeight, deltaHeightQuality?. `AngularObservation`: angle, angularType?, angularQuality?. `DistanceObservation`: distance, distanceType?, distanceQuality?
   - `GnssObservation`: antennaHeight, quality? (HDOP, GDOP, PDOP, VDOP, TDOP), rtkInfo? (network, mount point, format), satInfo* (system, satellites tracked and used). **It has no vector and no covariance**; positions stand only in the results.
   - `TargetPoint`: geometry, isComplete, quality?; `Stakeout`: diffNorthing, diffEasting, diffElevation, targetPoint, designPoint?
5.-6. **Lost, mapping.** As LandXML: setups, observations and results fit; CityGML is buildings, terrain and vegetation at levels of detail, all **coordinate**.
7. **Open readers.** GDAL's GML driver reads the geometry generically. None for the survey part found.
8. **Samples.** None found.
9. **Sources** (read 2026-12-24): linked above.

## GeoJSON

**Verdict:** specified here

1. `.geojson`, `.json`; IETF [RFC 7946](https://www.rfc-editor.org/rfc/rfc7946.txt) (2016); written by every GIS and web service.
2. Public, free.
3. UTF-8 JSON. Positions are arrays **[longitude, latitude, optional height in metres above the WGS 84 ellipsoid]** in degrees. RFC 7946 has no coordinate system field, but allows another system "where all involved parties have a prior arrangement". The older 2008 form had a `crs` member, which still occurs, also on a single geometry: honour it.
4. Objects:

| Object | Members | Class |
|---|---|---|
| FeatureCollection | `type`, `features` [ ] | meta |
| Feature | `type`, `geometry` (or null), `properties` { }, optional `id` | meta |
| Point / MultiPoint, LineString / MultiLineString, Polygon / MultiPolygon | `coordinates`: a position; a list of positions (LineString, MultiPoint); a list of rings or lines (Polygon, MultiLineString); a list of polygons | coordinate |
| GeometryCollection | `geometries` [ ] | coordinate |
| any | optional `bbox` [west, south, (low), east, north, (high)] | coordinate |

   Rings are closed (first = last position); outer ring counter-clockwise, holes clockwise; older files may break this, so do not reject. Constructed example: `{"type":"Feature","geometry":{"type":"Point","coordinates":[-104.99,39.74,1600.5]},"properties":{"code":"IP"}}` = a point at longitude -104.99, latitude 39.74, height 1600.5 m, code IP.
5. The RFC itself calls WGS 84 "a relatively coarse" datum: NAD 83 or ITRF, and the epoch, are lost: an error of 1 to 2 m in the United States. RFC writers often round to 7 decimals (about 1 cm). Arcs become short lines. Files with projected coordinates and no `crs` exist: a value over 180 shows them.
6. Points with code, linework, parcel (attributes only).
7. [GDAL](https://gdal.org/en/stable/drivers/vector/geojson.html) (MIT); any JSON library.
A box or geometry across the 180th meridian should be cut in two; its `bbox` then has west > east.
8. **Samples, tested:** the RFC's own examples (IETF Trust terms); from the [GDAL test files](https://github.com/OSGeo/gdal/tree/master/autotest/ogr/data/geojson): `grenada.geojson` (12 922 bytes, SHA-256 `e1e2f3a5392bfffa21d9ef6bc1501f9b280ce943881a7b7dbdd1f5fc0cf40d91`; ODbL, OpenStreetMap: outer ring closed and counter-clockwise; it adds a foreign member `geocoding`, so ignore unknown members) and `srs_name.geojson` (551 bytes, `3b98d2810f9f7f4ebda9a1e0abc2c6d6c0b477978ef5dafca320465bbfc8f235`). **Real** excerpt of the latter, an old-style system on one geometry: `{"type":"Point","coordinates":[100.0,0.0],"crs":{"type":"name","properties":{"name":"urn:ogc:def:crs:EPSG::26916"}}}` = NAD 83 / UTM 16N, metres, although the numbers look like degrees.
9. Sources (read 2026-12-24): linked above.

## KML and KMZ

**Verdict:** specified here for geometry and attributes (styles, tours, network links and models are not described)

1. **Name.** `.kml` (XML), `.kmz` (ZIP; read the first `.kml` in it, usually `doc.kml`); OGC, from Google. Written by Google Earth, GIS, drone and phone apps.
2. **Specification.** Public: [OGC KML 2.3, 12-007r2](https://docs.ogc.org/is/12-007r2/12-007r2.html), [Google reference](https://developers.google.com/kml/documentation/kmlreference). Namespaces `http://www.opengis.net/kml/2.2` or `/2.3`; old files `http://earth.google.com/kml/2.x`: match by local name. Google's additions are in the `gx:` namespace.
3. **Container.** Horizontal system always WGS 84, decimal degrees; altitude in metres. Text of `coordinates`: tuples **longitude,latitude[,altitude]**, comma inside a tuple, white space between tuples, no blank after the comma. The specification measures altitude from the **EGM96 geoid** (EPSG 5773), not from the ellipsoid. No epoch.
4. **Records.**

| Element | Content | Class |
|---|---|---|
| `Document`, `Folder` | nested containers with `name`; keep the path as layer name | meta |
| `Placemark` | `name`, `description` (often HTML with a table of attributes), `styleUrl`, `TimeStamp`, one geometry | meta |
| `ExtendedData` | `Data name=` with `value`, or `SchemaData schemaUrl=` with `SimpleData name=`; types in `Schema/SimpleField` | meta |
| `Point`, `LineString`, `LinearRing` | `coordinates`; a ring repeats its first tuple | coordinate |
| `Polygon` | `outerBoundaryIs/LinearRing`, `innerBoundaryIs/LinearRing`+ | coordinate |
| `MultiGeometry` | any of these; may be nested | coordinate |
| `altitudeMode` | `clampToGround` (default: **ignore the altitude**), `relativeToGround` (needs a terrain model), `absolute` | meta |
| `Track` (`gx:Track`) | parallel lists of `when` and `gx:coord` = "longitude latitude altitude", separated by **blanks** | coordinate |
| `GroundOverlay` | `Icon/href`, `LatLonBox` with `north`, `south`, `east`, `west`, `rotation` (degrees, counter-clockwise, about the centre) | image |

   Constructed example: `<Placemark><name>101</name><Point><altitudeMode>absolute</altitudeMode><coordinates>-104.99,39.74,1617.2</coordinates></Point></Placemark>` = point 101 at latitude 39.74, longitude -104.99, 1617.2 m above the geoid.
5. **Lost.** Datum shift as in GeoJSON; positions digitised on imagery look like surveyed ones; arcs become chords. Many writers put ellipsoidal heights in `absolute` altitudes. Use for planning only.
6. **Mapping.** Points with code, linework, image. No observations.
7. **Readers.** [GDAL LIBKML](https://gdal.org/en/stable/drivers/vector/libkml.html) and [KML](https://gdal.org/en/stable/drivers/vector/kml.html) drivers (MIT).
8. **Samples, tested.** [GDAL test files](https://github.com/OSGeo/gdal/tree/master/autotest/ogr/data/kml): `samples.kml` (36 766 bytes, SHA-256 `753ea5dc112286c364ea81190c7e6e4da471816c38473dc100222ddf711c9b2e`; Google's demonstration file, no terms in it): namespace 2.1, 20 placemarks, all 20 `coordinates` parse as tuples in range, 11 `relativeToGround`, 4 `absolute`. `geometries.kml` (3 226 bytes, `f5330126c1fd854307c7c447dbb4208038a0b1f4cbb35c6b3cbaa2ce0c525e1e`) has **empty** `coordinates` elements: allow them. Not tested: KMZ, `Track`, `ExtendedData`.
9. **Sources** (read 2026-12-24): linked above.

## GML

**Verdict:** partly specified (the geometry grammar is given; feature names belong to each application schema and need their own reader)

1. **Name.** OGC Geography Markup Language, also ISO 19136; `.gml` (with `.xsd`, `.gfs` beside it); versions 2.1.2, 3.1.1, 3.2.x. Written by cadastral and mapping agencies and by web feature services.
2. **Specification.** The [3.2.1 schemas](http://schemas.opengis.net/gml/3.2.1/) are public and were read for the curve types; the document itself (OGC 07-036) answered with a redirect page in two attempts.
3. **Container.** XML. Namespace `http://www.opengis.net/gml/3.2`, older `http://www.opengis.net/gml`. The system is `srsName` on the geometry, or on an enclosing geometry or `Envelope`: inherit it. `srsDimension` = numbers per point (default from the system; 2 when unknown). `uomLabels`, `axisLabels` are only repetition. **Axis order depends on how `srsName` is written** ([GDAL](https://gdal.org/en/stable/drivers/vector/gml.html)): `urn:ogc:def:crs:EPSG::4326` and `http://www.opengis.net/def/crs/EPSG/0/4326` mean the EPSG order (latitude first; northing first for some projected systems); `EPSG:4326` and `http://www.opengis.net/gml/srs/epsg.xml#4326` usually mean x first. Check against the known area.
4. **Records**, all **coordinate**:

| Element | Content |
|---|---|
| `Point` | `pos`, or old `coordinates` ("x,y x,y": comma inside, blank between; attributes `decimal`, `cs`, `ts` can change that), or `coord` with `X`, `Y`, `Z` |
| `LineString`, `LinearRing` | `posList` (one list of numbers, `srsDimension` per point), or repeated `pos` |
| `Polygon` | `exterior`, `interior`*; version 2: `outerBoundaryIs`, `innerBoundaryIs` |
| `Curve` | `segments` in order: `LineStringSegment`; `Arc` (3 points: start, on the arc, end); `ArcString` (3, 5, 7 ... points); `Circle` (3 points); `ArcByBulge` (2 points, `bulge`, `normal`); `ArcByCenterPoint` (centre, `radius uom=`, `startAngle uom=`, `endAngle uom=`: called **bearings** by the schema, 2D only); `Clothoid` |
| `OrientableCurve` | `baseCurve`, `orientation` `-` = reversed |
| `CompositeCurve`, `Ring` | `curveMember`+, inline or by `xlink:href="#id"` |
| `Surface`, `CompositeSurface`, `MultiSurface`, `MultiCurve`, `MultiPoint` | `patches/PolygonPatch`; members |

   The schema does not say which zero and sense `startAngle` and `endAngle` have; writers use both the mathematical and the azimuth sense **[unverified]**: compare with the neighbouring segments. `bulge` in ISO 19107 is a mid-ordinate, **not** the DXF tangent value **[unverified]**.
   **Real**, from the GDAL file below: `<gml:Point srsName="urn:ogc:def:crs:EPSG::4326"><gml:pos>49 2</gml:pos></gml:Point>` = **latitude 49, longitude 2** (France): the URN form gives latitude first.
5. **Lost.** Depends on the schema; quality and record dimensions only where the schema has them. 6. **Mapping.** Parcels, points, linework.
7. **Readers.** GDAL GML driver (MIT), generic for simple features.
8. **Samples, tested.** [GDAL test files](https://github.com/OSGeo/gdal/tree/master/autotest/ogr/data/gml): `expected_gml_gml3degree.gml` (1 565 bytes, SHA-256 `77d7ee0857d4fb31a26456c0ae649dfd1fdb5c7692c2f77f22b9d1701dbc038c`). Points only; no arc file was tested.
9. **Sources** (read 2026-12-24): linked above.

## Shapefile and the .prj dialects

**Verdict:** specified here

### 1.-2. Name, status
Esri; `.shp` geometry, `.shx` index, `.dbf` attributes, optional `.prj`, `.cpg` (encoding). [Technical description, 1998](https://www.esri.com/content/dam/esrisites/sitecore-archive/Files/Pdfs/library/whitepapers/pdfs/shapefile.pdf), public, freely implemented.

### 3.-4. Layout
`.shp` header, 100 bytes; `.shx` has the same header:

| Byte | Field | Type |
|---|---|---|
| 0 | 9994 | int32 **big**-endian |
| 24 | file length in 16-bit words | int32 big |
| 28 | version 1000 | int32 little |
| 32 | shape type | int32 little |
| 36, 44, 52, 60 | Xmin, Ymin, Xmax, Ymax | double little |
| 68, 76, 84, 92 | Zmin, Zmax, Mmin, Mmax | double little |

Then records: record number (int32 big, from 1), content length in 16-bit words (int32 big), content. `.shx`: per record offset and length in words, int32 big. Content, all little-endian, begins with the shape type:

| Type | Content after the type (all **coordinate**) |
|---|---|
| 0 Null | nothing |
| 1 Point | X, Y |
| 8 MultiPoint | box (4 doubles), NumPoints, points |
| 3 PolyLine, 5 Polygon | box (byte 4), NumParts (36), NumPoints (40), Parts[NumParts] int32 = index of the first point of each part (44), points X, Y |
| 11 PointZ | X, Y, Z, M |
| 13 PolyLineZ, 15 PolygonZ, 18 MultiPointZ | as the 2D type, then Zmin, Zmax, Z[NumPoints], then optionally Mmin, Mmax, M[NumPoints] |
| 21, 23, 25, 28 | the M types: 2D type plus the M block |
| 31 | MultiPatch: also a part type array |

M below -10^38 means no data. Outer rings of a polygon are clockwise, holes counter-clockwise; several outer rings may stand in one record, so assign holes by containment. The M block is optional in the Z types: it is present only if the content length allows it. Null shapes may stand between others. MultiPatch: box, NumParts, NumPoints, Parts, **PartTypes** (0 triangle strip, 1 fan, 2 outer ring, 3 inner ring, 4 first ring, 5 ring), points, Z block, optional M block. Do not trust the header ranges: in a real file of an M type the M range stood in the Zmin, Zmax fields, in another Mmax was NaN.

`.dbf` ([layout](https://www.clicketyclick.dk/databases/xbase/format/dbf.html)), little-endian: byte 0 version; 4 number of records (int32); 8 header length (int16); 10 record length (int16); 29 language code. From byte 32, field descriptors of 32 bytes: name (0-10, ends with 0), type (11: C text, N number, F float, D date YYYYMMDD, L logical), length (16), decimals (17); the list ends with 0x0D, but stop at the header length in any case. Each record: 1 byte deletion mark (blank or `*`), then the fields as fixed-width text in order. Record n belongs to shape n. All attributes **meta**.

`.prj` is one line of WKT 1 in Esri's dialect: names such as `GCS_North_American_1983`, `D_North_American_1983` (datum names begin with `D_`), `NAD_1983_StatePlane_Texas_South_Central_FIPS_4204_Feet`, no EPSG code, no `AXIS`. **Real** (`Stacks.prj`), end of the line: `PARAMETER["False_Easting",1968500.0], ... PARAMETER["Latitude_Of_Origin",27.83333333333333],UNIT["Foot_US",0.30480060960121924]]`. Projection parameters are in the unit of the file (here survey feet), angles in degrees; the last `UNIT` is the unit of x and y. Match by parameters, not by name. Units of x and y come only from here. No vertical system, no epoch.

### 5. Lost
No arcs (parcel curves become chords); field names of 10 characters; no true null; COGO bearings and distances survive only as attributes. A missing `.prj` is the commonest fault.
### 6. Mapping
Points with code, linework, parcel (polygon).
### 7. Open readers
[GDAL](https://gdal.org/en/stable/drivers/vector/shapefile.html) (MIT); [pyshp](https://github.com/GeospatialPython/pyshp) (Python, MIT).
### 8. Samples
County and state GIS downloads in great number. Tested with a reader built from the tables above, from the [GDAL test files](https://github.com/OSGeo/gdal/tree/master/autotest/ogr/data/shp): `Stacks.shp` (648 bytes, SHA-256 `2825fcdc0dd340cdfeb3d28944af2b037a9424551997a6a59847da4c46ba77c3`; two outer rings clockwise, two holes counter-clockwise, DBF and `.prj`), `testpoly.shp` (2152, `f76ad1e6222a288e14bc12f861ea6202293b75cea3092e080618a1fe8915a853`; its outer rings run counter-clockwise against the rule), `pointzm_with_one_valid_m.shp` (188, `0d9b4b976eb90d49646ca6cafa210679ac80e622ad355a02651f29c713745412`), `arcm_with_m.shp` (392, `e513613e459a4cf89ff281c4e521d1802bc8e60a58d6085c140a8f9405dba78c`), `polygonm_with_m.shp` (536, `c5e972ada2596df52f9196ee470e1ae514d2bf0fac056e39b9f95cd25f271f68`), `multipatch.shp` (1000, `69f399bef45a113ae9da35fcf976f97c3d22745c45a065d8ed0556f80a862425`). Every record was consumed to its last byte, and every `.shx` agrees.
### 9. Sources (read 2026-12-24)
Linked above.

## File Geodatabase and Esri parcel fabric export

**Verdict:** partly specified: read with GDAL; or use export X = Shapefile or GeoPackage

1. `.gdb` folder of `a000000nn.gdbtable`, `.gdbtablx`, index files; Esri ArcGIS 9.x and later.
2. Format not published by Esri. Esri offers a [C++ API](https://github.com/Esri/file-geodatabase-api) whose repository is under the **Apache 2.0** licence: usable without a fee. Even Rouault's [reverse-engineered specification](https://github.com/rouault/dump_gdbtable/wiki/FGDB-Spec) describes the files ("work in progress").
3.-4. Binary, little-endian; tables with a field description block (with the coordinate origin and scale of the geometry field) and rows of variable-length integers. ArcGIS Pro 3.2 added 64-bit object ids. Layout: see the linked wiki; not repeated. Coordinate system as Esri WKT per layer, with vertical system. True arcs are stored.
   **Parcel fabric** ([Esri](https://pro.arcgis.com/en/pro-app/latest/help/data/parcel-editing/whatisparcelfabric.htm)): a dataset of polygons, lines and points, driven by records (plats, deeds). The lines store **COGO dimensions from the legal document**: direction, distance, radius, arc length: **reduced**; point positions **coordinate**. Fields, all doubles ([Esri COGO](https://pro.arcgis.com/en/pro-app/3.6/sdk/api-reference/conceptdocs/docs/ProConcepts-COGO.html), [schema](https://pro.arcgis.com/en/pro-app/latest/help/data/parcel-editing/aboutparcelfabricschema.htm)): `Direction` in decimal degrees 0 to 360, **clockwise from north**, for a curve the direction of the **chord**; `Distance` (empty for curves); `Radius`, `ArcLength`, `Radius2` (spiral only). **Negative radius = turning left**, the opposite of IFC. Lengths are in the unit of the projected system, or metres when the system is geographic. Also: direction and distance accuracy (a-priori standard deviations; defaults are filled in, so they are not evidence), Is COGO Ground, Scale, Created By Record and Retired By Record (retired = historic). Export: [Export Parcel Record Features](https://doc.esri.com/en/arcgis-pro/latest/tool-reference/parcel/export-parcel-record-features.html) writes the parcels of one record as ordinary feature classes, or copy the geodatabase.
5. Topology and rules are lost in any other format. No raw observations.
6. Parcel with record dimensions; points; linework.
7. [GDAL OpenFileGDB](https://gdal.org/en/stable/drivers/vector/openfilegdb.html) (MIT; reads ArcGIS 9.x, reads and writes 10 and later; also `.gdb.zip`); [FileGDB](https://gdal.org/en/stable/drivers/vector/filegdb.html) driver over Esri's API.
8. **Tested**: `testopenfilegdb.gdb.zip` (85 562 bytes, SHA-256 `fa58b0c8f21649c2a456268180b6da9c8e9074985131c0bff6fed9b02f24d18b`) from the [GDAL test files](https://github.com/OSGeo/gdal/tree/master/autotest/ogr/data/filegdb). A small reader written from the wiki page read table 1 (`GDB_SystemCatalog`: row number = number of the table file, in hexadecimal) with 45 rows, and the tables `point`, `linestring` and `polygon`, 5 rows each: every row was consumed to its last byte. **Real**: x origin -400, y origin -400, scale 999999999.9999999; the first point decodes to (1.0000000000000568, 2.000000000000057): stored integers are (value - origin) x scale + 1, so coordinates come back rounded to the grid. Line vertices, arcs and parcel fabrics were not decoded.
9. Sources (read 2026-12-24): linked above.

## GeoPackage

**Verdict:** specified here (vector layers with the standard geometry types; tiles, gridded elevation and other extensions are named only)

1. **Name.** `.gpkg`, OGC; versions 1.0 to 1.4; the open successor of the shapefile. Written and read by QGIS, GDAL, ArcGIS and field apps.
2. **Specification.** Public and free: [1.3.1](https://www.geopackage.org/spec131/index.html), the edition read here.
3. **Container.** An SQLite 3 database file. Check three things: bytes 0-15 `SQLite format 3` + 0; `application_id` at byte 68 = 0x47504B47 ("GPKG"; `GP10` and `GP11` in versions 1.0 and 1.1, which have no `user_version`); `user_version` at byte 60, big-endian int32 = major, two digits minor, two digits fix (10300 = 1.3.0). Copy `-wal` and `-journal` files together with it. Coordinates are in the unit of the layer's coordinate system. **Axis order in geometries is always x (easting or longitude), y, z, m**; the specification says that this overrides the order in the system's own definition.
4. **Records.**

| Table | Columns | Class |
|---|---|---|
| `gpkg_contents` | `table_name`, `data_type` (`features`, `attributes`, `tiles`, extensions), `identifier`, `description`, `last_change` (UTC), `min_x`, `min_y`, `max_x`, `max_y`, `srs_id` | meta |
| `gpkg_geometry_columns` | `table_name`, `column_name`, `geometry_type_name`, `srs_id`, `z`, `m` (0 prohibited, 1 mandatory, 2 optional) | meta |
| `gpkg_spatial_ref_sys` | `srs_name`, `srs_id`, `organization`, `organization_coordsys_id`, `definition` (WKT 1), `description`; with the WKT extension also a WKT 2 column. `srs_id` -1 = undefined Cartesian, 0 = undefined geographic: **no system**, ask | meta |
| each feature table | integer primary key, one geometry blob, attribute columns | coordinate, meta |

   Geometry blob:

| Byte | Field |
|---|---|
| 0-1 | `GP` |
| 2 | version, 0 = version 1 |
| 3 | flags: bit 0 byte order of `srs_id` and envelope (1 = little-endian); bits 1-3 envelope code; bit 4 empty geometry; bit 5 extended type (then an extension code follows, not WKB); bits 6-7 zero |
| 4-7 | `srs_id`, int32 |
| 8- | envelope, doubles: code 0 none; 1 = minx, maxx, miny, maxy (32 bytes); 2 = these and minz, maxz (48); 3 = x, y and minm, maxm, without z (48); 4 = z and m (64) |
| next | ISO WKB |

   WKB: byte order (0 big, 1 little, may differ from the header), uint32 type, body. Type: 1 point, 2 line, 3 polygon, 4 multipoint, 5 multiline, 6 multipolygon, 7 collection; 8 circular string, 9 compound curve, 10 curve polygon, 11 multicurve, 12 multisurface (extension); + 1000 with Z, + 2000 with M, + 3000 with both. Body: point = its doubles; line = uint32 count and points; polygon = uint32 number of rings, each with uint32 count and points; types 4 to 7 = uint32 count and that many complete WKB geometries, each with its own byte order and type. A circular string (8) has the body of a line: count and points, in the order start, point on the arc, end, point on the arc, end ...; types 9 to 12 = count and complete geometries.

   **Real**, first feature of `poly_golden.gpkg`: `47 50` magic, `00` version, flags `03` (little-endian, envelope code 1), srs_id 27700, envelope 479647, 480389.6875, 4764856.5, 4765610.5, then at byte 40 (8 + 32) the WKB, type 3. Values are shown decoded. Note that the envelope runs minx, maxx, miny, maxy, but the columns of `gpkg_contents` min_x, min_y, max_x, max_y. The envelope equals the extent of the ring points.
5. **Lost or ambiguous.** No epoch, geoid model or accuracy; vertical system only if the WKT is compound. Arcs only through the extension; many writers turn them into chords. A `srs_id` in the blob that differs from the table: trust `gpkg_geometry_columns`, warn.
6. **Mapping.** Points with code, linework, parcels; gridded coverage: surface. No raw observations.
7. **Readers.** [GDAL](https://gdal.org/en/stable/drivers/vector/gpkg.html) (MIT); any SQLite library (public domain) with the table above.
8. **Samples, tested.** [GDAL test files](https://github.com/OSGeo/gdal/tree/master/autotest/ogr/data/gpkg) (GDAL is MIT): `poly_golden.gpkg` (106 496 bytes, SHA-256 `e56644c5198240f1dc8ccf7058cabb13e827bf3ed2c1c29f9e30825a9f996586`), `3d_envelope.gpkg` (98 304, `cb068428ea223cae4860077cc636f80ffeddc6a89cbad54ffff802d6060be98c`), `no_envelope.gpkg` (98 304, `59e812df7e34d35d36518b65e6f6293b92feb18c0820b897b35e5c7de50dbb20`), `first_geometry_null.gpkg` (98 304, `1e4541fec3d6f3e7ed45dca8357e25274843a30f47e3a9e65c1faa3f8aabe616`). Every polygon and line blob was consumed to its last byte; envelope codes 0, 1 and 2, Z values and a NULL geometry occur. Not tested: M values, big-endian blobs, curves; the type numbers 8 to 12 are from the table of geometry type codes in the specification.
9. **Sources** (read 2026-12-24): linked above.

## SVG and PDF as input, georegistered PDF

**Verdict:** partly specified (the two georegistration encodings and the way to use them; not the PDF grammar, use a library)

1. A plat often exists only as PDF. Kinds: vector PDF plotted from CAD; scanned PDF (image only: see `06-legal-and-records.md`); georegistered PDF (USGS maps, GIS layouts).
2. PDF is ISO 32000. Adobe's georegistration (2008) went into ISO 32000-2:2017; the older TerraGo encoding is OGC Best Practice 08-139r3, offered "on a reasonable and non-discriminatory, royalty free basis"; "GeoPDF" is a TerraGo trademark ([Library of Congress](https://loc.gov/preservation/digital/formats/fdd/fdd000312.shtml)). The OGC file itself did not open (redirect page). Adobe's free copy of ISO 32000-1 was not fetched (size).
3. **Coordinates.** PDF user space: 1/72 inch, origin lower left, y up. SVG: y **down**, scaled by [`viewBox`](https://www.w3.org/TR/SVG2/coords.html). Paper to ground: plot scale x 1/72 inch. At 1 inch = 50 ft one point is 0.69 ft: coordinates measured from a PDF are for drawing and checks only; the written bearings and distances are the data.
4. **Records.**
   - Page content: path operators `m l c re h S f`, `cm` for matrices, text `Tj TJ` with `Tm`, layers as optional content: `/OC /name BDC` ... `EMC` around the objects of a layer. Seen in the sample `adobe_style_geospatial.pdf`: `m l h c S Tf Tm Td Tj` and four such layers. All **coordinate** (paper). Arcs arrive as Bezier curves: refit circles. Text gives **reduced** values.
   - Adobe / ISO encoding, as [GDAL reads it](https://raw.githubusercontent.com/OSGeo/gdal/master/frmts/pdf/pdfdataset.cpp): page `/VP` array of viewports, each with `/BBox` and `/Measure` with `/Subtype /GEO`; in it `/GPTS` (latitude, longitude pairs), `/LPTS` (the same points in the unit square of the BBox), `/Bounds`, `/GCS` with `/EPSG` or `/WKT`. Fit the transformation from LPTS to GPTS **after projecting GPTS** to the system in GCS. Some writers put northing, easting in GPTS (GDAL tests for values over 91 or 361). **Keep the order of `/BBox` as written**: LPTS (u, v) is at x = b0 + u (b2 - b0), y = b1 + v (b3 - b1), and b1 may be the **top** edge. Sorting the box first turns the map upside down.
     **Real** (`adobe_style_geospatial.pdf`): `/BBox[57 713 561 297]`, `/GPTS[44.20536 -65.02379 44.53593 -65.03521 44.54453 -64.4757 44.21387 -64.46741]`, `/LPTS[0 1 0 0 1 0 1 1]`: the first pair, latitude 44.20536 and longitude -65.02379, belongs to (u, v) = (0, 1), that is page point (57, 297), the lower left corner. Projected to NAD 83 / UTM 20N it is E 338304.2, N 4896673.6; GDAL's own test transformation gives 338304.0, 4896674.0; all four corners agree within 0.7 m on a map 44 km wide.
   - OGC / TerraGo encoding: page `/LGIDict`, one dictionary or an array of map frames; `/CTM` (6 numbers, page to map) or `/Registration` (list of 4 numbers: page x, y, map x, y), `/Projection` with `/ProjectionType`, `/Datum`, parameters, or `/WKT`; `/Neatline`; `/Description`. Numbers may be written as **strings**. **Real** (`test_ogc_bp.pdf`): `/CTM [ (0.05) 0 0 (0.05) 2 48 ]`, `/Projection << /Datum (WGE) /ProjectionType (GEOGRAPHIC) >>` = page point (x, y) is longitude 2 + 0.05 x, latitude 48 + 0.05 y; the page of 20 x 20 points covers 2 to 3 E, 48 to 49 N.
5. Lost: line codes, precision, everything but the picture. 6. Linework (paper), annotation, image.
7. [GDAL PDF](https://gdal.org/en/stable/drivers/raster/pdf.html) raster and [vector](https://gdal.org/en/stable/drivers/vector/pdf.html) (MIT; needs Poppler (GPL), PoDoFo or PDFium).
8. **Samples, tested**, from the [GDAL test files](https://github.com/OSGeo/gdal/tree/master/autotest/gdrivers/data/pdf) (GDAL is MIT): `adobe_style_geospatial.pdf` (57 553 bytes, SHA-256 `8492c975c7dd68977566d95b0c1f0db2a24d464bf2105612e20799b04485766b`; two viewports), `test_iso32000.pdf` (1 625, `c57b35f6820dcb7d08ae273ed39e935f91af1c9594f99bfb3b3da05ed0197da1`), `test_ogc_bp.pdf` (1 367, `ec2a34f853a4d5bf86ccf6a7170439b5c89e9a6a674db965ba7d762cbea3a93b`). USGS US Topo maps are larger than allowed here and their terms page refused the request (403). No SVG and no scanned or CAD-plotted plat was tested. 9. Sources (read 2026-12-24): linked above.

## CSV and TXT with headers

**Verdict:** specified here (a procedure, since no standard fixes the columns). Headerless PNEZD files are in `01-total-station-and-field-jobs.md`.

1.-2. `.csv`, `.txt`; no owner. GDAL's [CSV driver](https://gdal.org/en/stable/drivers/vector/csv.html) adds a side file `.csvt` with column types.
3. **Reading.** Encoding: byte order mark, else UTF-8, else cp1252. Separator: the one of `, ; tab |` that gives the same number of fields in most lines, outside double quotes; `""` inside quotes is one quote. With `;` test for decimal commas.
4. **Columns.** Match header names without case, blanks and units:

| Meaning | Names | Class |
|---|---|---|
| point | point, pt, name, number, id, pnt | meta |
| north | n, north, northing, y | coordinate |
| east | e, east, easting, x | coordinate |
| height | z, elev, elevation, height, h; keep apart: ellipsoid(al) height | coordinate |
| code | code, desc, description, layer | meta |
| latitude, longitude | lat, lon, lng, longitude | coordinate |
| quality | hrms, vrms, sigma, sd, std, pdop | coordinate quality |

   Units may be in the header ("Northing (ftUS)"): keep them. Constructed example: `Name;Easting (m);Northing (m);Code` / `101;350991,357;5814496,815;IP` = point 101, E 350991.357, N 5814496.815, code IP, separator `;`, decimal comma.
5. `x` = **north** in some countries: the EPSG definition of the German system 31467 names its axes "northing (X)" and "easting (Y)" ([WKT](https://epsg.io/31467.wkt2)). Confirm the order on a map. System, epoch, units and geoid are usually absent. 6. Point with code; GNSS position when sigmas are given.
7. Any CSV library. 8. **Tested**, from the [GDAL test files](https://github.com/OSGeo/gdal/tree/master/autotest/ogr/data): `csv_with_utf8_bom.csv` (141 bytes, SHA-256 `c84f69c4012eb1b800933abcc5863b454469ba638dc36a9a858f965ec82d59b3`): starts `EF BB BF`; **real** line `426,Colac Bay/Ōraka,LOC,POINT (1205949.55535 4853065.413164)` under the header `id,name,WKT`: a geometry can also stand in one WKT column, x first. `prime_meridian.csv` (715 bytes, `be744286f49a56d21e0278d5ac32ff83f2e5f00c956d4a4e9a9500608ae11c4e`): every header name quoted, empty fields between commas, a `;` inside a field. No survey point file with a header and stated terms was found; see also files 01 and 02. 9. Source (read 2026-12-24): GDAL page.

## Trimble TTM and Topcon TIN surfaces

**Verdict:** closed: use export X = LandXML surface from Trimble Business Center, or DXF 3DFACE

1. `.ttm`, Trimble triangulated terrain model, written by Trimble Access from three or more points of a job and by Trimble Business Center ([Trimble Access help](https://help.fieldsystems.trimble.com/trimble-access/2023.10/en/Map-files-DTMs.htm), [TBC help](https://help.fieldsystems.trimble.com/tbc/1578.htm)). Topcon `.tn3`, `.tp3` likewise.
2. No published specification and no open reader was found in the searches made. Layout **unknown**. Carlson converts it (commands `ttm2tin`, `tin2ttm`, [manual](https://files.carlsonsw.com/mirror/manuals/Carlson_2022/source/Site_Road_Design/Surface/Trimble_TTM_File/Trimble_TTM_File.html)).
A further extended search in this unit found nothing more; Topcon's pages need a login. 3.-6. Binary or not is **[unverified]** (no file seen); triangles and vertices (**coordinate**); units and system unknown; maps to surface. 7. None found. 8. None found. 9. Sources (read 2026-12-24): linked above.

## Carlson TIN and FLT

**Verdict:** partly specified (points and triangles; the header and other records are unknown). Export X = LandXML from Carlson.

1. `.tin`, binary triangulation; `.flt`, older, edges only ([Carlson DTM API](https://files.carlsonsw.com/mirror/manuals/Carlson_2016/source/Programming_Interfaces/DTM/DTM_API.html)).
2. Not published. What follows is from the **writer** in [PerfectTIN](https://raw.githubusercontent.com/phma/perfecttin/master/carlsontin.cpp) (C++, LGPL-3.0 or later), whose author says he does not know whether the header words mean anything.
3.-4. Little-endian:

| Order | Content |
|---|---|
| 1 | uint16 0xFF00 |
| 2 | text `#Carlson DTM $Revision: 20717 $` + line feed (the revision will vary) |
| 3 | 58 32-bit words (counted in the source listing), meaning unknown, different between programs |
| 4 | uint16 0x003E |
| 5 | point records: uint16 0x1C01, int32 number from 1, three doubles x, y, z (**coordinate**) |
| 6 | triangle records: uint16 0x0D04, int32 a, b, c (point numbers), 1 byte 0 |

   Robust reading: after the text line, search for the first `01 1C 01 00 00 00`. Stop with a message at any unknown tag: Carlson's own files may hold others (edges, breaklines). x = east (inferred from the DXF convention of the program). No units, no coordinate system.
5. Hidden triangles, breaklines unknown. 6. Surface. 7. PerfectTIN (writer only). 8. No sample found, so the layout is **not tested**. One could be made with PerfectTIN, but running a downloaded program was not allowed here. 9. Sources (read 2026-12-24): linked above.

## Carlson GRD grid

**Verdict:** specified here

1.-2. `.grd`, text; layout in the [Carlson manual](https://files.carlsonsw.com/mirror/manuals/Carlson_2018/source/Site_Road_Design/Surface/Make_3D_Grid_File/Make_3D_Grid_File.htm).
3.-4. One value per line: 1 lower left **Y**, 2 lower left X, 3 upper right Y, 4 upper right X, 5 X resolution, 6 Y resolution, then the elevations (**coordinate**) from the lower left, left to right, row by row to the upper right; `N` = no value. The manual says that the values are those of the grid **intersections**. "Resolution" is ambiguous: the same page lets the user enter the number of cells or, by another option, the cell size. Decide by the count of elevations: if it equals (r5 + 1)(r6 + 1), they are cell counts; if it equals (width/r5 + 1)(height/r6 + 1), sizes. Constructed example: `0 0 10 20 2 1 100 101 102 103 N 105` (one per line) = 2 x 1 cells of 10 by 10, first row 100, 101, 102 at y = 0, second 103, none, 105 at y = 10.
   Other `.grd` files are common: test for these first:
   - Surfer text, `DSAA`: columns, rows; xmin xmax; ymin ymax; zmin zmax; then values from the **bottom** row up. x and y are those of the nodes.
   - Surfer 6 binary, `DSBB`: two int16 columns, rows; six doubles as above; float32 values from byte 56, bottom row first; little-endian.
   - Surfer 7 binary, `DSRB`: blocks of 4-byte tag, int32 size; `GRID` (72 bytes): int32 rows, int32 columns, doubles xll, yll, xsize, ysize, zmin, zmax, rotation, blank value; `DATA`: doubles, bottom row first. (Rows before columns is from general knowledge: the sample is square **[unverified]**.)
   - Esri ASCII grids are also named `.grd`: they begin with `ncols`.
   Tested on `gsg_ascii.grd` (1 729 bytes, SHA-256 `f92901f0bb90cfab19e30f32de6ec6cf6320d41a6274af954beb08c2bc5e2ad4`), `gsg_binary.grd` (1 656, `9bf48b35738c7f63fa09a059e91d6227ced10edd5ec59286d40aafb4097973b4`), `gsg_7binary.grd` (3 300, `2d2a1dc6f98b1782d603ef6a1c8f0a308e614cbc5b4c03174ea6823c8309360e`) from the [GDAL test files](https://github.com/OSGeo/gdal/tree/master/autotest/gdrivers/data/gsg): all three hold the same 400 heights as the Esri file of the next entry, rows reversed.
5. No units or coordinate system. Grids run north-south and east-west only. 6. Surface. 7. None found. 8. No Carlson file found, so the Carlson layout itself is **not tested**. 9. Source (read 2026-12-24): as linked.

## Esri ASCII grid

**Verdict:** specified here

1.-2. `.asc`; [Esri's public description](https://desktop.arcgis.com/en/arcmap/latest/manage-data/raster-and-images/esri-ascii-raster-format.htm). 3. Text; keywords without regard to case.
4. `NCOLS`, `NROWS`; `XLLCORNER`/`YLLCORNER` (corner of the lower left cell) or `XLLCENTER`/`YLLCENTER` (its centre); `CELLSIZE`; `NODATA_VALUE` (optional, default -9999); then the values, blank separated, **row 1 at the top (north)**. Centre of column i, row j (from 0): x = xllcorner + (i + 0.5) cs, y = yllcorner + (nrows - j - 0.5) cs. Values **coordinate**, header **meta**. Constructed example: `NCOLS 2 NROWS 1 XLLCORNER 0 YLLCORNER 0 CELLSIZE 10 5.1 -9999` = height 5.1 at (5, 5), none at (15, 5).
5. System only in a `.prj` beside it. 6. Surface. 7. [GDAL AAIGrid](https://gdal.org/en/stable/drivers/raster/aaigrid.html) (MIT). 8. **Tested**, from the [GDAL test files](https://github.com/OSGeo/gdal/tree/master/autotest/gdrivers/data/aaigrid): `byte.tif.grd` (2 948 bytes, SHA-256 `2a2ebc0fbe34970173cbd9be2270cb832653e76385b99f14c88d77168af200f2`): **real** header `ncols 20 nrows 20 xllcorner 440720.0 yllcorner 3750120.0 cellsize 60.0`, first values `107 123 132 115` = the north row; the 400 values equal those of the GeoTIFF below in the same order. `pixel_per_line.asc` (2 963 bytes, `3295cba2ded9d7c7923ec0e6db5c9ae5018fef50490c7d0434ec5d98dd9483a2`): **one value per line**, numbers like `.500E+02`: count values, not lines. Some files use a decimal comma. 9. Sources (read 2026-12-24): linked above.

## GeoTIFF and COG grids

**Verdict:** partly specified (georeferencing tags; the TIFF container and compression are not). See also files 04 and 05.

1.-2. `.tif`; [OGC GeoTIFF 1.1, 19-008r4](https://docs.ogc.org/is/19-008r4/19-008r4.html) and [Cloud Optimized GeoTIFF, 21-026](https://docs.ogc.org/is/21-026/21-026.html); public. 3. TIFF tags in either byte order.
4. Tags (all **meta**): 33550 ModelPixelScale (sx, sy, sz); 33922 ModelTiepoint (i, j, k, x, y, z); 34264 ModelTransformation (16 numbers); 34735 GeoKeyDirectory (4 uint16: version, revision, minor, count; then per key id, tag, count, value); 34736 doubles; 34737 text; 42113 GDAL no-data as text ([GDAL](https://gdal.org/en/stable/drivers/raster/gtiff.html): not standard). Keys: 1024 model type (1 projected, 2 geographic); 1025 raster type (**1 = pixel is area, 2 = pixel is point**: half a pixel of shift); 2048 geodetic system; 3072 projected system (EPSG); 3076 linear unit; 4096 vertical system; 4099 vertical unit. Position: x = X + (col - i) sx, y = Y - (row - j) sy. Pixel values are heights (**coordinate**). COG is a GeoTIFF with internal tiles and overviews, ordered for partial reading: any reader works.
5. Height unit and vertical datum are often missing; heights may be ellipsoidal. 6. Surface, image. 7. [GDAL](https://gdal.org/en/stable/drivers/raster/gtiff.html) (MIT), libtiff/libgeotiff. 8. **Tested**, from the [GDAL test files](https://github.com/OSGeo/gdal/tree/master/autotest/gcore/data): `byte.tif` (736 bytes, SHA-256 `59ed6e9dd19291bbdc230092ab7f6bc46fb0537ee4c9eec15dd58021cd9c12be`), tags read by hand. **Real**: 33550 = (60, 60, 0); 33922 = (0, 0, 0, 440720, 3751320, 0); 34735 = (1, 1, 0, 5, then 1024,0,1,1; 1025,0,1,1; 1026,34737,21,0; 3072,0,1,26711; 3076,0,1,9001) = five keys: projected, pixel is area, citation of 21 characters in tag 34737 (`NAD27 / UTM zone 11N|`), EPSG 26711, metre. The upper left **corner** of the upper left pixel is E 440720, N 3751320; its centre 440750, 3751290. Not tested: vertical keys, compression, tiles. For USGS 3DEP see file 05. 9. Sources (read 2026-12-24): linked above.

## Added: 12d ASCII, GENIO, REB

**Verdict:** partly specified, all three. 12da: the survey subset is given from the maker's document, but was not tested on a real file. GENIO and REB: from help pages of other makers, with gaps. LandXML 1.2 is still the easier export where the program offers it.

### 12da

1. **Name.** `.12da`, zipped `.12daz`; 12d Solutions, Australia; the text archive of 12d Model. [Trimble Access](https://help.fieldsystems.trimble.com/trimble-access/2023.10/en/Map-files-12da.htm) reads it. A newer XML form is `.12dxml`.
2. **Specification.** Public: [12d Archive File Format, version 15](https://downloads.12dmodel.com/v15/12d_Model_15_C1t/12d_A_File_Format.pdf) (PDF, no terms stated in it for implementing).
3. **Container.** Text, Unicode since version 10 (detect the byte order mark). `//` starts a comment. Words separated by white space; a keyword and its value may stand on different lines. Names or texts with blanks in double quotes, backslash as escape. Header comments such as `// archive_version "15.00.00.473"`, `// output_hex_floats false`. When that is true, numbers look like `0x1.4p+1`: hexadecimal digits, then a power of 2: (1 + 4/16) x 2^1 = 2.5, as `strtod` in C and `float.fromhex` in Python read it. x = east, y = north (as in the program's plan view). **No coordinate system and no unit in the file.** Null height -999, unless `null value` says otherwise.
4. **Records.** Commands hold until changed: `model name` (or `model { name ... attributes { ... } }`), `colour name` (a colour name, default red), `style name` (a line style name, default 1), `breakline point|line` (`point`, the default: only the vertices go into a triangulation; `line`: the segments are breaklines too), `null value`. Unknown strings can be skipped to the closing brace.

| Record | Content | Class |
|---|---|---|
| `attributes { type name value ... }` | type `integer`, `real`, `text` (newer files also `group`) | meta |
| `string super { chainage, model, name, colour, style, breakline, closed true/false, blocks }` | the general string | coordinate |
| - `data_2d { x y ... }` + `z value`, or `data_3d { x y z ... }` | vertices; `z` is one height for all of them, no `z` = no heights | coordinate |
| - `radius_data { r ... }`, `major_data { 0/1 ... }` | one per segment; radius 0 = straight; major 1 = the longer arc | coordinate |
| - `geometry_data { segment_info_1 { ... } ... }` | per segment `straight { }`, `arc { radius major }`, `spiral { type leading l1 r1 a1 l2 r2 a2 }` (keyword and value each; leading 1 = it tightens from the infinite radius, 0 = trailing), or a `curve` block | coordinate |
| - `point_data { ... }` | point numbers of the vertices | meta |
| `string 2d`, `3d`, `4d`, `polyline` (older) | `data { ... }` with x y; x y z; x y z text; x y z radius bulge-flag | coordinate |
| `string text { x y z text angle textstyle worldsize justify }` | annotation | meta |
| `string arc` | `radius`, `xcentre`, `ycentre`, `zcentre`, `xstart`, `ystart`, `zstart`, `xend`, `yend`, `zend`, each keyword and value | coordinate |
| `string circle` | `radius`, `xcentre`, `ycentre`, `zcentre` | coordinate |
| `string alignment { spiral_type, hipdata { x y radius [spil1 L spil2 L] }, vipdata { chainage z length [parabola] or radius circle } }` | alignment by intersection points | coordinate |
| `string super_alignment` | `horizontal_parts` (`ip`, `arc`, `spiral` blocks with id, r, l1, l2, x, y; other parts are not documented), and the **solved** `horizontal_data` and `vertical_data`: read these | coordinate |
| `tin { name points { x y z ... } triangles { a b c ... } }` | point numbers from 1; vertices **clockwise** from above | coordinate |
| `full_tin` | also `neighbours`, `nulling { 1 = null, 2 = visible }`; its **first four points are construction points** round the data: drop every triangle that uses them | coordinate |

   In a super string all fields but the vertices are optional and stand in any order; the maker's text says that true may be written 1, T, Y or a word beginning so, false 0, F, N. An open string of n vertices has n - 1 segments, a closed one n.
   Arcs of a super string: **positive radius curves to the right**, the opposite of IFC; the document says the same of the radii in `spiral`, and nothing on the sign in `hipdata` and `string arc`. In `spiral`, l1 and l2 are lengths from the infinite-radius end, r1 and r2 the radii there, a1 and a2 tangent angles in decimal degrees, radius 0 = infinite. The document gives the zero and sense of angles only for the `curve` block (counter-clockwise from the positive x axis); that a1 and a2 follow it is likely **[unverified]**. The words after `type` and `spiral_type` are explained next. The word `cubic parabola` in a file means the New South Wales curve, `cubic spiral` the usual cubic parabola, `clothoid` an approximation, `natural clothoid` the true one.
   `horizontal_data` holds name, chainage (station of the start), breakline, colour, style, closed 0/1, then `data_2d` with the x y of the n vertices and `geometry_data` with n - 1 segments, all exactly as in a super string. `vertical_data` has the same form, but its `data_2d` holds **chainage and height**, and its segments are `straight { }`, `arc { radius major }` (positive = above the line between its ends, a **crest**, the opposite of IFC; major is ignored) or `parabola { chainage height }` = the vertical intersection point; the tangents run from the two vertices to it.
   `curve { type leading xorigin yorigin radius length start end angle offset mvalue }` = a transition or its parallel: origin of the full transition where the radius is infinite, tangent angle there (decimal degrees, counter-clockwise from the positive x axis), radius and length at its other end, `start` and `end` = the lengths, measured along the full transition from that origin, between which the piece runs (the document's comments on the two words are interchanged against its own text: take the smaller and the larger, and check with the vertices), the offset of the parallel (0 = none; for a leading transition positive = to the right in the direction of travel; for a trailing one the side is not stated), and `mvalue`, the constant m of the New South Wales cubic parabola (0 for all other types). Here the sign of the radius holds for travel **towards the smaller radius**.
   In `horizontal_parts`: id = part number (a multiple of 100), r = arc radius (sign not stated), l1, l2 = leading and trailing transition length, x, y = intersection point. In `hipdata`: `spil1 L`, `spil2 L` = left and right transition length. In `vipdata`: `length`, or `length parabola` = length of the parabola at that point; `radius circle` = radius of an arc (sign not stated; the gradients on both sides decide between crest and sag). `neighbours`: three triangle numbers per triangle, 0 = none (not needed). `nulling`: one value per triangle, in their order. `chainage` of a string = station of its first vertex.
   Not explained by the document, or left out here: values of the polyline `bulge-flag` (probably as `major`) and the sign of its radius, `group` in attributes, zero and sense of the text `angle`, and `offset`, `raise`, `justify`, `worldsize`, `textstyle`, `slant`, `xfactor`, which only place annotation.
   Constructed example: `model "EDGE" string super { name "K1" closed false data_3d { 1000 2000 -999 1020 2000 50.25 } radius_data { 30 } major_data { 0 } }` = in model EDGE string K1 from (E 1000, N 2000, no height) to (1020, 2000, 50.25) by the shorter arc of radius 30 curving right, so passing north of the chord.
5. **Lost.** Raw observations, system, units. Drainage, pipeline, plot, trimesh and drawing blocks are not described here. 6. **Mapping.** Points with code (string name), linework, alignment, surface.
7. **Reader.** [12da_to_agent](https://github.com/willsmith443/12da_to_agent) (Python, MIT, experimental, 2026).
8. **Sample.** No real file with terms was found. The reader's own invented `complete.12da` (688 bytes, SHA-256 `eca64fef2735f78598152147af5674392bda982e7b0d516f2cbec688c77650c2`) was compared by eye with the table above; it uses `null -123`, `f` for false and hexadecimal floats. **So the layout rests on the maker's document, not on a real file.**
9. **Sources** (read 2026-12-24): linked above.

### GENIO

1. `.gen`, `.mos`, `.crd`, `.txt`; from MOSS, later MX (Bentley); road strings, [written by MXROAD and 12d](https://help.fieldsystems.trimble.com/trimble-access/latest/en/genioroad-intro.htm).
2. The maker's specification was not found; this is from the help pages of two readers, [LISCAD](https://portal.listech.com/liscad/help/see/topics/Convert/MossGENIOFile.htm) and [Mimaka](http://www.mimaka.com/help/gs/html/007_Read%20MOSS%20File.htm). 3. Text, fixed columns, capitals. No units or system.
4. All data **coordinate**, the rest **meta**:

| Line | Meaning |
|---|---|
| `GENIO model name` | start of a block |
| at least 3 blanks, or `***` | comment (between strings only) |
| `001FORMAT(2F14.5,F12.5)` | FORTRAN format of the coordinate lines (a comma after `001` may occur): `nFw.d` = n numbers of width w, with d decimals (d matters only if the field has no decimal point); `nAw` = n texts of width w; `/` = next line. Here widths 14, 14, 12 |
| `003,ORDR,4=1,1,2,3` or `003ORDR 1 1 2 3` | after `4=`: points per line, then the order of the fields: 1 = x, 2 = y, 3 = z |
| `080,GX03,MX03,5= 0.0, 0.0, 3` | string header: label of 4 characters, then a sub-reference of 4; in the form without commas columns 4-7 and 8-11. The sub-reference is a second code, which readers match together with the label. The user chooses how many first characters of the label are the feature code. The three numbers are not explained by either page; the last is probably the values per point. `n=` probably means "the values that follow begin at field n" **[unverified]** |
| coordinate lines | cut by the format, not by blanks; height -999 = none (one writer uses -9999.9: treat both as none) |
| x = 0 and y = 0 | end of the string, not a point; ignore the rest of the line |
| `080*001,7=6` | text string, under `001,FORMAT(4F13.3,/,11A4)`: a line x, y, z, angle (unit and zero not stated); a line of text, up to 11 x 4 = 44 characters; a line of null values (`-9999.900` three times); a dummy line that must be there: skip both. Meaning of `*001` (it stands where the label stands in the other form) and `7=6` not stated |
| `999` / `FINISH` | end of the block / of the file |

   From the LISCAD page, with the blanks put back that the web page drops, under the `001` and `003` lines of the table:

   ```
       1757.62900    1009.16400  -999.00000
   ```

   Columns 1-14, 15-28, 29-40 = x 1757.629, y 1009.164, no height. Such a line also begins with blanks: inside a string it is data, never a comment. Neither page says whether x is east or north: ask. If the `ORDR` line holds anything but 1, 2, 3 (chainage, bearing, radius exist), stop with a message.
5. Point numbers do not exist. 6. Linework, points with code, alignment. 7. None found. 8. No sample file found. 9. Sources (read 2026-12-24): linked above.

### REB data types (Germany)

1. Text records of the rules for electronic construction accounts (REB): the extension is `.d` and the type number (`.d45`, `.d49`, `.d58`, `.d40`, `.d66` in the FME paper), or `.reb` for types 45 and 50 at Allplan. 2. The rules are sold by the publisher and were not bought; from [Allplan](https://help.allplan.com/PLANBAR/2016-1/1033/Allplan/8924.htm), [AKG](https://www.akgsoftware.de/docs/de/infravision/b64/akgcad/webhelp/glossary/gl_datenarten.html) and [an FME plug-in](https://www.oebvi-schroeder.de/download/FME_Datenart.pdf).
3. Lines of 80 columns; the first two are the type. Coordinates, heights, lengths and stations are **integers in millimetres** without a decimal point (Allplan); AKG mentions a variant with a decimal point in metres, by name for type 21 only: a point in the field decides. Columns not named below are not described by the sources: ignore them. A blank height means none.
4. Records:

| Type | Columns | Class |
|---|---|---|
| 45 points | 3-9 name, 11-20 east ("right value"), 21-30 north ("height value"), 31-40 height; a second point may follow in 43-80, by the same pattern 43-49, 51-60, 61-70, 71-80 | coordinate |
| 58 triangles | 8-9 surface number, 17-20 running number, point names in 24-30, 34-40, 44-50; a name in 54-60 makes a second triangle of names 2, 3, 4 | coordinate, by the points of type 45 |
| 49 lines | kind (0 line, 1 border, 2 breakline), surface number, two point names; **columns not found** | coordinate |
| 50 axis | 10-18 start station, 22-30 end station, 31-40 radius (which sign turns which way, and how a straight is written, is **not stated**), 41-50 clothoid constant (mm), 51-60 "Y", 61-70 "X" of the start point (German use: Y = east, X = north), 71-77 direction. Allplan prints "grad*1E7" for its unit, but seven digits would then hold less than 1 gon: **do not decode it**, compute the direction from the points | coordinate |
| 40 axis, 66 cross sections | fields known (station, length, radius, constant, direction in gon; offset and height), columns not found | coordinate |

   Constructed example, type 45: `45` + `    101` + ` ` + `3509991357` + `5814496815` + `     98120` = point 101, east 3509991.357, north 5814496.815, height 98.120.
5. No coordinate system; the unit is fixed by the format. 6. Points, surface, linework, alignment. 7. None found. 8. No sample file found. 9. Sources (read 2026-12-24): linked above.

## Index rows

| Format | Family | Maker | Text/binary | Specification status | Raw observations | Covariance/quality | Coordinate system | Open reader (licence) | Public samples (count) | Verdict |
|---|---|---|---|---|---|---|---|---|---|---|
| LandXML 1.2 (1.0, 1.1, 2.0 draft) | 3 | LandXML.org | text (XML) | public schema | yes | partly (GNSS vectors, standard errors) | yes, free text and EPSG | Total Open Station (GPL-3.0), partial | 60+, 19 tested | specified here |
| DXF | 3 | Autodesk | both | public | no | no | rarely (GEODATA) | ezdxf (MIT), GDAL (MIT) | 2 folders, 7 tested | specified here (survey subset) |
| DWG | 3 | Autodesk | binary | reverse-engineered (ODA PDF) | no | no | rarely | LibreDWG (GPL) | 1 folder, headers of 3 read | partly specified; export DXF |
| Civil 3D objects in DWG | 3 | Autodesk | binary | closed | no | no | drawing setting | none | 0 | closed: use export LandXML |
| Carlson drawing conventions | 3 | Carlson | both | public in part | no | no | no | as DXF | 0 | partly specified |
| DGN V7 | 3 | Intergraph/Bentley | binary | public | no | no | no | GDAL (MIT) | 1 tested | partly specified (2D importer possible) |
| DGN V8 | 3 | Bentley | binary | closed | no | no | possible | none without ODA | 0 | closed: use export DXF |
| IFC 4.3 | 3 | buildingSMART | text | public | no | no | yes | IfcOpenShell (LGPL-3.0) | 10 tested | partly specified (alignment and georeferencing complete) |
| InfraGML / LandInfra | 3 | OGC | text (XML) | public | yes | yes, model | yes | none for survey | 0 | partly specified |
| CityGML | 3 | OGC | text (XML) | public | no | no | yes | GDAL, generic (MIT) | 0 | partly specified |
| GeoJSON | 3 | IETF | text | public | no | no | WGS 84 only | GDAL (MIT) | RFC and 2 tested | specified here |
| KML/KMZ | 3 | OGC/Google | text, zipped | public | no | no | WGS 84 only | GDAL (MIT) | 2 tested | specified here (geometry, attributes) |
| GML | 3 | OGC | text (XML) | public | no | no | yes | GDAL (MIT) | 1 tested | partly specified |
| Shapefile and .prj | 3 | Esri | binary | public | no | no | yes (.prj) | GDAL (MIT) | many, 6 tested | specified here |
| File Geodatabase | 3 | Esri | binary | reverse-engineered; API Apache 2.0 | no | no | yes | GDAL (MIT) | 1 tested | partly specified |
| Esri parcel fabric export | 3 | Esri | binary | public in part | no | partly | yes | GDAL (MIT) | 0 | partly specified |
| GeoPackage | 3 | OGC | binary (SQLite) | public | no | no | yes | GDAL (MIT) | 4 tested | specified here (vector) |
| SVG | 3 | W3C | text | public | no | no | no | many | 0 | partly specified |
| PDF, georegistered PDF | 3 | ISO/Adobe, OGC/TerraGo | binary | public in part | no | no | if georegistered | GDAL (MIT) | 3 tested | partly specified |
| CSV/TXT with headers | 3 | none | text | none exists | no | partly | rarely | GDAL (MIT) | 2 tested | specified here |
| Trimble TTM, Topcon TN3/TP3 | 3 | Trimble, Topcon | binary | closed | no | no | unknown | none found | 0 | closed: use export LandXML |
| Carlson TIN / FLT | 3 | Carlson | binary | reverse-engineered in part | no | no | no | PerfectTIN, writer (LGPL) | 0 | partly specified |
| Trimble `.tin` | 3 | Trimble | binary | not found | no | no | no | none | 0 | closed: use export LandXML |
| Carlson GRD | 3 | Carlson | text | public | no | no | no | none found | 0 | specified here, not tested |
| Esri ASCII grid | 3 | Esri | text | public | no | no | .prj only | GDAL (MIT) | 2 tested | specified here |
| GeoTIFF / COG grids | 3 | OGC | binary | public | no | no | yes | GDAL (MIT) | 1 tested | partly specified |
| 12da, GENIO, REB | 3 | 12d, Bentley, Germany | text | public (12da); by third parties (GENIO, REB) | no | no | no | 12da_to_agent (MIT) | 1 invented | partly specified (12da: survey subset from the maker's document, not tested on a real file) |

## Weak spots

- Unit F2b checked every entry of this file against its sources. Tested on sample files: LandXML, DXF, DGN V7, IFC, GeoJSON, KML, GML, Shapefile, GeoPackage, File Geodatabase (points), PDF georegistration, CSV, Esri ASCII grid, GeoTIFF; DWG by its header only. **Not tested, for lack of a file:** Carlson GRD, Carlson TIN, 12da, GENIO, REB, SVG, InfraGML, parcel fabric. Most samples are small test files of the GDAL project, not files from a survey office.
- LandXML: `orientationAzimuth`, `circleAzimuth`, units of the covariance and the frame of `GPSVector` are not defined by the schema, and no sample holds a GPS vector. Real files with raw observations: five from Civil 3D and one from Leica; the Topcon, Trimble and Carlson dialects were not seen. Only a few of the writers' files are newer than 2008.
- DXF: the excerpts B and C are constructed; D is real. Not tested on a real survey drawing, nor on GEODATA, 8-byte integers and MTEXT rotation (rests on ezdxf's source). The 2014 reference was used; codes added in 2018 come from ezdxf only. Plain-text codes in TEXT (`%%d` and others) and most MTEXT format codes are not described.
- The OGC GeoPDF paper, the GML standard, the ISO IFC file grammar, the REB rules and the ICSM ePlan mapping did not open or were not read.
- TTM and TN3: no layout found in repeated searches. GENIO and REB rest on help pages of other makers, without a sample.
- **Signs differ:** positive radius is left in IFC, right in 12da and Esri COGO; in the profile it is a sag in IFC, a crest in 12da.
- Few licences for samples are stated anywhere.

