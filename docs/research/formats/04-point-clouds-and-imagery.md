# Family 4: Point clouds and imagery

Read 2026-12-24 unless a line says otherwise. A statement marked **[unverified]** comes from general knowledge and was not
checked against a source in this session. Links marked "(not opened)" came from a search result and were not opened. File names
in the sample lists were read from the repository listing. **Files under "Tested" were downloaded and read by unit F2c with small
readers written from the entry alone**; size and the first 12 digits of the SHA-256 are given, the files are not in the repository.

## How to use this file

**Field classes.** Every field is classed:

- **raw**: something an instrument measured (range, angle, time, intensity, tilt).
- **reduced**: computed from raw values without fixing a coordinate frame (normalised intensity, calibrated focal length).
- **coordinate**: a position or orientation in some frame, or the parameters needed to produce one.
- **meta**: identification, bookkeeping, quality flags.

**What this family gives a survey adjustment.** Almost nothing here is a raw survey observation. A point in LAS, PTS or XYZ is a
finished coordinate. The three exceptions worth importing as observations are:

1. the pose of each scan in E57 and PTX (a registration result, but one that keeps the scan as a unit),
2. spherical points in E57 (range, azimuth, elevation in the scanner frame),
3. the exposure time, antenna-to-camera offset and standard deviations in DJI MRK files, with the GNSS observation file beside them.

**Four checks for every importer in this family.**

1. Which coordinate frame, and does the file say so? PTS, PTX, XYZ, PLY, PCD and world files never do.
2. Which linear unit? A US survey foot read as an international foot moves a coordinate of 2,000,000 ft by 4 ft (2 ppm).
3. Is the height ellipsoidal or orthometric? Usually not stated outside a CRS record with a vertical part.
4. Grid or ground? Trimble Business Center, for example, lets the user export E57, LAS, LAZ, POD, PTS and RCP at either scale, always
   exports PTX and TDX at ground scale, and writes a separate `.txt` with the coordinate system and scale factor for a grid export
   ([TBC help](https://help.fieldsystems.trimble.com/tbc/11769_1.htm)). Ask for that text file.

Coordinates need 64-bit floats. A 32-bit float has 24 significant bits, so at 5,000,000 m its step is 0.5 m.

---

## LAS 1.0, 1.1, 1.2, 1.3, 1.4 (and 1.5)

**Verdict:** specified here, tested on 18 real files of versions 1.0 to 1.4 (1.4 in full; 1.0 to 1.3 and 1.5 as differences)

### 1. Name, maker, versions

LASer file format, owned by the American Society for Photogrammetry and Remote Sensing (ASPRS). Extension `.las`; external waveform
data `.wdp`. Written by nearly all airborne, mobile and drone lidar software and by terrestrial packages as an export (Leica Cyclone
REGISTER 360 PLUS writes LAS 1.2 only, [Leica help](https://rcdocs.leica-geosystems.com/cyclone-register-360/latest/third-party-file-export)).

| Version | Date on document | Header bytes | Point formats | Main change |
|---|---|---|---|---|
| 1.0 | 2003-05-09 | 227 | 0, 1 | first version; signatures 0xAABB and 0xCCDD |
| 1.1 | 2005-03-07 | 227 | 0, 1 | File Source ID; Point Source ID; standard classes; signatures removed |
| 1.2 | 2008 | 227 | 0 to 3 | Global Encoding with GPS time type; RGB |
| 1.3 | 2010-10-24 (R11) | 235 | 0 to 5 | waveform packets |
| 1.4 | approved November 2011 (R11); read: R16, 2025-08-27 | 375 | 0 to 10 | 64-bit counts, EVLR, WKT, 15 returns, 256 classes, Extra Bytes |
| 1.5 | R00 2025-08 | 393 | 6 to 10 only | GPS time min/max, time offset, any OGC WKT, no GeoTIFF |

LAS 1.5 is new and is not in most checklists. A reader should accept it: its first 375 bytes equal LAS 1.4.

### 2. Status of the specification

Public and free: [LAS 1.4 R16 PDF](https://github.com/ASPRSorg/LAS/releases/download/1.4.R16/LAS_1_4_r16.pdf),
[LAS 1.5 R00 PDF](https://github.com/ASPRSorg/LAS/releases/download/1.5.R00/LAS_1_5_r00.pdf), source and issues at
[ASPRSorg/LAS](https://github.com/ASPRSorg/LAS). Also an OGC Community Standard since 2018. Third parties may implement it; the
documents opened name no fee or patent. The 1.4 text says "LAS" files are little-endian throughout.

### 3. Container

Binary, **little-endian**, fields packed without padding. Order of parts:

1. Public Header Block at byte 0.
2. Variable Length Records (VLR), starting at byte `Header Size`.
3. Point records, starting at byte `Offset to Point Data`. There may be unused bytes before it.
4. From 1.4: Extended VLRs (EVLR), starting at the offset in the header. In 1.3 the waveform packet record sits here.

Strings are fixed-length ASCII, padded with nulls. A string that fills its field has **no** terminating null.

**Coordinates.** Stored as signed 32-bit integers. For each axis: `coordinate = integer * scale + offset`. X is easting (or
longitude), Y northing (or latitude), Z height, in the units of the CRS. If the CRS is geographic, X and Y are decimal degrees and Z metres.

**CRS.** In a GeoTIFF or WKT record, see below. Datum epoch, geoid and combined scale factor have no field of their own.

### 4. Record types

#### 4.1 Public Header Block, LAS 1.4

Source: [LAS 1.4 R16](https://github.com/ASPRSorg/LAS/releases/download/1.4.R16/LAS_1_4_r16.pdf), Table 3.

| Offset | Type | Field | Class | Meaning |
|---|---|---|---|---|
| 0 | char[4] | File Signature | meta | `LASF` |
| 4 | uint16 | File Source ID | meta | flight line or setup number; 0 = not assigned |
| 6 | uint16 | Global Encoding | meta | bit field, table 4.2 |
| 8 | uint32 | Project ID, GUID part 1 | meta | optional |
| 12 | uint16 | Project ID, GUID part 2 | meta | |
| 14 | uint16 | Project ID, GUID part 3 | meta | |
| 16 | uint8[8] | Project ID, GUID part 4 | meta | |
| 24 | uint8 | Version Major | meta | 1 |
| 25 | uint8 | Version Minor | meta | 0 to 5 |
| 26 | char[32] | System Identifier | meta | sensor name, or `MERGE`, `MODIFICATION`, `EXTRACTION`, `TRANSFORMATION`, `OTHER` |
| 58 | char[32] | Generating Software | meta | |
| 90 | uint16 | File Creation Day of Year | meta | 1 January = 1, in GMT |
| 92 | uint16 | File Creation Year | meta | four digits |
| 94 | uint16 | Header Size | meta | 375 |
| 96 | uint32 | Offset to Point Data | meta | from start of file |
| 100 | uint32 | Number of VLRs | meta | |
| 104 | uint8 | Point Data Record Format | meta | 0 to 10. In LAZ the two high bits mark compression: mask with 0x3F |
| 105 | uint16 | Point Data Record Length | meta | may exceed the format's minimum: rest is extra bytes |
| 107 | uint32 | Legacy Number of Point Records | meta | 0 for formats 6 to 10 or when the count exceeds 4,294,967,295 |
| 111 | uint32[5] | Legacy Number of Points by Return | meta | |
| 131 | double | X scale | coordinate | |
| 139 | double | Y scale | coordinate | |
| 147 | double | Z scale | coordinate | |
| 155 | double | X offset | coordinate | |
| 163 | double | Y offset | coordinate | |
| 171 | double | Z offset | coordinate | |
| 179 | double | Max X | coordinate | true coordinates, already scaled |
| 187 | double | Min X | coordinate | **note the order: max before min, axis by axis** |
| 195 | double | Max Y | coordinate | |
| 203 | double | Min Y | coordinate | |
| 211 | double | Max Z | coordinate | |
| 219 | double | Min Z | coordinate | |
| 227 | uint64 | Start of Waveform Data Packet Record | meta | 0 if none or external |
| 235 | uint64 | Start of first EVLR | meta | 0 if none |
| 243 | uint32 | Number of EVLRs | meta | |
| 247 | uint64 | Number of Point Records | meta | always filled in 1.4 |
| 255 | uint64[15] | Number of Points by Return | meta | ends at byte 375 |

If a non-zero legacy count differs from the 64-bit count, the specification says to use the legacy value and to report the error.

#### 4.2 Global Encoding bits

| Bit | Since | Meaning when set |
|---|---|---|
| 0 | 1.2 | GPS time is Adjusted Standard GPS Time: seconds since 1980-01-06 00:00 minus 1,000,000,000. Clear: seconds of GPS week |
| 1 | 1.3 | waveform packets inside this file (deprecated) |
| 2 | 1.3 | waveform packets in the `.wdp` file with the same base name |
| 3 | 1.3 | return numbers are synthetic |
| 4 | 1.4 | CRS is WKT; clear: GeoTIFF. Formats 6 to 10 with this bit clear are an error |
| 5 | | reserved |
| 6 | 1.5 | Offset GPS Time: standard GPS time minus 1,000,000 times the header's Time Offset. Bit 0 must be set too |
| 7 to 15 | | reserved |

The bit descriptions are from the 1.4 and 1.5 texts. The 1.2 text defines bit 0 only; bit 1 is set in a real 1.3 file (`simple1_3.las`); that bits 2 and 3 also began with 1.3 is **[unverified]**, because the 1.3 text could not be had.

#### 4.3 VLR and EVLR headers

| VLR offset | EVLR offset | Type | Field |
|---|---|---|---|
| 0 | 0 | uint16 | Reserved (0; in 1.0 the record signature 0xAABB). **Ignore the value:** real files of 1.2, 1.3 and 1.4 still hold `BB AA`, and 1.0 files of libLAS hold 0 |
| 2 | 2 | char[16] | User ID |
| 18 | 18 | uint16 | Record ID |
| 20 | 20 | uint16 in VLR, **uint64 in EVLR** | Record Length After Header |
| 22 | 28 | char[32] | Description |
| 54 | 60 | | payload starts |

Records must be walked one after the other: next record = this start + 54 (or 60) + length. Unknown records are to be ignored, and
should be kept on rewriting. All fields are **meta**, except the CRS payloads (**coordinate**).

| User ID | Record ID | Payload |
|---|---|---|
| `LASF_Projection` | 34735 | GeoKeyDirectoryTag |
| `LASF_Projection` | 34736 | GeoDoubleParamsTag: array of double |
| `LASF_Projection` | 34737 | GeoAsciiParamsTag: characters |
| `LASF_Projection` | 2111 | OGC math transform WKT, UTF-8, null-terminated |
| `LASF_Projection` | 2112 | OGC coordinate system WKT, UTF-8, null-terminated |
| `LASF_Spec` | 0 | Classification lookup: 256 entries of uint8 class + char[15] text (deprecated in 1.5) |
| `LASF_Spec` | 1 | 1.0 only: flight line lookup, 256 entries of uint8 file marker + char[256] file name |
| `LASF_Spec` | 2 | 1.0: histogram; layout not given in the document |
| `LASF_Spec` | 3 | Text area description, null-terminated |
| `LASF_Spec` | 4 | Extra Bytes: n descriptors of 192 bytes |
| `LASF_Spec` | 7 | Superseded: ignore this record |
| `LASF_Spec` | 100 to 354 | Waveform Packet Descriptor |
| `LASF_Spec` | 65535 | Waveform Data Packets (a real Leica file spells the user ID `LAS_Spec`: find the record by the header's offset, not by name) |
| `laszip encoded` | 22204 | LAZ parameters (not LAS), see LAZ |
| `copc` | 1, 1000 | COPC, see COPC |

#### 4.4 Point data record formats 0 to 5 (legacy)

First 20 bytes, common to formats 0 to 5 (R16 Table 7):

| Offset | Type | Field | Class | Meaning |
|---|---|---|---|---|
| 0 | int32 | X | coordinate | apply scale and offset |
| 4 | int32 | Y | coordinate | |
| 8 | int32 | Z | coordinate | |
| 12 | uint16 | Intensity | reduced | pulse return magnitude, to be normalised to 16 bits; 0 if absent |
| 14 | bits 0-2 | Return Number | raw | 1 to 5 |
| 14 | bits 3-5 | Number of Returns | raw | 1 to 5 |
| 14 | bit 6 | Scan Direction Flag | raw | 1 = left to right of track |
| 14 | bit 7 | Edge of Flight Line | raw | |
| 15 | bits 0-4 | Classification | meta | 0 to 31 |
| 15 | bit 5 | Synthetic | meta | not directly observed |
| 15 | bit 6 | Key-point | meta | |
| 15 | bit 7 | Withheld | meta | treat as deleted |
| 16 | int8 | Scan Angle Rank | raw | whole degrees, -90 (left) to +90, roll included |
| 17 | uint8 | User Data | meta | |
| 18 | uint16 | Point Source ID | meta | flight line or setup; key to splitting merged files |

Appended blocks. Offsets are byte positions in the record:

| Block | Fields in order | PDRF 0 | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|---|---|
| GPS Time | double (raw) | - | 20 | - | 20 | 20 | 20 |
| RGB | uint16 red, green, blue (raw) | - | - | 20 | 28 | - | 28 |
| Wave packet | 29 bytes, table 4.6 | - | - | - | - | 28 | 34 |
| **Minimum record length** | | **20** | **28** | **26** | **34** | **57** | **63** |

#### 4.5 Point data record formats 6 to 10

First 30 bytes, common to formats 6 to 10 (R16 Table 15):

| Offset | Type | Field | Class | Meaning |
|---|---|---|---|---|
| 0 | int32 | X | coordinate | |
| 4 | int32 | Y | coordinate | |
| 8 | int32 | Z | coordinate | |
| 12 | uint16 | Intensity | reduced | |
| 14 | bits 0-3 | Return Number | raw | 1 to 15 |
| 14 | bits 4-7 | Number of Returns | raw | 1 to 15 |
| 15 | bit 0 | Synthetic | meta | |
| 15 | bit 1 | Key-point | meta | |
| 15 | bit 2 | Withheld | meta | |
| 15 | bit 3 | Overlap | meta | |
| 15 | bits 4-5 | Scanner Channel | raw | 0 to 3 |
| 15 | bit 6 | Scan Direction Flag | raw | |
| 15 | bit 7 | Edge of Flight Line | raw | |
| 16 | uint8 | Classification | meta | 0 to 255, full byte |
| 17 | uint8 | User Data | meta | |
| 18 | int16 | Scan Angle | raw | units of **0.006 degree**, -30000 to 30000 |
| 20 | uint16 | Point Source ID | meta | |
| 22 | double | GPS Time | raw | |

| Block | Fields in order | PDRF 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|
| RGB | uint16 x 3 (raw) | - | 30 | 30 | - | 30 |
| NIR | uint16 (raw) | - | - | 36 | - | 36 |
| Wave packet | 29 bytes | - | - | - | 30 | 38 |
| **Minimum record length** | | **30** | **36** | **38** | **59** | **67** |

Colours are to be normalised to 16 bits: an 8-bit value is multiplied by 256. Many files break this rule; if all values are at most 255,
treat them as 8-bit (a rule of thumb of this study, not of the specification).

**Standard classes.**

| Code | Formats 0-5 | Formats 6-10 | Code | Formats 6-10 |
|---|---|---|---|---|
| 0 | Created, never classified | same | 12 | Reserved (0-5: Overlap points) |
| 1 | Unclassified | same | 13 | Wire, guard |
| 2 | Ground | same | 14 | Wire, conductor |
| 3 | Low vegetation | same | 15 | Transmission tower |
| 4 | Medium vegetation | same | 16 | Wire-structure connector |
| 5 | High vegetation | same | 17 | Bridge deck |
| 6 | Building | same | 18 | High noise |
| 7 | Low point (noise) | same | 19 | Overhead structure |
| 8 | Model key-point | Reserved | 20 | Ignored ground |
| 9 | Water | same | 21 | Snow |
| 10 | Reserved | Rail | 22 | Temporal exclusion |
| 11 | Reserved | Road surface | 23-63 / 64-255 | Reserved / User definable |

#### 4.6 Waveform packet block and descriptor

The 29-byte block in formats 4, 5, 9, 10. Offsets are inside the block; class **raw** except where noted:

| Offset | Type | Field |
|---|---|---|
| 0 | uint8 | Wave Packet Descriptor Index: this + 99 = Record ID of the descriptor; 0 = no waveform (meta) |
| 1 | uint64 | Byte Offset to Waveform Data, counted from the start of the waveform record header (or of the `.wdp` file) (meta) |
| 9 | uint32 | Waveform Packet Size in bytes (meta) |
| 13 | float | Return Point Waveform Location, picoseconds from the anchor point |
| 17 | float | Parametric dx, CRS units per picosecond |
| 21 | float | Parametric dy |
| 25 | float | Parametric dz |

Anchor point (start of the waveform): `X0 = Xpoint + location * dx`, likewise Y and Z. **A sample at time t lies at `X = X0 - t * dx`**, that is `Xpoint + (location - t) * dx`.
The specification (1.4 and 1.5) and the wiki print a plus sign, `X = X0 + t * dx`; that cannot be right together with the first formula, because t = location would then not give the point itself. The
[official wiki](https://github.com/ASPRSorg/LAS/wiki/Waveform-Data-Packet-Descriptors-Explained) states that the vector "points toward the origin, not toward the returns" and that dz is almost always positive for airborne data.
Real: in `simple1_3.las` all 999 vectors point up, with length 0.00014986 m/ps = half the speed of light. In refracted (bathymetric) data each return has its own vector: go from return to return.
Reprojected files may have kept the old vectors: check the length against 0.00014990 m/ps in the unit of the CRS.

Descriptor payload, 26 bytes: uint8 bits per sample (2 to 32); uint8 compression type (0 only); uint32 number of samples; uint32 sample
spacing in ps; double digitizer gain; double digitizer offset. Voltage = offset + gain * raw value.

#### 4.7 Extra Bytes descriptor (192 bytes each)

| Offset | Type | Field |
|---|---|---|
| 0 | uint8[2] | reserved |
| 2 | uint8 | data_type |
| 3 | uint8 | options: bit 0 no_data valid, 1 min valid, 2 max valid, 3 scale valid, 4 offset valid |
| 4 | char[32] | name |
| 36 | uint8[4] | unused |
| 40 | 8 bytes | no_data |
| 48 | uint8[16] | deprecated |
| 64 | 8 bytes | min (unscaled) |
| 72 | uint8[16] | deprecated |
| 88 | 8 bytes | max (unscaled) |
| 96 | uint8[16] | deprecated |
| 112 | double | scale |
| 120 | uint8[16] | deprecated |
| 136 | double | offset |
| 144 | uint8[16] | deprecated |
| 160 | char[32] | description |

`data_type`: 0 undocumented (length in `options`), 1 uint8, 2 int8, 3 uint16, 4 int16, 5 uint32, 6 int32, 7 uint64, 8 int64, 9 float,
10 double; 11 to 30 deprecated (11 to 20 are pairs and 21 to 30 triples of types 1 to 10, as
[PDAL](https://raw.githubusercontent.com/PDAL/PDAL/master/doc/stages/readers.las.md) reads them; the three value slots of the deprecated
fields then hold the other members). `no_data`, `min` and `max` are widened to uint64, int64 or double. Value = raw * scale + offset.
The descriptors apply in order from the first byte after the standard record. If they describe more bytes than exist, the record is invalid.
Real (`extrabytes.las`, format 3, 27 extra bytes): types 23, 0 (7 bytes), 12, 5, 7 = `Colors` (3 x uint16), `Reserved`, `Flags` (2 x int8), `Intensity`, `Time`; 6 + 7 + 2 + 4 + 8 = 27.
Agreed names ([registry](https://github.com/ASPRSorg/LAS/wiki/Standard-ExtraByte-Definitions)): published `echo width` (uint16, ns), `height above ground` (int16), `beam id` (uint8); drafts **`sigma xy`, `sigma z`** (uint8, coordinate uncertainty: the only place for an accuracy per point), `reflectance`, `refracted range`, `groupid`.

#### 4.8 CRS as GeoTIFF keys

Payload of 34735 is an array of uint16. The first four are: version (1), revision (1), minor revision (0), number of keys. Then four per key:

| uint16 | Meaning |
|---|---|
| key ID | GeoTIFF key |
| location | 0: value is in the fourth word; 34736: in the double array; 34737: in the ASCII array |
| count | number of values, or characters for ASCII; else 1 |
| value or offset | the value, or the index into the array |

Keys a surveyor meets: 1024 model type (1 projected, 2 geographic), 1025 raster type, 1026 citation, 2048 geographic CRS, 2049 its citation,
2054 angular unit, 3072 projected CRS, 3073 its citation, 3076 projected linear unit, 4096 vertical CRS, 4097 its citation, 4099 vertical unit.
Unit codes: 9001 metre, 9002 international foot, 9003 US survey foot. Value 32767 means user-defined, 0 undefined. The key numbers and unit
9001 were checked in the GeoTIFF standard, covered in family 3; 9003 in the EPSG text of system 2264; 9002, the model types and 32767 agree with the real files below.

| Real file | Keys (decoded with this table) | Reading |
|---|---|---|
| `autzen_geo_proj.las` | 1024=1, 1025=1, 1026=`NAD83(HARN) / Oregon Lambert (ft)`, 2048=4152, 2054=9102, 3072=2994, 3076=9002 | projected, international feet, no vertical CRS |
| `certainty3d-color-utm-feet-navd88.las` | 1024=1, 1025=2, 3072=2229, 4097=`NAVD88 via Geoid09; ...`, 4099=9003 | the geoid stands only in the citation text: show it to the user |
| `file_with_both_wkt_and_geotiff_vlrs.las` | 3072=**32104**, 3073=`NAD83_2011 / Nebraska (ft)`, 3076=**9003**, 2048=6318, no 1025 | **conflict in one file**: 32104 is the metre system of Nebraska, the unit key says US survey feet. The unit key and the WKT (`Foot_US`) agree, so the coordinates are feet |
| `simple1_3.las` | 1025=2, 3076=**32632**, 2052=9001, 4096=5030 | a CRS code (UTM 32N) written into the unit key: reject a unit that is no unit |
| `plane.laz` | 3072=32767, 3074=32767, 3075=8, 3078=44.25, 3079=45.75, 3084=3, 3085=45, 3086=1700000, 3087=4200000 | user-defined Lambert: build it from its parameters |

The ASCII values end in `|`. The payload may be longer than the key count says, and record 34736 may be empty.
The 1.0 text misprints 34737 as 34767 in one place; real files use 34737.

#### 4.9 CRS as WKT

Record 2112. LAS 1.4 prescribes the WKT of OGC 01-009 (WKT 1) and explicitly not the Esri dialect. LAS 1.5 allows any published OGC WKT,
which includes WKT 2 with a coordinate epoch. Real 1.4 files hold all three: `test1_4.las` a mixture (WKT 1 `PROJCS` with a `VERTCS` nested **inside** it, whose unit reads `UNIT["US survey foot",1.0]` with the metre code 5703: the vertical unit contradicts itself, so ask), `simple_with_page.copc.laz` a proper WKT 1 `COMPD_CS`, `file_with_both...las` Esri WKT (`GCS_NAD_1983_2011`, `Foot_US`), `fullwave.laz` WKT 2 (`PROJCRS[..., ENSEMBLE[...`). The null at the end can be missing (`simple_with_page.copc.laz`). A horizontal and a
vertical CRS come together as `COMPD_CS`. If a file has both GeoTIFF and WKT records, bit 4 decides.

#### 4.10 Differences from 1.4

**LAS 1.3**: header ends after offset 227 + 8 = 235 bytes (the waveform offset is its last field); no EVLR fields, no 64-bit counts. The
counts at 107 and 111 are the only counts. Formats 0 to 5. The waveform record uses the 60-byte EVLR header. Header length and field:
[laspy header.py](https://raw.githubusercontent.com/laspy/laspy/master/laspy/header.py); the 1.3 document itself could not be opened. Checked on the real `simple1_3.las`: header size 235, waveform offset at 227, 60-byte record header there.

**LAS 1.2** ([PDF](https://liblas.org/_static/files/specifications/asprs_las_format_v12.pdf)): header ends at 227. Formats 0 to 3. Global Encoding has bit 0 only.

**LAS 1.1** ([PDF](https://liblas.org/_static/files/specifications/asprs_las_format_v11.pdf)): as 1.2, but bytes 6 and 7 are reserved, so GPS
time is always seconds of week. Formats 0 and 1.

**LAS 1.0** ([PDF](https://liblas.org/_static/files/specifications/asprs_las_format_v10.pdf)):

- Bytes 4 to 7 are one reserved uint32.
- Bytes 90 to 93 are the **flight** day and year, not the file creation date.
- Each VLR header begins with 0xAABB instead of the reserved word.
- Two bytes 0xCCDD stand before the first point; the real libLAS files store them as `CC DD`, a strict little-endian writer as `DD CC`. `Offset to data` is described as including these two bytes; writers disagreed.
  Rule for a reader: if the two bytes at the offset are CC DD or DD CC, skip them. In the real files the offset points **behind** them, against the text.
- In the point record, byte 15 is a plain user-defined class; byte 17 is File Marker and bytes 18-19 a user bit field.

**LAS 1.5**: after byte 375 come double Max GPS Time (375), double Min GPS Time (383), uint16 Time Offset (391). WKT bit must be set.

#### 4.11 Examples

**Real**, the only point of `1.0_1.las` (libLAS, format 1, scale 0.01, offset 0; from byte 440, after `CC DD`):

`3C 38 CE 02 | 7A 73 6F 1B | 40 06 00 00 | 00 00 | 02 | 02 | F3 | 00 | 00 00 | 00 00 00 74 27 F8 D1 41` = X 470 692.44, Y 4 602 888.90, Z 16.00 (UTM 15N, m); intensity 0; return 2 of 0; class 2 ground; scan angle -13; file marker 0; user field 0; time 1 205 902 800.0. That time is neither seconds of week nor GPS standard time but **Unix time** (2008-03-19): a value over 604 800 with bit 0 clear is never a second of the week. "2 of 0" shows that the return fields are not always consistent.

Constructed, not from a file. A 28-byte format 1 record in hex, with scale 0.01 and offsets 0:

`40 42 0F 00 | 80 84 1E 00 | 10 27 00 00 | 64 00 | 51 | 22 | FB | 00 | 07 00 | 00 00 00 00 00 6A 08 41`

| Bytes | Value | Meaning |
|---|---|---|
| 40 42 0F 00 | 1,000,000 | X = 10,000.00 |
| 80 84 1E 00 | 2,000,000 | Y = 20,000.00 |
| 10 27 00 00 | 10,000 | Z = 100.00 |
| 64 00 | 100 | intensity |
| 51 = 0101 0001 | | return 1 (bits 0-2) of 2 (bits 3-5), direction 1, not edge |
| 22 = 0010 0010 | | class 2 ground, synthetic flag set |
| FB | -5 | scan angle -5 degrees |
| 00 | 0 | user data |
| 07 00 | 7 | point source 7 |
| last 8 | 200,000.0 | GPS seconds of week (bit 0 clear) |

### 5. What is lost or ambiguous

- No covariance and no accuracy field per point or per file. Extra Bytes may carry one, under a name the writer chose.
- Range, scan geometry and trajectory are gone. The point cannot be re-adjusted without the sensor's own files.
- GPS week is not stored when time is seconds of week. The creation date is not the flight date.
- CRS often missing, or horizontal only. Vertical datum and geoid model then exist only in the delivery report.
- Unit traps: key 3072 names a CRS whose unit is metres while the coordinates are feet, or the reverse. Compare the extent with the CRS area.
- Scale too fine for the extent overflows int32: limit is about 2147 km at 0.001.
- Header min/max and counts are often stale after editing. Recompute. Real cases: `simple1_3.las` stores the box in raw integers instead of coordinates; the box of `certainty3d...las` is up to 460 ft wider than its points; `test1_4.las` has a non-zero legacy count with format 6.
- Class 12 means overlap in formats 0 to 5 and is reserved in 6 to 10.
- Coordinates written with scale 0.01 were rounded to that step.

### 6. Mapping to the neutral model

| LAS | Neutral |
|---|---|
| File | scan, plus metadata (system ID, software, date) |
| Point | point with code (class) and attributes; not an adjustment observation |
| Classes 2 and 8 | input to surface |
| CRS record | metadata: coordinate system |
| Point Source ID / GPS time | key to station setup or trajectory, if that is supplied separately |
| Does not fit | waveform packets, return structure, extra bytes: keep as named attributes |

### 7. Open readers

| Project | Language | Licence | State |
|---|---|---|---|
| [PDAL](https://github.com/PDAL/PDAL) | C++ | BSD | active in 2026; no waveform formats 4, 5, 9, 10 |
| [laspy](https://github.com/laspy/laspy) | Python | BSD 2-clause ([`LICENSE.txt`](https://github.com/laspy/laspy/blob/master/LICENSE.txt)) | active in 2026; knows 1.1 to 1.5 header sizes |
| [las-rs](https://github.com/gadomski/las-rs) | Rust | MIT | active |
| [LAStools / LASlib](https://github.com/LAStools/LAStools) | C++ | mixed; part closed | active |
| [libLAS](https://github.com/libLAS/libLAS) | C++ | BSD 3-clause (`LICENSE.txt`) | superseded by PDAL |

### 8. Public samples

**Tested** 2026-12-24 with a reader written only from the tables above (size in bytes, start of SHA-256). For every uncompressed file the points fill the file exactly and the computed box equals the header's, except where section 5 says so:
from [libLAS test/data](https://github.com/libLAS/libLAS/tree/master/test/data) (BSD): `1.0_0.las` (460, `f422c9bdd8e7`), `1.0_1.las` (468, `6a1d81a7a6d6`), `1.1_0`, `1.1_1`, `1.2_0`, `1.2_1`, `1.2_2.las` (464, `c2642ce57d2a`), `1.2_3.las` (472, `7c577e550db0`), one point each, `srs_vertcs.las` (1 039, `e72a4e82427c`), `certainty3d-color-utm-feet-navd88.las` (344 764, `65f6f5b4f4f2`);
from laspy: `simple1_3.las`, format 4 (62 888, `6753c0da6e89`), `vegetation_1_3.las`, format 1, no waveform (299 359, `c3e882a096b1`), `1_4_w_evlr.las`, format 6 with an EVLR (32 381, `7123dad6ee56`), `file_with_both_wkt_and_geotiff_vlrs.las` (763 642, `58bc14d3268e`), `autzen_geo_proj.las` (4 970, `55c6ed9656c1`);
from PDAL: `extrabytes.las` (66 354, `b8daf5a96114`), `spec_3.las` (898, `d67c014ed822`), `test1_4.las` (32 305, `f4e840920885`). Formats 7 and 10 were met only inside LAZ (header and record length checked). **Not tested on a real file: formats 5, 8 and 9, and version 1.5**; their byte offsets were compared with the tables of R16.

- [laspy tests/data](https://github.com/laspy/laspy/tree/master/tests/data): `simple.las`, `simple1_1.las`, `simple1_3.las`, `simple1_4.las`,
  `vegetation_1_3.las`, `extrabytes.las`, `1_4_w_evlr.las`, `file_with_both_wkt_and_geotiff_vlrs.las`, `fullwave.laz` with `fullwave.wdp`. Repository licence.
- [PDAL test/data/las](https://github.com/PDAL/PDAL/tree/master/test/data/las): `1.2-with-color.las`, `no-points.las`, `bad_vlr_count.las`,
  `bad-geotiff-keys.las`, `test_utm17.las`, `4_6.las`. Good for error handling. Repository licence.

### 9. Sources

The PDFs linked above; [laspy header.py](https://raw.githubusercontent.com/laspy/laspy/master/laspy/header.py);
[LAS wiki](https://github.com/ASPRSorg/LAS/wiki), its pages on waveforms, extra bytes and project IDs. The Project ID is a GUID: parts 1 to 3 little-endian, part 4 as eight plain bytes. Read 2026-12-24. The LAS 1.3 document was not opened: the ASPRS address returned 404 and a mirror asked for a bot check.

---

## LAZ (LASzip)

**Verdict:** container specified here and tested; the arithmetic decoder is published by the maker but not laid out here: use an open library

1. **Name, maker, versions.** LASzip, by Martin Isenburg, now maintained by rapidlasso GmbH. Extension `.laz`. Library version 3.5.1 is in the
   source read. It is the usual delivery form of LAS; USGS 3DEP uses it (family 5).
2. **Status.** Open source under Apache 2.0 ([LASzip README](https://raw.githubusercontent.com/LASzip/LASzip/master/README.md)). The maker's
   [LAZ Specification 1.4 R1](https://downloads.rapidlasso.de/doc/LAZ_Specification_1.4_R1.pdf) (2 750 115 bytes) grants "unrestricted use and distribution" and describes the coder, all item codecs and the chunk table in full: a decoder can be written from it alone. A third party may implement or link a reader.
3. **Container.** A LAS file whose point block is compressed. Header, VLRs and EVLRs are plain LAS. Compression is lossless.
   - Byte 104 (point format) has bit 7 and/or bit 6 set. Real format = value & 0x3F ([laszip_dll.cpp](https://raw.githubusercontent.com/LASzip/LASzip/master/src/laszip_dll.cpp)).
   - One VLR with User ID `laszip encoded`, Record ID 22204.
   - At `Offset to Point Data` stands an int64: the file offset of the chunk table. If it is -1, the offset is in the last 8 bytes of the file
     (the writer could not seek back). **This field and the table exist only for compressors 2 and 3**; with compressor 1 the points follow at once. Compressed chunks start 8 bytes later
     ([laz-rs](https://raw.githubusercontent.com/laz-rs/laz-rs/master/src/laszip/chunk_table.rs)).
   - Each chunk starts with its first point stored uncompressed, item by item (all compressors; with compressor 3 a table of layer sizes follows). The chunk table begins with uint32 version (0) and uint32 number of chunks; the rest is arithmetic-coded. With fixed chunks it holds byte counts; with variable chunks, point and byte counts.
4. **Record: the LASzip VLR payload** ([laszip.cpp](https://raw.githubusercontent.com/LASzip/LASzip/master/src/laszip.cpp),
   [laszip.hpp](https://raw.githubusercontent.com/LASzip/LASzip/master/src/laszip.hpp)). All fields **meta**; the points are classed as in LAS.

| Offset | Type | Field |
|---|---|---|
| 0 | uint16 | compressor: 0 none, 1 pointwise, 2 pointwise chunked, 3 layered chunked (formats 6 to 10) |
| 2 | uint16 | coder: 0 arithmetic |
| 4 | uint8, uint8 | version major, minor |
| 6 | uint16 | version revision |
| 8 | uint32 | options |
| 12 | uint32 | chunk size in points; default 50000; 0xFFFFFFFF = variable (seen in real COPC files; formats 6 to 10 only) |
| 16 | int64 | number of special EVLRs, -1 if unused |
| 24 | int64 | offset to special EVLRs, -1 if unused |
| 32 | uint16 | number of items n |
| 34 | n x 6 bytes | uint16 type, uint16 size, uint16 version |

   Item types: 0 BYTE, 1 SHORT, 2 INT, 3 LONG, 4 FLOAT, 5 DOUBLE, 6 POINT10, 7 GPSTIME11, 8 RGB12, 9 WAVEPACKET13, 10 POINT14, 11 RGB14, 12 RGBNIR14,
   13 WAVEPACKET14, 14 BYTE14. A record is the items laid end to end: for example POINT10 (20) + GPSTIME11 (8) = format 1.
5. **Lost or ambiguous.** Nothing beyond LAS. A User ID `lascompatible`, Record ID 22204 marks 1.4 points down-converted to old formats: the
   extra attributes then sit in extra bytes.
6. **Mapping.** As LAS.
7. **Open readers.** [LASzip](https://github.com/LASzip/LASzip) (C++, Apache 2.0), [laz-perf](https://github.com/hobuinc/laz-perf) (C++/JavaScript, Apache 2.0),
   [laz-rs](https://github.com/laz-rs/laz-rs) (Rust, Apache 2.0). All had commits in 2026. Use one of these; do not write a decoder.
8. **Samples. Tested** 2026-12-24 (container only, no decompression; size, start of SHA-256): laspy `simple.laz` (18 217, `87ac5d2e8edb`), whose first 34 point bytes equal those of `simple.las`; `plane.laz` (59 344, `2251306106cd`); `extra.laz` (29 084, `8aa6c3ff384d`): items `(6,20,2) (7,8,2) (8,6,2) (0,27,2)` = 61 bytes, the record length; `fullwave.laz` (200 894, `8d49c1c46bf8`): format byte 138 = 10, compressor 3, items `(10,30,3) (12,8,3) (13,29,3)` = 67; PDAL `simple-laszip-compressor-version-1.2r0.laz` (22 149, `91a7f42d5d9b`): compressor 1, chunk size 0, no chunk table.
   Sources: [PDAL test/data/laz](https://github.com/PDAL/PDAL/tree/master/test/data/laz) (`simple.laz`, `autzen_trim.laz`);
   [laspy tests/data](https://github.com/laspy/laspy/tree/master/tests/data) (`simple.laz` beside `simple.las`: decompress and compare; `plane.laz`, `extra.laz`).
9. **Sources.** Linked above, read 2026-12-24.

---

## COPC (Cloud Optimized Point Cloud)

**Verdict:** specified here for the index, tested; the point chunks need a LAZ library

1. **Name, maker, versions.** COPC 1.0, Hobu Inc., 2021. Extension `.copc.laz`. Written by PDAL and others; read by any LAZ 1.4 reader.
2. **Status.** Public: [copc.io](https://copc.io/), [PDF](https://copc.io/copc-specification-1.0.pdf). Repository licence MIT. Free to implement.
3. **Container.** A LAZ 1.4 file, little-endian, point format 6, 7 or 8 only, points sorted into an octree. The info VLR must be the first VLR, at byte 375.
4. **Records.** Info VLR: User ID `copc`, Record ID 1, payload 160 bytes from byte 429. All **meta** except the cube, which is **coordinate**.

| Offset | Type | Field |
|---|---|---|
| 0, 8, 16 | double x 3 | centre x, y, z of the octree cube (true coordinates) |
| 24 | double | half the cube's side |
| 32 | double | point spacing at the root; halves at each level |
| 40 | uint64 | file offset of the root hierarchy page |
| 48 | uint64 | its size in bytes |
| 56 | double | smallest GPS time |
| 64 | double | largest GPS time |
| 72 | uint64 x 11 | reserved, 0 |

   Hierarchy: User ID `copc`, Record ID 1000. A page is a run of 32-byte entries: int32 level, int32 x, int32 y, int32 z, uint64 offset, int32 byte size, int32 point count.
   - Point count > 0: a LAZ chunk at `offset`, compressed length `byte size`.
   - Point count = -1: `offset` and `byte size` describe a child page.
   - Point count = 0: empty node; children may exist.
   - Node cube: side = 2 * half / 2^level, lower corner = centre - half + index * side.

   Detection: bytes 0-3 `LASF`; bytes 377-380 `copc`; bytes 393-394 are 1, 0. The specification says to read "549 bytes" first, but its own sum
   375 + 54 + 160 is **589**: read 589.
5. **Lost or ambiguous.** As LAS. Original point order is lost. Editing the file with a plain LAZ tool can leave a stale index.
6. **Mapping.** As LAS; the hierarchy is an index, not data.
7. **Open readers.** PDAL (C++, BSD), laspy (Python), [copc.js](https://github.com/connormanning/copc.js) (JavaScript, MIT), copc-lib (licence not checked). [Untwine](https://github.com/hobuinc/untwine) writes COPC (GPL-3.0).
8. **Samples. Tested** 2026-12-24: PDAL `1.2-with-color.copc.laz` (33 684, `c94fa8dfe14c`) and laspy `simple_with_page.copc.laz` (33 716, `f99e0dc8dd57`, one child page). Both signatures stand where stated; walking the hierarchy gives 65 nodes with 1065 points, the header's count. **Real** info record: centre 637937.715, 851217.565, 2724.455; half side 2317.865; spacing 36.217; root page at 31604, 1952 bytes. First entry `(0, 0, 0, 0, 28853, 665, 24)` = root node, 665 bytes at 28853, 24 points.
   Others: [autzen-classified.copc.laz](https://github.com/PDAL/data/blob/master/autzen/autzen-classified.copc.laz) (80 MB, repository CC-BY-4.0, link from the specification, not opened);
   [PDAL test/data/copc](https://github.com/PDAL/PDAL/tree/master/test/data/copc) (`1.2-with-color.copc.laz` 34 kB, `lone-star.copc.laz`);
   [laspy tests/data](https://github.com/laspy/laspy/tree/master/tests/data) (`simple_with_page.copc.laz` tests child pages).
9. **Sources.** The PDF above, read 2026-12-24.

---

## E57 (ASTM E2807)

**Verdict:** specified here, tested (container, packets and the standard elements, from the open reference code, not from the paid standard)

### 1. Name, maker, versions

ASTM E57 3D Imaging Data File, standard ASTM E2807, format version 1.0. Extension `.e57`. Written and read by Leica Cyclone, FARO SCENE, Trimble RealWorks and
Perspective, Autodesk ReCap, RIEGL RiSCAN PRO, CloudCompare and others. It is the best open exchange form for terrestrial scans: it keeps
scans apart, with pose, grid and images.

### 2. Status

The standard is sold by ASTM and was **not** opened. Public in part: [libe57.org](http://www.libe57.org/) (coordinate systems, XML example, features, test data) and the
open implementation [libE57Format](https://github.com/asmaloney/libE57Format) (Boost licence 1.0). The layouts below come from that code. No licence is needed to write a reader; the pages opened name no patent.

### 3. Container

Mixed: an XML tree for the metadata, binary sections for points and images. Little-endian (checksums excepted).

**Pages.** The file is a chain of 1024-byte physical pages: 1020 bytes of data and a 4-byte CRC. Remove the CRC bytes to get the *logical* stream.

- Checksum: CRC-32C (polynomial 0x1EDC6F41, initial and final XOR 0xFFFFFFFF, reflected) over the 1020 bytes, **stored big-endian**.
- physical = (logical div 1020) * 1024 + logical mod 1020. Every offset stored in the file is **physical**; every length is **logical**, except the file length at byte 16 of the header, which is physical.

**File header**, 48 bytes at 0 ([ImageFileImpl.cpp](https://raw.githubusercontent.com/asmaloney/libE57Format/master/src/ImageFileImpl.cpp)):

| Offset | Type | Field |
|---|---|---|
| 0 | char[8] | `ASTM-E57` |
| 8 | uint32 | major version, 1 |
| 12 | uint32 | minor version, 0 |
| 16 | uint64 | physical file length |
| 24 | uint64 | physical offset of the XML |
| 32 | uint64 | logical length of the XML |
| 40 | uint64 | page size, 1024 |

**XML.** UTF-8. Root `e57Root`, namespace `http://www.astm.org/COMMIT/E57/2010-e57-v1.0`. Each element has a `type` attribute:

| type | Attributes (default) | Value |
|---|---|---|
| Structure | | named children |
| Vector | allowHeterogeneousChildren (0) | children named `vectorChild` |
| Integer | minimum, maximum (int64 limits) | text; **empty means 0** |
| ScaledInteger | minimum, maximum, scale (1), offset (0) | text is the raw integer; value = raw * scale + offset |
| Float | precision `single` or `double` (double), minimum, maximum | text; empty means 0 |
| String | | text, often CDATA |
| Blob | fileOffset, length | binary section |
| CompressedVector | fileOffset, recordCount | children `prototype` (record layout) and `codecs` (empty = bit packing, the only case met; refuse a file with an entry) |

**Blob section** at `fileOffset`: 16-byte header (uint8 id 0; 7 zero bytes; uint64 section length), then `length` bytes of the JPEG or PNG. The section length counts the header, the data and zero padding to a multiple of 4: in `PinholeImageWithDistortionParameters.e57` a `length` of 375 has a section length of 392.

**CompressedVector section** at `fileOffset`, 32-byte header: uint8 id 1; 7 zero bytes; uint64 section logical length, **these 32 bytes included**; uint64 physical offset of the first
data packet; uint64 physical offset of the first index packet.

**Packets** follow one another from the first data packet to the end of the section. Each starts with uint8 type, uint8 flags, uint16 (length - 1). Length counts the **whole packet, header included**; it is a multiple of 4, at most 65536. The flags are not needed for reading (0 in the files tested).

| Type | Content |
|---|---|
| 1 data | uint16 bytestreamCount; then that many uint16 byte lengths; then the bytestreams in order; zero padding to a multiple of 4 |
| 0 index | uint16 entryCount; uint8 indexLevel; 9 zero bytes; entries of uint64 record number and uint64 physical offset. Can be skipped |
| 2 empty | skip by its length |

**Decoding.** There is one bytestream per leaf field of the prototype, in prototype order. For each field, join its bytestreams from all data packets, then:

- Integer and ScaledInteger: width w = number of bits needed for (maximum - minimum). Values are packed without gaps, least significant bit first, across byte
  and packet borders. raw = minimum + bits. If w = 0, no bits are stored and every value is `minimum`; the field still has its entry in the packet, with length 0.
- Float: 4 or 8 bytes IEEE.
- String: if bit 0 of the first byte is 0, length = byte >> 1; if 1, length = the 8-byte little-endian number >> 1, its first byte being the one just tested. Then the UTF-8 bytes. From the reference code; no string field was met in a file.

Stop after `recordCount` records; the last bits are padding.

**Units and frames.** Metres, radians, right-handed. Spherical: x = r cos(el) cos(az), y = r cos(el) sin(az), z = r sin(el); azimuth is counter-clockwise from +X, elevation
is up from the horizontal, so it is **not** a zenith angle and not a clockwise survey direction ([libE57 coordinate systems](http://www.libe57.org/bestCoordinates.html)).

**CRS.** One string, `coordinateMetadata` in the root: WKT by the reference code; empty in all five sample files that have it. The dialect is not stated in the open sources. No epoch, geoid or scale factor element.

### 4. Elements

Names from [WriterImpl.cpp](https://raw.githubusercontent.com/asmaloney/libE57Format/master/src/WriterImpl.cpp), meanings from
[E57SimpleData.h](https://raw.githubusercontent.com/asmaloney/libE57Format/master/include/E57SimpleData.h).

**Root:** formatName, guid, versionMajor, versionMinor, e57LibraryVersion, creationDateTime (all **meta**), coordinateMetadata (**coordinate**), `data3D` (Vector of scans), `images2D` (Vector of images).
Date-times are Structures: dateTimeValue (Float, GPS seconds since 1980-01-06) and isAtomicClockReferenced (1 = from GPS or similar).

**data3D / vectorChild (a scan):**

| Element | Class | Meaning |
|---|---|---|
| guid, name, description, originalGuids | meta | |
| sensorVendor, sensorModel, sensorSerialNumber, sensorHardwareVersion, sensorSoftwareVersion, sensorFirmwareVersion | meta | |
| temperature, relativeHumidity, atmosphericPressure | raw | degrees C, percent, pascal, at the sensor; not said whether applied to the ranges |
| acquisitionStart, acquisitionEnd | raw | date-times |
| pose / rotation (w, x, y, z), pose / translation (x, y, z) | coordinate | scanner frame to file frame: P = R(q) p + t, formula below the table. Missing = identity |
| cartesianBounds, sphericalBounds, indexBounds | meta | **`cartesianBounds` is in the file frame, after the pose**, the points are before it (real: `translationWithoutRotation.e57`, points 0 to 1, pose 4, 5, 6, bounds 4 to 5); xMinimum..., rangeMinimum..., azimuthStart, azimuthEnd, rowMinimum... |
| intensityLimits, colorLimits | meta | needed to scale intensity and colour |
| pointGroupingSchemes / groupingByLine | meta | idElementName (`rowIndex` or `columnIndex`); `groups` is a CompressedVector of its own, read like `points`, with the Integer fields idElementValue, startPointIndex, pointCount. Not needed for the coordinates |
| points | | CompressedVector; fields below |

Rotation, right-handed, quaternion first divided by its length:

```text
        | 1-2(yy+zz)   2(xy-wz)     2(xz+wy)   |
R(q) =  | 2(xy+wz)     1-2(xx+zz)   2(yz-wx)   |
        | 2(xz-wy)     2(yz+wx)     1-2(xx+yy) |
```

So w = cos(a/2), z = sin(a/2) turns the scan by +a counter-clockwise seen from above. This is the usual formula; it was not tested on a file, because none with a rotated pose was had.

Names of the limits: `xMinimum`, `xMaximum`, the same with `y`, `z`; `rangeMinimum/Maximum`, `elevationMinimum/Maximum`, `azimuthStart`, `azimuthEnd`; `rowMinimum/Maximum`, `columnMinimum/Maximum`, `returnMinimum/Maximum`; `intensityMinimum/Maximum`; `colorRedMinimum/Maximum`, the same with `Green`, `Blue`.
Scaling to 0..1: (value - minimum) / (maximum - minimum). **Real** (`ColouredCubeFloat.e57`): `<colorRedMaximum type="Integer">255</colorRedMaximum> <colorRedMinimum type="Integer"/>`, so 0 to 255.

**points / prototype** (each optional, any order):

| Field | Class | Meaning |
|---|---|---|
| cartesianX, cartesianY, cartesianZ | coordinate (scanner frame) | m |
| sphericalRange, sphericalAzimuth, sphericalElevation | raw or near-raw | m, rad; instrument corrections already applied, no flag |
| cartesianInvalidState, sphericalInvalidState | meta | 0 valid, 1 not valid by the reference code's comment; the example below allows 2. That 1 means "direction only" and 2 "nothing valid" is **[unverified]**: the paid standard defines it. Use the coordinates only when the value is 0 |
| intensity, isIntensityInvalid | raw | scale by intensityLimits |
| colorRed, colorGreen, colorBlue, isColorInvalid | raw | scale by colorLimits |
| rowIndex, columnIndex | raw | scan grid, zero-based |
| returnIndex, returnCount | raw | number of this return, from 0; how many returns the pulse had |
| timeStamp, isTimeStampInvalid | raw | seconds since acquisitionStart |
| nor:normalX, nor:normalY, nor:normalZ | reduced | extension; other prefixed names must be decoded and ignored |

**images2D / vectorChild:** guid, name, description, acquisitionDateTime, associatedData3DGuid, sensor fields, pose (camera to file frame) and one of:

| Representation | Fields besides jpegImage or pngImage (Blob), imageMask, imageWidth, imageHeight |
|---|---|
| visualReferenceRepresentation | none |
| pinholeRepresentation | focalLength, pixelWidth, pixelHeight (m), principalPointX, principalPointY (pixels) |
| sphericalRepresentation | pixelWidth, pixelHeight (radians) |
| cylindricalRepresentation | pixelWidth (rad), pixelHeight (m), radius (m), principalPointY |

Projection, with (0,0) the outer corner of the top left pixel; the pinhole camera looks along **-z**, y up:

- pinhole: u = ppx - (x/z) f/pw; v = ppy + (y/z) f/ph. The libE57 page prints a minus sign in the second equation as well, which does not fit y up with v down. The plus sign here is our own derivation: test with a real file.
- spherical: u = W/2 - az/pw; v = H/2 - el/ph.
- cylindrical: not given in the sources read; keep the picture without projecting.
- `imageMask` is a Blob holding a PNG; the sources read do not say what its values mean. Ignore it.

Images are not needed for coordinates: an importer of points may leave all of this out.

**Real excerpt**, shortened, from the [libE57 example page](http://www.libe57.org/example.html):

```xml
<sensorVendor type="String"><![CDATA[Z+F]]></sensorVendor>
<sensorModel type="String"><![CDATA[I5006]]></sensorModel>
<pose type="Structure">
  <rotation type="Structure">
    <w type="Float">4.1495323938135464e-001</w>
    <x type="Float">-3.2966867867298849e-003</x>
    <y type="Float">1.0011244071749291e-003</y>
    <z type="Float">-9.0983621533387571e-001</z>
  </rotation>
  <translation type="Structure">
    <x type="Float">-1.0437926491522425e+002</x>
    <y type="Float">7.193530136798914e+001</y>
    <z type="Float">-5.1076336466587668e-001</z>
  </translation>
</pose>
<points type="CompressedVector" fileOffset="40" recordCount="1345856">
  <prototype type="Structure">
    <cartesianX type="ScaledInteger" minimum="-2147483648" maximum="2147483647" scale="1.0000000000000001e-005"/>
    <cartesianInvalidState type="Integer" minimum="0" maximum="2"/>
    <intensity type="ScaledInteger" minimum="0" maximum="32767" scale="3.0518509475997192e-005" />
```

Annotation: a Z+F scan, turned about the vertical by 2 atan2(z, w) = -130.97 degrees, at (-104.379, 71.935, -0.511) m. X takes 32 bits per point in steps of 0.01 mm, the invalid state 2 bits, the
intensity 15 bits, running from 0 to 1. The example is from a pre-release writer: its `fileOffset="40"` lies inside the 48-byte header, limit names are spelt `...Mimimum`, and
its spherical bounds are plainly not radians. Accept the misspelt names as aliases, and do not use bounds of spherical coordinates for anything; compute bounds from the points. The excerpt shows only names and types: with this `fileOffset` its points cannot be reached. For a file that can be followed to its points see section 8.

**Real, from the first byte to a point** (`translationWithoutRotation.e57`, 3 072 bytes): header at 0: `ASTM-E57`, 1, 0, file length 3072, XML at 140 with 2808 bytes, page 1024. The XML gives pose translation 4, 5, 6, no rotation, and `<points type="CompressedVector" fileOffset="48" recordCount="4">` with cartesianX, Y, Z as Float `single`. At 48: `01`, 7 zero bytes, section length 92, first data packet at 80, no index (0). At 80: `01 00 3b 00 03 00 10 00 10 00 10 00`: data packet, flags 0, length 0x3b + 1 = 60, 3 bytestreams of 16 bytes each. X stream from 92: `00 00 00 00  00 00 80 3f  00 00 00 00  00 00 80 3f` = 0, 1, 0, 1; Y stream: 0, 0, 1, 1; Z stream: 0, 0, 0, 0. First point (0, 0, 0) in the scanner frame, (4, 5, 6) in the file frame. 32 + 60 = 92 closes the section, and the XML follows at 140.

### 5. Lost or ambiguous

- No covariance of the pose and no residuals of the registration. Export the registration report too.
- No target observations, no instrument height, no tilt values.
- "One unified cloud" exports drop pose and grid. Ask for separate structured setups.
- Leica offers a "compatibility format" switch that alters what is written, for ReCap; leave it off.
- libe57.org warns that a Leica sample has camera axes Z forward, Y down instead of the standard's.
- Page checksums: some writers leave wrong ones; offer to read on with a warning (`bad-crc.e57` is a test file for this).

### 6. Mapping

| E57 | Neutral |
|---|---|
| data3D child | scan, and a station setup (position and orientation from the pose; no instrument height) |
| sphericalRange / Azimuth / Elevation | slope distance, direction, zenith angle = 90 degrees - elevation. Possible, but only useful for picked targets |
| images2D child | image with pose |
| Cartesian points | point with attributes |
| Weather, sensor, times | metadata |

### 7. Open readers

[libE57Format](https://github.com/asmaloney/libE57Format) (C++, BSL-1.0, active), [pye57](https://github.com/davidcaron/pye57) (Python, MIT, active), [e57 crate](https://github.com/cry-inc/e57) (Rust, MIT, active),
PDAL readers.e57 (C++), CloudCompare (GPL).

### 8. Samples

**Tested** 2026-12-24 with a decoder written only from this entry (size, start of SHA-256): PDAL `A4.e57` (4 096, `47b17e6a666d`) and `A_B.e57` (6 144, `59fbade75d9a`, two scans); from [libE57Format-test-data](https://github.com/asmaloney/libE57Format-test-data) `bunnyInt32.e57` (374 784, `6b3696c452a2`), `ColouredCubeFloat.e57` (118 784, `6dbf7972b358`, with an index packet), `PinholeImageWithDistortionParameters.e57` (6 144, `2bbc531965a8`), `bad-crc.e57` (1 024, `64d1b03f9459`); from [pye57](https://github.com/davidcaron/pye57/tree/master/tests/test_data) `testWithNormals.e57` (3 072, `7a4ae0baa7f9`) and `translationWithoutRotation.e57` (3 072, `72e1a6923f88`).
All page checksums agree, except in the file made to fail. All points decode; for `bunnyInt32.e57` 30 571 points in 8 packets, 32-bit integers with scale 1e-6 and a one-bit invalid state (3 822 bytes), give exactly the stored bounds.
**Not tested on a file:** spherical fields, row and column index, a rotated pose, the image projections. Files with these are over the 1 MB limit of this study (`testSpherical.e57` 5.2 MB, `test.e57` 13.7 MB, pye57).
Seen besides the tables: a `distortion` Structure inside `pinholeRepresentation` with `CV_K1` to `CV_K6`, `CV_P1`, `CV_P2`, `CV_CX`, `CV_CY`, `CV_FX`, `CV_FY` (names of the OpenCV camera model); some writers leave out optional elements (`ColouredCubeFloat.e57` has no `name`, no bounds and no creation time).


- [libe57.org test data](http://www.libe57.org/data.html), own permissive licence: BunnyDouble, BunnyInt19 (bit packing), PumpASpherical, PumpARowColumnIndex, Pump (5 scans with poses, with `Pump.ptx` for
  comparison), Station018 (panorama), a Trimble TX8 set. Best conformance set for this format.
- [PDAL test/data/e57](https://github.com/PDAL/PDAL/tree/master/test/data/e57): `A4.e57`, `A_B.e57`, 4 to 6 kB each.

### 9. Sources

Linked above, plus [Packet.cpp](https://raw.githubusercontent.com/asmaloney/libE57Format/master/src/Packet.cpp), [CheckedFile.cpp](https://raw.githubusercontent.com/asmaloney/libE57Format/master/src/CheckedFile.cpp),
[Decoder.cpp](https://raw.githubusercontent.com/asmaloney/libE57Format/master/src/Decoder.cpp), [SectionHeaders.h](https://raw.githubusercontent.com/asmaloney/libE57Format/master/src/SectionHeaders.h). Read 2026-12-24.

---

## PTX (Leica Cyclone)

**Verdict:** specified here, tested (from independent descriptions and reader code; no Leica specification was found)

1. **Name, maker, versions.** Leica Cyclone scan exchange, `.ptx`. No version number. Written by Cyclone, FARO SCENE, Trimble Business Center and others; read by nearly all scan software.
2. **Status.** No published maker specification found. Described by [Paul Bourke](https://paulbourke.net/dataformats/ptx/) and implemented in
   [PDAL PtxReader.cpp](https://raw.githubusercontent.com/PDAL/PDAL/master/io/PtxReader.cpp) (BSD). Plain text; no restriction on readers found.
3. **Container.** ASCII, space separated, one or more scans one after another. Units: metres, untransformed
   ([Leica help](https://rcdocs.leica-geosystems.com/cyclone-register-360/latest/third-party-file-export)); other writers may differ. No CRS.
4. **Records.** Ten header lines per scan, then columns x rows point lines:

| Line | Content | Class |
|---|---|---|
| 1 | number of columns | meta |
| 2 | number of rows | meta |
| 3 | scanner position x y z | coordinate |
| 4, 5, 6 | scanner axes X, Y, Z in the target frame, one per line | coordinate |
| 7, 8, 9 | rotation, 3 numbers + `0`: **rows apply to a row vector** | coordinate |
| 10 | translation tx ty tz `1` | coordinate |
| then | `x y z intensity` or `x y z intensity r g b`; intensity 0 to 1, colours 0 to 255 | coordinate (scanner frame), raw, raw |

   World = [x y z 1] * M, that is X = x*m11 + y*m21 + z*m31 + tx, and so on down the columns. Points run column by column, bottom to top (supported by one sample, see 8; **[not proven on a full scan]**). A missing return is `0 0 0 ...`, usually with intensity 0.5, and must be kept
   for the grid but dropped as a point. There is no flag for 4 or 7 columns: count them on each scan's first point.

   Real excerpt (Bourke):

```text
6282
157
558312.218127 5240857.469093 76.298415
0.644200 -0.764857 0.000038
0.764857 0.644200 -0.000027
-0.000004 0.000047 1
0.644200 -0.764857 0.000038 0
0.764857 0.644200 -0.000027 0
-0.000004 0.000047 1.000000 0
558312.218127 5240857.469093 76.298415 1
0 0 0 0.500000 0 0 0
12.032272 -2.613480 -2.036392 0.159304 168 183 142
```

   Parsed: 6282 x 157 = 986,274 point lines. The first is a missing return. The second becomes E 558317.9704, N 5240846.5824, H 74.2626 with intensity 0.159 and colour (168, 183, 142).
5. **Lost or ambiguous.** Range and angles (recomputable), time, instrument, serial number, CRS, unit, covariance. The transformation is a registration result.
   A scan cropped in the office may no longer be a true grid. A file with one missing line shifts every later scan: check that line 1 of each scan is an integer.
6. **Mapping.** Header: station setup (position, orientation). Points: scan, and point with attributes.
7. **Open readers.** PDAL (C++, BSD), CloudCompare (C++, GPL).
8. **Samples. Tested** 2026-12-24 (size, start of SHA-256): `1.2-with-color.ptx` (62 876, `0004b6280e08`; 15 x 71, 1 065 lines of 7 values), `complex-transform.ptx` (595, `d26c4867b871`; 8 of 12 lines are missing returns), `multiple-and-transform.ptx` (557, `b91cf50f80ff`; two scans, 2 x 2 and 4 x 1), `no-color.ptx` (780, `937c9e9609c2`; 4 values): in each the count columns x rows ends exactly at the next header or the end. Order: in `complex-transform.ptx` the four neighbouring returns keep their azimuth (90.50°, steps of 0.001 to 0.006°) while the elevation rises by 0.07° each, so points follow a vertical line upward: column by column. That is one short run in one file, not a proof; the full scans at libe57.org lead to a SourceForge web page instead of the file. Other sources name the first line "rows" ([Photoneo](https://wiki.photoneo.com/index.php/PTX_file_format)), so check the grid by the angles.
   From [PDAL test/data/ptx](https://github.com/PDAL/PDAL/tree/master/test/data/ptx): `complex-transform.ptx`, `multiple-and-transform.ptx`, `no-color.ptx` (under 1 kB each);
   `PumpA.ptx`, `Pump.ptx` at [libe57.org](http://www.libe57.org/data.html), with matching E57.
9. **Sources.** Linked above, read 2026-12-24.

---

## PTS (Leica Cyclone)

**Verdict:** specified here, tested (same basis as PTX)

1. **Name, maker, versions.** Leica Cyclone, `.pts`. No version. Written by Cyclone, ReCap, SCENE, TBC.
2. **Status.** No maker specification found; described by [Bourke](https://paulbourke.net/dataformats/pts/), Leica's export page and
   [PDAL PtsReader.cpp](https://raw.githubusercontent.com/PDAL/PDAL/master/io/PtsReader.cpp).
3. **Container.** ASCII, space separated. No unit, no CRS, no header beyond the count. Points are already registered.
4. **Records.** Line 1: number of points that follow (**meta**). Then per line 3, 4 or 7 values: `x y z` (**coordinate**), `intensity` (**raw**), `r g b` 0 to 255 (**raw**).

```text
253730194
-0.41025 -2.0806 8.00981 55 52 44 65
-0.63016 -1.84527 6.59447 228 228 230 225
```

   Real excerpt (Bourke): 253,730,194 points; first point x -0.41025, y -2.0806, z 8.00981, intensity 55, colour (52, 44, 65).

   **Repeated counts.** A user reported Cyclone files in which, after the first block, another count line and block follow, and so on
   ([LAStools list](https://groups.google.com/g/lastools/c/iLhaGdFYfbs)). So a line with a single integer anywhere starts a new block. A reader that trusts line 1 loses points silently.
5. **Lost or ambiguous.** Pose, grid, unit, CRS. **Intensity range is not declared**: Cyclone uses -2048 to 2047 (PDAL adds 2048); others write 0 to 255. Scan the range before scaling.
6. **Mapping.** Point with attributes; one block may be one scan, but do not rely on it.
7. **Open readers.** PDAL, CloudCompare, LAStools `txt2las -ipts`.
8. **Samples. Tested:** `autzen.pts` (557, `49c28ced5b5f`, 7 values, intensity from -1998), `test.pts` (889, `0c9d3f5c6d59`, 7 values), `site_56_8.pts` (314, `8349d581085d`, 4 values), `bunny_8.pts` (248, `aea57c14b5de`, 3 values): **the last says 8 and holds 9 points**; count the lines. From [PDAL test/data/pts](https://github.com/PDAL/PDAL/tree/master/test/data/pts): `autzen.pts`, `test.pts`, `bunny_8.pts`; `BunnyData.pts` at [libe57.org](http://www.libe57.org/data.html).
9. **Sources.** Linked above, read 2026-12-24.

---

## XYZ, TXT, CSV point clouds

**Verdict:** specified here as a detection procedure (there is no standard, so nothing to test against)

1. **Name, maker.** Extensions `.xyz`, `.txt`, `.csv`, `.asc`. Everybody writes it.
2. **Status.** A convention without owner.
3. **Container.** Text, one point per line, separated by space, tab, comma or semicolon. Header optional. Decimal comma occurs with semicolon separators.
4. **Records.** First three numbers x y z (**coordinate**); further columns intensity, r g b, normals, class (**raw**, **reduced** or **meta**). Procedure:
   1. Read 100 lines; choose the separator that gives a constant column count.
   2. If the first line has letters, use it as header names.
   3. Otherwise: columns that are integers 0 to 255 in threes are colour; a column in 0 to 1 is intensity; triples of unit length are normals.
   4. Compare columns 1 and 2 with the project area to detect N, E order. Never decide silently: show the guess.
5. **Lost or ambiguous.** Everything except the numbers: axis order, unit, CRS. A line with a leading integer may be PNEZD control points, not a cloud: see family 1.
6. **Mapping.** Point with attributes.
7. **Open readers.** PDAL readers.text, CloudCompare.
8. **Samples.** [PDAL test/data/text](https://github.com/PDAL/PDAL/tree/master/test/data/text): `utm17_1.txt`, `crlf_test.txt`, `quoted.txt`, `missingheader.txt`.
9. **Sources.** Own analysis; repository listing read 2026-12-24.

---

## PLY (Polygon File Format)

**Verdict:** specified here, tested

1. **Name, maker, versions.** Stanford / Greg Turk, format 1.0. `.ply`. Written by Metashape, Pix4D, OpenDroneMap, CloudCompare, MeshLab.
2. **Status.** Public: [specification text at Paul Bourke](https://paulbourke.net/dataformats/ply/). Free to implement.
3. **Container.** ASCII header, then ASCII or binary data. Byte order is declared. No unit, no CRS (some writers put one in a comment).
4. **Records.** Header lines:

| Line | Meaning |
|---|---|
| `ply` | first line |
| `format ascii 1.0` / `binary_little_endian` / `binary_big_endian` | encoding |
| `comment ...` (also `obj_info ...`, from general knowledge **[unverified]**: not in the text read nor in a sample) | ignore, but look for a CRS or an offset |
| `element NAME COUNT` | starts an element; elements' data follow in this order |
| `property TYPE NAME` | scalar field of the last element |
| `property list COUNTTYPE TYPE NAME` | count, then that many values |
| `end_header` | data begin right after this line's newline |

   Types: char (int8) 1 byte, uchar (uint8) 1, short (int16) 2, ushort (uint16) 2, int (int32) 4, uint (uint32) 4, float (float32) 4, double (float64) 8. The sized names in brackets are common aliases; PDAL's
   test set has both. Binary data have no padding. ASCII data: one line per element item, but parse by token count.

   Usual vertex properties: x y z (**coordinate**); nx ny nz (**reduced**); red green blue, intensity (**raw**); class or label (**meta**). Face: `vertex_index` or `vertex_indices`, zero-based (a triangle fan).

```text
ply
format ascii 1.0
comment made by Greg Turk
element vertex 8
property float x
property float y
property float z
element face 6
property list uchar int vertex_index
end_header
0 0 0
0 0 1
...
4 0 1 2 3
```

   Real excerpt, shortened: 8 vertices of three floats, then 6 faces; `4 0 1 2 3` is a list of 4 indices.
5. **Lost or ambiguous.** `float` coordinates in a projected CRS are damaged (0.5 m steps at 5,000,000). Writers therefore subtract an offset and may store it nowhere, or in a separate file. Ask for it.
6. **Mapping.** Vertices: point with attributes, or scan. Faces: surface.
7. **Open readers.** PDAL (BSD), [python-plyfile](https://github.com/dranjan/python-plyfile) (GPL-3.0), [trimesh](https://github.com/mikedh/trimesh) (MIT).
8. **Samples. Tested** to the last byte: `simple_binary.ply` (244, `8e26146745eb`), `mesh.ply` (229, `2af8ce97dbef`, sized names), `sized_dims.ply` (176, `19e91b34b7d7`), `text_extradim.ply` (410, `3d0a1bfce640`, unknown property `omg`: keep it as an attribute), and PCL's `cube.ply` (640, `8a0eaf41f7ed`, binary with 12 faces). A big-endian file was not had. From [PDAL test/data/ply](https://github.com/PDAL/PDAL/tree/master/test/data/ply): `simple_text.ply`, `simple_binary.ply`, `mesh.ply`, `sized_dims.ply`, `text_extradim.ply`.
9. **Sources.** Linked above, read 2026-12-24.

---

## PCD (Point Cloud Library)

**Verdict:** specified here, tested (ascii, binary and binary_compressed; the last needs a small LZF routine)

1. **Name, maker, versions.** Point Cloud Library, `.pcd`, version 0.7 in use (header text `.7` or `0.7`). Robotics and SLAM scanners; rare in survey offices.
2. **Status.** Public: [PCL documentation](https://pcl.readthedocs.io/projects/tutorials/en/latest/pcd_file_format.html). Library BSD.
3. **Container.** ASCII header in fixed order, then data. Binary is a memory copy without a byte order mark; all five binary files tested are little-endian. No unit (metres by habit), no CRS.
4. **Records.**

| Header line | Meaning | Class |
|---|---|---|
| `# ...` | comment | meta |
| `VERSION .7` | | meta |
| `FIELDS x y z rgb` | field names | meta |
| `SIZE 4 4 4 4` | bytes per element: 1, 2, 4, 8 | meta |
| `TYPE F F F F` | I signed, U unsigned, F float | meta |
| `COUNT 1 1 1 1` | elements per field; 1 if the line is absent | meta |
| `WIDTH 213`, `HEIGHT 1` | HEIGHT 1 = unorganised; else a grid of rows | meta |
| `VIEWPOINT 0 0 0 1 0 0 0` | tx ty tz qw qx qy qz of the sensor | coordinate |
| `POINTS 213` | WIDTH x HEIGHT | meta |
| `DATA ascii` | or `binary`, `binary_compressed`; data begin after this line | meta |

   Record length = sum of SIZE x COUNT. Fields named `_` are padding by custom **[unverified]**: none in the files tested. Missing points are `nan`. `binary_compressed`: uint32 compressed size, uint32 uncompressed size, LZF data (a control byte below 32 copies that many + 1 bytes; else length = top three bits + 2, with one more length byte when they are 7, and a 13-bit distance + 1); after
   decompression the fields stand one after the other (all x, then all y, ...), not point by point.

   Real data line from the PCL page: `0.93773 0.33763 0 4.2108e+06` = x, y, z, rgb.

   **Colour trap.** `rgb` is normally a uint32 0x00RRGGBB whose *bits* are stored in a float. In this line, reading the number as an integer (4210752 = 0x404040) gives grey 64, reading its float bits
   (0x4A808080) gives grey 128. Rounded ASCII cannot settle it. For TYPE U or I take the integer; for TYPE F take the bits, and warn on ASCII.
5. **Lost or ambiguous.** Unit, CRS, time; VIEWPOINT is often left at the default, and the page does not say whether it has been applied to the points.
6. **Mapping.** Scan (VIEWPOINT as pose) and point with attributes.
7. **Open readers.** [PCL](https://github.com/PointCloudLibrary/pcl) (C++, BSD, active), PDAL.
8. **Samples. Tested:** PDAL `autzen-utm.pcd` (55 748, `8e65b94db472`, 16 fields of 1 to 8 bytes, 52 bytes a record), `utm17_space.pcd` (416, `580ff7ef5314`, ASCII); PCL `bun0.pcd` (32 101, `d714de14c068`), `colored_cloud.pcd` (32 241, `30e3a4937388`, `rgb` as TYPE U), `office1_keypoints.pcd` (21 274, `31ce5d956983`), and compressed `car6.pcd` (65 638, `0abbde3ff8d0`; 61 534 to 120 372 bytes = 10 031 x 12) and `milk_color.pcd` (146 087, `78023d6dd8d6`). Compressed files end in some 3 900 bytes of padding: use the stored size, not the file's end. More in the [PCL test directory](https://github.com/PointCloudLibrary/pcl/tree/master/test) and [PointCloudLibrary/data](https://github.com/PointCloudLibrary/data) (pages load; single files not checked).
9. **Sources.** Linked above, read 2026-12-24.

---

## RCP and RCS (Autodesk ReCap)

**Verdict:** closed: use export E57 (structured) from ReCap Pro, or PTS

**Correction.** RCP and RCS are often listed under Leica. They are **Autodesk ReCap** formats. Leica software only writes them:
Leica's own help says "The RCP format is an Autodesk format" ([Leica help](https://rcdocs.leica-geosystems.com/cyclone-register-360/latest/third-party-file-export)).

1. **Name, maker, versions.** Autodesk ReCap. `.rcp` is a small project file that points to scan files; `.rcs` holds one scan's points. An RCP without its RCS files is useless. Read by AutoCAD, Civil 3D, Revit. Versions: unknown.
2. **Status.** Not published. Autodesk's [Reality Solutions SDK](https://help.autodesk.com/cloudhelp/ENU/Reality-Capture/files/Product_Overview/recap_sdk.html) reads and writes both; it needs a Standard or Professional membership of the Autodesk Developer Network and Windows.
3. **Container.** Binary, layout **unknown**; an `.rcs` starts with `41 44 4F 43 54` (`ADOCT`) ([PRONOM fmt/2070](https://www.nationalarchives.gov.uk/PRONOM/fmt/2070), The National Archives). Whether a CRS is stored: **unknown**.
4. **Record types.** Unknown.
5. **Lost or ambiguous.** On structured E57 export, ReCap writes **all** data: deletions and clips made in the project are not applied ([Autodesk help](https://help.autodesk.com/cloudhelp/ENU/Reality-Capture/files/Getting_Started/supported_file_formats.html)).
   So the export may hold points the user thought removed. The same page lists the exports: E57, PTS, RCP/RCS.
6. **Mapping.** Through E57.
7. **Open readers.** [PclIO](https://github.com/IOExtend/PclIO) (C#, MIT, preview 0.x) says it reads `.rcs` container version 3.2 and the `.rcp` beside it, "experimental", without Autodesk software; stored positions lie on a millimetre grid, rotation is not applied. Its repository does not say how the layout was found; not run here. [rcs-export-plugin](https://github.com/hallko1234/rcs-export-plugin) (MIT) needs AutoCAD's own library.
8. **Samples.** None with clear terms found, so nothing tested.
9. **Sources.** Linked above, and a GitHub and web search for readers, 2026-12-24.

---

## LGS and LGSx (Leica)

**Verdict:** closed: use export E57 (separate setups) from Cyclone REGISTER 360, or PTX

1. **Name, maker, versions.** Leica Geosystems (Hexagon) single-file project with setups, images, control and assets. `.lgs`; newer `.lgsx`. Written by Cyclone REGISTER 360 and PUBLISHER, read by CloudWorx, TruView, Cyclone.
2. **Status.** Not published. [Leica help on LGS](https://rcdocs.leica-geosystems.com/cyclone-register-360/latest/lgs-files).
3. **Container.** Binary, **unknown**. A file can carry a password ([Hexagon GeoCloud](https://rcdocs.leica-geosystems.com/en/hexagon-geocloud/latest/supported-file-formats), read 2026-12-24).
4. **Record types.** Unknown in layout. Contents as Leica lists them include control files, images, views, slices and metadata.
5. **Lost on export.** E57 "as separate files" or "Separate Setups" keeps grid and panoramas for tripod setups; the unified export and LAS do not. An LGS used as *input* is exported without its scan grid.
6. **Mapping.** Through E57 or PTX.
7. **Open readers.** [PclIO](https://github.com/IOExtend/PclIO) (C#, MIT, preview), "experimental": `.lgsx` with version 22 point blocks (points, intensity, colour, pose as **translation** only) and one `.lgs` layout (one cloud in project coordinates, no setups). Not run here.
8. **Samples.** None with clear terms found, so nothing tested.
9. **Sources.** Leica help pages above, read 2026-12-24. PTG, Leica's binary gridded format, is also unpublished as far as found: use PTX.

---

## FLS, FWS, LSPROJ (FARO)

**Verdict:** closed: use export E57 or PTX from FARO SCENE

1. **Name, maker, versions.** FARO Focus scanners and SCENE. `.fls` is a scan (often a folder), `.fws` a workspace, `.lsproj` a project.
2. **Status.** Not published. FARO's Windows library, the FARO LS SDK, had its final release on 2022-02-16 and is unsupported. It is meant for opening SCENE files in third-party software; a different SDK
   needs a signed non-disclosure agreement ([FARO](https://knowledge.faro.com/Software/FARO_SCENE/SCENE/SDK_File_Download_for_SCENE)).
3. **Container.** Binary, **unknown**.
4. **Record types.** Unknown. Raw content is known in kind only (ranges, angles, inclinometer, compass) **[unverified]**.
5. **Lost on export.** SCENE's E57 carries scan points only, not objects ([FARO export formats](https://knowledge.faro.com/Software/FARO_SCENE/SCENE/Export_Formats_Supported_by_SCENE)). Spheres, checkerboards and the registration report must be exported separately.
6. **Mapping.** Through E57 or PTX.
7. **Open readers.** [PclIO](https://github.com/IOExtend/PclIO) (C#, MIT, preview), "experimental": single-file `.fls` with distance mode 26 only, no registered pose. Not run here. All others found need the SDK.
8. **Samples.** `gargage.e57` at [libe57.org](http://www.libe57.org/data.html) is FARO data already in E57 (548 MB).
9. **Sources.** Pages above, read 2026-12-24.

---

## ZFS, ZFC, ZFPRJ (Zoller + Froehlich)

**Verdict:** closed: use export E57 or PTX from Z+F LaserControl **[export menu unverified]**

1. **Name, maker.** Zoller + Froehlich IMAGER scanners, LaserControl. `.zfs` scan, `.zfprj` project.
2. **Status.** Not published; Z+F's developer page could not be reached (404). Safe Software's FME reads it on Windows ([FME help](https://docs.safe.com/fme/html/FME-Form-Documentation/FME-ReadersWriters/zfs/zfs.htm)). SDK terms: **unknown**.
3. **Container.** Binary header block, then point data, optionally compressed (FME). Header properties are numbered; property 35 is the text encoding, 100 and 112 the minimum and maximum valid reflectance. Byte layout: **unknown**.
4. **Record types.** Unknown beyond that. Colour may sit in a raster file beside the scan.
5. **Lost or ambiguous.** Files hold many points outside the valid reflectance range and masks that other readers ignore: export from LaserControl after filtering.
6. **Mapping.** Through E57.
7. **Open readers.** None found (web and GitHub searched again 2026-12-24).
8. **Samples.** The [E57 example](http://www.libe57.org/example.html) shows Z+F metadata; no ZFS sample with terms found.
9. **Sources.** Read 2026-12-24.

---

## RXP, RDB, RDBX (RIEGL)

**Verdict:** closed: use export E57 or LAS from RiSCAN PRO / RiPROCESS **[menu unverified]**, or RIEGL's library if the user is a RIEGL customer

1. **Name, maker, versions.** RIEGL. `.rxp`: the V-Line scanner's data stream. `.rdb`, `.rdbx`: point cloud database (version 2). `.rds`: older **[unverified]**.
2. **Status.** Layouts not published. Libraries: [RiVLib](https://www.riegl.com/en-uk/products/detail/rivlib) for RXP and [RDBLib](https://www.riegl.com/en-uk/products/detail/rdblib) for RDB. RIEGL calls RDBLib a free package for developers, but both
   downloads are "exclusively accessible to RIEGL customers". Licence text: not seen.
3. **Container.** Binary; RXP is a compressible stream. Points in RXP are in the scanner's own frame. Byte layout: **unknown**.
4. **Record types.** Through the library: time, returns, reflectance (**raw**) and points (**coordinate**, scanner frame). RDBX attributes have names such as `riegl.class` ([PDAL readers.rdb](https://raw.githubusercontent.com/PDAL/PDAL/master/doc/stages/readers.rdb.md)).
5. **Lost or ambiguous.** RXP has no registration: scan position and project matrices are in the RiSCAN project. Time is the scanner's own unless a GPS pulse was connected.
6. **Mapping.** Scan with raw returns; pose from E57.
7. **Open readers.** PDAL plugins `readers.rxp` and `readers.rdb`, and [rivlib-utils](https://github.com/gadomski/rivlib-utils) (MIT): open code, but each needs RIEGL's library.
8. **Samples.** `openpitmine.e57` at [libe57.org](http://www.libe57.org/data.html) (RIEGL data, 553 MB). PDAL's page names `autzen-thin-srs.rdbx` as an example.
9. **Sources.** Read 2026-12-24.

---

## TZF, RWP, TDX, TCF, RWCX (Trimble)

**Verdict:** closed by the maker: use export gridded E57 from RealWorks (Scan Explorer) or Perspective, or PTX from TBC. For X9 `.tzf` files a **third-party** description exists (below); not tested here for want of a sample

1. **Name, maker.** Trimble. `.tzf`: one scan, "in a zipped format". `.rwp`: RealWorks project. `.tdx`: exchange file between TBC and RealWorks. `.tcf`, `.toi`: images of X7/X9 and X12. `.tpf`: station panoramas ([Perspective help](https://help.fieldsystems.trimble.com/perspective/export-a-project.htm)).
   `.rwcx`: point cloud part of field jobs **[unverified]**.
2. **Status.** Not published by Trimble; no SDK page found. The `.tzf` layout below is the finding of the independent project [trimble-tzf](https://github.com/northidaholabs/trimble-tzf) ([format.md](https://github.com/northidaholabs/trimble-tzf/blob/HEAD/docs/format.md), Apache-2.0), made from scans of its own X9 in 2026. Its [PROVENANCE.md](https://github.com/northidaholabs/trimble-tzf/blob/HEAD/docs/PROVENANCE.md) says that its authors had also looked at the vendor's software: a question for the owner before code is built on it. X7 and X12 files: not tried by them.
3. **Container.** `.tzf`: not a ZIP archive; little-endian blocks, each packed. Others: **unknown**.
4. **Record types** (`.tzf`, after trimble-tzf; everything not named is unknown):
   - File: 0 magic `5e de 73 9b db 7e 79 ab`; 0x10 uint64 = offset of the scan's metadata, which is also the end of the blocks; first block at 0x5c.
   - Block, 60 bytes, then the packed data: 16 uint32 length L (data = L - 28 bytes); 20 uint32 component; 24, 28 uint32 tile row, tile column; 36, 40 uint32 width, height (512); 44 uint32 unpacked size; 48 float32 scale.
   - Packing: raw DEFLATE after uint32 size and `78 01`; or a raw Snappy block; or a JPEG.
   - Components: 1 range, uint32, **raw**, metres = value / scale / 1000, 0 and 0xFFFFFFFF = no return; 2 vertical angle from the zenith, **raw**, microradians; 3 horizontal angle, **raw**, microradians, stored **negated**; 4 intensity, **raw**, 8-bit JPEG, row by row. In 1 to 3 the cells run down the columns; in 2 and 3 the first cell of each column is the angle, the others signed int32 differences, to be summed also over empty cells.
   - Metadata, from its start: 0x10, 0x18 float64 angle steps (rad); 0x20 first vertical angle; 0x28 first horizontal angle, negated; 0x30, 0x34 uint32 rows, columns; 0x38 tile size; 0x3c number of points; 0x44 nine float64: tilt rotation R (**reduced**), row by row.
   - x = r sin v cos h, y = r sin v sin h, z = r cos v; level with p' = R^T p. The project reports 777 580 and 6 281 859 points decoded, as declared, and a wall flat to 1.2 mm.
5. **Lost on export.** Perspective writes gridded E57 as one file per scan, or one non-gridded E57 for the project with a panorama per station. RealWorks' production-mode export contains only the points currently extracted. TBC's PTX is always at ground scale.
6. **Mapping.** Through E57.
7. **Open readers.** [trimble-tzf](https://github.com/northidaholabs/trimble-tzf) (Rust, Apache-2.0), X9 `.tzf` only. None for the others.
8. **Samples.** No `.tzf` with terms found; the project keeps its scans private. `Trimble_StSulpice-Cloud-50mm.e57` at [libe57.org](http://www.libe57.org/data.html).
9. **Sources.** Pages above and [TBC help](https://help.fieldsystems.trimble.com/tbc/11769_1.htm), read 2026-12-24.

### Other scan formats met in practice

| Format | Maker | State |
|---|---|---|
| CL3, CLR | Topcon ScanMaster | not published as far as found; ReCap imports them; export PTS or E57 |
| POD | Bentley Pointools | not published as far as found; export E57 or LAS |
| PTG, PTZ | Leica | not published as far as found; export PTX |
| LDR, LDRT, CLC, CLI, IMU, RTK, RTS, RTL, RTB | DJI Zenmuse L1/L2 | LiDAR data, LiDAR for playback, camera and IMU calibration, IMU data, main and auxiliary antenna, pole compensation, base RTCM ([L2 manual](https://fsf.nerc.ac.uk/assets/documents/L2/Zenmuse-L2-User-Manual.pdf)); LDR layout unknown; process in DJI Terra and export LAS |

---

## JPEG and TIFF metadata from drones (EXIF and XMP)

**Verdict:** specified here and tested for the DJI XMP fields and how to reach them; partly specified for senseFly, Parrot and Autel

### 1. Name, maker, versions

JPEG (`.jpg`) and TIFF (`.tif`) images with EXIF and XMP metadata. Writers: DJI, senseFly/AgEagle, Parrot, Autel, Skydio, MicaSense. Readers: all photogrammetry packages.

### 2. Status

DJI publishes a field list in the [Zenmuse P1 manual](https://dl.djicdn.com/downloads/Zenmuse_P1/20210510/Zenmuse_P1%20_User%20Manual_EN_v1.2_3.pdf) (pages 22-23) and explains some fields in its [Enterprise FAQ](https://enterprise-insights.dji.com/blog/geospatial-solutions-faq). XMP is ISO 16684-1. No restriction on reading.

### 3. Container

- **Simple way to the XMP**, as OpenDroneMap does: find the bytes `<x:xmpmeta` and `</x:xmpmeta>` in the file and parse what lies between as UTF-8 XML ([photo.py](https://raw.githubusercontent.com/OpenDroneMap/ODM/master/opendm/photo.py)). In a JPEG it is in an APP1 segment.
- DJI writes its fields as **attributes** of `rdf:Description`, namespace `http://www.dji.com/drone-dji/1.0/`, prefix `drone-dji`. Others write child elements. Accept both, and match on namespace, not prefix.
- EXIF GPS ([tag list](https://exiftool.org/TagNames/GPS.html)): 1 LatitudeRef, 2 Latitude (three rationals: degrees, minutes, seconds), 3 LongitudeRef, 4 Longitude, 5 AltitudeRef, 6 Altitude (rational, metres), 7 TimeStamp, 11 DOP, 18 MapDatum, 29 DateStamp, 31 HPositioningError. Write precision of the seconds limits the position: prefer XMP.

### 4. DJI fields

Class **coordinate** unless said otherwise. Descriptions from the P1 manual; types from [ExifTool](https://exiftool.org/TagNames/DJI.html).

| Field | Class | Meaning |
|---|---|---|
| GpsLatitude, GpsLongitude | coordinate | decimal degrees at exposure. Older firmware misspells `GpsLongtitude`; ExifTool also knows `Latitude`, `Longitude` |
| AbsoluteAltitude | coordinate | m, with sign, e.g. `+156.50`. **P1: geodetic (ellipsoidal) height.** On non-RTK drones it is a barometric value ([Agisoft statement quoted here](https://photogrammetrycommunity.github.io/metashape-expert-manual/workflow/project-setup/dji-drone-metadata/)) |
| RelativeAltitude | reduced | m above the take-off point |
| AltitudeType | meta | kind of altitude; seen: `GpsFusionAlt` (Mavic 3T) |
| GpsStatus | meta | seen: `Invalid`, then with position `+0.000000000`: **drop such a position** |
| GimbalRollDegree, GimbalPitchDegree, GimbalYawDegree | raw | camera attitude, degrees; pitch -90 = straight down; yaw from north, clockwise (checked: see section 8) |
| FlightRollDegree, FlightPitchDegree, FlightYawDegree | raw | aircraft attitude, degrees |
| FlightXSpeed, FlightYSpeed, FlightZSpeed | raw | m/s; Y is east and Z vertical per manual, so X is north (checked: a flight with yaw +92.80 has X -0.30, Y +7.00) |
| CamReverse, GimbalReverse | meta | camera upside down |
| RtkFlag | meta | 0 no position; 16 single point; 34 float; 50 fixed. [Sitemark](https://support.sitemark.com/en/articles/9610492-how-to-read-dji-rtk-ntrip-metadata) gives 34 to 49 as float |
| RtkStdLon, RtkStdLat, RtkStdHgt | meta (quality) | standard deviations; metres, as in the MRK file |
| RtkDiffAge | meta | age of corrections, s |
| SurveyingMode | meta | 1 suitable for mapping, 0 not |
| DewarpFlag | meta | 1 = the image is already undistorted: **do not** apply DewarpData again |
| DewarpData | reduced | `date;fx,fy,cx,cy,k1,k2,p1,p2,k3`; pixels; cx, cy counted from the **image centre** |
| CalibratedFocalLength, CalibratedOpticalCenterX, ...Y | reduced | pixels; nominal, not per camera: in both cameras tested the centre is exactly half the image size (800, 650; 2736, 1824), unlike DewarpData |
| DewarpHMatrix, RelativeOpticalCenterX, ...Y | reduced | multispectral cameras: 3 x 3 matrix, nine numbers row by row, and a pixel shift between the bands |
| BandName, BandFreq, SensorIndex, Irradiance, SensorGain, ExposureTime, VignettingData | raw / reduced | multispectral TIFF only |
| CaptureUUID, DroneID, RtkSrcType, SelfData | meta | `CaptureUUID` is the same in all bands of one shot |
| UTCAtExposure | raw | UTC of exposure, `YYYY-MM-DDThh:mm:ss.ffffff`; `0000-00-00T00:00:00.000000` = none |
| LRFStatus, LRFTargetDistance, LRFTargetLon, ...Lat, ...Alt, ...AbsAlt | raw / reduced | laser range finder of the Mavic 3 Enterprise series; zeros = no measurement |
| ImageSource | meta | e.g. `InfraredCamera`: not for mapping geometry |
| ShutterType, ShutterCount, CameraSerialNumber, LensSerialNumber, DroneModel, DroneSerialNumber | meta | |
| NTRIP host, port, mount point | meta | on Mavic 3 Enterprise; exact tag spelling **unknown** |

DewarpData to an OpenCV camera: focal lengths fx, fy; principal point = (width/2 + cx, height/2 + cy); distortion in OpenCV order (k1, k2, p1, p2, k3).

**Real** (`DJI_0010.JPG`, Phantom 4 Multispectral): `drone-dji:AbsoluteAltitude="+717.48" drone-dji:RelativeAltitude="+120.60" drone-dji:GpsLatitude="42.65230866" drone-dji:GpsLongitude="23.53407314" drone-dji:GimbalYawDegree="+13.90" drone-dji:GimbalPitchDegree="-90.00" drone-dji:RtkFlag="16" drone-dji:RtkStdLon="0.98881" drone-dji:RtkStdLat="1.32879" drone-dji:RtkStdHgt="2.44044" drone-dji:DewarpData="2023-07-05;1956.7399902,1938.9699707,-27.1740112,-24.1829834,-0.3740220,0.1189400,0.0033845,0.0033845,0.0656977" drone-dji:DewarpFlag="0"`.
Reading: camera straight down, looking up the image to 13.9° east of north; single-point position (16), sigma 1.33 m north, 0.99 m east, 2.44 m up; calibrated 2023-07-05, fx 1956.74, fy 1938.97, principal point 27.2 px left and 24.2 px above the image centre; not yet undistorted.
**Real**, fixed (`100_0005_0018.tif`, Phantom 4 RTK): `drone-dji:GpsLatitude="24.68027804" drone-dji:GpsLongtitude="120.95170160"` (the misspelt name), `RtkFlag="50"`, `RtkStdLon="0.00970"`, `RtkStdLat="0.00935"`, `RtkStdHgt="0.02382"`, `DewarpData=" 2018-09-07;3657.02...`: note the **blank before the date**.

Other makers:

| Maker | Namespace | Fields |
|---|---|---|
| senseFly, some Sony | `http://ns.sensefly.com/Camera/1.0/` | Roll, Pitch, Yaw; may be the aircraft's, not the camera's ([orthority source](https://raw.githubusercontent.com/leftfield-geospatial/orthority/main/orthority/exif.py)) |
| Pix4D schema, used by Parrot and others | `http://pix4d.com/camera/1.0/`, prefix `Camera` | Roll, Pitch, Yaw, GPSXYAccuracy, GPSZAccuracy, ModelType, PrincipalPoint, PerspectiveFocalLength, PerspectiveFocalLengthUnits, PerspectiveDistortion, FisheyePolynomial, FisheyeAffineMatrix ([Parrot list](https://developer.parrot.com/docs/pdraw/photo-metadata.html)) |
| Autel EVO II RTK | **DJI's own namespace** `http://www.dji.com/drone-dji/1.0/`, but prefix `drone` | DJI's names, with `GpsLongtitude`. Real (`MAX_0029.JPG`): `tiff:Make="Autel Robotics"`, `RtkFlag="50"`, `DewarpData=" 1970-01-01;0.000000000000,0.0..."` and optical centre 0: **zeros mean "no calibration"**, never use them |

### 5. Lost or ambiguous

- **The datum is that of the correction service.** DJI's FAQ says the positions need not be WGS 84; with a network RTK in NAD 83 they are NAD 83. The file does not say.
- Heights: ellipsoidal, barometric or above take-off, by model and firmware.
- P1 and MRK positions are of the camera centre (offset applied). For other models this is not stated.
- Correlations between the standard deviations are missing. RTK fixed says nothing about the base station's coordinates.
- Software that re-saves images often drops XMP.

### 6. Mapping

Image; GNSS position with covariance (diagonal, from RtkStd fields; keep RtkFlag); metadata (serial numbers, calibration). Gimbal angles: image orientation, weak a priori values.

### 7. Open readers

[ExifTool](https://github.com/exiftool/exiftool) (Perl, GPL-3.0 as listed on GitHub, very complete), [orthority](https://github.com/leftfield-geospatial/orthority) (Python, AGPL-3.0), [ODM](https://github.com/OpenDroneMap/ODM) (Python, AGPL-3.0).

### 8. Samples

**Tested** 2026-12-24 (size, start of SHA-256): from the su-fmi set, folder `16.07.2024/aerial`, `DJI_0010.JPG` (953 874, `d7b6d8a9d4f7`) and the last 77 249 bytes of `DJI_0011.TIF` (the TIFF directory and the XMP stand at the **end** of that 4.2 MB file: do not search only its start); from orthority `100_0005_0018.tif` (347 509, `5df94a5736e4`).
XMP position and sigmas equal the MRK line of photo 10. EXIF: 42° 39' 8.3111", 23° 32' 2.6633", altitude 717.484 with reference 0: EXIF calls that "above sea level", but it is the **ellipsoidal** height. EXIF carries no map datum here.
Yaw: from photo 15 to the next shot the drone moved 19.6 m on a bearing of 12.2°; its yaw was 13.7°.

Also GDAL's [`DJI_M3T.JPG`](https://github.com/OSGeo/gdal/tree/master/autotest/gdrivers/data/jpeg/dji) (1 245 184 bytes, first 65 536 read): Mavic 3T, taken without satellite reception.
**Pix4D CRS in XMP.** Two GDAL samples (`pix4d_xmp_crs_vertcs_ellipsoidal.jpg`, `..._orthometric.jpg`) hold, in `http://pix4d.com/camera/1.0/`, `Camera:HorizCS` = `EPSG:6318` and `Camera:VertCS` = `ellipsoidal` or `EPSG:6360`: the one place where an image states its datum and height type. DJI declares this namespace **without** the last slash; accept both.

- [su-fmi sunflower dataset](https://huggingface.co/datasets/su-fmi/sunflower-density-estimation-2024): DJI Phantom 4 Multispectral images with MRK files, CC-BY-4.0.
- [orthority tests/data](https://github.com/leftfield-geospatial/orthority/tree/main/tests/data): test images; one tested above.

### 9. Sources

Linked above, read 2026-12-24.

---

## DJI MRK, PPK and flight log files

**Verdict:** specified here and tested (`.MRK`, `PPKRAW.bin` as RTCM); partly specified (the other files beside it); closed (flight logs from version 13 without a DJI key)

### 1. Name, maker

DJI Phantom 4 RTK, P4 Multispectral, Zenmuse P1, Mavic 3 Enterprise. `*_Timestamp.MRK`, one per flight folder, beside the images. Autel EVO II RTK writes a file with the same columns ([forum post](https://autelpilots.com/threads/timestamp-mrk-fields.11174/)). Read by RTKLIB-based tools, Qinertia, Propeller.

### 2. Status

Columns published by DJI in the [P1 manual](https://dl.djicdn.com/downloads/Zenmuse_P1/20210510/Zenmuse_P1%20_User%20Manual_EN_v1.2_3.pdf) (page 23) and the [Enterprise FAQ](https://enterprise-insights.dji.com/blog/geospatial-solutions-faq). Free to read.

### 3. Container

ASCII, one line per photo, no header. **11 tab-separated fields** ([ph4rtk_ppk](https://raw.githubusercontent.com/sbonaime/ph4rtk_ppk/master/rinex_to_ppk.py) splits so); the 10th holds three numbers separated by comma and space. Splitting on any white space gives 13 tokens
([Propeller's converter](https://raw.githubusercontent.com/PropellerAero/propeller-ppk-spec/master/dji_to_propeller_ppk.py) does that). Values carry a suffix `,N` `,E` `,V` `,Lat` `,Lon` `,Ellh` `,Q`: **check the suffix**; tokens 1, 2, 3 and 10 to 12 have none and go by position. Trim blanks inside the fields. Negative numbers are written with a minus sign, as in `-10,N`; south and west are negative degrees. GPS week 0 began on 1980-01-06, weeks begin on Sunday at 0 h GPS time. Datum: that of the RTK service, not stated.

### 4. Record

| Token | Example | Class | Meaning |
|---|---|---|---|
| 1 | `10` | meta | photo number: the digits of the image name (10 = `DJI_0010.JPG`, 29 = `MAX_0029.JPG`). On the Phantom 4 Multispectral the last digit is the sensor: 0 the colour JPEG, 1 to 5 the band TIFFs, each with its own line |
| 2 | `208621.329853` | raw | exposure time, GPS seconds of week. The FAQ adds "UTC time"; the manual says GPS TOW. **It is GPS time**: photo 10 gives 09:57:01.33, the image's own clock 12:56:42 at UTC+3, 09:56:42 UTC; the difference is the 18 leap seconds and about 1 s of camera clock |
| 3 | `[2323]` | raw | GPS week |
| 4 | `39,N` | reduced | offset antenna phase centre to camera, north, **mm** |
| 5 | `12,E` | reduced | the same, east, mm |
| 6 | `159,V` | reduced | the same, vertical, mm, **positive down** |
| 7 | `42.65230866,Lat` | coordinate | latitude of the **camera**, degrees |
| 8 | `23.53407314,Lon` | coordinate | longitude, degrees |
| 9 | `717.485,Ellh` | coordinate | ellipsoidal height, m |
| 10-12 | `1.328788, 0.988809, 2.440440` | meta (quality) | standard deviations north, east, up, m |
| 13 | `16,Q` | meta | 0 none, 16 single, 34 float, 50 fixed; any other value: keep it, do not count it as fixed |

Tokens 10 to 12 describe the position in tokens 7 to 9 (the XMP of the image repeats both together). The classes raw, reduced, coordinate and meta are defined at the head of this file.

Example: real line, photo 10 of a Phantom 4 Multispectral flight, [su-fmi dataset](https://huggingface.co/datasets/su-fmi/sunflower-density-estimation-2024/blob/main/16.07.2024/aerial/100_Timestamp.MRK), CC-BY-4.0. It was flown without RTK (flag 16, sigmas of 1.0 to 2.4 m).

**Real line** (white space shown as it is, tabs between the 11 fields): `10⇥208621.329853⇥[2323]⇥    39,N⇥    12,E⇥   159,V⇥42.65230866,Lat⇥23.53407314,Lon⇥717.485,Ellh⇥1.328788, 0.988809, 2.440440⇥16,Q`. All 216 lines of the file have 11 tab fields and 13 tokens. With the multispectral camera each band has its own line, milliseconds apart and **not always in order of time** (photo 14 is later than 15).

**Documentation error:** the P1 manual names token 7 longitude and token 8 latitude. The labels in the real file and the FAQ show latitude first.

**PPK use.** The trajectory comes from the user's PPK program (e.g. a RTKLIB `.pos` file, family 2): time, antenna position, height. Bring it to GPS week and seconds (UTC + 18 s since 2017-01-01). Interpolate it at token 2, linearly between the two epochs on either side; with 5 Hz data at 10 m/s they lie 2 m apart; refuse gaps over 1 s. DJI prescribes no method. Then, with antenna latitude φ, longitude λ, ellipsoidal height h, and the offsets in m, n = token4/1000, e = token5/1000, d = token6/1000: camera φ = φ + n/(M + h), λ = λ + e/((ν + h) cos φ) (radians), height = h - d. M and ν are the ellipsoid's radii of curvature in the meridian and prime vertical ([math 01](../math/01-geodesy.md)). The offsets point to true north and east by the manual's wording (north, east): do not add them to grid coordinates without the convergence. The result is in the frame of the PPK base. The coordinates in tokens 7 to 9 already include the offset: do not add it to them.

**Files beside it:**

| File | Content |
|---|---|
| `*_PPKRAW.bin` | satellite observations and ephemerides in **RTCM 3.2**, 5 Hz on the P1 (P1 manual). Tested: starts with `D3`; the first 400 messages (68 328 bytes) follow each other without a gap, all CRCs right: 1075, 1085, 1095, 1125 (MSM5 of GPS, GLONASS, Galileo, BeiDou), 1006, ephemerides 1019, 1020, 1046, and 4011 (proprietary; skip) |
| `*_Rinex.obs` | RINEX 3.03 rover observations. Tested on the head of a real one: dual frequency (`C1C L1C ... C2W L2W`), antenna type **empty**, `ANTENNA: DELTA H/E/N` 0 0 0 |
| `*_EVENTLOG.bin` | begins with `AA 44 12 1C`, the sync bytes of a NovAtel binary log; content not decoded |
| `.nav` | RINEX navigation by its extension; not in the tested folder **[unverified]** |
| `.RTK`, `.RTB` | lidar payloads: main antenna data; base station RTCM (L2 manual) |

These map to raw GNSS epoch data and are decoded as in family 2.

**Flight logs.** `DJIFlightRecord_*.txt`, binary, versions 1 to 14. From version 13 encrypted; the keys come from DJI's web service with an API key. Reader: [dji-log-parser](https://github.com/lvauvillier/dji-log-parser) (Rust, MIT);
official: [FlightRecordParsingLib](https://github.com/dji-sdk/FlightRecordParsingLib), needs an App Key. About 10 records per second of position and attitude: useful for the record of a flight, not for surveying. Aircraft `.DAT` logs: layout **unknown** here.

### 5. Lost or ambiguous

Antenna type and pattern, camera attitude (the offset is already turned into N, E, down with it), correlations. Line count and image count differ if a photo failed: match by number, then by time.

### 6. Mapping

GNSS position with covariance (diagonal); time tag; offset as metadata of the image; observation files as raw GNSS epoch data.

### 7, 8. Readers and samples

[ph4rtk_ppk](https://github.com/sbonaime/ph4rtk_ppk) (Python), [propeller-ppk-spec](https://github.com/PropellerAero/propeller-ppk-spec) (Python); licences not checked. **Tested:** `100_Timestamp.MRK` (28 242, `2ecfc306e22d`), `100_PPKRAW.bin` (932 225, `3441ac6d9aa0`), first 6 001 bytes of `100_Rinex.obs`, all CC-BY-4.0. From the [Helenenschacht set](https://github.com/OpenDroneMap/odm_data_helenenschacht) (Autel EVO II RTK, GPL-3.0) `101FTASK_Timestamp.mrk` (23 654, `02124c391e3f`): 176 lines, all `50,Q`, sigmas 0.014, 0.014, 0.030 m; photo number and image name agree, and so do the positions in MRK and XMP. Samples: the su-fmi dataset, folders `10.07.2024/aerial` and `16.07.2024/aerial`.

### 9. Sources

Linked above, read 2026-12-24.

---

## World files

**Verdict:** specified here, tested

1. **Name, maker.** Esri. Beside the image: `.tfw` (TIFF), `.jgw` (JPEG), `.pgw` (PNG), `.gfw` (GIF), `.j2w` (JPEG 2000); or full extension + `w` (`.jpgw`); or `.wld`.
2. **Status.** Public convention ([Wikipedia](https://en.wikipedia.org/wiki/World_file), [GDAL](https://gdal.org/en/stable/drivers/raster/wld.html)).
3. **Container.** ASCII, six numbers, one per line. No CRS, no unit: look for a `.prj` or `.aux.xml` beside it.
4. **Record** (all **coordinate**). x counts columns to the right, y rows down, both from 0.

| Line | Name | Meaning | Real example (Wikipedia) |
|---|---|---|---|
| 1 | A | change of X per column | 32.0 |
| 2 | D | change of Y per column | 0.0 |
| 3 | B | change of X per row | 0.0 |
| 4 | E | change of Y per row, normally negative | -32.0 |
| 5 | C | X of the **centre** of the top left pixel | 691200.0 |
| 6 | F | Y of the centre of the top left pixel | 4576000.0 |

   X = A x + B y + C; Y = D x + E y + F. Note the order A, D, B, E. In the example, pixel (100, 50) has its centre at X 694400, Y 4574400.
   **Decimal commas and stray characters occur.** **Constructed** (test files of GDAL): `byte_nogeoref.tfw` holds `1,` `0,` `0,` `-1,` `100,` `200` (a comma after the number); `test.wld` holds `0.38` `-0,01` `0.01` `-0,38` `700000.50` `4287500,50` (decimal comma and point in one file). Reader rule: strip a trailing comma, take a comma inside a number as the decimal point.
5. **Lost or ambiguous.** CRS, unit. Some writers give the corner instead of the centre: half a pixel off.
6. **Mapping.** Image with affine georeference.
7. **Open readers.** GDAL (C++, MIT-style).
8. **Samples. Tested** (GDAL test suite, MIT): `byte_nogeoref.tfw` (21, `9474efff2bc1`), `test.wld` (144, `17704af32bac`), `byte_nogeoref.j2w` (21, `9474efff2bc1`).
9. **Sources.** Linked above, read 2026-12-24.

---

## GeoTIFF tags and keys

**Verdict:** the georeference is specified here and tested; pixel coding is not; full entry in family 3 ([OGC GeoTIFF 1.1](https://docs.ogc.org/is/19-008r4/19-008r4.html))

1. **Maker, versions.** OGC 19-008r4 (1.1); older GeoTIFF 1.0. `.tif`. Orthophotos and elevation models. 2. **Status.** Public, free to implement. 3. **Container.** TIFF: `II` little-endian or `MM` big-endian.
4. **Tags** (all **coordinate**):

| Tag | Name | Values |
|---|---|---|
| 33550 | ModelPixelScale | 3 doubles: sx, sy, sz |
| 33922 | ModelTiepoint | 6 doubles per point: i, j, k, X, Y, Z |
| 34264 | ModelTransformation | 16 doubles, row by row |
| 34735, 34736, 34737 | GeoKey directory, doubles, ASCII | as in LAS, 4.8 |

   With one tie point: X = Xt + (col - i) sx; Y = Yt - (row - j) sy. With tag 34264 (numbers a b c d / e f g h / ...): X = a col + b row + d; Y = e col + f row + h.
   **Real:** `byte.tif` and `byte_point.tif` both hold scale (60, 60, 0) and tie point (0, 0, 0, 440720, 3751320, 0). Key 1025 is 1 in the first and 2 in the second, so the corner of the image is (440720, 3751320) in the first and (440690, 3751350) in the second: 30 m apart. `geomatrix.tif` (rotated, key 1025 = 2): 1.5, -5, 0, 1841000 / -5, -1.5, 0, 1144000: corner (1841001.75, 1144003.25). GDAL's own tests expect exactly these corners.
5. **Ambiguous.** Key 1025 (OGC 19-008r4, 7.2.1): 1 = pixel is area (tie point at the corner), 2 = pixel is point (at the centre), 0 = undefined, 32767 = user-defined. Wrong handling shifts by half a pixel, and against a world file as well. 6. **Mapping.** Image or surface.
7. **Readers.** GDAL, libgeotiff. 8. **Samples. Tested** (GDAL test suite, MIT): `byte.tif` (736, `59ed6e9dd192`), `byte_point.tif` (686, `45d0f68b312e`), `geomatrix.tif` (730, `f5272110b8c9`). 9. **Sources.** Above, and [GDAL tiff_read.py](https://raw.githubusercontent.com/OSGeo/gdal/master/autotest/gcore/tiff_read.py), read 2026-12-24.

---

## DNG (Digital Negative)

**Verdict:** partly specified: metadata as TIFF, tested; decode pixels with a library

Adobe's raw image format, `.dng`, based on TIFF; DJI and others write it, Metashape reads it. Adobe publishes the specification; its page refused access (403), so its text was not read. The [Library of Congress](https://www.loc.gov/preservation/digital/formats/fdd/fdd000628.shtml) describes version 1.6 and quotes Adobe: the page is "a patent license granted by Adobe" to those who read or write compliant files. EXIF and XMP are read as in the drone entry; pixel data are **raw**, without lens correction applied; correction is
at most recorded as opcodes (tag 51022, big-endian whatever the file's byte order: count, then per item id, version, flags, size, data; id 1 WarpRectilinear, 3 FixVignetteRadial, from Adobe's [SDK header](https://android.googlesource.com/platform/external/dng_sdk/+/nougat-dev/source/dng_opcodes.h)).
**Tested:** `DJI_0220.DNG` of a Phantom 4 Pro ([raw.pixls.us](https://raw.pixls.us/data/DJI/FC6310/), public domain, 40 196 555 bytes, first 131 072 read): `II`; main directory = 160 x 120 preview, tag 50706 = 1.4.0.0, XMP in tag 700, EXIF 34665, GPS 34853; tag 330 points to the full image, 5472 x 3648, uncompressed, colour filter array (32803). **The first directory is the thumbnail: take the size from the sub-directory.** The XMP has the DJI pose fields but no DewarpData. The full image's directory carries tag 51022 with two items: id 3 (vignetting: 5 coefficients, centre 0.5, 0.5) and id 1 (warp for 3 colour planes, each 4 radial and 2 tangential coefficients, first 0.9986669, -0.2055052, 0.0556778, -0.0088053, 0, 0; centre 0.5, 0.5, relative to the image). So the stored pixels are **not** corrected. Lost: often no DewarpData; match with the JPEG of the same name. Mapping: image, metadata. Readers: ExifTool, LibRaw (not checked here).

---

## ECW and JPEG 2000

**Verdict:** ECW: pixels closed, use export GeoTIFF, but the georeference of version 2 files is laid out here from two files; JPEG 2000: georeference specified and tested, pixels through a library

| Point | ECW | JPEG 2000 |
|---|---|---|
| Maker, files | Hexagon (ERDAS), `.ecw` | ISO/IEC 15444, `.jp2`, `.j2k` |
| Status | proprietary; SDK 5.x: desktop decoding free, compression and server use licensed ([GDAL](https://gdal.org/en/stable/drivers/raster/ecw.html)) | public standard, sold; open implementations |
| Container | binary wavelet; layout unknown | binary boxes |
| Georeference (**coordinate**) | in the header | GeoJP2 box (a small GeoTIFF), GMLJP2 box, or `.j2w` ([GDAL](https://gdal.org/en/stable/drivers/raster/jp2openjpeg.html)). They can disagree: report which was used |
| Lost | lossy compression | lossy or lossless; axis order in GMLJP2 |
| Mapping | image | image |
| Readers | GDAL with the SDK | GDAL with [OpenJPEG](https://github.com/uclouvain/openjpeg) (BSD) |
| Samples (GDAL test suite) | `jrc.ecw` (71 937, `a7b88097ca5d`), `spif83.ecw` (21 879, `33ec3ad23a74`) | `byte.jp2` (10 247, `ef330c025133`), `gmljp2_epsg3035_easting_northing.jp2` (2 431, `37abaf357a9d`), `gmljp2_dtedsm_epsg_4326_axes.jp2` (7 485, `ab6ee040a673`) |

**ECW version 2 header, own observation** (no document; both files agree). Byte 0 `65`, byte 1 `02` = version; 6-9 width and 10-13 height, uint32 **big-endian**; 14-15 number of bands, uint16 big-endian; 24 unit code; from 25 four doubles **little-endian**: pixel size X, pixel size Y (negative), X and Y of the top left corner; from 57 text ended by 0: datum. The projection name stands further on, after bytes of unknown meaning.
**Real** (`spif83.ecw`): 519 x 512, 1 band, 195.5116973254697, -198.3241496491837, 6138559.557641864, 2274798.783667921, `NAD83`, `L2CAL6M`: equal to the numbers GDAL's test expects from Hexagon's library. `jrc.ecw`: 400 x 400, 3 bands, 16.5475, -16.5475, 467498.5, 5077883.2825, `RAW` (= no CRS).
**Trap:** the unit byte is 1 in both. `L2CAL6M` names a metric zone (California 6, false easting 2 000 000 m), but the easting 6 138 559 only fits US survey feet. Do not trust the unit; ask. Version 3 files are different: boxes as in JPEG 2000, brand `ecw `, `ECW3` (`stefan_full_rgba_ecwv3_meta.ecw`, size and position not laid out).

**JPEG 2000 georeference.** Boxes: uint32 big-endian length, 4 letters; length 1 = 64-bit length follows, 0 = to the end. (a) `uuid` box with `b14bf8bd-083d-4b43-a5ae-8cd7d5a6ce03`: a small GeoTIFF; read as above. Its image size is **1 x 1**: take the size from `ihdr` (height first, then width). **Real** (`byte.jp2`): scale 60, tie point 440720, 3751320, key 3072 = 26711. (b) `asoc` with `lbl ` = `gml.data`, in it `asoc` with `gml.root-instance` and an `xml ` box: `gml:RectifiedGrid` with `gml:pos` (origin, **centre** of the first pixel) and two `gml:offsetVector`, first per column, then per row, in the axis order of the CRS. **Real**, EPSG:3035: `<gml:pos>4895767.000000000000000 2296945.000000000000000</gml:pos>`, vectors `2 0` and `0 -2`: **easting first, although EPSG:3035 is defined northing first**; the file says so only in `gml:axisName`. **Real**, EPSG:4326: `<gml:pos>33.9962809917355 43.0037190082645</gml:pos>`, vectors `0 0.00827...` and `-0.00827... 0`: latitude first. So compare with `axisName` and the project area.


---

## Pix4D, Metashape and OpenDroneMap files

**Verdict:** partly specified (image geolocation, ODM, OpenSfM and Pix4D's open project format OPF here; Metashape and `.p4d` project files not laid out)

1. **Makers.** Pix4D (`.p4d`), Agisoft Metashape (`.psx` + `.files` folder, `.psz`), OpenDroneMap / OpenSfM.
2. **Status.** Documented in user help, not as specifications. ODM and OpenSfM are open source.
3. **Container.** Text files; Metashape's `.psx` only links to the archive in the `.files` folder ([manual 2.2](https://www.agisoft.com/pdf/metashape-pro_2_2_en.pdf)).
4. **Records:**

**Pix4D geolocation CSV** ([help](https://support.pix4d.com/hc/en-us/articles/202558539)), comma separated, no header:
`imagename, latitude, longitude, altitude [, omega, phi, kappa [, accuracy horizontal, accuracy vertical]]`. A second variant has **longitude before latitude**; for a projected CRS the order is X/easting, Y/northing, Z. Real line: `IMG_3165.JPG,46.2345612,6.5611445,539.931234`. The file does not say which variant it is.

**ODM `geo.txt`** ([docs](https://docs.opendronemap.org/geo/)): line 1 the CRS (`EPSG:4326` or a PROJ string); then `image x y [z] [yaw] [pitch] [roll] [horizontal accuracy] [vertical accuracy] [extras]`, x = longitude or easting. Angles in degrees, accuracies in metres.
Real line: `DJI_0028.JPG -91.9942096111111 46.84252125 198.609`.

**OpenSfM `reconstruction.json`** ([docs](https://opensfm.org/docs/dataset.html)), per shot: `camera` (id), `rotation` (angle-axis vector, 3 numbers), `translation` (3), `gps_position` (3). World to camera: x_cam = R X + t, centre = -R^T t (as ODM's `shots.py` computes it); coordinates are local to a reference point.
**ODM `shots.geojson`** ([source](https://raw.githubusercontent.com/OpenDroneMap/ODM/master/opendm/shots.py)): Point features with filename, camera, focal (ratio to the longer image side), width, height, capture_time, translation, rotation. **Trap:** here `translation` is the camera centre itself (normally in the projected CRS), not the t of `reconstruction.json`.

**Pix4D outputs** ([list](https://support.pix4d.com/hc/en-us/articles/202977149)): `..._calibrated_internal_camera_parameters.cam`, `..._wkt.prj` and others; columns not checked: **unknown** here.
**OPF, Open Photogrammetry Format** ([Pix4D](https://github.com/pix4d/opf-spec), version 1.0, CC BY 4.0, written by PIX4Dmatic): JSON files bound together by `project.opf` (`format`, `version`, `generator`, `items[]` with `type`, `resources[]` {`uri`, `format`}, `sources[]`). For survey work: `input_cameras` (a priori **coordinate** with `sigmas`, orientation `yaw_pitch_roll` or `omega_phi_kappa` in degrees with `sigmas_deg`, `height_above_takeoff_m`, ISO 8601 `time`, internals in pixels), `calibrated_cameras` (adjusted), `control_points` (next entry), `gps_bias`, `scene_reference_frame`, `point_cloud`. Yaw, pitch, roll refer to an image frame right-top-back and a navigation frame East-North-Down. **It says which values are measured and which adjusted, and carries uncertainties: the best form to ask of a Pix4D user.** **Real** (example of the specification): `"coordinates": [46.522838638888885, 6.549273638888889, 531.239990234375], "sigmas": [1.69, 1.69, 2.4]`: latitude, longitude, height; m.

**Metashape exports:** Agisoft XML, PATB, BINGO, Inpho, Blocks Exchange, Bundler and others. Its XML: attributes not checked, **unknown** here. Ask for Blocks Exchange XML or a CSV of the Reference pane.

   Classes: positions, rotations **coordinate** (adjusted or a priori, not marked which); focal length and distortion **reduced**; accuracies **meta**.
5. **Ambiguous.** Angle conventions. In Metashape, pitch 0 means looking **straight down**; DJI's gimbal pitch is -90 there. Add 90 degrees. Omega, phi, kappa differ in axis order between programs. The unit of distortion terms (pixels, focal lengths, image width) differs too.
6. **Mapping.** Image with pose; GNSS position with covariance (from accuracies).
7. **Readers.** [ODM](https://github.com/OpenDroneMap/ODM), [orthority](https://github.com/leftfield-geospatial/orthority) (both AGPL-3.0).
8. **Samples.** [ODMdata](https://github.com/OpenDroneMap/ODMdata) lists public image sets, each with its own terms.
9. **Sources.** Linked above, read 2026-12-24.

---

## Ground control point files for photogrammetry

**Verdict:** specified here and tested (ODM `gcp_list.txt`), specified (Pix4D OPF control points); convention only (others)

1-3. OpenDroneMap `gcp_list.txt` ([docs](https://docs.opendronemap.org/gcp/)): text, separated by spaces or tabs.
4. Line 1: CRS, as a PROJ string, `EPSG:n` or `WGS84 UTM 16N`. Then one line per **mark**, so a point is repeated for each image:

| Column | Class | Meaning |
|---|---|---|
| 1, 2, 3 | coordinate | X (easting), Y (northing), Z |
| 4, 5 | raw | image x, y in pixels, from the **top left corner, y downward** (proven, see 8) |
| 6 | meta | image file name |
| 7 and on | meta | extras, kept as text; by custom the point name |

Reader rules ([gcp.py](https://raw.githubusercontent.com/OpenDroneMap/ODM/master/opendm/gcp.py)): a byte order mark is dropped; lines starting with `#`, empty lines and lines with fewer than 6 fields are ignored; any white space separates, so an image name cannot hold a blank. With a geographic CRS the order is **longitude, latitude**. `WGS84 UTM 16N` = zone and hemisphere.

```text
+proj=utm +zone=10 +ellps=WGS84 +datum=WGS84 +units=m +no_defs
544256.7 5320919.9 5 3044 2622 IMG_0525.jpg
```

   Real excerpt: point at E 544256.7, N 5320919.9, Z 5, seen at pixel (3044, 2622) of IMG_0525.jpg.
   Coordinate-only lists: `label,X,Y,Z[,accuracies]` in Pix4D and Metashape, order chosen on import. ODM's own page heads a file `GCP Label,Northing,Easting,Elevation` while the first number (529356) is the **easting**: check against the project area.
   **Real**, international control (`gcp_michigan_feet_valid.txt`, whole file): `EPSG:2251` / `26607594.75468351 -26813.882366498266 563.1987598425 1331 350 DJI_0002.JPG`: Michigan Central in feet, height in feet too.
   **Real**, geographic (`gcp_list.txt` of the Helenenschacht set): `EPSG:4326` / `16.47592207⇥47.64350399⇥463.662⇥2501.095418408543⇥2452.0052112575277⇥MAX_0029.JPG⇥1`. The same point in the surveyor's list: header `Name;Easting;Northing;Elevation;Longitude;Latitude`, row `1;610852.39;5277733.59;463.662;16.47592207;47.64350399` (semicolons, byte order mark).

   **OPF control points** (JSON, `application/opf-input-control-points+json`, [specification](https://github.com/pix4d/opf-spec), CC BY 4.0): `gcps[]` with `id`, `geolocation` {`crs` {`definition`, `geoid_height`}, `coordinates` [3], `sigmas` [3]} (**coordinate** with uncertainty), `marks[]` {`camera_id`, `position_px` [x, y], `accuracy`} (**raw**), `is_checkpoint` (true = only for checking); `mtps[]` = manual tie points without coordinates. Pixel (0, 0) is the top left corner of the top left pixel. **Trap:** `coordinates` follow the axis order of the CRS: for EPSG:4326 latitude first, the reverse of ODM.
5. **Lost** (ODM file; OPF keeps them). Accuracy of the points, height type, checkpoint or control role.
6. **Mapping.** Control coordinate with uncertainty (ask for the uncertainty); image marks fit no neutral record except image metadata.
7-8. Reader: ODM [gcp.py](https://raw.githubusercontent.com/OpenDroneMap/ODM/master/opendm/gcp.py) (AGPL-3.0). **Tested** 2026-12-24 (size, start of SHA-256): [ODM tests/assets](https://github.com/OpenDroneMap/ODM/tree/master/tests/assets) `gcp_extras.txt` (240, `c8fcf793b49f`), `gcp_latlon_south.txt` (55, `787446443d11`), `gcp_latlon_valid.txt` (182, `33978f1e80bb`), `gcp_michigan_feet_valid.txt` (85, `333fff824a3e`), `gcp_utm_north_valid.txt` (225, `44600d5892f3`); Helenenschacht `gcp_list.txt` (2 952, `79af7a75181a`) and `latlon-easting_northing.csv` (335, `6011ccab0b98`). More sets: [ODMdata](https://github.com/OpenDroneMap/ODMdata).
   **Pixel origin.** Control point 1 is marked in images 29, 30 and 142. With the RTK camera positions, yaw 29.14° or 118.65°, a camera tilted 10° forward and the height above the point, the rule "y down from the top" gives one focal length from all three marks: 4038, 4112, 4133 pixels. Counting y upward gives contradictory values.
   OPF was read as a specification with its own examples, not tested on a project from Pix4D.
9. Read 2026-12-24.

---

## Index rows

| Format | Family | Maker | Text/binary | Specification status | Raw observations | Covariance/quality | Coordinate system | Open reader (licence) | Public samples (count) | Verdict |
|---|---|---|---|---|---|---|---|---|---|---|
| LAS 1.0-1.5 | 4 | ASPRS | binary | public | no (time, intensity only) | no | yes (GeoTIFF keys or WKT) | PDAL (BSD), las-rs (MIT) | 18 tested | specified here, tested |
| LAZ | 4 | rapidlasso | binary | public specification and open source, Apache 2.0 | no | no | as LAS | LASzip, laz-perf, laz-rs (Apache 2.0) | tested | partly specified (container here, tested; decoder by library) |
| COPC | 4 | Hobu | binary | public | no | no | WKT | PDAL (BSD) | 2 tested | specified here, tested (points need LAZ library) |
| E57 | 4 | ASTM | XML + binary | standard sold; open reference code | partly (spherical points, pose) | no | optional string | libE57Format (BSL-1.0), pye57 (MIT) | 8 tested | specified here, tested |
| PTX | 4 | Leica | text | not published; described openly | no (pose, grid) | no | no | PDAL (BSD) | 4 tested | specified here, tested (point order from one sample) |
| PTS | 4 | Leica | text | not published; described openly | no | no | no | PDAL (BSD) | 4 tested | specified here, tested |
| XYZ/TXT/CSV cloud | 4 | none | text | convention | no | no | no | PDAL (BSD) | 4+ | specified here |
| PLY | 4 | Stanford | text or binary | public | no | no | no | PDAL (BSD), trimesh (MIT) | 5 tested | specified here, tested |
| PCD | 4 | PCL | text or binary | public | no | no | no | PCL (BSD) | 7 tested | specified here, tested |
| RCP/RCS | 4 | Autodesk | binary | closed | no | unknown | unknown | PclIO (MIT), experimental, not run | 0 | closed: use export structured E57 from ReCap Pro |
| LGS/LGSx | 4 | Leica | binary | closed | unknown | unknown | unknown | PclIO (MIT), experimental, not run | 0 | closed: use export E57 (separate setups) or PTX |
| FLS/FWS | 4 | FARO | binary | closed; SDK ended 2022 | yes, not readable | unknown | unknown | PclIO (MIT), experimental, not run | 0 | closed: use export E57 from SCENE |
| ZFS/ZFPRJ | 4 | Zoller + Froehlich | binary | closed | yes, not readable | unknown | unknown | none | 0 | closed: use export E57 from LaserControl |
| RXP/RDBX | 4 | RIEGL | binary | closed; library for customers | yes, via library | unknown | unknown | PDAL plugin (BSD) + RIEGL library | 0 | closed: use export E57 or LAS |
| TZF/RWP/TDX | 4 | Trimble | binary | closed; X9 `.tzf` described by a third party | `.tzf`: range, two angles, tilt (third party) | unknown | unknown | trimble-tzf (Apache-2.0), X9 `.tzf` only, not run | 0 | closed: use export gridded E57 |
| Drone EXIF/XMP | 4 | DJI and others | XML in JPEG/TIFF | public in part | partly (position, attitude) | yes (RtkStd, RtkFlag) | no; Pix4D tags may name it | ExifTool (GPL-3.0) | 6 tested | specified here, tested (DJI, Autel); partly (others) |
| DJI .MRK | 4 | DJI | text | public | partly (time, offset) | yes (3 sigmas, flag) | no | ph4rtk_ppk | 2 tested | specified here, tested |
| DJI PPK .bin/.obs | 4 (see 2) | DJI | RTCM / RINEX | public in part | yes | as RINEX | no | RTKLIB, see family 2 | 1 of each tested | partly specified (RTCM and RINEX as in family 2, tested) |
| DJI flight log | 4 | DJI | binary | closed; reverse-engineered | no | no | no | dji-log-parser (MIT) | 0 | partly specified |
| World file | 4 | Esri | text | public convention | no | no | no | GDAL (MIT) | 3 tested | specified here, tested |
| GeoTIFF tags | 4 (see 3) | OGC | binary | public | no | no | yes | GDAL (MIT) | 3 tested | partly specified (georeference here, tested; full in family 3) |
| DNG | 4 | Adobe | binary | published, page refused access | no | no | no | ExifTool (GPL-3.0) | 1 tested (metadata) | partly specified |
| ECW | 4 | Hexagon | binary | closed; SDK | no | no | yes | GDAL + SDK | 2 tested (header) | closed: use export GeoTIFF (georeference of version 2 laid out) |
| JPEG 2000 | 4 | ISO/IEC | binary | standard sold | no | no | yes | OpenJPEG (BSD) | 3 tested (georeference) | partly specified (georeference here, tested) |
| Pix4D/Metashape/ODM files | 4 | several | text, XML, JSON | user help; OPF public (CC BY 4.0) | no | partly (accuracies) | partly | ODM (AGPL-3.0) | 1 collection; OPF examples | partly specified (OPF, geolocation, ODM here) |
| GCP files | 4 | several | text | public (ODM, Pix4D OPF) | image marks only | OPF: sigmas | yes (ODM) | ODM (AGPL-3.0) | 7 tested | specified here, tested (ODM) |

## Weak spots

1. **LAS 1.3** was described from laspy's source, the 1.4 text and real 1.3 files; the 1.3 document could not be had. Point formats 5, 8 and 9 and version 1.5 were not met in a file.
2. **E57** rests on the open implementation, not on the paid ASTM standard. Eight files were read, but none with spherical fields, row and column index, a rotated pose or image projections: test these before use (the libe57.org samples lead to a web page, not to the file).
3. **LAZ** needs a library: the arithmetic coder is published by the maker but not laid out here.
4. **PTX and PTS** have no maker specification. The point order of PTX rests on four neighbouring points of one file.
5. **Samples are small** (limit 1 MB a file). Big project files with many scans or tiles were not tried.
6. **Closed scan formats**: SDK licence texts of Autodesk, Z+F, RIEGL and Trimble were not found or not seen. Export menu names for LaserControl and RiSCAN PRO are unverified. The third-party readers (PclIO, trimble-tzf) were read about, not run, and nobody here checked their layouts on a file. The authors of trimble-tzf had also looked at the vendor's software: decide on that before using their findings in code.
7. **DJI**: settled on real files: yaw sense, GPS time in the MRK, camera position in MRK and XMP. Open: the exact NTRIP tag names, a P1 image, sign of roll, senseFly and Parrot samples.
8. **Pix4D `.cam` and Metashape XML** layouts are not given.
9. **DNG, ECW, JPEG 2000**: only metadata and georeference are laid out. The ECW header is an observation on two files of version 2.
10. **Licences** of sample files are mostly those of the repository that holds them; the origin of single files was not traced.
