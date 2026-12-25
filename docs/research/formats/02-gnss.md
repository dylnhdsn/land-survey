# Family 2: GNSS formats

Sources were read on 2026-12-24 unless a line says otherwise. A link marked "(not opened)" came back from a search
but was not opened. Statements that could not be checked say so in words; the tag "unverified" of the first version is used up.

## Reading conventions of this file

**Column numbers** are 1-based. **Fortran edit descriptors** are used because the specifications use them:

| Descriptor | Meaning for a reader |
|---|---|
| `A20` | 20 characters of text; trim both ends |
| `I6` | integer in 6 columns; blank means "not given" (treat as 0 only where the format says so) |
| `F14.3` | fixed point in 14 columns; if the point is written it governs, the `.3` only matters when it is missing |
| `E19.12`, `D19.12` | floating point in 19 columns; exponent letter may be `E`, `e`, `D` or `d` |
| `5X` | five columns to skip |
| `4(1X,I2)` | the group repeated four times |

Never split these files on white space. Adjacent fields touch when a value is negative
(`5.123456789012e-03-1.234567890123e-11`) and blank fields carry meaning.

**Excerpts.** "Real" = copied from a file; "invented" = written by hand after the columns of the entry, with numbers that belong to no station, satellite or product. All excerpts of files from the IGS, BKG and CelesTrak servers, of the IGS format texts and of the test data of georinex and RTKLIB (IONEX) were replaced by invented ones (see [CORRECTIONS](../CORRECTIONS.md)). The tests on real files that the entries report were made before that.

**Class of each field:** *raw* (measured by the receiver), *reduced* (computed or corrected), *coordinate*, *meta*.

### Rules that hold for every GNSS format

1. **Four different heights are all called "antenna height".** (a) vertical, marker to the antenna reference point (ARP);
   (b) slant, marker to a notch, bumper or ground plane edge; (c) vertical to the nominal phase centre (L1, or the
   ionosphere-free combination); (d) zero, because the height was already subtracted. The neutral model must store the
   value, the *method* (vertical/slant), the *measured-to point* and the antenna type. With R the horizontal radius from the
   antenna axis to the slant target and h0 the vertical distance of that target above the ARP:
   `vertical_ARP = sqrt(slant^2 - R^2) - h0`. R and h0 are per antenna model.
2. **Position reference point.** A coordinate may be of the marker, the ARP, or the phase centre. A format that does not
   say which is ambiguous by up to 2 m.
3. **Frame and epoch.** ITRF/IGS/WGS 84(G) coordinates move with the plates (centimetres a year); NAD 83(2011) is
   published at epoch 2010.00. A position without a frame *and* an epoch cannot be used at the centimetre level.
4. **Covariance has an axis system, an order and a unit.** Geocentric (X, Y, Z) or local (E, N, U or N, E, U); variances,
   standard deviations, correlations, or cofactors still to be scaled; upper or lower triangle. Rotation from ECEF to local,
   with latitude φ and longitude λ:

   ```
   [e]   [ -sinλ          cosλ         0    ] [dX]
   [n] = [ -sinφ·cosλ    -sinφ·sinλ    cosφ ] [dY]        C_enu = R · C_xyz · Rᵀ
   [u]   [  cosφ·cosλ     cosφ·sinλ    sinφ ] [dZ]
   ```
5. **Vector direction and end points.** "From" minus "to" or "to" minus "from"; marker to marker, or ARP to ARP.
6. **Time.** GPS time is ahead of UTC by the leap seconds (18 s since 2017-01-01). BeiDou time is 14 s behind GPS time.
   GLONASS tags in RINEX are UTC. NMEA is UTC.

---

## RINEX 2 (2.10, 2.11): observation, navigation, meteorological

**Verdict:** specified here

### 1. Name, maker, versions, extensions, who writes and reads it
Receiver Independent Exchange format, first proposed at the Astronomical Institute of the University of Bern; now kept by
the IGS/RTCM RINEX Committee. 2.10 and 2.11 are the versions met in the field; 2.11 (last edited 2012-06-26) was the last
official version 2. 2.20 was an unofficial version for spaceborne receivers
([RINEX 4.02, section 2](https://files.igs.org/pub/data/format/rinex_4.02.pdf) (read before its robots.txt was seen)). Nearly every receiver, office package and
CORS archive has written it, and every processor reads it.

File names `ssssdddf.yyt`: 4-character station, day of year, session (`0` = whole day, `a`..`x` = hour), 2-digit year, type:

| t | Content | Hatanaka form |
|---|---|---|
| `o` | observations | `d` |
| `n` | GPS navigation | |
| `g` | GLONASS navigation | |
| `h` | geostationary (SBAS payload) navigation | |
| `l` | reserved in 2.11 for Galileo navigation | |
| `m` | meteorological | |
| `b`, `c`, `s` | SBAS broadcast data, clock (separate definitions); summary (no standard) | |

High-rate files use `ssssdddhmm.yyo` (mm = 00, 15, 30, 45). Compressed files add `.Z`; since the
[addendum of 2020-07-06](https://files.igs.org/pub/data/format/Addendum-rinex211.pdf) (read before its robots.txt was seen) `.gz` is recommended. Old DOS names of compressed files:
`.yyY` (observations), `.yyE` (Hatanaka), `.yyX`, `.yyV`, `.yyU`, `.yyT` (navigation GPS, GLONASS, GEO, Galileo), `.yyW` (met).

**2.10 against 2.11** (both texts compared line by line on 2026-12-24):

| Item | 2.10 | 2.11 |
|---|---|---|
| Systems | `G R S T M`; `T` = Transit | `G R S E M`; Transit removed |
| Observation codes | `C1 P1 P2 L1 L2 D1 D2 S1 S2`, `T1 T2` (Transit, cycles) | adds `C2` (L2C), digits 5 to 8; no `T` |
| Default `WAVELENGTH FACT L1/2` | required | optional |
| Time system `GAL` | no | yes |
| GEO navigation, line 1 field 3 | message frame time, s of **day** | transmission time, s of GPS **week** |
| GEO navigation, line 4 field 4 | spare | IODN |
| GEO header | `CORR TO SYSTEM TIME` | `D-UTC A0,A1,T,W,S,U`; the old record is obsolete |
| Met codes | no `WD WS RI HI` | has them |

### 2. Status of the specification
Public, free: [rinex211.txt](https://files.igs.org/pub/data/format/rinex211.txt) (read before its robots.txt was seen),
[rinex210.txt](https://files.igs.org/pub/data/format/rinex210.txt). The documents state no restriction on writing a
reader. No patents or SDK are involved in reading a text file; none are mentioned.

### 3. Container
ASCII text. Header lines and observation lines are at most 80 characters; trailing blanks may be cut, so pad each line to 80 before slicing.
LF or CR LF. A header line holds data in columns 1-60 and its label in columns 61-80. The header ends with
`END OF HEADER`. Units: metres (pseudorange), whole cycles (phase), hertz (Doppler). Coordinates are geocentric X, Y, Z in metres.
The marker position is described as "WGS84", approximate, with no epoch. **No datum, geoid or projection is recorded, and none should be inferred.**

**What the observations are.** Time, code and phase are as the receiver measured them; atmosphere and satellite clocks are *not* corrected. Phase has the sign of the range (negative Doppler).
If the receiver clock offset dT was applied, it was applied to all three: t - dT, P - c·dT, φ - f·dT. In mixed GPS and GLONASS files the leap seconds must
already have been removed from the code (`P_GLO - c·leap` when the receiver runs on GPS time).

### 4. Records

**4.1 Observation header** (2.11 table A1). `*` = optional. Order is free, except that the version line is first, a
default wavelength line precedes satellite-specific ones, and `# OF SATELLITES` is followed by its `PRN / # OF OBS` lines.

| Label (61-80) | Columns and format | Meaning | Class |
|---|---|---|---|
| `RINEX VERSION / TYPE` | 1-9 `F9.2`; 21 `A1`; 41 `A1` | version; file type `O`; system: blank or `G` GPS, `R` GLONASS, `S` geostationary, `E` Galileo, `M` mixed | meta |
| `PGM / RUN BY / DATE` | `3A20` | program, agency, date | meta |
| `COMMENT` * | `A60` | free text; may hold converter notes about antenna height | meta |
| `MARKER NAME` | `A60` | station name | meta |
| `MARKER NUMBER` * | `A20` | station number (DOMES at IGS sites) | meta |
| `OBSERVER / AGENCY` | `A20,A40` | | meta |
| `REC # / TYPE / VERS` | `3A20` | receiver serial, type, firmware | meta |
| `ANT # / TYPE` | `2A20` | antenna serial (1-20), type (21-40; IGS name in 21-35, radome code in 37-40) | meta |
| `APPROX POSITION XYZ` | `3F14.4` | approximate marker position, m, geocentric | coordinate |
| `ANTENNA: DELTA H/E/N` | `3F14.4` | H: height of the *bottom surface of the antenna* above the marker; E, N: eccentricity of the antenna centre from the marker; m | raw (but see 5) |
| `WAVELENGTH FACT L1/2` * | `2I6`, `I6`, `7(3X,A1,I2)` | factor for L1, L2: 1 full cycle, 2 half cycle (squaring), 0 in L2 = single frequency; then a count and list of satellites it applies to, or zero/blank for the default | meta |
| `# / TYPES OF OBSERV` | `I6`, `9(4X,2A1)` | number of types, then type codes; continuation lines `6X,9(4X,2A1)` with the same label | meta |
| `INTERVAL` * | `F10.3` | seconds | meta |
| `TIME OF FIRST OBS` | `5I6,F13.7,5X,A3` | y, m, d, h, min, s; time system (49-51) `GPS`, `GLO` (= UTC) or `GAL`. Required in mixed files; default GPS for GPS-only, GLO for GLONASS-only | meta |
| `TIME OF LAST OBS` * | as above | | meta |
| `RCV CLOCK OFFS APPL` * | `I6` | 1 = epoch, code and phase are already corrected by the clock offset; 0 or absent = not | meta |
| `LEAP SECONDS` * | `I6` | since 1980-01-06 | meta |
| `# OF SATELLITES` * | `I6` | | meta |
| `PRN / # OF OBS` * | `3X,A1,I2,9I6`; continuation `6X,9I6` | observation count per type | meta |
| `END OF HEADER` | blank | | meta |

**Observation codes** are two characters: type + frequency.

| Type | Meaning | Unit | Class |
|---|---|---|---|
| `C` | pseudorange: GPS C/A (L1) or L2C (`C2`), GLONASS C/A, all Galileo | m | raw |
| `P` | pseudorange from P code, GPS and GLONASS | m | raw |
| `L` | carrier phase; grows with range | cycles | raw |
| `D` | Doppler; positive for an approaching satellite | Hz | raw |
| `S` | signal strength as the receiver gives it | receiver-dependent, usually dB-Hz | raw |

| Digit | GPS | GLONASS | Galileo | SBAS |
|---|---|---|---|---|
| 1 | L1 | G1 | E1 | L1 |
| 2 | L2 | G2 | | |
| 5 | L5 | | E5a | L5 |
| 6 | | | E6 | |
| 7 | | | E5b | |
| 8 | | | E5a+b | |

**4.2 Observation epochs** (table A2). Epoch line:

| Columns | Format | Meaning |
|---|---|---|
| 2-3, 5-6, 8-9, 11-12, 14-15 | `I2` each | year (80-99 = 19xx, 00-79 = 20xx), month, day, hour, minute |
| 16-26 | `F11.7` | second |
| 29 | `I1` | epoch flag |
| 30-32 | `I3` | number of satellites, or of special records that follow |
| 33-68 | `12(A1,I2)` | satellites; blank letter = GPS; `G 9` and `G09` both occur |
| 69-80 | `F12.9` | receiver clock offset, s, optional |

More than 12 satellites: continuation lines `32X,12(A1,I2)`.

| Flag | Meaning | What follows |
|---|---|---|
| 0 | normal | observation records |
| 1 | power failure since the previous epoch | observation records; break all phase arcs |
| 2 | antenna starts to move | n header-type records |
| 3 | new site occupation | n records, at least `MARKER NAME` |
| 4 | header information | n records |
| 5 | external event (time significant: camera exposure, event mark) | n records |
| 6 | cycle slip records | satellites listed; same layout as observations, slips in place of values |

For flags 2-5 the epoch fields may be blank. For flags 2-5 the count n is the number of lines, so n lines can always be *stepped over*; but **do not ignore them**: after
flags 2, 3 and 4 header records may follow, with a new marker, antenna height, wavelength factor or type list, and each value holds until it is changed. For flag 6 the count is the number of
satellites, and their records have the normal layout; do not store them as observations.

Observation records: for each satellite, in the order of the epoch line, one field per type in header order, five fields per 80-character line, as many lines as needed.

| Field columns | Format | Meaning | Class |
|---|---|---|---|
| 1-14, 17-30, 33-46, 49-62, 65-78 | `F14.3` | value; blank or 0.0 = missing | raw |
| 15, 31, 47, 63, 79 | `I1` | loss-of-lock indicator: bit 0 = lock lost, slip possible; bit 1 = wavelength factor opposite to the declared one, this epoch only; bit 2 = observed under anti-spoofing. Bits 0 and 1 for phase only | raw |
| 16, 32, 48, 64, 80 | `I1` | signal strength 1-9, 0 or blank unknown | raw |

Lines per satellite = ceil(number of types / 5), always, even if the last lines are blank. Phases too large for
`F14.3` are wrapped by 10^9 cycles and flagged in bit 0. A blank satellite letter means GPS in a pure GPS file (the only case that 2.11 allows); older pure GLONASS files leave it blank
too (table A13 of 2.11 still shows ` 2R01R21`), so take the letter of the version line.

**4.3 Navigation files.** Every value after the first line starts in column 4.

First line of each GPS record: satellite `I2` (1-2); year `I2.2` (4-5); month, day, hour, minute `I2` at 7-8, 10-11, 13-14, 16-17;
second `F5.1` (18-22); then three `D19.12` at 23-41, 42-60, 61-79. Lines 2-8: `3X,4D19.12` (4-22, 23-41, 42-60, 61-79). Exponents have two digits; the letter may be `E e D d`.

| Line | Field 1 | Field 2 | Field 3 | Field 4 |
|---|---|---|---|---|
| 1 | (sat, Toc) | clock bias s | clock drift s/s | drift rate s/s² |
| 2 | IODE | Crs m | Δn rad/s | M0 rad |
| 3 | Cuc rad | e | Cus rad | √A √m |
| 4 | Toe, s of GPS week | Cic rad | Ω0 rad | Cis rad |
| 5 | i0 rad | Crc m | ω rad | Ω̇ rad/s |
| 6 | IDOT rad/s | codes on L2 | GPS week of Toe (continuous) | L2 P data flag |
| 7 | SV accuracy m | SV health | TGD s | IODC |
| 8 | transmission time, s of week (may be negative) | fit interval, h (0 = unknown) | spare | spare |

GPS header records: `ION ALPHA` and `ION BETA` (`2X,4D12.4`, Klobuchar A0-A3, B0-B3), `DELTA-UTC: A0,A1,T,W`
(`3X,2D19.12,2I9`), `LEAP SECONDS` (`I6`), `COMMENT`, `END OF HEADER`.

GLONASS (`G` in column 21 of the version line) and geostationary (`H`) records have four lines with the same columns:

| Line | Field 1 | Field 2 | Field 3 | Field 4 |
|---|---|---|---|---|
| 1 | (slot or PRN-100, epoch) | GLONASS: -TauN s; GEO: aGf0 s | +GammaN; aGf1 | message frame time, s of UTC day; GEO: transmission time, s of GPS week |
| 2 | X km | Ẋ km/s | Ẍ km/s² | health, 0 = good |
| 3 | Y km | Ẏ | Ÿ | GLONASS: frequency number -7..+13; GEO: URA m |
| 4 | Z km | Ż | Z̈ | GLONASS: age of information, days; GEO: IODN |

GLONASS epochs are UTC (not Moscow time); geostationary epochs are GPS time. GLONASS header: `CORR TO SYSTEM TIME`
(`3I6,3X,D19.12`: y, m, d, -TauC). GEO header: `D-UTC A0,A1,T,W,S,U` (`2D19.12,I7,I5,1X,A5,1X,I2,2X`: A0 s, A1 s/s, second of week, GPS week, provider `EGNOS`/`WAAS`/`MSAS` or `Snn`, UTC id
1 NIST, 2 USNO, 3 SU, 4 BIPM, 5 Europe, 6 CRL, 0 unknown). Clock to UTC: GPS t_sv - af0 - af1·Δt - A0 - leap; GLONASS t_sv + TauN - GammaN·Δt + TauC, so the *stored* signs work as for GPS.
GEO health: bits 0-3 as in message type 17, bit 4 = that health is missing, bit 5 = URA index 15; URA 32767 m = index 15. The GEO transmission time is moved by ±604 800 s to the week of the epoch.
Trap: the GEO example of the 2.10 text (table A18) has X, Y, Z in **metres** (near `.4D+08`) although its table says km; check |r| ≈ 42 164 km.

All navigation values are class *reduced* (broadcast model parameters); no observations of the user's receiver are in them.

**4.4 Meteorological files.** Header: version line with `M`; `PGM / RUN BY / DATE`; `MARKER NAME`; `MARKER NUMBER`*;
`# / TYPES OF OBSERV` (`I6,9(4X,A2)`; continuation `6X,9(4X,A2)`); `SENSOR MOD/TYPE/ACC` (`A20,A20,6X,F7.1,4X,A2,1X`: model, type,
accuracy, code); `SENSOR POS XYZ/H` (`4F14.4,1X,A2,1X`: geocentric X, Y, Z, ellipsoidal height, code; required for the barometer).

| Code | Quantity | Unit | Class |
|---|---|---|---|
| PR | pressure at the sensor | mbar | raw |
| TD | dry temperature | °C | raw |
| HR | relative humidity | % | raw |
| ZW, ZD, ZT | wet, dry, total zenith delay | mm | reduced |
| WD, WS | wind azimuth (from), speed | deg, m/s | raw |
| RI | rain since last measurement | 0.1 mm | raw |
| HI | hail since last measurement | flag | raw |

Data line: `1X,I2.2,5(1X,I2)` (y, m, d, h, min, s; GPS time) then `F7.1` per type from column 19; eight values on the first line, continuation `4X,10F7.1`.

### Annotated excerpt (observation)
**Invented numbers**, header shortened; the layout is that of a RINEX 2.11 file with seven types:

```
     2.11           OBSERVATION DATA    M (MIXED)           RINEX VERSION / TYPE
0000                TESTANT 1       NONE                    ANT # / TYPE
   3912345.6789    512345.6712   5000123.4560               APPROX POSITION XYZ
         1.2340         0.0000         0.0000               ANTENNA: DELTA H/E/N
     7    L1    L2    P1    P2    C1    S1    S2            # / TYPES OF OBSERV
  2021     8     9     0     0    0.0000000     GPS         TIME OF FIRST OBS
     1                                                      RCV CLOCK OFFS APPL
                                                            END OF HEADER
 21  8  9  0  0  0.0000000  0 14G09R04G17R21G 5R13G30G12R06G26G02G19-0.012340000
                                G07S20
 114215640.73107  88999236.26815  21734512.306 8  21734519.842 6  21734508.915 7
        47.000          39.000  
 116482903.51708                                                  21807345.129 7
        52.000  
```

Reading it: 7 types, so two lines per satellite. Epoch 2021-08-09 00:00:00 GPS time, flag 0, 14 satellites (12 on the epoch
line, 2 on the continuation), clock offset -0.01234 s, already applied (`RCV CLOCK OFFS APPL` = 1). First satellite G09:
L1 = 114215640.731 cycles, LLI 0, strength 7; L2 = 88999236.268, LLI 1 (lock lost, slip possible), strength 5; P1 = 21734512.306 m, LLI blank, strength 8;
P2 = 21734519.842, strength 6; C1 = 21734508.915, strength 7; S1 = 47.000; S2 = 39.000. Second satellite R04 has no L2, P1 or P2. The other 12 satellites are left out.
The file `demo.10o` of the program gLAB (see 8) writes the time system in columns 48-50 instead of 49-51: read columns 44-60 and trim.
**Navigation files of gLAB are shifted too** (formats finding 11): in `demo.10n` the line `DELTA-UTC: A0,A1,T,W` stands one column off. Read by columns, A1 loses the last digit of its exponent (D-12 becomes D-1) and still looks like a number. Note: the code of `crates/formats` does not split this line at blanks; it refuses the value (`unreadable-field`), as it does in all formats for a number that crosses the border of its field.

### 5. What is lost or ambiguous
- **Antenna height.** The field is defined vertical to the bottom of the antenna, but converters have written the slant height, the
  height to the phase centre, or 0 with the true value only in a comment. Nothing in the file shows which. Ask, or compare with the field log.
- **Antenna type** may be the maker's own name instead of the IGS name, the radome may be missing, and column 37 may be shifted. Without an exact IGS name no
  ANTEX model can be chosen; the error in height reaches centimetres.
- `P2` can be true P code, Z-tracking, or cross-correlation; the tracking mode is lost. `C2` and `P2` differ by satellite code biases (nanoseconds: P1 - C1 of G01 is 0.956 ns in the CODE file below).
- BeiDou, QZSS and NavIC have no codes in 2.11. Some makers write "2.12" or private codes. Treat those as dialects, not as the standard.
- Quarter-cycle alignment between L2C and L2W phase is not declared in version 2.
- Kinematic files hold several sites, separated only by flags 2 and 3; the antenna height may change in an event record.
- Navigation: a health value above 32 means bits 18-22 are stored, 1 means they are not; "fit interval" is in hours but some writers store the flag.
- Year: the observation line has a two-digit year; combine with `TIME OF FIRST OBS`.

### 6. Mapping to the neutral model
| Record | Becomes |
|---|---|
| epoch + observation fields | raw GNSS epoch data |
| flags 2, 3 + `MARKER NAME` | occupation boundaries (static/kinematic), each with its own antenna height |
| flag 5 | event mark (time-tagged event; needs a "time event" type that the neutral list lacks) |
| `APPROX POSITION XYZ` | point, quality "approximate"; never a control coordinate |
| `ANT #`, `ANTENNA: DELTA`, `REC #` | metadata: instrument, serial, antenna height with method "vertical to ARP (declared)" |
| navigation records | broadcast ephemeris (auxiliary; not in the neutral list) |
| met records | metadata: weather, time series |

### 7. Open readers and writers
[RTKLIB](https://github.com/tomojitakasu/RTKLIB/tree/rtklib_2.4.3) (C, BSD 2-clause, original quiet since 2024; reads and writes 2.x and 3.x observation and navigation, no met),
[rtklibexplorer/RTKLIB](https://github.com/rtklibexplorer/RTKLIB) (fork, active in December 2026),
[georinex](https://github.com/geospace-code/georinex) (Python, MIT, active in 2026; reads 2, 3, 4),
[nav-solutions/rinex](https://github.com/nav-solutions/rinex) (Rust, MPL-2.0, active),
[GNSSTk](https://github.com/SGL-UT/gnsstk) (C++, active; LGPL-3.0, licence file read 2026-12-24),
[GFZRNX](https://gnss.gfz.de/services/gfzrnx) (GFZ; binary tool to check, edit and convert; licence terms not read).

### 8. Public sample files
- [georinex test data](https://github.com/geospace-code/georinex/tree/main/src/georinex/tests/data) (MIT repository): `demo.10o`, `demo.10n`, `ab422100.18n`, `p1462100.18g`, `14601736.18o` (2.x), plus deliberately damaged files.
- [RTKLIB test data](https://github.com/tomojitakasu/RTKLIB/tree/rtklib_2.4.3/test/data): `rinex/07590920.05o`, `30400920.05o` with `.05n`, a short Japanese baseline (repository BSD 2-clause; origin of the data not stated).
- [NOAA CORS Network on AWS](https://registry.opendata.aws/noaa-ncn/): the daily archive; "open to the public and can be used as desired", attribution requested. Files `https://noaa-cors-pds.s3.amazonaws.com/rinex/YYYY/DDD/ssss/ssssDDD0.YYd.gz`
  (listing read 2026-12-24; still RINEX 2 names in 2026). The older address `geodesy.noaa.gov/corsdata/` no longer serves data since 2026-11-01 ([NGS data page](https://geodesy.noaa.gov/CORS/data.shtml)).

**Tested on 2026-12-24** with a throwaway script written from the tables above (every satellite list, line count and field position had to fit to the end of the file):

| File | Bytes | SHA-256 | Result |
|---|---|---|---|
| georinex `p1462100.18g` (GLONASS nav.) | 49 663 | `9e439a28e027c70ab8e0a4ff9ed9d1c2feb330cbc4b6252100ee66f8460bdbec` | 154 records of 4 lines; orbit radius 25 442 to 25 576 km |
| georinex `14601736.18n` (GPS nav.) | 5 192 | `e9dbf92894f56a6f3664518f768242ffc58a70bd6d96cdd13be7d905a30cf903` | 7 records of 8 lines; semi-major axis 26 559.5 to 26 561.5 km, week 2006, Toe = Toc |
| georinex `demo.10o` (2.11, mixed) | 6 878 | `b91455641e925e3a1884413fec3ccb83e0f99154815816d578b559f9af689013` | 7 types, 2 epochs, 22 satellites with values; codes 20 307 to 37 200 km (SBAS) |
| georinex `14601736.18o` (2.11, mixed) | 7 386 | `1ed2928a0ceca1addb02e6cb6e54a7f262dddc3af198d2be2caf0d06605f1fe8` | 3 epochs, 38 satellite records, flags 2 (twice) and 3 with their lines; codes 19 500 to 25 816 km |
| RTKLIB `07590920.05o` (2.10, GPS) | 68 266 | `8474af556633e9c03293a8fb1e2c1f55180b42336b17574a84fda06eb6a02f9e` | 120 epochs, 948 satellite records, 3 events of flag 4; codes 20 311 to 26 490 km |

### 9. Sources
[rinex211.txt](https://files.igs.org/pub/data/format/rinex211.txt) (read before its robots.txt was seen), [rinex210.txt](https://files.igs.org/pub/data/format/rinex210.txt),
[RINEX 4.02](https://files.igs.org/pub/data/format/rinex_4.02.pdf), the sample file and project pages linked above; read 2026-12-24.

---

## RINEX 3 (3.00 to 3.05)

**Verdict:** specified here

### 1. Name, maker, versions, extensions, who writes and reads it
Same keeper as RINEX 2. Versions: 3.00 (2007), 3.01 (2009), 3.02 (2013), 3.03 (2015), 3.04 (2018), 3.05 (December 2020, last of the
series). Extension `.rnx`, or the short RINEX 2 names; Hatanaka form `.crx`. Written by all current receivers and office suites.

Long file name (from 3.02):
`XXXXMRCCC_S_YYYYDDDHHMM_LLU_FFU_TT.rnx[.gz]`, e.g. `ALGO00CAN_R_20121601000_01H_01S_MO.rnx`.

| Part | Meaning |
|---|---|
| `XXXXMRCCC` | 4-character site, monument number, receiver number, ISO country code; industry may put a project name here |
| `S` | source: `R` receiver, `S` data stream, `U` unknown |
| `YYYYDDDHHMM` | nominal start: year, day of year, hour, minute, in the time system of the file |
| `LLU` | length: `M` minutes, `H` hours, `D` days, `Y` years, `U` unspecified |
| `FFU` | interval (observation and meteorological files, not navigation): `C` 100 Hz units, `Z` Hz, `S`, `M`, `H`, `D`, `U` |
| `TT` | `MO` mixed observation, `MN` mixed navigation, `MM` meteorological; first letter may be a single system `G R E J C I S` |

### 2. Status of the specification
Public, free, no stated restriction: [3.05](https://files.igs.org/pub/data/format/rinex305.pdf) (read before its robots.txt was seen),
[3.04](https://files.igs.org/pub/data/format/rinex304.pdf), [3.03](https://files.igs.org/pub/data/format/rinex303.pdf),
[3.02](https://files.igs.org/pub/data/format/rinex302.pdf), [3.00](https://files.igs.org/pub/data/format/rinex300.pdf).

### 3. Container
As RINEX 2 (ASCII, label in columns 61-80 of header lines), with these differences: observation lines have **no length limit**, one line per satellite;
each epoch starts with `>`; years have four digits; observation codes have three characters and are listed per constellation.

Satellite identifier `snn`: `G` GPS, `R` GLONASS (slot), `E` Galileo, `C` BeiDou, `J` QZSS (`J01` = PRN 193 for the standard signals, 183 for L1S, 203 for L6E; so nn = PRN - 192 for the standard signals), `I` NavIC,
`S` SBAS (PRN - 100). Read `G 9` as `G09`.

**Differences between the versions** (texts of 3.00 to 3.05 compared by search, 3.05 read in full, 2026-12-24):

| Version | What a reader notices |
|---|---|
| 3.00 | no `SYS / PHASE SHIFT`: phases are **not** aligned; systems `G R E S` only |
| 3.01 | phases must be aligned; label spelled `SYS / PHASE SHIFTS`; Compass (`C`) and GPS L1C added |
| 3.02 | label `SYS / PHASE SHIFT`; `GLONASS SLOT / FRQ #` becomes required; `GLONASS COD/PHS/BIS` is new and required; QZSS added; BeiDou (called Compass in 3.01) with B1 as band **1**; long file names |
| 3.03 | NavIC added; B1 back to band 2; fit interval settled (GPS hours, QZSS flag); `LEAP SECONDS`, `TIME SYSTEM CORR` and `IONOSPHERIC CORR` get their present fields; GLONASS bias may be blank |
| 3.04 | new GLONASS, QZSS II and BDS-3 codes; `GPGA` renamed `GAGP` |
| 3.05 | GLONASS navigation record has a fifth line; B1A, B3A; the type `I` (model ionosphere delay in cycles, code `In` + blank, present in 3.00 to 3.04) is removed |

### 4. Records

**4.1 Observation header.** Same labels as RINEX 2 where the name is the same, apart from the changes below; this table has every label but `COMMENT` (columns 1-60 free text, anywhere, also between epochs after flag 4). `*` optional.

| Label (61-80) | Format | Meaning | Class |
|---|---|---|---|
| `RINEX VERSION / TYPE` | `F9.2,11X,A1,19X,A1,19X` | version; `O`; `G R E J C I S M` | meta |
| `PGM / RUN BY / DATE` | `3A20` | date is `yyyymmdd hhmmss zone`, zone `UTC` or `LCL` | meta |
| `MARKER NAME`, `MARKER NUMBER`* | `A60`, `A20` | | meta |
| `MARKER TYPE` | `A20` | `GEODETIC`, `NON_GEODETIC`, `NON_PHYSICAL`, `SPACEBORNE`, `AIRBORNE`, `WATER_CRAFT`, `GROUND_CRAFT`, `FIXED_BUOY`, `FLOATING_BUOY`, `FLOATING_ICE`, `GLACIER`, `BALLISTIC`, `ANIMAL`, `HUMAN`. Anything but the first two means a moving receiver. The record is required for all but the first two; users may add own words | meta |
| `OBSERVER / AGENCY` | `A20,A40` | | meta |
| `REC # / TYPE / VERS`, `ANT # / TYPE` | `3A20`, `2A20` | | meta |
| `APPROX POSITION XYZ` | `3F14.4` | marker, geocentric, m, ITRF recommended; optional when moving | coordinate |
| `ANTENNA: DELTA H/E/N` | `3F14.4` | **ARP above the marker, vertical**; east and north eccentricity of the ARP, m | raw |
| `ANTENNA: DELTA X/Y/Z`* | `3F14.4` | ARP in the body frame of a vehicle, m | raw |
| `ANTENNA: PHASECENTER`* | `A1,1X,A3,F9.4,2F14.4` | system, observation code, mean phase centre from the ARP: north/east/up (fixed) or X/Y/Z (vehicle), m | meta |
| `ANTENNA: B.SIGHT XYZ`* | `3F14.4` | unit vector of the antenna axis: body frame, or left-handed N/E/U if tilted and fixed | meta |
| `ANTENNA: ZERODIR AZI`* | `F14.4` | azimuth of the antenna's zero (north) mark, degrees | raw |
| `ANTENNA: ZERODIR XYZ`*, `CENTER OF MASS: XYZ`* | `3F14.4` | unit vector of the zero direction (body frame, or left-handed N/E/U if tilted and fixed); centre of mass of the vehicle in the body frame, m | meta |
| `SYS / # / OBS TYPES` | `A1,2X,I3,13(1X,A3)`; continuation `6X,13(1X,A3)` | system, count, codes; repeated per system | meta |
| `SIGNAL STRENGTH UNIT`* | `A20` | `DBHZ` | meta |
| `INTERVAL`* | `F10.3` | s | meta |
| `TIME OF FIRST OBS`, `TIME OF LAST OBS`* | `5I6,F13.7,5X,A3` | time system `GPS GLO GAL QZS BDT IRN`; required in mixed files | meta |
| `RCV CLOCK OFFS APPL`* | `I6` | 1 = already applied to epoch, code and phase | meta |
| `SYS / DCBS APPLIED`* | `A1,1X,A17,1X,A40` | system, program, source: differential code biases already applied | meta |
| `SYS / PCVS APPLIED`* | `A1,1X,A17,1X,A40` | **phase centre variations already applied**: do not apply ANTEX again | meta |
| `SYS / SCALE FACTOR`* | `A1,1X,I4,2X,I2,12(1X,A3)`; continuation `10X,12(1X,A3)` | divide stored values by 1, 10, 100 or 1000; count 0 or blank = all types | meta |
| `SYS / PHASE SHIFT` | `A1,1X,A3,1X,F8.5,2X,I2.2,10(1X,A3)`; continuation `18X,10(1X,A3)` | cycles that **were added**: φ_file = φ_original + Δφ. Do not add them again; subtract only to restore the original. Then count and list of satellites (none = all). Zero = the receiver had already aligned them; code given and rest blank = reference signal; all blank = alignment **unknown**. Mandatory in 3.01-3.05 | meta |
| `GLONASS SLOT / FRQ #` | `I3,1X,8(A1,I2.2,1X,I2,1X)`; continuation `4X,...` | slot and frequency number -7..+6, needed to convert GLONASS cycles to metres | meta |
| `GLONASS COD/PHS/BIS` | `4(1X,A3,1X,F8.3)` | code-phase bias for C1C, C1P, C2C, C2P, m; **already applied**: φ_file = φ_observed + bias/λ. Zeros = aligned by the receiver; blank = unknown | meta |
| `LEAP SECONDS`* | `4I6,A3` | current; future or past; week of the change; day (1-7 for GPS, 0-6 for BeiDou), the day *before* the change; `GPS` (blank = GPS, since 1980) or `BDT` (since 2006, so 4 where GPS has 18) | meta |
| `# OF SATELLITES`*, `PRN / # OF OBS`* | `I6`; `3X,A1,I2.2,9I6`, continuation `6X,9I6` | | meta |
| `END OF HEADER` | | | meta |

**Observation code** `tna`: type `t` (`C` pseudorange m, `L` phase cycles, `D` Doppler Hz, `S` strength, `X` receiver channel; all *raw*), band `n`, attribute `a` (tracking).
Type `X` has a blank attribute and packs up to five two-digit channel numbers into the `F14.3` field (`0910.000` = channels 9 and 10).

| System | Band n = frequency MHz | Allowed attributes |
|---|---|---|
| GPS `G` | 1 = 1575.42 | `C S L X P W Y M N`, `R` (from 4.01); no `C1N` |
| | 2 = 1227.60 | `C D S L X P W Y M N`, `R` (from 4.01); no `C2N` |
| | 5 = 1176.45 | `I Q X` |
| GLONASS `R` | 1 = 1602 + k·9/16 (k = frequency number from `GLONASS SLOT / FRQ #`) | `C P` |
| | 4 = 1600.995 (G1a) | `A B X` |
| | 2 = 1246 + k·7/16 | `C P` |
| | 6 = 1248.06 (G2a) | `A B X` |
| | 3 = 1202.025 | `I Q X` |
| Galileo `E` | 1 = 1575.42 | `A B C X Z` |
| | 5 = 1176.45 (E5a), 7 = 1207.140 (E5b), 8 = 1191.795 (E5) | `I Q X` |
| | 6 = 1278.75 | `A B C X Z` |
| BeiDou `C` | 2 = 1561.098 (B1I) | `I Q X` |
| | 1 = 1575.42 (B1C; B1A) | `D P X`; `S L Z` |
| | 5 = 1176.45 (B2a) | `D P X` |
| | 7 = 1207.140 (B2I on BDS-2; B2b on BDS-3) | `I Q X`; `D P Z` |
| | 8 = 1191.795 (B2a+b) | `D P X` |
| | 6 = 1268.52 (B3I; B3A) | `I Q X`; `D P Z` |
| QZSS `J` | 1 = 1575.42 | `C E S L X Z` |
| | 2 = 1227.60 | `S L X` |
| | 5 = 1176.45 | `I Q X D P Z` |
| | 6 = 1278.75 | `S L X E Z` |
| NavIC `I` | 5 = 1176.45, 9 = 2492.028 (S) | `A B C X` |
| | 1 = 1575.42 (4.01 on) | `D P X` |
| SBAS `S` | 1 = 1575.42; 5 = 1176.45 | `C`; `I Q X` |

Tables 14-20 of [3.05](https://files.igs.org/pub/data/format/rinex305.pdf) (read before its robots.txt was seen) and 10-16 of
[4.02](https://files.igs.org/pub/data/format/rinex_4.02.pdf). What the attribute says: `C` C/A code (or Galileo pilot), `W` Z-tracking of encrypted P,
`P` P code (or pilot), `L`/`S`/`X` L2C long, medium, both. Wavelength = 299 792 458 / f.

**Version trap: BeiDou B1.** 1561.098 MHz is `C2I` in 3.01 and from 3.03 on, but `C1I` in 3.02. In a 3.02 file read both `1I 1Q 1X` and `2I 2Q 2X` as band 2 (note to table 19 of 3.05).
Do not carry this rule to later files: there `C1X` is B1C at 1575.42 MHz.

**Phase alignment** (table A23 of 3.05): Δφ in cycles added to the signal as the satellite sends it, so that all phases of a band agree with the reference signal.

| System, band | Reference | Δφ of the others |
|---|---|---|
| GPS 1 | `L1C` | `S L X P W N`: +1/4 |
| GPS 2 | `L2P` | `W N D` none; `C` none for blocks II to IIR, -1/4 for IIR-M, IIF, III; `S L X`: -1/4 |
| GPS 5 | `L5I` | `Q`: -1/4; `X` aligned to I |
| GLONASS 1, 2 | `L1C`, `L2C` | `P`: +1/4 |
| GLONASS 3, 4, 6 | `L3I`, `L4A`, `L6A` | `L3Q L3X` aligned to I; the others none |
| Galileo 1 | `L1B` | `C`: +1/2; `X` aligned to B |
| Galileo 5, 7, 8 | `I` | `Q`: -1/4; `X` aligned to I |
| Galileo 6 | `L6B` | `C`: -1/2; `X` aligned to B |
| QZSS 1 | `L1C` | `S L X`: +1/4 (block I: `S` none, `L` +1/4) |
| QZSS 2, 6 | `L2S`, `L6S` | none |
| QZSS 5 | `L5I`; `L5D` | `Q`, `P`: -1/4; `X`, `Z` aligned |
| BeiDou | `L2I L1D L1S L5D L7I L7D L8D L6I L6D` | `L7Q`: -1/4; all others aligned to the reference |
| NavIC | `L5A`, `L9A` | `C` none; `X` aligned to A; `B` restricted |

**4.2 Epoch line** (table A3)

| Columns | Format | Meaning |
|---|---|---|
| 1 | `>` | epoch start |
| 3-6, 8-9, 11-12, 14-15, 17-18 | `I4`, `I2.2` | year, month, day, hour, minute |
| 19-29 | `F11.7` | second |
| 32 | `I1` | flag, see below |
| 33-35 | `I3` | number of satellites or records |
| 42-56 | `F15.12` | receiver clock offset dT, s, optional: receiver time minus true time. True time = time tag - dT, range - c·dT, phase - f·dT, all three or none; if `RCV CLOCK OFFS APPL` = 1 this has been done already |

*Epoch flag.* 0 = data; 1 = data, and the power failed since the previous epoch (treat all phases as slipped). For 2 to 5 columns 33-35 count the **records** that follow, not satellites, and the time may be blank for 2, 3 and 4: 2 = antenna starts to move; 3 = new site (end of moving), at least `MARKER NAME` follows; 4 = header lines follow, which replace the header values from here on; 5 = external event, the time is that of the event. 6 = cycle slip records follow, laid out as observations, with the detected and repaired slips in place of the values (LLI and strength blank): not new observations, skip them.

Observation line: `A1,I2.2` (1-3), then per type `F14.3,I1,I1`. Type number j (from 1) occupies columns 4+16(j-1) to 17+16(j-1), with
LLI in 18+16(j-1) and strength in 19+16(j-1). Trailing blank fields may be cut. A blank LLI means 0 or not known, a blank strength not given.
LLI: bit 0 lost lock (slip possible), bit 1 half-cycle ambiguity possible (this epoch only), bit 2 BOC tracking of an MBOC signal. Note that bits 1 and 2 changed meaning from RINEX 2.
Strength digit = min(max(int(dBHz/6),1),9). Software that cannot handle half cycles must drop a phase with bit 1 set.
Two epochs with the same time tag are not allowed (events excepted), and epochs are in order of time.

**4.3 Navigation header** (table A5): version line with `N`, `PGM / RUN BY / DATE`, `COMMENT`*, and

| Label | Format | Meaning |
|---|---|---|
| `IONOSPHERIC CORR`* | `A4,1X,4E12.4,1X,A1,1X,I2` | type `GAL` (ai0-ai2), `GPSA/GPSB`, `QZSA/QZSB`, `BDSA/BDSB`, `IRNA/IRNB` (α, β); hour letter A-X and satellite, both required for BDS |
| `TIME SYSTEM CORR`* | `A4,1X,D17.10,D16.9,1X,I6,1X,I4,1X,A5,1X,I2,1X` | type; a0 s; a1 s/s; reference seconds of week; week; source satellite; UTC id. Types `GPUT GLUT GAUT BDUT QZUT IRUT SBUT GLGP GAGP QZGP IRGP`. `GPGA` before 3.04 is the same value and sign as `GAGP` |
| `LEAP SECONDS`* | `4I6,A3` | as above |

**4.4 Navigation records.** First line `A1,I2.2` (1-3), year `I4` (5-8), month, day, hour, minute, second `I2.2` at 10-11, 13-14, 16-17, 19-20, 22-23,
then three `E19.12` at 24-42, 43-61, 62-80. Following lines `4X,4E19.12`: 5-23, 24-42, 43-61, 62-80.
In RINEX 3 there is no message label; one record type exists per system. The contents are the *legacy* messages tabled in the RINEX 4 entry below:

| System | Lines in total | Content table in the next entry |
|---|---|---|
| `G` | 8 | GPS LNAV |
| `E` | 8 | Galileo INAV/FNAV (data source bits tell which) |
| `R` | 4 up to 3.04, **5 from 3.05** | GLONASS FDMA |
| `J` | 8 | QZSS LNAV |
| `C` | 8 | BeiDou D1/D2 |
| `S` | 4 | SBAS |
| `I` | 8 | NavIC LNAV |

Robust rule: a new record starts whenever column 1 is not blank; all lines with a blank first column belong to the current record.
Do not count lines by version, because writers mix them.

**4.5 Meteorological file:** as RINEX 2, but the data line begins `1X,I4.4,5(1X,I2)` (year 2-5; second ends in column 20), values `F7.1` from column 21, continuation `4X,10F7.1`.

### Annotated excerpts
**Invented numbers**, observation; three header lines have the wrong columns that the program gLAB writes (explained below); one satellite line, cut after four fields:

```
     3.05           OBSERVATION DATA    M (MIXED)           RINEX VERSION / TYPE
         1.2340         0.0000         0.0000               ANTENNA: DELTA H/E/N
G    8 C1C C1W C2W C2X L1C L2W S1C S2W                      SYS / # / OBS TYPES
  2021     8     9     0     0     0.0000000     GPS        TIME OF FIRST OBS
  4 R02  3R08 -1R14  0R21 -6                                GLONASS SLOT / FRQ #
> 2021 08 09 00 10 30.0000000  0 12      -0.000271828183
G07  22345678.901 8                  22345676.543 8  22345675.321 7
```

Epoch 2021-08-09 00:10:30 GPS time, flag 0, 12 satellites, clock offset -0.000271828183 s. G07: C1C = 22345678.901 m, strength 8;
C1W blank (missing); C2W = 22345676.543; C2X = 22345675.321. The antenna is 1.2340 m above the marker. The slot line reads R02 +3, R08 -1, R14 0, R21 -6. When a file has `RCV CLOCK OFFS APPL` = 1, the clock offset has already been applied to time, code and phase. The gLAB file `obs3.05gage.19o` spells one label `SYS / PHASE SHIFTS` (plural), an old form that readers must accept.

**Files of gLAB break the columns.** Three of the lines above are laid out as gLAB writes them and do not fit the formats of the table: in `ANTENNA: DELTA H/E/N` the fields are 15 wide, not 14; in `TIME OF FIRST OBS` seconds and time system stand one column to the right; in `GLONASS SLOT / FRQ #` the groups are 6 wide, not 7. All three files in our samples that were written by the program **gLAB** have the wide antenna fields and the shifted seconds (`demo.10o`, which is RINEX 2, `obs3.01gage.10o`, `obs3.05gage.19o`), the narrow slot groups are in both that have the line, and the shifted time system only in the last; the five by `sbf2rin`, `cnvtToRINEX`, `teqc` and the Canadian server do not. Read by columns, the height loses its last digit, east and north become unreadable text, the time system becomes ` GP`, and frequency numbers are **lost or wrong, perhaps without an error**. So read these labels twice, by columns and as below; if the two differ, use the second and warn:

- `ANTENNA: DELTA ...` and `TIME OF FIRST OBS`: split columns 1-60 at blanks (3 numbers; 6 numbers and the time system). This is the only exception to the rule never to split at white space.
- `GLONASS SLOT / FRQ #`: **do not split at blanks**, the groups touch each other. Search columns 5-60 of all lines with this label for the pattern `R(\d\d) +([+-]?\d)`: slot, frequency number. Their count must equal the number in columns 1-3 of the first line; if not, refuse the GLONASS phases.

**Two more lines of gLAB** (formats finding 12): in `obs3.01gage.10o` the clock offset of the second epoch stands one column too far left, so that its field holds the number without the minus sign; in both RINEX 3 files of gLAB the numbers of `ANTENNA: PHASECENTER` are too wide as well. Note: the code of `crates/formats` refuses these values (`unreadable-field`) and keeps the epoch and its observations.

Tested on all eight observation files: the pattern finds every pair (24, 4, 8, 3 and 4 in the five files with the line) and gives the same as the columns in the three files that keep the format. Correct lines, for comparison (the first of three slot lines; **invented numbers**):

```
        1.2340        0.0000        0.0000                  ANTENNA: DELTA H/E/N
  2021     8     9     0     0    0.0000000     GPS         TIME OF FIRST OBS
 24 R01  3 R02 -2 R03  5 R04 -7 R05  0 R06  6 R07 -1 R08  4 GLONASS SLOT / FRQ #
```

**Invented numbers**, navigation, in the layout of a 3.04 broadcast file:

```
GPSA   1.2345e-08 -6.7890e-09 -5.4321e-08  1.0987e-07       IONOSPHERIC CORR
GAGP  1.8626451492E-09-1.234567890E-15 172800 2249          TIME SYSTEM CORR
    18                  GPS                                 LEAP SECONDS
                                                            END OF HEADER
E09 2023 02 14 00 00 00-3.217845678901E-04-7.105427357601E-12 0.000000000000E+00
     6.600000000000E+01-4.368750000000E+01 3.021554430513E-09-1.234567890123E+00
    -1.918524503708E-06 2.345678901234E-04 7.450580596924E-06 5.440612345678E+03
     1.728000000000E+05 3.456789012345E-08 2.109876543211E+00-5.432109876543E-08
     9.612345678901E-01 1.876562500000E+02-5.432109876543E-01-5.612733791207E-09
     1.246480532201E-10 2.580000000000E+02 2.249000000000E+03 0.000000000000E+00
     3.120000000000E+00 0.000000000000E+00-1.164153218269E-09 0.000000000000E+00
     1.734650000000E+05 0.000000000000E+00 0.000000000000E+00 0.000000000000E+00
```

Galileo E09, Toc 2023-02-14 00:00:00 GST. Data source 258 = binary 1 0000 0010: bit 1 (F/NAV) and bit 8 (clock for E5a,E1). Week 2249, SISA 3.12 m, health 0,
BGD E5a/E1 -1.16e-9 s, BGD E5b/E1 0 (not valid for F/NAV). One satellite can stand several times in a file for the same Toc: `BRDC00IGS_R_20201360000_01D_MN.rnx` holds E24 **four** times (sources 258, 513, 516 and 517; the last is I/NAV of E1 and E5b merged) (was "three times", corrected from formats finding 10). Key records by satellite, Toc *and* message type.

### 5. What is lost or ambiguous
- Height method and antenna name problems as in RINEX 2. The text says ARP, vertical; nothing enforces it.
- `SYS / PCVS APPLIED` and `SYS / DCBS APPLIED` are the only flags for applied corrections. Receiver-side multipath mitigation and smoothing are not flagged.
- `SYS / SCALE FACTOR` is easy to miss: phase would be wrong by 10 or more times.
- Phase alignment: if the shift record is absent in a 3.x file, L2C and L2W may differ by a quarter cycle. Do not mix tracking modes in one double difference without checking.
- BeiDou week counts from 2006-01-01 (GPS week - 1356) in navigation records; Galileo week is aligned to the GPS week.
- Galileo: F/NAV and I/NAV records with the same issue of data, and several of one kind, are normal. With I/NAV the E1B and E5b health bits and both group delays are valid; with F/NAV only E5a health and BGD E5a/E1. The rest is 0 and to be ignored.
- GLONASS 3.05 line 5: the status bits P4, P and the URAI hold only when M = 01; bit 0 of the health flags only when bit 1 is set; unknown group delay is `.999999999999E+09`, unknown URAI 15.
- Raw files hold nonsense values: `CEDA00USA..._MO.rnx` has Galileo codes from 2 547 to 67 000 km. A range check (about 19 000 to 42 000 km) belongs in the reader.
- NavIC and QZSS "fit interval": hours for GPS, a flag for QZSS (cleared up in 3.03; older files mix both).
- Unknown transmission time is `.999999999999E+09`.

### 6. Mapping
As RINEX 2. In addition: `MARKER TYPE` decides static or moving; `ANTENNA: ZERODIR AZI` maps to antenna orientation (metadata of the station setup).

### 7. Open readers and writers
Those of RINEX 2 (RTKLIB, its fork, georinex, nav-solutions/rinex, GNSSTk, GFZRNX).

### 8. Public sample files
[georinex test data](https://github.com/geospace-code/georinex/tree/main/src/georinex/tests/data) (MIT repository): `obs3.05gage.19o`, `obs3.01gage.10o`, `BRDC00IGS_R_20201360000_01D_MN.rnx`,
`CEDA00USA_R_20182100000_23H_15S_MO.rnx.gz`, `demo_nav3.17n`, `galileo3.15n`, `qzss_nav3.14n`. NOAA's CORS archive on AWS holds RINEX 2 names only in the folders opened (2010, 2026).

**Tested on 2026-12-24** by a throwaway script from the tables above (all lines used, none left over):

| File | Bytes | SHA-256 | Result |
|---|---|---|---|
| `obs3.05gage.19o` (3.05; G R E C S) | 16 383 | `206756b8d14426d1a3cb02a92ad5684f77a2f39101cbe8875be17da15bfffb1a` | 2 epochs, 20 satellites; uses every optional header record of the table |
| `obs3.01gage.10o` (3.01; G R S) | 7 209 | `b3fe193593ee0584bdea9faf2b0c8406d181779fcaa39646b5684c9e2be31377` | 2 epochs, 22 satellites; label `SYS / PHASE SHIFTS` |
| `CEDA00USA_R_20182100000_23H_15S_MO.rnx.gz` (3.03; R E) | 536 254 | `781d445832492015533e3b7aaac435568d80da26f38b3528fb1a07f2a451556b` | 4 675 epochs, 14 849 satellite lines |
| `BRDC00IGS_R_20201360000_01D_MN.rnx` (3.04; E) | 11 914 | `5e79e517c845479c55bb109e95e1d7ed41d6a02de381c53d633abf819b6b0e63` | 4 records of 8 lines, a = 29 600 km |
| `qzss_nav3.14n` (3.03; J) | 918 | `dc0c6b453fb55447254eb26fd52bb70adae2ac33ffd0106b9c497afc29c1724f` | 1 record, a = 42 158 km |
| `spare_filled_nav3.rnx` (3.03; G R E) | 5 051 | `c773c63fa415fafab117d515d5a2bc400f7ddb2598b442d97c209c937d13452a` | 8, 4 and 8 lines per record; spare fields hold numbers, so ignore them |

From [BKG's IGS archive](https://igs.bkg.bund.de/root_ftp/IGS/obs/2026/300/) (read before its robots.txt was seen) (no login; no licence line seen):

| File | Bytes | SHA-256 | Result |
|---|---|---|---|
| `ALBH00CAN_R_20263000000_01D_MN.rnx.gz` (3.03) | 187 544 | `b76d01b906fa51208e1bb9bccd9fc0bbdbd92354760aa5886cbb69f0824965bd` | 931 Galileo, 212 GPS (8 lines), 450 GLONASS (**4** lines); orbit sizes right |
| `ASCG00SHN_R_20263000000_01D_CN.rnx.gz` (3.04) | 41 795 | `c2487262d2bb76478cee94a529e25e59c0b56586d1a37294f64e5f2afa440b6e` | 273 BeiDou, 8 lines, a = 27 906 km; week 1086 = GPS 2442 - 1356; spare fields blank |
| `CIBG00IDN_R_20263000000_01D_IN.rnx.gz` (3.04) | 23 572 | `f3af6c4ad41c2e869e18e27efe7d62158d45cc4b4d3512b5bc71b10dfb1eb266` | 165 NavIC, 8 lines, a = 42 163 to 42 166 km |

SBAS and the five-line GLONASS record were tested in the RINEX 4 file (next entry); their RINEX 3 tables A10 and A16 were compared with the text.

### 9. Sources
The specification PDFs linked above (3.05 read in full; 3.00 to 3.04 searched for differences), the release notes of [3.03](https://files.igs.org/pub/data/format/rinex303-release-notes.pdf) (read before its robots.txt was seen) and
[3.04](https://files.igs.org/pub/data/format/rinex304-release-notes.pdf), and the sample files; read 2026-12-24.

---

## RINEX 4 (4.00, 4.01, 4.02)

**Verdict:** specified here (observation, navigation with every record type, meteorological)

### 1. Name, versions, use
IGS/RTCM RINEX Committee. 4.00 (December 2021), 4.01 (July 2023), 4.02 (October 2024; editorial update 1 September 2025: this is the latest published). Written by
newer receivers and by IGS merged broadcast files. The reason for version 4 is the navigation file: several messages per satellite, each labelled.

### 2. Status
Public, free: [4.02](https://files.igs.org/pub/data/format/rinex_4.02.pdf) (read before its robots.txt was seen), [4.01](https://files.igs.org/pub/data/format/rinex_4.01.pdf), [4.00](https://files.igs.org/pub/data/format/rinex_4.00.pdf).

### 3. Container
As RINEX 3.

### 4. Records

**4.0 Versions** (change lists of 4.01 and 4.02):

| Version | What a reader notices |
|---|---|
| 4.00 | the `>` record headers in navigation files |
| 4.01 | GPS attribute `R`, NavIC L1 codes; the message type field is `A4` (4.00 printed `A2` in places). BeiDou CNV records are repeated only for a new Toc, so t_op and SISAI may differ between two files |
| 4.02 | subtype field; `L1NV`, `L1OC`, `L3OC`, `LXOC`; CNAV and CNV2 flags; picosecond digits in the observation epoch; `S` allowed in STO; `UTC(BIPM)` removed |

**4.1 Observation files** are RINEX 3 observation files with these changes:

- New optional header lines, each `A60`: `DOI`, `LICENSE OF USE`, `STATION INFORMATION` (link to site log or GeodesyML).
- `SYS / PHASE SHIFT` and `GLONASS COD/PHS/BIS` are optional, deprecated, and to be **ignored**: phases must already be aligned.
- `LEAP SECONDS` allows only `GPS` as identifier.
- 4.02 epoch line: columns 58-62 (`1X,I5.5` after the clock offset) hold five more digits of the second (the total is then in picoseconds): t = sec + digits·10⁻¹².
- Extra codes as marked in the code table above.

**4.2 Navigation header:** `RINEX VERSION / TYPE`, `PGM / RUN BY / DATE`, `REC # / TYPE / VERS`*, `COMMENT`*, `MERGED FILE`* (`I9`, number of files), `DOI`*, `LICENSE OF USE`*,
`STATION INFORMATION`*, `LEAP SECONDS` (now required, `4I6,A3`), `END OF HEADER`. The ionosphere and time-system lines have moved into the body.

**4.3 Record header line:**

| Columns | Format | Content |
|---|---|---|
| 1 | `>` | new record |
| 3-5 | `A3` | `EPH` orbit and clock, `STO` system time offset, `EOP` earth orientation, `ION` ionosphere |
| 7-9 | `A3` | satellite, or only the system letter for STO/EOP/ION |
| 11-14 | `A4` | message type (table below) |
| 16-19 | `A4` | subtype, 4.02: `WIDE`, `JAPN` (QZSS CNVX ION), `KLOB`, `NEQN` (NavIC L1NV ION); else blank |

| Record | System: allowed message types |
|---|---|
| `EPH` | G: `LNAV CNAV CNV2`; R: `FDMA L1OC L3OC`; E: `INAV FNAV`; J: `LNAV CNAV CNV2`; C: `D1 D2 CNV1 CNV2 CNV3`; I: `LNAV L1NV`; S: `SBAS` |
| `STO`, `EOP`, `ION` | `LNAV` (G, J, I), `FDMA`, `LXOC` (R), `IFNV` (E), `D1D2` (C), `CNVX` (G, J, C), `SBAS`, `L1NV` (I) |

A reader that does not know a type skips to the next `>`.

**No separate Toe:** for GPS and QZSS CNAV and CNV2 the file gives only the epoch of line 0, and Toe **is** that epoch (IS-GPS-200, IS-GPS-800); line 3 field 1 is t_op, the time of the prediction. Using t_op as Toe is an error of hours.
For these messages A = (√A0)² + Ȧ·t_k and Δn = Δn0 + ½·Δṅ0·t_k. √A0 is already the full root, not a difference to a reference value.

**4.4 EPH layouts.** Column positions as in RINEX 3: first line satellite, Toc, three values; then `4X,4E19.12`. "-" = spare or blank.
Line 0 is `clock bias a0 s | drift a1 s/s | drift rate a2 s/s²` for every type except where stated. "Orbit block" is common to all Kepler messages:

| Line | Field 1 | Field 2 | Field 3 | Field 4 |
|---|---|---|---|---|
| 1 | *A1* | Crs m | Δn (or Δn0) rad/s | M0 rad |
| 2 | Cuc rad | e | Cus rad | √A (or √A0) √m |
| 3 | *A3* | Cic rad | Ω0 rad | Cis rad |
| 4 | i0 rad | Crc m | ω rad | Ω̇ rad/s |

| Message | A1 | A3 |
|---|---|---|
| GPS, QZSS LNAV | IODE | Toe, s of week |
| Galileo INAV/FNAV | IODnav | Toe, s of GAL week |
| BeiDou D1/D2 | AODE | Toe, s of BDT week |
| NavIC LNAV | IODEC | Toe, s of week |
| GPS, QZSS CNAV and CNV2 | Ȧ m/s | top s |
| BeiDou CNV1, CNV2, CNV3 | Ȧ m/s | Toe, s of BDT week |
| NavIC L1NV | Ȧ m/s | IODEC |

Lines 5 and up:

| Message (lines incl. line 0) | Line | Field 1 | Field 2 | Field 3 | Field 4 |
|---|---|---|---|---|---|
| **GPS LNAV** (8) | 5 | IDOT rad/s | codes on L2 | GPS week of Toe | L2 P flag |
| | 6 | SV accuracy m | health | TGD s | IODC |
| | 7 | t_tm s | fit interval h | | |
| **QZSS LNAV** (8) | 5 | IDOT | status flags | GPS week | L2P flag = 1 |
| | 6 | accuracy m | health | TGD s (blank = do not use) | IODC |
| | 7 | t_tm s | fit flag 0 / 1 | | |
| **Galileo INAV, FNAV** (8) | 5 | IDOT | data source bits | GAL week (aligned to GPS week) | - |
| | 6 | SISA m (-1 = none) | health bits | BGD E5a/E1 s | BGD E5b/E1 s |
| | 7 | t_tm s | | | |
| **BeiDou D1, D2** (8) | 5 | IDOT | - | BDT week | - |
| | 6 | accuracy m | SatH1 | TGD1 B1/B3 s | TGD2 B2/B3 s |
| | 7 | t_tm s | AODC | | |
| **NavIC LNAV** (8) | 5 | IDOT | - | week (counted from 1980) | - |
| | 6 | URA m | health (0 both good, 1 S bad, 2 L5 bad, 3 both bad) | TGD s | - |
| | 7 | t_tm s | | | |
| **GPS CNAV, QZSS CNAV** (9) | 5 | IDOT | Δṅ0 rad/s² | URAI_NED0 | URAI_NED1 |
| | 6 | URAI_ED | health | TGD s | URAI_NED2 |
| | 7 | ISC_L1CA s | ISC_L2C s | ISC_L5I5 s | ISC_L5Q5 s |
| | 8 | t_tm s | wn_op | flags (4.02, optional) | |
| **GPS CNV2, QZSS CNV2** (10) | 5-7 | as CNAV | | | |
| | 8 | ISC_L1Cd s | ISC_L1Cp s | | |
| | 9 | t_tm s | wn_op | flags (4.02, optional) | |
| **BeiDou CNV1** (10) | 5 | IDOT | Δṅ0 | satellite type 1 GEO, 2 IGSO, 3 MEO | top s |
| | 6 | SISAI_oe | SISAI_ocb | SISAI_oc1 | SISAI_oc2 |
| | 7 | ISC_B1Cd s | - | TGD_B1Cp s | TGD_B2ap s |
| | 8 | SISMAI | health | integrity flags (3 bits) | IODC |
| | 9 | t_tm s | - | - | IODE |
| **BeiDou CNV2** (10) | 5, 6 | as CNV1 | | | |
| | 7 | - | ISC_B2ad s | TGD_B1Cp s | TGD_B2ap s |
| | 8 | SISMAI | health | integrity flags (6 bits) | IODC |
| | 9 | t_tm s | - | - | IODE |
| **BeiDou CNV3** (9) | 5, 6 | as CNV1 | | | |
| | 7 | SISMAI | health | integrity flags (3 bits) | TGD_B2bI s |
| | 8 | t_tm s | | | |
| **NavIC L1NV** (9) | 5 | IDOT | Δṅ0 | - | RSF flag |
| | 6 | URAI | L1 health | TGD L1P-L5 s (RSF 0) | TGD S-L5 s (RSF 1) |
| | 7 | ISC_S s (RSF 0) | ISC_L1D s (RSF 0) | ISC_L1P s (RSF 1) | ISC_L1D s (RSF 1) |
| | 8 | t_tm s | | | |

State-vector messages:

| Message (lines) | Line | Field 1 | Field 2 | Field 3 | Field 4 |
|---|---|---|---|---|---|
| **GLONASS FDMA** (5) | 0 | -TauN s | +GammaN | frame time, s of UTC week | |
| | 1 | X km | Ẋ km/s | Ẍ km/s² | health 0 = good |
| | 2 | Y | Ẏ | Ÿ | frequency number |
| | 3 | Z | Ż | Z̈ | age, days |
| | 4 | status flags (9 bits) | L1/L2 group delay s | URAI (15 = unknown) | health flags (3 bits) |
| **GLONASS L1OC, L3OC** (9) | 0 | -TauN s | +GammaN | Beta s/s² | |
| | 1 | X km | Ẋ | Ẍ | signal health |
| | 2 | Y | Ẏ | Ÿ | data validity, 0 = valid |
| | 3 | Z | Ż | Z̈ | L1OC: TGD_L2OCp s; L3OC: ISC_L3OCp s |
| | 4 | satellite type M | source flags | AODE d | AODC d |
| | 5 | attitude flag | Tin s of day | Tau1 s | Tau2 s |
| | 6 | yaw angle rad | sign flag | rate rad/s | acceleration rad/s² |
| | 7 | max rate rad/s | X phase centre m | Y m | Z m |
| | 8 | URAI_orb | URAI_clk | - | t_tm s |
| **SBAS** (4) | 0 | aGf0 s | aGf1 | t_tm, s of GPS week | |
| | 1 | X km | Ẋ | Ẍ | health |
| | 2 | Y | Ẏ | Ÿ | URA m (32767 = index 15) |
| | 3 | Z | Ż | Z̈ | IODN |

Bit fields: round the number to an integer first.
*Galileo data source:* bit 0 I/NAV E1-B, 1 F/NAV E5a-I, 2 I/NAV E5b-I, 8 clock for E5a/E1, 9 clock for E5b/E1.
*Galileo health:* bit 0 E1B DVS, 1-2 E1B HS, 3 E5a DVS, 4-5 E5a HS, 6 E5b DVS, 7-8 E5b HS.
*GLONASS status flags:* bits 7-8 M (type), 6 P4, 5 P3, 4 P2, 2-3 P1, 0-1 P.
*CNAV flags:* bit 0 integrity status, 1 L2C phasing (QZSS: ephemeris status), 2 alert. *CNV2 flags:* GPS only bit 0; QZSS bits 0 and 1.
*BeiDou integrity flags:* CNV1 and CNV3 bit 2 DIF, 1 SIF, 0 AIF; CNV2 bits 5-3 the same for B2a, bits 2-0 for B1C. Health 0 good, 1 bad or in test.
*GLONASS L1OC, L3OC source flags:* bits 0-1 RT, 2-3 RE. Attitude flag 1 = rate-limited yaw turn.
QZSS: a blank TGD or ISC means "do not use", not zero.
SV accuracy in metres from index N: N ≤ 6 → 2^(1+N/2); N ≥ 7 → 2^(N-2); 8192 = own risk.
Time: Toc is in the time of the system (GLONASS: UTC); t_tm refers to the week of Toc and may be negative.

**4.5 STO, EOP, ION layouts.** Line 0 starts with the epoch at the same columns as an EPH line (`4X,I4,5(1X,I2.2)`: 5-8, 10-11, 13-14, 16-17, 19-20, 22-23).

| Record | Line | Content |
|---|---|---|
| **STO** | 0 | reference epoch; columns 25-42 offset label (`GPUT`, `GAUT`, `BDUT`, `GLUT`, `QZUT`, `IRUT`, `SBUT`, `GAGP`, `GLGP`, `BDGP`, `IRGP`...: first system minus second, `UT` = UTC); 44-61 SBAS name (`WAAS`, `EGNOS`...); 63-80 UTC id (`UTC(USNO)`, `UTC(SU)`, `UTCGAL`, `UTC(NTSC)`, `UTC(NICT)`, `UTC(NPLI)`, `UTCIRN`, `UTC(OP)`, `UTC(NIST)`) |
| | 1 | t_tm s, A0 s, A1 s/s, A2 s/s² (fraction of a second only; leap seconds are in the header) |
| **EOP** | 0 | epoch; xp arcsec, ẋp arcsec/day, ẍp arcsec/day² |
| | 1 | spare; yp, ẏp, ÿp |
| | 2 | t_tm s; ΔUT1 s, rate s/day, s/day² (UT1-UTC, or UT1-GPST if larger than 1 s) |
| **ION** Klobuchar (G `LNAV CNVX`, J, C `D1D2`, I `LNAV`) | 0 | transmit time; α0, α1, α2 |
| | 1 | α3, β0, β1, β2 |
| | 2 | β3 (α: s, s/semicircle, ...; β likewise) |
| **ION** NeQuick-G (E `IFNV`) | 0 | transmit time; ai0, ai1, ai2 (sfu, sfu/deg, sfu/deg²) |
| | 1 | region disturbance flags, bit 4 = region 1 ... bit 0 = region 5 |
| **ION** BDGIM (C `CNVX`) | 0, 1, 2 | transmit time; α1-α3; α4-α7; α8, α9 (TECu) |
| **ION** NavIC `L1NV KLOB` | 0 | transmit time; IODK |
| | 1, 2, 3 | α0-α3; β0-β3; longitude min, max, latitude min, max (deg) |
| **ION** NavIC `L1NV NEQN` | 0 | transmit time; IODN |
| | 1/2, 3/4, 5/6 | per region: a0, a1, a2, IDF; then longitude min, max, modip min, max (deg) |
| **ION** GLONASS `LXOC` | 0 | transmit time; c_A, c_F10.7, c_Ap |

All of these are class *reduced* (broadcast).

**4.6 Meteorological file:** as RINEX 3, plus `DOI`, `LICENSE OF USE`, `STATION INFORMATION`.

### Annotated excerpt
**Invented numbers**, in the formats of the tables of 4.3 to 4.5:

```
> EPH G11 CNAV
G11 2025 06 10 05 30 00-2.345678901234e-04-3.456789012345e-12 0.000000000000e+00
    -1.234567890123e-03-4.567890123400e+01 4.321098765432e-09-1.098765432109e+00
    -2.345678901234e-06 3.456789012345e-03 7.654321098765e-06 5.153712345678e+03
     1.836000000000e+05 5.678901234567e-08 2.345678901234e+00-6.789012345678e-08
     9.654321098765e-01 2.345678901200e+02-7.890123456789e-01-8.123456789012e-09
     1.234567890123e-10 2.109876543211e-14-1.000000000000e+00 1.000000000000e+00
     1.000000000000e+00 0.000000000000e+00-1.098765432109e-08 2.000000000000e+00
    -4.321098765432e-10-5.432109876543e-09 3.210987654321e-09 4.321098765432e-09
     1.890180000000e+05 2.370000000000e+03
> STO I05 LNAV
    2025 06 10 01 00 00 IRUT                                  UTCIRN
     1.765200000000e+05-7.654321098765e-09-2.345678901234e-15 0.000000000000e+00
> ION E09 IFNV
    2025 06 10 04 20 00 7.125000000000e+01 2.656250000000e-01 1.123456789012e-02
     0.000000000000e+00
```

CNAV record: Ȧ = -0.0012346 m/s, Crs = -45.679 m, √A0 = 5153.71 √m, top = 183600 s, health 0 (all three signals good), ISC values on line 7, t_tm = 189018 s, wn_op = 2370, no flags (allowed before and after 4.02).
STO: NavIC time minus UTC, source I05 LNAV, A0 = -7.7 ns. The text of RINEX 4.02 contains one record headed `> STO E LEG`, a type that is in none of its tables: skip unknown types instead of failing.

**Invented numbers**, two time offset records as merged files hold them:

```
> STO C25 CNVX
    2025 06 09 12 00 00 BDGA
     1.224300000000e+05-2.345678901234e-08 4.567890123456e-14 1.234567890123e-19
> STO C41 D1D2
    2025 06 09 00 00 14 BDUT                                  UTC(NTSC)
     9.000000000000e+04 0.000000000000e+00-6.543210987650e-15 0.000000000000e+00
```

BeiDou minus Galileo time, from C25: transmitted at second 122 430 of the week, A0 = -23.5 ns, A1 = 4.6e-14, A2 = 1.2e-19. Then BeiDou time minus UTC(NTSC): A0 = 0, A1 = -6.5e-15.

### 5. What is lost or ambiguous
Antenna and height problems as before. Navigation: the same satellite and Toc legitimately appear under several message types; clocks differ by group delays (LNAV clock refers to the L1/L2 P combination, INAV to E1/E5b, FNAV to E1/E5a).
Never combine the clock of one message with the group delay of another.

### 6. Mapping
As RINEX 3. STO, EOP and ION have no neutral type; keep them as auxiliary broadcast parameters.

### 7. Open readers and writers
[georinex](https://github.com/geospace-code/georinex) (states 4.x support), [nav-solutions/rinex](https://github.com/nav-solutions/rinex), [GFZRNX](https://gnss.gfz.de/services/gfzrnx).
RTKLIB 2.4.3's original (`rinex.c`, searched 2026-12-24) has no code for the `> EPH` record headers of 4.x; the rtklibexplorer fork is the one to check.

### 8. Public sample files
The specification's own appendix holds examples of every navigation type (tables A12, A14, A18, A22, A27, A29, A32, A41). Whole files: DLR's daily merged version 4 file `BRD400DLR_S_YYYYDDD0000_01D_MN.rnx.gz` at [BKG](https://igs.bkg.bund.de/root_ftp/IGS/BRDC/2026/300/) (read before its robots.txt was seen), no login (DOI 10.57677/BRD400DLR; no licence line in its header).

**Tested on 2026-12-24:** the first 1 000 000 bytes (one range request) of `BRD400DLR_S_20263000000_01D_MN.rnx.gz` of 2026 day 300, SHA-256 of that part `7a31ee78cfee0a7fe7947b8725c74c7907c8f063b2ee378e1256fcbadcb0c4ad`, unpack to 6.7 MB of version 4.02.
Every number in every complete record parsed at the columns above. Lines per record without the `>` line, all constant within a type:
EPH LNAV G 8 (428 records), CNAV G 9 (377), FDMA 5 (1 259), INAV 8 (1 851), FNAV 8 (1 716), SBAS 4 (9 496); STO 2; EOP 3; ION 3 (Galileo 2). Orbit sizes: GPS a = 26 553 to 26 561 km, Galileo 27 977 to 29 601 km, GLONASS |r| = 25 451 to 25 565 km, SBAS 42 131 to 42 241 km.
What the file shows beyond the tables: QZSS **LNAV** ionosphere records also carry `WIDE` or `JAPN`, although a note under table A35 keeps the subtype for `CNVX`; the label `BDGA` occurs; header lines `DOI` and `MERGED FILE` are in use; the leap second line has a blank time system.

### 9. Sources
RINEX 4.02 (tables A9 to A41 compared field by field), its revision history, 3.05, and the BKG file above; read 2026-12-24.

---

## Hatanaka compressed RINEX (CRINEX, Compact RINEX)

**Verdict:** specified here (derived from the reference decoder's source)

### 1. Name, maker, versions, extensions
Y. Hatanaka, Geospatial Information Authority of Japan (GSI). Observation files only. CRINEX 1.0 wraps RINEX 2, CRINEX 3.0 wraps RINEX 3 and 4.
Extensions `.yyd`, `.crx`, usually with `.Z` or `.gz`. The IGS, national networks and NGS distribute observations this way.

### 2. Status
Public: [GSI download page](https://terras.gsi.go.jp/ja/crx2rnx.html) (tool version 4.2.0), with the paper Hatanaka (2008), Bulletin of GSI 55, 21-30. The tools' licence is the GSI website terms with a duty to cite when the
software is modified or redistributed ([licence text](https://raw.githubusercontent.com/valgur/hatanaka/master/rnxcmp/docs/LICENSE.txt)). A reader written from the description needs no licence.

### 3. Container
ASCII. Two extra header lines, then the untouched RINEX header, then differenced data. **Invented** program and date in the second line:

```
3.0                 COMPACT RINEX FORMAT                    CRINEX VERS   / TYPE
WRITTEN BY HAND                         09-Aug-21 00:00     CRINEX PROG / DATE
```

### 4. Data records
Per epoch: (1) the epoch line, (2) the clock line, (3) one line per satellite. All text differences use this *repair* rule against the previous version of the same line:
for each character position, a blank means "unchanged", `&` means "now a blank", anything else replaces the character; text beyond the old length is appended (with `&` → blank).

**Epoch line.** The full, uncompressed line is the RINEX epoch line cut before the clock, with **all** satellites appended in one string:

| | CRINEX 1 | CRINEX 3 |
|---|---|---|
| Line starts a new (uncompressed) epoch if column 1 is | `&` | `>` |
| Satellite count at | columns 30-32 | 33-35 |
| Event flag at | 29 | 32 |
| Satellite list starts at | 33 | 42 |

A line that starts with the initial character resets everything: the epoch string, all satellite arcs and flags. Otherwise it is a difference to be repaired. If the event flag is above 1, the line and the n lines after it are plain RINEX (copy them, updating the type list if they redefine it),
and the next epoch line must be initialised. In CRINEX 3, lines that begin with `&` are escape lines to be skipped.

**Clock line.** Empty = no clock offset. `m&value` starts an arc of maximum order m; otherwise a difference. The integer is the clock offset without its decimal point (9 decimals in RINEX 2, 12 in RINEX 3/4).
The clock line is there for every epoch with flag 0 or 1, also when it is empty: a reader that drops empty lines loses its place.

**Note, picoseconds of RINEX 4.02** (formats finding 8). The epoch line is cut before the clock offset, and the picosecond digits of 4.02 stand behind it. Whether a CRINEX file keeps them is not known here. The code of `crates/formats` expands what is there, so the epochs of such a file are good to 100 ns.

**Satellite line.** For each observation type one integer followed by one blank; an empty field = missing observation. After the last field's blank comes the flag string, 2 characters per type (LLI, strength), to be repaired against the flag string of the same satellite in the
previous epoch (a new satellite starts from blanks). Integers are observations × 1000. `m&value` starts an arc of order m (3 in practice).

**Undoing the differences.** Keep for every satellite and type a list d[0..m] and an order k:

```
start of arc:        k = 0;  d[0] = value;                       result = d[0]
next epoch, input x: if k < m:  k = k + 1;  new[0] = x;  new[i+1] = new[i] + d[i]    for i = 0..k-1
                     else:                  new[0] = x;  new[i+1] = new[i] + d[i+1]  for i = 0..k-1
                     d = new;  result = d[k]
```

Match satellites by identifier, not by position. Use 64-bit integers. When a field is empty the arc ends, and the next value must be an `m&` start.
In CRINEX 1 the two flags of an empty field are forced to blank; in CRINEX 3 they are kept.

### Annotated excerpt
**Invented numbers**, CRINEX 1: 11 types `L1 L2 L5 C1 P1 C2 P2 C5 S1 S2 S5`; one satellite (G18), three epochs. The empty line in each epoch is the clock line.

```
&21  8  9  0  0  0.0000000  0  1G18

3&-7203518446 3&-5613131258  3&23120457318   3&23120459806  3&45000 3&31000  4645  5     5   4 5
                3

-111383671 -86792643  -21195444   -21195256  -1000 -500   7
              1 &

474258 367318  90572   90619  3000 2000   7
```

Epoch 1: L1 = -7203518.446, L2 = -5613131.258, L5 empty, C1 = 23120457.318, P1 and C2 empty, P2 = 23120459.806, C5 empty, S1 = 45.000, S2 = 31.000, S5 empty (its empty field leaves one more blank). Flag string `4645  5     5   4 5`, two characters per type: L1 LLI 4 (anti-spoofing), strength 6; L2 LLI 4, strength 5; L5 blank; C1 LLI 5; P1, C2 blank; P2 LLI 5; C5 blank; S1 LLI 4; S2 LLI 5.
Epoch 2 (seconds become 30): L1 = -7203518.446 - 111383.671 = -7314902.117. Epoch 3 (minute 1; `&` blanks the 3 of the seconds): first difference = -111383671 + 474258 = -110909413, so L1 = -7425811.530.

### 5. Lost or ambiguous
Nothing: the compression is loss-free for observations. A damaged line makes all data useless until the next initialised epoch.

### 6. Mapping
Decode, then treat as RINEX.

### 7. Open implementations
GSI RNXCMP (C); [valgur/hatanaka](https://github.com/valgur/hatanaka) (Python wrapper with the GSI C source, active in 2026; its `LICENSE` file opens with the GSI terms: read it in full before use); georinex reads it; nav-solutions/rinex has its own Rust version of the algorithm (its readme, 2026-12-24).

### 8. Samples
georinex test data: `york0440.15d` (CRINEX 1), `P43300USA_R_20190012056_17M_15S_MO.crx` (CRINEX 3), `CEBR00ESP_R_20182000000_01D_30S_MO.crx.gz`. NOAA CORS archive: `.d.gz` files.

CRINEX 1: three epochs of `york0440.15d` were decoded with a throwaway script; ranges stayed smooth. **CRINEX 3, tested 2026-12-24** with a second script written from the text above, to the end of each file:

| File | Bytes | SHA-256 | Result |
|---|---|---|---|
| `P43300USA_R_20190012056_17M_15S_MO.crx.bz2` (georinex) | 42 941 | `93ec1ece2109339931fc36b51a95502cc9e7991ec91d72addf389a249fd4f80e` | 70 epochs, 2 447 satellite lines, five systems; codes 19 227 to 39 968 km |
| `BAIE00CAN_R_20263000000_01D_30S_MO.crx.gz` ([BKG](https://igs.bkg.bund.de/root_ftp/IGS/obs/2026/300/) (read before its robots.txt was seen)) | 438 686 | `b6e29c4583def7e75e85653c760a984934af1397fa3af6b6010f0df4da41e7d1` | 902 epochs, 14 189 satellite lines, one initialisation only; codes 19 077 to 25 647 km after 901 steps |

For the first satellite of the first file, a BeiDou one, phase times wavelength (1561.098 MHz) is 13 mm from the code. No file with a clock offset or an escape line was met.

### 9. Sources
[crx2rnx.c](https://raw.githubusercontent.com/valgur/hatanaka/master/rnxcmp/source/crx2rnx.c), GSI page and licence above; read 2026-12-24.

---

## RINEX meteorological files

**Verdict:** specified here

The full layouts stand in the RINEX entries: version 2 under 4.4, version 3 under 4.5, version 4 under 4.6 (sources there).
1. *Name and use:* `.yym` (version 2) or `..._MM.rnx`; written by reference stations with a PTU sensor; read by PPP and tropospheric software. 2. *Status:* public. 3. *Container:* ASCII as RINEX.
4. *Records:* one line per epoch, codes as in the version 2 table; pressure, temperature, humidity, wind and rain are *raw*, the ZW, ZD, ZT delays *reduced*.
**Invented numbers**, version 2:

```
     3    PR    TD    HR                                    # / TYPES OF OBSERV
TESTBARO            MODEL 1                       0.1    PR SENSOR MOD/TYPE/ACC
        0.0000        0.0000        0.0000      432.1000 PR SENSOR POS XYZ/H
                                                            END OF HEADER
 21  8  9  0  0 30  965.4   18.3   71.2
```

2021-08-09 00:00:30 GPS time: 965.4 mbar, 18.3 °C, 71.2 %. The barometer (accuracy 0.1 mbar) is at ellipsoidal height 432.1 m; X, Y, Z not given.

**Invented numbers**, version 3, with seven types:

```
     7    HI    HR    PR    RI    TD    WD    WS            # / TYPES OF OBSERV
        0.0000        0.0000        0.0000      123.4560 PR SENSOR POS XYZ/H
Testmaker           model 2                       0.3    PR SENSOR MOD/TYPE/ACC
 2021 08 09 00 05 00    0.0   64.3 1001.8    0.0   21.6  142.5    1.7
```

   No hail, 64.3 %, 1001.8 mbar, no rain, 21.6 °C, wind from 142.5° at 1.7 m/s; barometer at 123.456 m, X, Y, Z not given.
   Tested on `ACRG00GHA_R_20263000000_01D_05M_MM.rnx.gz` from [BKG](https://igs.bkg.bund.de/root_ftp/IGS/obs/2026/300/) (read before its robots.txt was seen) (4 511 bytes, SHA-256 `15bfd00ebf7ba7498ef321cfed79b727e168d59cd20389b25c0ad64ddd8eca75`, version 3).
5. *Ambiguity:* pressure refers to the **sensor height**, not the antenna, and is station pressure, not sea-level pressure. Codes not in the table occur; skip by width.
   The specification names no code for "missing"; the tested file writes **-999.9** and says so only in a comment. Header labels outside the table occur (`OBSERVER / AGENCY` there).
6. *Mapping:* metadata (weather, time series). 7. *Open readers:* few; RTKLIB does not (`rinex.c` knows the file types `O N G H J L` and clock `C`). 8. *Samples:* [NOAA CORS on AWS](https://registry.opendata.aws/noaa-ncn/) holds meteorological files for some sites; the specification's own examples.

---

## SP3 (SP3-c, SP3-d): precise orbits and clocks

**Verdict:** specified here

1. **Name and use.** Extended Standard Product 3 (origin NGS), kept by the IGS. Extensions `.sp3`, `.SP3`, usually gzipped. Written by analysis centres, read by every post-processor. Versions a, b, c, d.
2. **Status.** Public, free: [SP3-d](https://files.igs.org/pub/data/format/sp3d.pdf) (read before its robots.txt was seen), [SP3-c](https://files.igs.org/pub/data/format/sp3c.txt).
3. **Container.** ASCII fixed columns, 80 characters. Kilometres, microseconds. Geocentric Earth-fixed; the frame name is in line 1 (`IGS20`, `ITR97`...), the time system in the first `%c` line. No covariance of the user's data; accuracy codes per satellite.
4. **Records**

| Line | Columns: content |
|---|---|
| 1 | 1-2 `#c` or `#d`; 3 `P` positions or `V` with velocities; 4-7 year; 9-10 month; 12-13 day; 15-16 hour; 18-19 minute; 21-31 second `F11.8`; 33-39 number of epochs; 41-45 data used, free text without a fixed list (`ORBIT` = combined from orbits; `u`, `d`, `U`, `D`... = kinds of phase and code data): ignore; 47-51 frame; 53-55 orbit type (`FIT` fitted, `EXT` predicted, `BCT` broadcast, `HLM` fitted after a Helmert transformation); 57-60 agency |
| 2 | 1-2 `##`; 4-7 GPS week; 9-23 seconds of week `F15.8`; 25-38 interval s `F14.8`; 40-44 MJD; 46-60 fraction of day `F15.13` |
| `+ ` | 4-6 number of satellites (first line only); from column 10, 17 identifiers `A1,I2.2`, unused places `  0`; 5 lines in c (up to 85 satellites), 5 or more in d (up to 999). |
| `++` | as many lines as `+ `; from column 10, 17 accuracy exponents `I3`: one sigma of the orbit over the whole file = 2^n mm, 0 = unknown |
| `%c` (2) | first line 4-5 file type (`G`, `R`, `E`, `C`, `J`, `I`, `S`, `L` low orbiters, `M` mixed); 10-12 time system (`GPS GLO GAL BDT TAI UTC IRN QZS`); all other groups of `cc`, `ccc`, `cccc`, `ccccc`, and the **whole second line**, are placeholders without meaning. SP3-a has a placeholder also in 10-12: GPS time |
| `%f` (2) | 4-13 base for position exponents `F10.7`; 15-26 base for clock exponents `F12.9`; 28-41 and 43-60 and the whole second line: not used, zero |
| `%i` (2) | reserved |
| `/*` | comments; exactly 4 lines in c, 4 or more in d |
| `* ` | epoch: 4-7, 9-10, 12-13, 15-16, 18-19, 21-31 as in line 1 |
| `P` | 2-4 satellite; X 5-18, Y 19-32, Z 33-46 km `F14.6`; clock 47-60 µs `F14.6` = satellite clock **minus** system time (GPS time = satellite time - value; pseudorange corrected = P + c·value), the sign of a_f0 in a broadcast message; exponents of sigma X 62-63, Y 65-66, Z 68-69, clock 71-73; flags 75 `E` clock event, 76 `P` clock predicted, 79 `M` manoeuvre, 80 `P` orbit predicted |
| `EP` (optional) | sigmas X 5-8, Y 10-13, Z 15-18 mm; clock 20-26 ps; correlations ×10⁷ `I8`: XY 28-35, XZ 37-44, XC 46-53, YZ 55-62, YC 64-71, ZC 73-80 |
| `V` (only with `V` in line 1) | columns as `P`, with the satellite in 2-4: velocity X, Y, Z in dm/s, clock rate in 10⁻⁴ µs/s; exponents with the same bases, in 10⁻⁴ mm/s and 10⁻⁴ ps/s; no flags |
| `EV` (optional) | columns as `EP`: sigmas in 10⁻⁴ mm/s and 10⁻⁴ ps/s, correlations |
| `EOF` | last line |

Sigma of a P field = base^exponent (mm for position, ps for clock); blank = unknown, 99 or 999 = too large to print (in `EP`, whose sigmas are plain numbers and not exponents: 9999 and 9999999). A base of 0 (as in SP3-a files) or an exponent of 0: take the sigma as unknown, never as 0 or 1 mm; RTKLIB does the same, the format text does not define either. The format text does not state the sign of the clock; we tested it: for all 32 GPS satellites of the IGS file below the value agrees with the broadcast clock polynomial of day 300 (`ALBH00CAN_R_20263000000_01D_MN.rnx.gz`), carried back 15 days without its quadratic term, to 0.6 µs, with values up to hundreds of µs of both signs. Missing position or velocity = 0.000000 in all three; missing clock or
clock rate = 999999.999999 (the six nines before the point are the test). All values are class *reduced*. Lines may be cut after the last value: pad with blanks.
Every epoch lists **all** satellites of the header in the same order; `EP` and `EV` have no satellite number: they belong to the `P` or `V` line just before them. `V` has one, equal to that of its `P` line. A flag E or M covers the interval since the previous epoch: do not interpolate across it.

**Invented numbers** (lines left out):

```
#cP2021  8  9  0  0  0.00000000      96 ORBIT IGS14 HLM  TST
## 2170  86400.00000000   900.00000000 59435 0.0000000000000
+    4   G05G07G11G22  0  0  0  0  0  0  0  0  0  0  0  0  0
++         3  2  2  1  0  0  0  0  0  0  0  0  0  0  0  0  0
%c G  cc GPS ccc cccc cccc cccc cccc ccccc ccccc ccccc ccccc
%f  1.2500000  1.025000000  0.00000000000  0.000000000000000
/* PCV:IGS14_2170 OL/AL:GOT4.10c NONE     YN ORB:CMB CLK:CMB
*  2021  8  9  0  0  0.00000000
PG05 -13456.789012  17890.123456  14295.312345    -45.678901  6  5  3 181
```

SP3-c, positions, 2021-08-09 00:00 GPS time, 96 epochs of 900 s, frame `IGS14`, orbit type `HLM` (Helmert-combined), agency TST; week 2170, second 86 400 (Monday), MJD 59435 (week 0 began on 1980-01-06, MJD 44244). G05: file sigma 2³ = 8 mm;
X = -13456.789012 km, clock -45.678901 µs; sigmas 1.25⁶ = 3.8, 1.25⁵ = 3.1, 1.25³ = 2.0 mm, clock 1.025¹⁸¹ = 87 ps; no flags. The comment names the antenna model (`igs14_2170.atx`) and that the clocks and orbits are combined (`CMB`). `OL/AL:GOT4.10c NONE     YN` = ocean loading model GOT4.10c, atmospheric loading none; the meaning of the two letters `YN` is **not in the SP3 text** (it is an IGS habit for the centre-of-mass corrections; not confirmed): keep the comment as text, and do not change orbit or clock because of it.

5. **Traps.** Positions refer to the satellite **centre of mass** in IGS products; satellite phase centre offsets (ANTEX) must be applied. The broadcast orbit refers to the antenna phase centre: do not mix. Use the ANTEX release named in the `PCV:` comment. The periodic relativistic clock term is **not** in the value and must be added by the reader (-2 r·v/c²); the format text is silent, but RTKLIB (`preceph.c`) and [M5, B.4](../math/05-gnss.md) do so.
   Frame names change: `IGS14`, `IGS20`, `IGb20`, and in October 2026 `IGc20`: keep the name as text and look it up; an unknown name must stop the frame transformation, not fall back.
   **`GLO` as time system** (formats finding 1): RINEX observation files use `GLO` for UTC, but here `UTC` stands beside it in the list, so `GLO` could also mean UTC + 3 h; the entry cannot settle it and no sample has it. Note: the code of `crates/formats` refuses such a file (`unclear-time-scale`) until the caller states the scale.
   Writers get line 2 wrong (one test file, `minimal.sp3d`, says week 1): compute time from the epoch lines. QZSS number = PRN - 192. SP3-a identifiers have no letter (GPS).
6. **Mapping.** Auxiliary product; metadata must keep frame, orbit type (final, rapid, ultra) and agency.
7. **Open readers.** RTKLIB (`preceph.c`, BSD 2-clause), georinex (MIT), GNSSTk.
8. **Samples.** georinex: `minimal.sp3d`, `minimal.sp3c`, `igs19362.sp3c`, `example1.sp3a` ([folder](https://github.com/geospace-code/georinex/tree/main/src/georinex/tests/data)); RTKLIB: `sp3/igs15904.sp3`, `esa15253.sp3` ([folder](https://github.com/tomojitakasu/RTKLIB/tree/rtklib_2.4.3/test/data)). IGS products without login: [BKG](https://igs.bkg.bund.de/root_ftp/IGS/products/2440/) (read before its robots.txt was seen).

   **Tested on 2026-12-24** by script (columns as above, whole file):

   | File | Bytes | SHA-256 | Result |
   |---|---|---|---|
   | `IGS0OPSRAP_20262850000_01D_15M_ORB.SP3.gz` (c) | 102 164 | `2320818829b22724f2b16425ceaf712c27b709146f0be558e942b4939014aa8c` | 96 epochs × 32 satellites, radius 26 004 to 27 118 km, sigmas in every line |
   | `igs15904.sp3` (c) | 250 510 | `e071b4f7bbdb6c583f645fcfc781afbc6ee8cd0c5295e1a582d2484485a46d59` | 96 × 32; 137 clocks 999999, their sigma fields blank |
   | `minimal.sp3d` (d) | 11 624 | `2410efb2dd367be5a78637d13bf19ba4034ae156997f7d1c07471f819d67b264` | 116 satellites on 7 `+` lines, 1 epoch although the header says 288 (cut file); radius 23 447 to 45 110 km |
   | `example1.sp3a` (a) | 2 642 | `affa13e3393ee9a5f5702c54371999e1510baa8a380304fa644a87f6576f698b` | 25 satellites without letter; bases 0 |

   No sample had `V`, `EP` or `EV` lines or flags; those columns were compared with the text only.
9. **Sources.** The two specifications above, read in full; preceph.c; read 2026-12-24.

---

## RINEX clock (CLK 2.00, 3.00, 3.02, 3.04): satellite and station clocks

**Verdict:** specified here

1. **Name and use.** "RINEX extensions to handle clock information", IGS. Versions 2.00 (1999), 3.00 (2006), 3.02 (2010), 3.04 (2017). Written by the IGS and its analysis centres, by precise point positioning services and timing laboratories; read by PPP software. Names: `cccwwwwd.clk` (old: centre, GPS week, day 0-6, 7 = whole week), `IGS0OPSRAP_20262850000_01D_05M_CLK.CLK.gz` (new), `ssssdddf.yyC` (station calibration files).
2. **Status.** Public, no terms printed: [3.04](https://files.igs.org/pub/data/format/rinex_clock304.txt) (read before its robots.txt was seen), [3.00](https://files.igs.org/pub/data/format/rinex_clock300.txt).
3. **Container.** ASCII; seconds; station coordinates in the header in whole **millimetres**, in the frame named there. Lines of 80 columns with the label in 61-80 up to 3.02, **85 columns with the label in 66-85 in 3.04**.
4. **Data record** (class *reduced*). Columns:

| Field | Up to 3.02 | 3.04 |
|---|---|---|
| type | 1-2 | 1-2 |
| name | 4-7 (`A4`) | 4-12 (`A9`; also 4 or 3 characters, left-justified) |
| year, month, day, hour, minute | 9-12, 14-15, 17-18, 20-21, 23-24 | 14-17, 19-20, 22-23, 25-26, 28-29 |
| second `F9.6` | 26-34 | 31-39 |
| number of values n (1-6) `I2` | 36-37 | 41-42 |
| bias, sigma of bias (s) `E19.12` | 41-59, 61-79 | 46-64, 67-85 |
| next line if n > 2: rate, its sigma (s/s), acceleration, its sigma (1/s) | 1-19, 21-39, 41-59, 61-79 | 4-22, 25-43, 46-64, 67-85 |

| Type | Meaning, and the sense of the value |
|---|---|
| `AS` | satellite clock from analysis: satellite **minus** reference |
| `AR` | receiver clock from analysis: receiver minus reference |
| `CR` | calibration of a receiver against an external clock: receiver minus reference |
| `DR` | jump of a receiver clock: after minus before |
| `MS` | broadcast satellite clock minus a laboratory standard |

   Two `AR` lines for one station and epoch mark a jump: before, then after. If a higher value is given, the lower ones are filled, with zeros if unknown.

   **Header** (label: content; positions for 3.04, those of 3.00 in brackets where they differ)

| Label | Content |
|---|---|
| `RINEX VERSION / TYPE` | version `F4.2` from column 1 in 3.04 (`F9.2` in 3.00), `C`, system letter |
| `PGM / RUN BY / DATE`, `COMMENT` | the comment must say how the clocks were aligned to another time scale |
| `SYS / # / OBS TYPES` | signals the clocks refer to, as in RINEX 3 |
| `TIME SYSTEM ID` | `3X,A3`: `GPS GLO GAL QZS IRN BDS UTC TAI`. Compulsory in 3.04; in 3.00 only for mixed files. BeiDou is `BDS` here, `BDT` in RINEX and SP3 |
| `LEAP SECONDS` `I6` | **3.04: TAI - UTC (37)**; 3.00: GPS - UTC (18) |
| `LEAP SECONDS GNSS` `I6` | 3.04 only: GPS - UTC (18) |
| `SYS / DCBS APPLIED`, `SYS / PCVS APPLIED` | system, program, source (the antenna file) |
| `# / TYPES OF DATA` | `I6,5(4X,A2)` |
| `STATION NAME / NUM`, `STATION CLK REF` | for `CR`, `DR` |
| `ANALYSIS CENTER` | `A3,2X`, name |
| `# OF CLK REF` | number, start and stop epoch (blank = whole file) |
| `ANALYSIS CLK REF` | name 1-9 (1-4), identifier 11-30 (6-25), a priori value `E19.12` 46-64 (41-59) |
| `# OF SOLN STA / TRF` | `I6,4X`, frame name |
| `SOLN STA NAME / NUM` | name, DOMES number 11-30 (6-25), X, Y, Z in mm `I11` at 31, 43, 55 (26, 38, 50) |
| `# OF SOLN SATS`, `PRN LIST` | `I6`; 16 (15) satellites a line |

   **Invented numbers**, 3.00 (lines left out):

```
     3.00           C                                       RINEX VERSION / TYPE
    18                                                      LEAP SECONDS
     2    AR    AS                                          # / TYPES OF DATA
TST  WRITTEN BY HAND                                        ANALYSIS CENTER
     1    IGS14                                             # OF SOLN STA / TRF
ZZZZ 99999M001            4123456789  -567890123  4812345678SOLN STA NAME / NUM
G                   igs14_2170.atx                          SYS / PCVS APPLIED
                                                            END OF HEADER
AR GPST 2021 08 09 00 00  0.000000  2   -8.765432109876e-11  0.000000000000e+00
AS G05  2021 08 09 00 00  0.000000  2   -4.567969135802e-05  4.321098765432e-12
```

   One station in frame IGS14; station ZZZZ at X = 4 123 456.789 m, Y = -567 890.123 m, Z = 4 812 345.678 m. At 00:00 the satellite clock of G05 is 45.679 691 µs behind the reference, sigma 4.3 ps. `GPST` is GPS time itself, entered as a "station": not a receiver.

   **Invented numbers**, 3.04, showing the wide columns (bias, its sigma, rate, its sigma):

```
AS G05       2021 08 09 00 30  0.000000  4   -4.567969135802E-05   4.321098765432E-12
   -1.234567890123E-12   3.210987654321E-15
```

5. **Lost or ambiguous.**
   - Clocks of a CLK file and of the SP3 file of the same product need **not** be on the same zero. Measured for the IGS rapid product of 2026-10-12: CLK minus SP3 = -0.79 ns at 00:00, common to all 32 satellites (scatter 0.06 ns), -0.74 ns at 08:30. A common shift goes into the receiver clock and does no harm; **mixing** the two files in one epoch gives 24 cm.
   - The satellite clock refers to a code combination (GPS: C1W, C2W). Other signals need a bias file (Bias-SINEX, DCB).
   - The periodic relativistic term is not included, as for SP3.
   - `LEAP SECONDS` changed its meaning with 3.04; the document's own first 3.04 example still has the old value (10). Decide by size: over 25 since 1981 means TAI - UTC.
   - Decide on the columns by the version, and check: the label starts at 61 or 66.
   - No time system in a GPS-only 3.00 file: take GPS time.
   - **Notes from the reader** (`crates/formats`), where the entry is silent or unclear; what the code does, not a rule of the format:
     - `GLO` as time system (finding 1): unclear beside `UTC`, as in the SP3 entry; refused (`unclear-time-scale`) until the caller states the scale.
     - First line of 3.04 (finding 2): the columns of file type and system in the wide layout are not known here. The code takes the first word between columns 10 and 40 as type and what stands in 41 to 65 as system; no published file could confirm it.
     - System field (finding 3): `Sample_Static.clk` of the NRCan examples writes `CLOCK DATA` as type and `EGR` as system, several letters. Read as a mixed file (repair `several-system-letters`).
     - Blank system field in 3.00 (finding 4): how a reader knows that a file is GPS only is not said; `igs15904.clk` has a blank field and lists only GPS satellites. Blank counts as GPS when `PRN LIST` names no other system, and the answer states this as the basis of the time scale.
     - Start and stop epoch of `# OF CLK REF` (finding 5): the columns are not given here. The text of the line is kept with the reference.
6. **Mapping.** Auxiliary data: satellite, epoch, clock offset, sigma, time system, source. Header coordinates are reference values of the analysis, not observations: do not import as control without the frame and its epoch, which the file does not give.
7. **Open readers.** RTKLIB (`rinex.c`, BSD 2-clause) reads `AS` records only, at the fixed columns of the narrow layout (time from column 9, bias from 41), whatever the version: it cannot read the wide 3.04 layout.
8. **Samples, tested 2026-12-24.** Products without login: [BKG](https://igs.bkg.bund.de/root_ftp/IGS/products/2440/) (read before its robots.txt was seen).

   | File | Bytes | SHA-256 | Result |
   |---|---|---|---|
   | `IGS0OPSRAP_20262850000_01D_05M_CLK.CLK.gz`, first 400 000 bytes | 400 000 | `d73db8e529b57a8e58db5cbb10d98a61c9089cd78c71c44ae68982c06cae5456` | 185 header lines, 3 320 `AS` and 15 217 `AR` records; all `AS` parsed, n = 2 throughout; agree with SP3 as said in 5 |
   | RTKLIB `sp3/igs15904.clk` | in the repository | see [folder](https://github.com/tomojitakasu/RTKLIB/tree/rtklib_2.4.3/test/data) | 3.00, 360 `AS`, 2 056 `AR` |

   No file in the wide 3.04 layout was found: the IGS product of October 2026 is still 3.00.
9. **Sources.** Both specifications, rinex.c, the files above; read 2026-12-24.

---

## ANTEX 1.4 and 2.0: antenna phase centre models

**Verdict:** specified here

1. **Name and use.** Antenna Exchange format, IGS. Extension `.atx` (1.4) and `.atx2` (2.0). Written by IGS, NGS and calibration institutes. ANTEX 2.0 (5 December 2025, updated 2 April 2026) is new and **not** compatible: records, axis order and column widths differ.
2. **Status.** [ANTEX 1.4](https://files.igs.org/pub/data/format/antex14.txt) (read before its robots.txt was seen) public; [ANTEX 2.0](https://files.igs.org/pub/data/format/antex20.pdf) CC BY 4.0, DOI 10.57677/antex.
3. **Container.** ASCII, label in columns 61-80 as in RINEX; grid rows are longer. Millimetres, degrees.
4. **Records of ANTEX 1.4** (columns 1-60; all *reduced* or *meta*)

| Label | Format | Content |
|---|---|---|
| `ANTEX VERSION / SYST` | `F8.1,12X,A1` | version, system |
| `PCV TYPE / REFANT` | `A1,19X,A20,A20` | `A` absolute, `R` relative; reference antenna for relative (blank = AOAD/M_T) |
| `END OF HEADER`, `COMMENT` | | |
| `START OF ANTENNA`, `END OF ANTENNA` | | block limits |
| `TYPE / SERIAL NO` | `A20,A20,A10,A10` | receiver antenna: IGS type with radome in 17-20, serial (blank = type mean). Satellite: type, `sNN`, `sNNN` (SVN), COSPAR id |
| `METH / BY / # / DATE` | `A20,A20,I6,4X,A10` | method (`ROBOT`, `CHAMBER`, `FIELD`, `COPIED`, `CONVERTED`), agency, number calibrated, date |
| `DAZI` | `2X,F6.1` | azimuth step; 0 = no azimuth rows |
| `ZEN1 / ZEN2 / DZEN` | `2X,3F6.1` | zenith (receiver) or nadir (satellite) range and step |
| `# OF FREQUENCIES` | `I6` | |
| `VALID FROM`, `VALID UNTIL` | `5I6,F13.7` | satellites |
| `SINEX CODE` | `A10` | |
| `START OF FREQUENCY`, `END OF FREQUENCY` | `3X,A1,I2` | `G01`, `G02`, `R01`, `E05`... |
| `NORTH / EAST / UP` | `3F10.2` | mean phase centre offset (PCO) **from the ARP**; for satellites X, Y, Z from the centre of mass |
| (row) | `3X,A5,mF8.2` | `NOAZI`: azimuth-independent variations (PCV) |
| (rows) | `F8.1,mF8.2` | azimuth, then PCV per zenith step; m = (ZEN2-ZEN1)/DZEN + 1 |
| `START OF FREQ RMS`, `END OF FREQ RMS` | as frequency | sigmas in the same layout |

Band codes are those of RINEX 3: `G01 G02 G05`, `R01 R02`, `E01 E05 E07 E08 E06`, `C01 C02 C05 C06 C07`, `J01 J02 J05 J06`, `S01 S05`. `NOAZI` is always there, also when azimuth rows follow; those run from 0 to 360 with both ends.
Serial number blank = valid for the whole type; a block with a serial number is an individual calibration and goes first for that antenna.

**Notes from the reader** (`crates/formats`), where the entry is silent; what the code does, not a rule of the format. *Time scale of `VALID FROM` and `VALID UNTIL`* (finding 6): none is named here; date and time are kept and compared as written, without a scale. *Satellite or receiver block* (finding 7): the serial field holds `G01` for a satellite, which could also be a serial number; a block counts as that of a satellite when columns 41 to 50 hold an SVN, a letter and three digits.

**Invented numbers**, not a calibration of any antenna; one whole block (the `NOAZI` line has 17 values, cut here):

```
                                                            START OF ANTENNA
TESTANT 1       NONE                                        TYPE / SERIAL NO
FIELD               TESTLAB                  3    09-AUG-21 METH / BY / # / DATE
     0.0                                                    DAZI
     0.0  80.0   5.0                                        ZEN1 / ZEN2 / DZEN
     1                                                      # OF FREQUENCIES
IGS14_2170                                                  SINEX CODE
WRITTEN BY HAND, NOT A CALIBRATION                          COMMENT
   G01                                                      START OF FREQUENCY
      0.85     -1.72     63.41                              NORTH / EAST / UP
   NOAZI    0.00    0.36    0.61    0.78    0.85    0.81    0.70    0.55    0.38 ...
   G01                                                      END OF FREQUENCY
                                                            END OF ANTENNA
```

Three antennas calibrated in the field; no azimuth dependence; zenith 0° to 80° by 5° (nothing below 10° elevation). GPS L1: the mean phase centre is 0.85 mm north, 1.72 mm west and 63.41 mm above the ARP.
Satellite in the east at zenith distance 40°: PCO·e = -1.72 sin 40° + 63.41 cos 40° = 47.47 mm; PCV = 0.38 mm; correction = 0.38 - 47.47 = **-47.09 mm**: the measured distance is that much shorter than from the ARP.

**Use.** With unit vector e from antenna to satellite (north, east, up), the phase correction is PCV(azimuth, zenith) - PCO·e, in millimetres, for the observed distance relative to the ARP. Azimuth runs clockwise from north. Interpolate linearly in zenith and azimuth.
For satellites: z points to the Earth's centre, y along the solar panel axis (z × direction to the Sun), x completes a right-handed system; azimuth runs from y towards x; the yaw attitude must be known.
Height of the L1 phase centre above the marker = ARP height + PCO up.

**ANTEX 2.0, differences**

| Item | 2.0 |
|---|---|
| Header | `ANTEX VERSION` `F8.1`; `START OF HEADER`; `ANTENNA TYPES` `A10`; `REFERENCE FRAME` `A10`; `RELEASE` `I4,I3.3`; `COMMENT`; `END OF HEADER` |
| Antenna | `TYPE / SN` `A20,A20` or `TYPE / SVN` `A20,20X,A4`; `ORIGIN` `A3` (`COM`, `ARP`; satellites only) |
| Methods | also `ESTIMATED`, `SCALE_ADJUSTED` |
| Satellites | keyed by **SVN**, not PRN: the PRN of the day comes from the IGS satellite metadata file |
| Bands | as 1.4, and `R03` (L3), `R04`, `R06` (GLONASS CDMA), `C08`, `I01 I05 I09` |
| Calibration block | `START OF CALIB` ... `END OF CALIB`; `TYPE / # OF FREQS` `A10,I6` (`PHASE`, `CODE`, `GAIN`); `METH / BY / # / DATE`; `VALID FROM/UNTIL`; `DAZI` (360 = no azimuth dependence); `ZEN1 / ZEN2 / DZEN` |
| Pattern block | `START OF PHASE`, `START OF CODE` or `START OF GAIN` with up to ten bands `3X,A1,I2.2`; one pattern can serve several bands |
| Offset | `X / Y / Z` `3F10.2` (code `3F10.1`), **X = east, Y = north, Z = up**: the reverse of 1.4's north, east. Gain: one value in dB, label `OFFSET` |
| Rows | azimuth `F8.1`, values `F8.2` (code `F8.1`); always from 0 to 360; no `NOAZI`; blank = missing |

5. **Traps.** Relative and absolute models must never be mixed in one project. If the exact antenna + radome pair is missing, the IGS practice of using the `NONE` radome is an approximation. Frequencies missing for a system are often copied from GPS by software, not by the file. `COPIED`/`CONVERTED` are weaker than `ROBOT`. In RINEX check `SYS / PCVS APPLIED`.
6. **Mapping.** Metadata: instrument calibration, keyed by antenna type, radome, serial.
7. **Open readers.** RTKLIB (1.4; BSD 2-clause). No open 2.0 reader was found.
8. **Samples.** [IGS station/general](https://files.igs.org/pub/station/general/) (read before its robots.txt was seen): `igs20.atx` (59 MB), `igs_01.atx` (113 kB), `igs20_rcv.atx2.gz`, `igs20_sat.atx2.gz`; [NGS calibrations](https://geodesy.noaa.gov/ANTCAL/). No licence text was seen on the IGS folder.

   **Tested 2026-12-24** by a script written from the tables: number of rows and columns, frequency count, closing labels.

   | File | Bytes | SHA-256 | Result |
   |---|---|---|---|
   | `igs_01.atx` (header says 1.3; type `R`, reference `AOAD/M_T`) | 116 100 | `e053a7de3fb0845421642d263e940c86644eeb8c8b3c4c014ab7573ba383de4d` | 81 blocks, all pass |
   | `igs20.atx`, bytes 0-599 999 | 600 000 | `dbee65978203c3f827af1dd45fed74327f8d7d551d60addb4cf225f94ded0b15` | 270 satellite blocks pass; nadir 0 to 14, 15 or 17° |
   | `igs20.atx`, bytes 30 000 000-30 599 999 | 600 000 | `c7a168ccbd2957836dccf9413dbecb6e8567f41584e061fba15083aeda8231fd` | 13 receiver blocks pass, 10 with 5° azimuth rows |
   | `igs20_rcv.atx2.gz`, first 300 000 bytes (2.0) | 300 000 | `3b34a9d2a8b16bfdf3882f9a88c6a80e4c5cfa7f856cca657f3e294f06b8d36f` | labels and columns as in the 2.0 table; read by eye |

   `NOAZI` is **not** exactly the mean of the azimuth rows (up to 0.95 mm apart in this sample): use the rows when they exist.
   `igs20.atx` is reissued in place under the same name: store its date and checksum with a project.
9. **Sources.** The two specifications and the files above; read 2026-12-24.

---

## NMEA 0183 (GGA, GST, GSA, GSV, RMC, ZDA) and Trimble PTNL

**Verdict:** specified here (GGA, GST, PTNL,GGK); other sentences partly specified

1. **Name and use.** National Marine Electronics Association, standard 0183. Every receiver writes it; field software and loggers read it. Extension `.nmea`, `.txt`, `.log`.
2. **Status.** The standard is sold by NMEA (not bought, not read). The sentences are openly documented by receiver makers and by [gpsd](https://gpsd.gitlab.io/gpsd/NMEA.html), the main source here.
3. **Container.** ASCII lines, `$` + 2-letter talker + 3-letter sentence + comma-separated fields + `*hh` CR LF. Checksum: XOR of all characters between `$` and `*`, two hexadecimal digits. Empty field = not available. Nominal limit 82 characters, exceeded by makers.
   Talkers: `GP` GPS, `GL` GLONASS, `GA` Galileo, `GB`/`BD` BeiDou, `GN` combined. **Datum and epoch are not recorded**: with a network correction the position is in the frame of the network (e.g. NAD 83(2011)), whatever "WGS 84" the manual says.
4. **Records**

`$--GGA,hhmmss.ss,ddmm.mm,a,dddmm.mm,a,x,xx,x.x,x.x,M,x.x,M,x.x,xxxx*hh`

| Field | Meaning | Class |
|---|---|---|
| 1 | UTC time, no date (take it from RMC or ZDA) | meta |
| 2, 3 | latitude: degrees and decimal minutes; `N`/`S` | coordinate |
| 4, 5 | longitude; `E`/`W` | coordinate |
| 6 | quality: 0 none, 1 autonomous, 2 differential, 3 PPS, 4 RTK fixed, 5 RTK float, 6 estimated, 7 manual, 8 simulation | meta |
| 7 | satellites in use (often capped at 12) | meta |
| 8 | HDOP (a pure number) | meta |
| 9, 10 | antenna height above mean sea level (geoid), `M` | coordinate, reduced |
| 11, 12 | geoid separation: geoid above ellipsoid, `M`. **Ellipsoidal height = field 9 + field 11** | reduced |
| 13 | age of corrections, s | meta |
| 14 | reference station id | meta |

`$--GST,hhmmss.ss,x,x,x,x,x,x,x*hh`

| Field | Meaning (all reduced) |
|---|---|
| 1 | UTC time of the matching GGA |
| 2 | RMS of the range residuals or inputs, m |
| 3, 4 | sigma of the error ellipse's semi-major and semi-minor axis, m |
| 5 | orientation of the semi-major axis, degrees from true north |
| 6, 7, 8 | sigma of **latitude, longitude, height**, m |

The horizontal covariance follows from the ellipse with a, b, θ: C_nn = a²cos²θ + b²sin²θ; C_ee = a²sin²θ + b²cos²θ; C_ne = (a² - b²) sinθ cosθ. No horizontal-vertical correlation is given.

Printed example ([gpsd](https://gpsd.gitlab.io/gpsd/NMEA.html)): `$GPGST,182141.000,15.5,15.3,7.2,21.8,0.9,0.5,0.8*54`: range RMS 15.5; ellipse 15.3 × 7.2 m at 21.8°; sigma latitude 0.9, longitude 0.5, height 0.8 m. The ellipse contradicts the sigmas, so this example (and some receivers) cannot be trusted for covariance: check a² + b² = σ_lat² + σ_lon².

`$PTNL,GGK,102939.00,051910,5000.97323841,N,00827.62010742,E,5,09,1.9,EHT150.790,M*73`
([Trimble](https://receiverhelp.trimble.com/alloy-gnss/en-us/NMEA-0183messages_PTNL_GGK.html)): 2 UTC time; 3 date **mmddyy**; 4-7 latitude, longitude; 8 quality with its **own code list**: 0 none, 1 autonomous, 2 RTK float, **3 RTK fixed**, 4 code differential, 5 SBAS, 6 network float, 7 network fixed, 8 and 9 network 2D float and fixed, 10 and 11 OmniSTAR, 12 location RTK, 13 beacon, 14 RTX, 15 xFill;
9 satellites; 10 DOP; 11 **ellipsoidal** antenna height with prefix `EHT`; 12 `M`.

| Sentence | Content |
|---|---|
| `GSA` | mode `M`/`A`, fix type 1 none, 2 2D, 3 3D, 12 satellite ids, PDOP, HDOP, VDOP; from 4.10 a system id: 1 GPS, 2 GLONASS, 3 Galileo, 4 BeiDou (QZSS: 0 by Trimble) |
| `GSV` | number of sentences, this one, satellites in view, then up to four times id, elevation, azimuth, SNR (dB); from 4.10 a signal id at the end |
| `RMC` | time, status `A` valid / `V` warning, latitude, `N`/`S`, longitude, `E`/`W`, speed (knots), course (true), date **ddmmyy**, magnetic variation, `E`/`W`, mode `A D E F M N R S`; from 4.10 a navigation status |
| `ZDA` | UTC time, day, month, 4-digit year, local zone hours (sign as printed), local zone minutes (same sign) |
| `GNS` | as GGA, but the quality is one letter for each system (`AANN`), then satellites, HDOP, height, separation, age, station |
| `PTNL,PJK` | projected northing, easting and height: see [PTNL,PJK](#ptnlpjk) below |

5. **Traps.** The number of decimals of the minutes decides the resolution: 0.0001' = 0.19 m; survey use needs 7 or more. Height is that of the *antenna* unless the receiver has subtracted a pole height, which is not flagged. A fix value of 4 means RTK in GGA and DGPS in GGK.
   Real receivers disagree on `GST`: in the u-blox log below (`$GNGST,103607.00,38,60,38,89,15,24,31*63`) the axes 60 and 38 m are 2.5 times the sigmas 24 and 15 m, as for a 95 % ellipse. Take fields 6 to 8 as the sigmas, and use the ellipse only for its direction. The Unicore UM981 writes `GLL` with a minus sign **and** `W` (`-0214.41467156,W`): the letter decides.
6. **Mapping.** GGA + GST → GNSS position with covariance (partial); frame must be asked of the user. Raw observations: none.
7. **Open readers.** [pynmeagps](https://github.com/semuconsulting/pynmeagps) (Python, BSD 3-clause, active), [pynmea2](https://github.com/Knio/pynmea2) (Python, MIT), gpsd, RTKLIB.
8. **Samples, tested 2026-12-24** ([pynmeagps](https://github.com/semuconsulting/pynmeagps/tree/master/tests), BSD 3-clause):

   | File | Bytes | SHA-256 | Result |
   |---|---|---|---|
   | `pygpsdata-nmea4.log` | 3 620 | `05ba932acc9266f8f6e7659be80cce7b07e9f51d173bc239daa7c48a25007767` | 58 sentences, NMEA 4.1 (u-blox), all checksums right, system and signal ids present |
   | `pygpsdata-um981.log` | 373 | `b52dc5e32e1ca3145dbb2899e99c60b3b011da43077e62e1ba6fe6a8abad06f8` | 5 sentences, 8 decimals of the minute |
   | `trimble_nmea.log` | 1 379 | `b8b68a6fda914c05112f72577617c9acfa53f8f39cc113dd7ddea2e17607a875` | 21 sentences: `PTNL` `AVR BPQ DG EVT GGK PJK PJT VHD VGK`, `PASHR`; examples from manuals |

   **Real** (`pygpsdata-um981.log`): `$GNGGA,130058.00,5327.03598945,N,00214.41467156,W,1,08,7.5,36.3017,M,51.6775,M,,*5B`: 13:00:58 UTC; 53°27.03598945' N; 2°14.41467156' W; autonomous; 8 satellites; HDOP 7.5; 36.3017 m above the geoid; geoid 51.6775 m above the ellipsoid, so the ellipsoid height is 87.9792 m.
9. **Sources.** gpsd page; Trimble pages for `GGK`, `PJK`, `GSA`, `ZDA`; the logs; read 2026-12-24.

---

## Receiver raw formats

### u-blox UBX (also Emlid raw logs)

**Verdict:** specified here for `RXM-RAWX`; other messages: public manual

Maker u-blox; `.ubx`. Public interface manuals, e.g. [ZED-F9P HPG 1.32](https://content.u-blox.com/sites/default/files/documents/u-blox-F9-HPG-1.32_InterfaceDescription_UBX-22008968.pdf) (opened; layout below taken from the decoders). Binary, little-endian.
Frame (tested): `B5 62`, class, id, length `U2`, payload, 2 checksum bytes (8-bit Fletcher over class to payload). `RXM-RAWX` = class 02, id 15.

| Payload offset | Type | Field | Class |
|---|---|---|---|
| 0 | R8 | receiver time of week, s (approximately GPS time) | raw |
| 8 | U2 | GPS week | raw |
| 10 | I1 | leap seconds | meta |
| 11 | U1 | number of measurements | meta |
| 12 | X1 | bit 0 leap second known, bit 1 clock reset | meta |
| 13 | U1 | version | meta |
| 16 + 32n | R8 | pseudorange, m | raw |
| 24 + 32n | R8 | carrier phase, cycles | raw |
| 32 + 32n | R4 | Doppler, Hz | raw |
| 36, 37, 38, 39 + 32n | U1 | gnssId, svId, sigId, freqId (GLONASS number + 7) | meta |
| 40 + 32n | U2 | lock time, ms (a fall = slip) | raw |
| 42 + 32n | U1 | C/N0, dB-Hz | raw |
| 43, 44, 45 + 32n | X1 | low 4 bits: sigma of range 0.01·2ⁿ m, phase 0.004·n cycles, Doppler 0.002·2ⁿ Hz | reduced |
| 46 + 32n | X1 | bit 0 range valid, 1 phase valid, 2 half cycle resolved, 3 half cycle subtracted | raw |

Position messages: `NAV-PVT` (1e-7°, mm), `NAV-HPPOSLLH` (adds 1e-9° and 0.1 mm parts), `NAV-COV` (NED covariance, m²: NN, NE, ND, EE, ED, DD), `NAV-RELPOSNED` (vector N, E, D), `TIM-TM2` (event marks). Antenna height and type are **not** in the file.
Readers: [pyubx2](https://github.com/semuconsulting/pyubx2) (BSD 3-clause, active), RTKLIB. Samples: RTKLIB `rcvraw/ubx_20080526.ubx` (old RXM-RAW message).
**Tested 2026-12-24:** [`pygpsdata-RXMRAWX.log`](https://github.com/semuconsulting/pyubx2/tree/master/tests) (10 384 bytes, SHA-256 `6aecebce87c8656a084f16da0120ca641a28bf56e9329fdbae8a040f881a5b61`): 14 messages, all checksums right, length = 16 + 32n. **Real,** first measurement: time of week 223793.0, week 2327, leap 18; range 21 431 659.961 m, phase 112 624 126.092 cycles, Doppler 366.0 Hz, gnssId 0, svId 11 (GPS G11), sigId 0 (L1 C/A), lock 64500 ms (the maximum), 43 dB-Hz, status 7. Phase × wavelength is 1.36 m short of the range, as it should be. gnssId: 0 GPS, 1 SBAS, 2 Galileo, 3 BeiDou, 5 QZSS, 6 GLONASS.
 Sources: [pyubx2 definitions](https://raw.githubusercontent.com/semuconsulting/pyubx2/master/src/pyubx2/ubxtypes_get.py), [ublox.c](https://raw.githubusercontent.com/tomojitakasu/RTKLIB/rtklib_2.4.3/src/rcv/ublox.c).
**Emlid** Reach logs raw data as UBX, RTCM3 or RINEX. For its solutions [Emlid's guide](https://docs.emlid.com/reachrs/tutorials/post-processing-workflow/analyzing-logs) names `.pos` files with RTKLIB's Q codes (read 2026-12-24); for the `.LLH` export no column list was found (one search; the page on data formats answers 404). Read it only if the `%` title line of RTKLIB is present.

### Septentrio SBF

**Verdict:** specified here for `MeasEpoch`, `PVTGeodetic`, `PosCovGeodetic`, `BaseVectorCart`, `ReceiverSetup`; other blocks: the maker's reference guide

`.sbf`, `.yy_`. Public reference guides per receiver (not opened; RTKLIB cites the mosaic-X5 guide 4.8.0); the layouts are from the decoders named below. Little-endian. Every block:

| Offset | Type | Field |
|---|---|---|
| 0 | 2 bytes | `24 40` (`$@`) |
| 2 | U2 | CRC-16 (polynomial 1021 hexadecimal, start 0, high bit first, not reflected, no final XOR) over everything from offset 4 |
| 4 | U2 | block id: bits 0-12 number, 13-15 revision |
| 6 | U2 | length of the **whole** block, header included; a multiple of 4 |
| 8, 12 | U4, U2 | time of week in ms, GPS week |

**`MeasEpoch` (4027).** Offsets 14-19, `U1` each: number N1 of type 1 sub-blocks; length of a type 1 and of a type 2 sub-block (**step by these**, not by 20 and 12); flags (bit 0 multipath mitigation, 1 code smoothing, 7 scrambled: **refuse the block**; bits 2-6 not explained by the decoders); clock jumps in ms (**sign and counting unknown**; RTKLIB ignores them); reserved. Then N1 times: one type 1 sub-block and its N2 type 2 sub-blocks.

| Offset | Type | Type 1 sub-block | "Do not use" |
|---|---|---|---|
| 0 | U1 | channel | |
| 1 | U1 | bits 0-4 signal number, 5-7 antenna (0 main, 1 and 2 auxiliary) | |
| 2 | U1 | satellite number | |
| 3, 4 | U1, U4 | range1 (m) = (bits 0-3 of the first)·4294967.296 + second·0.001. Bits 4-7: not explained by the decoder | both 0 |
| 8 | I4 | Doppler1, 0.0001 Hz; RTKLIB copies it to RINEX with the **same sign** | -2147483648 |
| 12, 14 | U2 LSB, I1 MSB | phase1 (cycles) = range1/λ + MSB·65.536 + LSB·0.001 | MSB -128 and LSB 0 |
| 15 | U1 | C/N0 = v·0.25 + 10 dB-Hz (signals 1 and 2: without the 10) | 255 |
| 16 | U2 | lock time, s | 65535 |
| 18 | U1 | info: bit 2 half-cycle ambiguity; bits 3-7 GLONASS frequency number + 8 (signals 8-11), or an extension if the signal is 31. **The rule for signal 31 is not settled:** RTKLIB computes 31 + 32·value, which cannot give its own signals 32 to 36; 32 + value would fit its list. Skip signal 31 until the maker's guide has been read. Bits 0-1: not explained by the decoder | |
| 19 | U1 | N2 | |

| Offset | Type | Type 2 sub-block (another signal of the satellite) | "Do not use" |
|---|---|---|---|
| 0 | U1 | signal and antenna, as above | |
| 1 | U1 | lock time, s | 255 |
| 2 | U1 | C/N0, as above | 255 |
| 3 | U1 | bits 0-2: range MSB, **signed** (-4 to 3); bits 3-7: Doppler MSB, **signed** (-16 to 15) | |
| 4 | I1 | phase MSB | |
| 5 | U1 | info, as above | |
| 6 | U2 | range2 = range1 + MSB·65.536 + LSB·0.001 | MSB -4 and LSB 0 |
| 8 | U2 | phase2 = range2/λ2 + MSB·65.536 + LSB·0.001 | MSB -128 and LSB 0 |
| 10 | U2 | Doppler2 = Doppler1·f2/f1 + MSB·6.5536 + LSB·0.0001 | MSB -16 and LSB 0 |

λ = c/f with c = 299 792 458 m/s and f of the signal from the band tables of [RINEX 3](#rinex-3-300-to-305); for GLONASS L1 and L2 with the frequency number k from the info byte. *Satellite number:* 1-37 GPS; 38-61 GLONASS + 37 (62 unknown slot, 63-68 GLONASS + 38); 71-106 Galileo + 70; 120-140 SBAS as it is; 141-180 BeiDou + 140; 181-187 QZSS + 180; 191-197 NavIC + 190; 198-215 SBAS + 57; 216-222 NavIC + 208; 223-245 BeiDou + 182.
*Signal number* and RINEX code: 0 GPS 1C, 1 1W, 2 2W, 3 2L, 4 5Q, 5 1L; 6 QZSS 1C, 7 2L; 8 GLONASS 1C, 9 1P, 10 2P, 11 2C, 12 3Q; 13 BeiDou 1P, 14 5P; 15 NavIC 5A; 17 Galileo 1C, 19 6C, 20 5Q, 21 7Q, 22 8Q; 24 SBAS 1C, 25 5I; 26 QZSS 5Q, 27 6L; 28 BeiDou 2I, 29 7I, 30 6I; 32 QZSS 1L, 33 1Z, 34 BeiDou 7D, 36 NavIC 9A.

**Position blocks**, offsets from the start of the block:

| Block | Fields |
|---|---|
| `PVTGeodetic` (4007) | 14 mode `U1`: bits 0-3 0 none, 1 stand-alone, 2 DGPS, 3 fixed location, 4 RTK fixed, 5 RTK float, 6 SBAS, 7 and 8 moving base fixed and float, 10 PPP, others reserved; bits 4-5 reserved; bit 6 = static position still being determined; bit 7 = 2D. 15 error `U1` (0 = none; **else take nothing**). 16, 24 latitude (north +), longitude (east +) `R8` radians. 32 ellipsoid height `R8` m. 40 undulation `R4` m, geoid above ellipsoid: orthometric = height - undulation. 44, 48, 52 velocity N, E, up `R4` m/s; 56 course `R4` degrees; 60 clock bias `R8` ms; 68 drift `R4` ppm; 72 time system `U1`: 0 GPS, 1 Galileo, 3 GLONASS, 4 BeiDou, 5 QZSS. 73 **datum** `U1`: 0 WGS 84/ITRS, 19 that of the base, 30 ETRS89, 31 NAD 83(2011), 32 NAD 83(PA11), 33 NAD 83(MA11), 34 GDA94, 35 GDA2020, 36 JGD2011, 250 and 251 user's. 74 satellites `U1`; later fields left out here |
| `PosCovGeodetic` (5906) | 14, 15 as above; from 16 ten `R4` in m²: latitude, longitude, height, clock variances; covariances lat-lon, lat-height, lat-clock, lon-height, lon-clock, height-clock |
| `BaseVectorCart` (4043) | 14 number of vectors `U1`, 15 length of one `U1`; the first begins at 16. Each: 0 satellites, 1 error (0 = none; **else take nothing from this vector**), 2 mode (error and mode codes as in `PVTGeodetic`), 3 misc, all `U1`; 4, 12, 20 ΔX, ΔY, ΔZ `R8` m; 28, 32, 36 their rates `R4` (m/s); 40 azimuth `U2` 0.01°, 42 elevation `I2` 0.01°; 44 base id `U2`; 46 age of the corrections `U2` 0.01 s; 48 signals used `U4` (bits not explained here). **The direction is not stated by the decoders** (base to rover, or the reverse), nor the frame, nor from which end azimuth and elevation are meant, so the angles cannot settle it: compare the vector with rover minus base coordinates from the same file, and refuse it if there are none |
| `ReceiverSetup` (5902) | 14 reserved `U2`; text: 16 marker name (60 characters), 76 marker number (20), 96 observer (20), 116 agency (40), 156 receiver serial (20), 176 receiver name (20), 196 receiver firmware (20), 216 antenna serial (20), 236 antenna type (20); **256, 260, 264 ΔH, ΔE, ΔN** `R4` m (marker to ARP). Two decoders agree on this: the ROS driver and the [demo5 branch of RTKLIB](https://raw.githubusercontent.com/rtklibexplorer/RTKLIB/demo5/src/rcv/septentrio.c). pysbf2 leaves out the receiver serial and so puts the heights at 236, which would read text as the antenna height: do not follow it here. Not tested, our samples hold no such block. Text fields are padded; the decoders do not state with what: cut at the first zero byte, then trim blanks. Later revisions append fields. **Observer is a person's name** |

*"Do not use" values in these blocks* (as the ROS driver tests them): `R4` and `R8` = -2·10^10, `U2` = 65535, `U4` = 4294967295; this holds also for time and week in the header. For `U1` and `I2` the driver tests nothing. Skip every signal, satellite, datum or time system number that is not listed here, and with a skipped type 1 sub-block also its type 2 sub-blocks, which are computed from it. In the same way drop every value whose source is missing: without range1 also phase1, range2 and phase2; without range2 also phase2; without Doppler1 also Doppler2.

`Misc` in `BaseVectorCart` (bits 2-5 reserved): bit 0 = the base point is the ARP, bit 1 = phase centre offset compensated, bits 6-7 = kind of the rover's ARP to marker offset (values in the guide, not read). So whether a position is marker or ARP is not certain from these blocks: compare with `ReceiverSetup` and ask.
Readers: RTKLIB, [pysbf2](https://github.com/semuconsulting/pysbf2) (BSD 3-clause), Septentrio's ROS driver (BSD 3-clause).
**Tested 2026-12-24** ([pysbf2 tests](https://github.com/semuconsulting/pysbf2/tree/main/tests), mosaic-X5): `pygpsdata_x5_measurements.log` (3 208 bytes, SHA-256 `1727a4af49fff6c53331da8b2f31e278160d4ce49f29d3961b6a1b8f5ab508b6`): one `MeasEpoch` with 44 type 1 sub-blocks; read as above it ends exactly at the block length 1572. **Real,** first satellite: GPS 17, L1 C/A, range 22 451 367.994 m, Doppler 2077.1658 Hz, phase = range/λ + 2.039 cycles, 46.0 dB-Hz, lock 513 s; its L2P range is 1.971 m shorter, its L2C range 2.105 m. `pygpsdata_x5_pvtgeod.log` (268 bytes, SHA-256 `1080234291a52fe9b61e26287b179ab70b00daf2ca1cadcb4cafa608fca34709`): mode 6, 53.3440525° N, 2.2466860° W, height 131.186 m, undulation 48.478 m; datum 0; `PosCovGeodetic` gives sigmas 0.402, 0.313 and 0.691 m (latitude, longitude, height), positive definite.
Sources: [septentrio.c](https://raw.githubusercontent.com/tomojitakasu/RTKLIB/rtklib_2.4.3/src/rcv/septentrio.c), [pysbf2 blocks](https://raw.githubusercontent.com/semuconsulting/pysbf2/main/src/pysbf2/sbftypes_blocks.py) and [codes](https://raw.githubusercontent.com/semuconsulting/pysbf2/main/src/pysbf2/sbftypes_decodes.py), units from the [ROS driver](https://github.com/septentrio-gnss/septentrio_gnss_driver/tree/master/msg); read 2026-12-24.

### NovAtel OEM4/6/7 logs (also ComNav, Unicore variants)

**Verdict:** partly specified (`RANGE`; header)

`.gps`, `.log`, `.nov`. Public manual OM-20000169 (not opened). Little-endian: `AA 44 12`, 28-byte header (message id `U2` at 4, type at 6 bits 5-6 (0 binary), time status at 13, week `U2` at 14, ms of week `U4` at 16), body, CRC-32.
`RANGE` (43): count `U4`, then 44 bytes each:

| Offset | Type | Field (raw) |
|---|---|---|
| 0, 2 | U2 | satellite number (GLONASS = slot + 37); GLONASS frequency + 8 |
| 4, 12 | R8, R4 | pseudorange m; sigma |
| 16, 24 | R8, R4 | carrier phase, cycles, **negative of the RINEX sign**; sigma |
| 28, 32, 36 | R4 | Doppler Hz; C/N0; lock time s |
| 40 | U4 | tracking status (lock flags, signal type) |

`RANGECMP` (140) is the 24-byte form. **Tested 2026-12-24:** first 100 000 bytes of RTKLIB `oemv_200911218.gps` (SHA-256 `6883497c61ab71df4973adc34663c486ecfeab09b6b6f870af1062e1761b8b2a`): 122 messages with 28-byte headers, all CRC-32 right (17 `RANGECMP`, 20 `BESTPOS` (42)); no `RANGE` in it. Reader: RTKLIB [novatel.c](https://raw.githubusercontent.com/tomojitakasu/RTKLIB/rtklib_2.4.3/src/rcv/novatel.c). Samples: RTKLIB `rcvraw/oemv_200911218.gps`, `oem3_20090410.gps`. The layout agrees with NovAtel's [RANGE page](https://docs.novatel.com/OEM7/Content/Logs/RANGE.htm) (message 43, 44 bytes an observation) and [binary header page](https://docs.novatel.com/OEM7/Content/Messages/Binary.htm), both read 2026-12-24. The header length can grow: take it from byte 3. ComNav: no public description found (one search); use its RINEX.

### Javad and Topcon (GREIS: `.jps`, `.tps`)

**Verdict:** partly specified: public GREIS manual (not opened), open decoder
Messages: 2-character id, 3 hexadecimal digits of length, body. Main ids: `~~` time, `::` epoch, `RD` date, `SI` satellite list, `R*`/`r*` ranges, `P*`/`p*` phases, `D*` Doppler, `E*` C/N0, `F*` flags, `GE NE EN QE CN IE WE` ephemerides.
RTKLIB's [javad.c](https://raw.githubusercontent.com/tomojitakasu/RTKLIB/rtklib_2.4.3/src/rcv/javad.c) reads it. **Tested 2026-12-24:** first 100 000 bytes of `rcvraw/javad_20110115.jps` (SHA-256 `1a26b926a44ef47add5bf85a5532579f96de0eb028e316032e9e88f7a799b618`): the id and length rule reads it to the end without one stray byte, 45 epochs (`~~`). Ids with `1`, `2`, `3`, `5`, `l`, `c` name the signal: `1r` range and `1p` phase of P1, and so on. Topcon's own dialect: differences **unknown**.

### BINEX

**Verdict:** partly specified (record frame and observation record 0x7f-05 via public source)
[Public description](https://www.unavco.org/data/gps-gnss/data-formats/binex/binex.html). Record: sync byte (`C2` little-endian, `E2` big-endian; `C8`/`E8` enhanced CRC; `D2 F2 D8 F8` reversible), record id, length, message, checksum. Ids: 00 site metadata, 01 ephemerides, 7e ancillary, 7f observations (05 = Trimble NetR8 and later).
Reader: RTKLIB [binex.c](https://raw.githubusercontent.com/tomojitakasu/RTKLIB/rtklib_2.4.3/src/rcv/binex.c). Samples: none found.

### Closed raw formats

| Format | Verdict and what is known |
|---|---|
| Trimble `.T01 .T02 .T04`, `.DAT` | **closed: use export RINEX.** Compressed logs. Trimble's free Convert to RINEX reads DAT, T00-T04, RT17, RT27 and writes RINEX 2.10, 2.11, 3.02 to 3.05, 4.01, 4.02 ([page](https://help.fieldsystems.trimble.com/tbc/17261.htm), read 2026-12-24) |
| Trimble RT17/RT27 | **partly specified**: no public Trimble document found; RTKLIB's [rt17.c](https://raw.githubusercontent.com/tomojitakasu/RTKLIB/rtklib_2.4.3/src/rcv/rt17.c) decodes RT17 packets |
| Leica MDB (`.m00`), LB2 | **closed: use export RINEX** (Infinity, Leica converter). The unmaintained teqc translates both ([teqc](https://www.unavco.org/software/data-processing/teqc/teqc.html), not opened) |
| CHC `.HCN` | **closed: use export RINEX** with CHC's converter ([Phoenix LiDAR note](https://docs-6.phoenixlidar.com/rover/theory-and-workflow/download-data/gnss-reference-station-data), read 2026-12-24) |

All raw formats map to *raw GNSS epoch data*; antenna height and type often come only from the field file.

---

## RTCM 2.x, RTCM 3.x, NTRIP

**Verdict:** RTCM 3 partly specified: frame, station messages and MSM header here; the observation cells through the open decoders. NTRIP 1 specified here

1. **Name and use.** RTCM Special Committee 104: 10402 (version 2), 10403 (version 3). Correction streams of base stations and networks; also logged to `.rtcm3`, `.rtcm`. NTRIP: transport over the internet, BKG, 2003; version 2 is RTCM 10410.
2. **Status.** The RTCM standards are sold; not bought, not read. **All below is from open decoders and tested on real streams**, not from the standard. NTRIP 1: free [BKG document](https://igs.bkg.bund.de/root_ftp/NTRIP/documentation/NtripDocumentation.pdf) (read before its robots.txt was seen), which leaves out the message examples.
3. **Container.** Binary, big-endian bit fields. Frame: byte `D3`; 6 zero bits; 10 bits length n; n bytes of message; 3 bytes CRC-24Q (polynomial 1864CFB hexadecimal, start 0) over everything before it. The message begins with its number in 12 bits.
4. **Messages** (names as the decoders use them)

| Message | Content |
|---|---|
| 1001-1004, 1009-1012 | legacy GPS, GLONASS observations |
| 1005, 1006 | reference station **ARP** in ECEF, 0.1 mm; 1006 adds the antenna height above the marker |
| 1007, 1008, 1033 | antenna; antenna and serial; antenna, serial, receiver, firmware, serial |
| 1013, 1230 | system parameters; GLONASS code-phase biases |
| 1019, 1020, 1042, 1044-1046 | ephemerides GPS, GLONASS, BeiDou, QZSS, Galileo F/NAV and I/NAV |
| 107x, 108x, 109x, 110x, 111x, 112x, 113x | MSM1-7 observations: GPS, GLONASS, Galileo, SBAS, QZSS, BeiDou, NavIC. MSM4 and 6: code, phase, C/N0; 5 and 7 add Doppler; 6 and 7 finer |

   *1005:* number 12 bits; station 12; ITRF year 6; GPS, GLONASS, Galileo, reference-station flags 1 each; X 38 signed; oscillator 1; reserved 1; Y 38; quarter cycle 2; Z 38. *1006:* then antenna height 16 bits. All lengths × 0.0001 m.
   *MSM header:* number 12; station 12; epoch 30; "more follow" 1; issue 3; reserved 7; clock steering 2; external clock 2; smoothing 1; interval 3; satellite mask 64 (first bit = satellite 1); signal mask 32; then the cell mask (satellites × signals).
   Epoch: milliseconds of the week, in **BeiDou time** for BeiDou (14 s behind GPS), for GLONASS 3 bits day and 27 bits milliseconds of the day in Moscow time.

   **Real** message 1006 (hexadecimal): `3ee00003841a8692bfb44b4bf4fab7dc37628a0157` = 1006, station 0, ITRF year 0, GPS + GLONASS + Galileo, X 1 762 489.6191, Y -5 027 633.8438, Z -3 496 008.8438 m (Santiago de Chile, 570.769 m), antenna height 0.0343 m.
5. **Traps.** The frame of the station is not named: the ITRF year is 0 in both logs. Ask the network. 1005 gives the ARP, not the marker; when 1006 has a height, marker = ARP - height along the vertical. A network (VRS) station is not a real point. Message 1013 and the week are often missing: the date must come from elsewhere.
6. **Mapping.** Observations to raw GNSS epoch data; 1005/1006/1033 to station metadata. For files the safe route is conversion to RINEX by RTKLIB `convbin`.
7. **Open readers.** RTKLIB [rtcm3.c](https://raw.githubusercontent.com/tomojitakasu/RTKLIB/rtklib_2.4.3/src/rtcm3.c), [rtcm2.c](https://raw.githubusercontent.com/tomojitakasu/RTKLIB/rtklib_2.4.3/src/rtcm2.c) (BSD 2-clause); [pyrtcm](https://github.com/semuconsulting/pyrtcm) (BSD 3-clause).
8. **Samples, tested 2026-12-24** ([pyrtcm tests](https://github.com/semuconsulting/pyrtcm/tree/main/tests)):

   | File | Bytes | SHA-256 | Result |
   |---|---|---|---|
   | `pygpsdata-RTCM3.log` | 2 387 | `06e1285a489da02d822d2ee240b9fe4aec62bbdaf17e7d61bbf91e12a103ad0e` | 11 messages, all CRC right; GPS and BeiDou epochs differ by 14.000 s |
   | `pygpsdata-NTRIP-USCL00CHL0.log` | 4 606 | `22d80aa368978c5e5622a1e328d4f340090102788727b6a3b14c5b5ccfa0bad8` | 35 different messages, all CRC right; 1033 = `SEPCHOKE_B3E6   SPKE`, 5856, `SEPT POLARX5`, 5.5.0 |

   The observation cells of the MSM messages were not decoded here. RTCM 2 was not tested. RTKLIB also has `rcvraw/testglo.rtcm3`, `testglo.rtcm2`, `GMSD7_20121014.rtcm3`.
9. **Sources.** Decoders, BKG document, logs; read 2026-12-24.

**NTRIP 1.** The client asks a caster by HTTP for a *mountpoint*, `User-Agent` begins with `NTRIP`, password in Basic form (readable by anyone on the way). Without a mountpoint, or with a wrong one, it gets the source table: `SOURCETABLE 200 OK`, lines with `;` between the fields, end `ENDSOURCETABLE`.
`STR` line: 1 type, 2 mountpoint, 3 identifier, 4 format, 5 message types with interval in brackets, 6 carrier (0 no, 1 L1, 2 L1 and L2), 7 systems, 8 network, 9 country, 10 latitude, 11 longitude (east, 0-360 allowed), 12 NMEA needed (1 = send GGA: a virtual station), 13 solution (0 single base, 1 network), 14 generator, 15 compression, 16 access (`N B D`), 17 fee, 18 bit rate, last: free text. `CAS` = other casters, `NET` = networks.
**Invented:** `STR;TEST0;Testville;RAW;Compact(1);2;GPS+GLO;NONE;ZZZ;47.50;8.25;0;0;Test receiver;none;B;N;3600;none`. The table names no reference frame. NTRIP is not a file format.

---

## Solutions and baselines

### RTKLIB `.pos` and `.stat`

**Verdict:** specified here

1. **Name and use.** Solution and status files of RTKLIB (T. Takasu) and its forks (rtklibexplorer "demo5"), RTKPOST, RTKRCV, Emlid Studio. `.pos`, `.pos.stat`.
2. **Status.** No document apart from the RTKLIB manual (appendix B.1, not opened); the writer is open: [solution.c](https://raw.githubusercontent.com/tomojitakasu/RTKLIB/rtklib_2.4.3/src/solution.c), [rtkpos.c](https://raw.githubusercontent.com/tomojitakasu/RTKLIB/rtklib_2.4.3/src/rtkpos.c) (BSD 2-clause).
3. **Container.** ASCII. Lines with `%` = header (options, optional). Separator is a blank by default but can be set. Metres, degrees.
4. **Records, `.pos`:** one line an epoch.

| Field | Format | Content |
|---|---|---|
| time | `yyyy/mm/dd hh:mm:ss.sss`, or week and seconds | GPS time, UTC or JST: **see the title line** (`GPST`, `UTC`, `JST`) |
| position | `F14.9 F14.9 F10.4` | latitude, longitude, height; or both angles as degrees, minutes, seconds in three fields each |
| | `3F14.4` | X, Y, Z; or **E, N, U of the baseline** from the reference position |
| Q | `I3` | 1 fixed, 2 float, 3 SBAS, 4 DGPS, 5 single, 6 PPP |
| ns | `I3` | satellites |
| three sigmas | `F8.4` | with latitude and longitude: **north, east, up**; X, Y, Z; or east, north, up |
| three cross terms | `F8.4` | with latitude and longitude: ne, eu, un; X, Y, Z: xy, yz, zx; baseline: en, nu, ue. **Signed roots of the covariances**: covariance = sign(v)·v² |
| age, ratio | `F6.2`, `F6.1` | age in s = rover time - base time (negative = base later); ratio of the ambiguity test |
| optional | | velocity (three values, sigmas, cross terms) |

   Header: `% ref pos` = position of the base; `% antenna1`, `% antenna2` = type and delta (E, N, U); `% (lat/lon/height=WGS84/ellipsoidal,...)` = datum and kind of height.

   **Real**, from JOSM's `rtklib_example.pos`:

```
% ref pos   : 47.060027749  -1.350495019   84.8600
% (lat/lon/height=WGS84/ellipsoidal,Q=1:fix,2:float,3:sbas,4:dgps,5:single,6:ppp,ns=# of satellites)
%  GPST                  latitude(deg) longitude(deg)  height(m)   Q  ns   sdn(m)   sde(m)   sdu(m)  sdne(m)  sdeu(m)  sdun(m) age(s)  ratio
2019/06/08 08:23:20.400   46.948018473   -1.486853406    95.6833   1   8   0.0337   0.0077   0.0232  -0.0093   0.0056   0.0195  -0.60  137.6
```

   08:23:20.4 GPS time; ellipsoid height 95.6833 m; fixed, 8 satellites; sigma north 33.7 mm, east 7.7, up 23.2; covariance north-east = -(0.0093)² = -8.6·10^-5 m²; base observation 0.6 s later; ratio 137.6.

   **`.stat`:** comma separated, week and time of week first:

| Line | Fields after `week,tow` |
|---|---|
| `$POS` | stat, X, Y, Z float, X, Y, Z fixed (m) |
| `$VELACC` | stat, velocity E, N, U, acceleration E, N, U, both float, then the same fixed |
| `$CLK` | stat, one more number, then clock GPS, GLONASS-GPS, Galileo-GPS, BeiDou-GPS (ns) |
| `$ION` | stat, satellite, azimuth, elevation, vertical delay L1 float, fixed (m) |
| `$TROP` | stat, receiver (1 rover, 2 base), zenith delay float, fixed (m) |
| `$HWBIAS` | stat, frequency, bias float, fixed (m/MHz) |
| `$SAT` | satellite, frequency, azimuth, elevation, code residual, phase residual (m), valid, C/N0, ambiguity flag (1 float, 2 fixed, 3 hold), slip, lock, outage, slip count, reject count |
5. **Traps.** `geodetic` in the header means the **height above the geoid**, not the ellipsoid. The cross terms are neither covariances nor correlations. RTKLIB 2.4.3 prints the last title as `sdue`; the order is the one above. The time may be cut to whole seconds, so that two lines have the same time. The frame is that of the base coordinates, whatever "WGS84" says. In degree-minute-second form the sign is only on the degrees.
6. **Mapping.** GNSS position with covariance; the baseline form = vector with covariance (turn it by the reference position).
7. **Open readers.** RTKLIB `readsol`; JOSM `RtkLibPosReader` (GPL).
8. **Samples, tested 2026-12-24** ([JOSM test data](https://github.com/JOSM/josm/tree/master/nodist/data), GPL project):

   | File | Bytes | SHA-256 | Result |
   |---|---|---|---|
   | `rtklib_example.pos` | 20 503 | `b406200ff53880711ea0efe56677d0ed7017023925873eae86a86b2ea7d585e4` | 137 epochs (109 fixed); every covariance matrix built as above is positive definite; with the last two cross terms exchanged 42 are not, which proves the order |
   | `rtklib_example2.pos` | 1 721 | `f7e5a2d57988d6e60429eceb9cbb7aeed549741ff82e76d5525a8cac118e2e16` | 6 epochs, times cut to seconds |

   No real `.stat`, baseline or X, Y, Z file was tested: those come from the source code.
9. **Sources.** solution.c, rtkpos.c, samples; read 2026-12-24.

### GVX 1.0: GNSS Vector Exchange (NGS, also Trimble export)

**Verdict:** specified here

1. **Name and use.** GNSS Vector Exchange format, D. Gillins and I. Sellars, NOAA National Geodetic Survey; 1.0 of 4 February 2021. `.gvx`, `.xml`. Made to carry RTK, network RTK and post-processed vectors with covariance into a network adjustment. Written by Trimble Access through the stylesheet [GNSS Vector Exchange.xsl](https://help.fieldsystems.trimble.com/trimble-access-downloads/Stylesheets/GeneralSurvey/GNSS%20Vector%20Exchange.xsl); read by [OPUS-Projects](https://geodesy.noaa.gov/OPUS-Projects/user_guide/section9.html); [exported by Trimble Business Center](https://help.fieldsystems.trimble.com/tbc/26412.htm). **The best open route for GNSS vectors, and the best Trimble route.**
2. **Status.** Public: [description](https://nweb.ngs.noaa.gov/data/formats/GVX/gvx_documentation.pdf), [schema](https://geodesy.noaa.gov/data/formats/GVX/schema_gvx.xml), [page](https://geodesy.noaa.gov/data/formats/GVX/). Work of the US government.
3. **Container.** XML, UTF-8, root `GVX VERSION="1.0"`, no namespace. Metres and decimal degrees only; `Datetime` in **GPS time**, `YYYY-MM-DDThh:mm:ss.ss`.
4. **Elements** (o = optional; `ID` values link the records)

| Element | Content |
|---|---|
| `SOURCE_DATA` (one) | `NAME`, `CREATED_DATE`, `APPLICATION` (`NAME VERSION`, o `MANUFACTURER`), `CONVERTED_BY` |
| `PROJECT_INFORMATION` (one) | `TITLE`, o `EMAIL_ADDRESS`, `PARTY_CHIEF`, `AGENCY`, `START_DATE`, `END_DATE`, o `REMARK` |
| `REFERENCE_SYSTEM` (1-n) | `ID` = number in the ISO Geodetic Register (126 NAD 83(2011), 101 MA11, 188 PA11, 153 IGS14, 724 IGb14, 159 IGb08, 131 WGS 84 (G1762)), o `CODE`, `NAME`, `LINEAR_UNIT`, `ANGULAR_UNIT` (each `NAME`, o `SIGNIFICANT_DIGITS`, o `CONVERSION_FACTOR`: what was applied **before** writing) |
| `EQUIPMENT` (2-n) | `ID`; `RECEIVER` `TYPE SERIAL_NUMBER FIRMWARE_VERSION`; `ANTENNA` `TYPE` (IGS name), o `CALIBRATION_TYPE` (`Absolute`, `Relative`), o `CALIBRATION_SOURCE`, `SERIAL_NUMBER` |
| `SURVEY_SETUP` (1-n) | `ID`; `SOLUTION_TYPE` (`Single-baseRTK`, `NetworkRTK`, `Post-processed`); `OPERATOR`; `PROCESSING_SOFTWARE`; o `CORRECTOR_FORMAT`; o `NETWORKRTK` (`MOUNT_POINT`, `TYPE` = `VRS MAC MAX i-MAX FKP RTX Other`, address, port) |
| `POINT` (n) | `ID`, `NAME`, o `CODE`, `EQUIPMENT_ID`, `ARP_HEIGHT` (mark to ARP, vertical), `POINT_TYPE` (`Keyed-in Code Float Fixed PartialFixed Adjusted`, `PPP Solution`), o `NETWORK_LOCATION`, o `TILT_COMPENSATOR` (1 or 0), `COORDINATES`: `REFERENCE_SYSTEM_ID`, `EPOCH` (decimal year), `GEODETIC_COORDINATES` (`LATITUDE LONGITUDE ELLIPSOIDAL_HEIGHT`), o `GEOCENTRIC_COORDINATES` (`X Y Z`), o `CORRELATION_MATRIX_LOCAL` (`SDN SDE SDU PNE PNU PEU`), o `CORRELATION_MATRIX` |
| `GNSS_VECTOR` (n) | `ID`, `INITIAL_POINT_ID`, `TERMINAL_POINT_ID`, `SURVEY_SETUP_ID`, `OBSERVATION_TIME` (`START`, `END`, o `UTC_OFFSET` = local - UTC in hours, o `LEAP_SECONDS`), `QUALITY_CONTROL` (o `EPOCHS_USED`, o `MASK`, o `RMS`, o `DILUTION_PRECISION`, o `SATELLITE_USED`, `ORBIT`: `TYPE` = `Final Rapid Broadcast`, `Ultra-rapid observed half`, `Ultra-rapid predicted half`; `SOURCE`; o `REFERENCE_SYSTEM_ID`; o `CORRECTOR_AGE` in s) |
| `GNSS_VECTOR/ECEF_DELTAS` | `DX DY DZ`: **mark to mark**, terminal minus initial point, geocentric axes; antenna heights are already applied |
| `GNSS_VECTOR/CORRELATION_MATRIX` | `SDX SDY SDZ` standard deviations (m), `PXY PXZ PYZ` **correlations** |
| `SESSION` (o, n) | attributes `ID`, `TOTAL_VECTORS`; `SESSION_TIME`; `CROSS_CORRELATION_MATRIX` with attribute `ORDER` (`XYZ`) and n(n-1)/2 `CCM_BLOCK` (`VECTOR_ID_COL`, `VECTOR_ID_ROW`, `CORRELATIONS` = nine values, comma separated; the description shows no order beyond `ORDER`: ask for a sample before reading them) |

   **Real**, from the NGS sample (lines left out):

```
<GNSS_VECTOR>
  <INITIAL_POINT_ID>00000045</INITIAL_POINT_ID>
  <TERMINAL_POINT_ID>00000057</TERMINAL_POINT_ID>
  <ECEF_DELTAS>
    <DX>43963.2117028116</DX>  <DY>-9932.1208660826</DY>  <DZ>-23217.5306241941</DZ>
  </ECEF_DELTAS>
  <CORRELATION_MATRIX>
    <SDX>0.00562616507579</SDX>  <SDY>0.01601647336245</SDY>  <SDZ>0.01478952423068</SDZ>
    <PXY>-0.45317068576054</PXY>  <PXZ>0.36179992590177</PXZ>  <PYZ>-0.78267735403562</PYZ>
  </CORRELATION_MATRIX>
</GNSS_VECTOR>
```

   Vector of 50.7 km from point 45 to 57; variance of X = 5.626² = 31.65 mm²; covariance XY = -0.45317 × 5.626 × 16.016 = -40.8 mm².
5. **Traps.**
   - **Frame of the vector.** The description says that deltas are in the frame of the `ORBIT`. In the sample, `ORBIT` names IGS14 (153), but every vector equals the difference of its two points in **NAD 83(2011)** (126) to 0.0001 mm. So test: if delta = difference of the points, the vector is in the points' frame. The two frames are turned by about 0.03", some 7 mm on 50 km.
   - Correlations, not covariances. RTK vectors from one base are correlated, and nothing says so when `SESSION` is missing.
   - A keyed-in base has `EQUIPMENT_ID` too, and `ARP_HEIGHT` 0.0000 may mean "not known".
   - `EPOCH` belongs to the points, not to the vectors.
6. **Mapping.** `GNSS_VECTOR` to GNSS vector with full 3 × 3 covariance (class *reduced*); `POINT` to approximate or control points by `POINT_TYPE`; `EQUIPMENT` and `ARP_HEIGHT` to metadata, **not** applied again.
7. **Open readers.** None found. NGS's own converter `jxl2gvx.m` is named in the sample, not published on the page. For JobXML itself see the [schema](https://ww2.trimble.com/schema/JobXML/6_2/JobXMLSchema-6.30.xsd): `ECEFDeltas` there are between antennas; the stylesheet reduces them to the ground first.
8. **Sample, tested 2026-12-24.** [`sample_gvx.xml`](https://geodesy.noaa.gov/data/formats/GVX/sample_gvx.xml), 50 235 bytes, SHA-256 `766686ea6db466beb0388ed2e335ff6294760bf78864a2a546eace049bd56e7c`: 20 points, 18 vectors, all with a positive definite matrix; geodetic and geocentric coordinates agree to 0.0001 mm on GRS 80; no `SESSION`. The page has three more: `052.jxl_1p0.gvx`, `053...`, `054...`. Schema: 59 719 bytes, SHA-256 `9cbb540957edbfa6a849e328231bd902c80630e33b545406a42488dae3bd7643`; it also accepts `metres`.
9. **Sources.** Description (read in full), schema (value lists), sample; read 2026-12-24. Agrees with [M5, I.11](../math/05-gnss.md), which names the frame trap too.

### NGS G-file

**Verdict:** specified here: columns, order rules and an annotated excerpt are in [01, NGS Bluebook](01-total-station-and-field-jobs.md#ngs-bluebook-b-file-and-g-file)
[FGCS Blue Book Annex N](https://www.ngs.noaa.gov/FGCS/BlueBook/pdf/Annex_N.pdf) was opened: it lists the coordinate system codes that a vector may carry, e.g. 34 NAD 83(2011) epoch 2010.00, 39 ITRF2020, 40 IGS20. Record layouts: see the [Blue Book](https://www.ngs.noaa.gov/FGCS/BlueBook/).

### Others

| Format | Verdict and what is known |
|---|---|
| SINEX 2.02 (`.snx`) | specified in its own section below |
| STAR*NET `.gps` | specified in [01](01-total-station-and-field-jobs.md#starnet-dat-input-and-gps-vectors): G0 name, G1 dX dY dZ, G2 = XX YY ZZ, G3 = XY XZ YZ: covariances in m², or sigmas and correlations, as the option `.GPS WEIGHT` says; G4 offset; always metres |
| Trimble `.asc` (Data Exchange Format), TDEF | **not laid out in any of our files.** [01, Trimble other exports](01-total-station-and-field-jobs.md#trimble-job-dc-v10-other-access-exports-tdef) says only where the public stylesheet that defines it is. Order and units of vector and covariance: not checked **[unverified]**; read the stylesheet before writing a reader |
| LandXML `GPSVector`, `GPSPosition`, `GPSQCInfoLevel1/2` | attributes in the LandXML tables of [03](03-exchange-and-cad.md): dX, dY, dZ from `setupID_A` to `setupID_B`; covarianceXX, XY, XZ, YY, YZ, ZZ. The schema states **neither the frame of the vector nor the unit of the covariance, nor whether `referenceVariance` is applied**, and no sample has a vector: test as 03 says |
| GeoLab `.iob` | specified in [01](01-total-station-and-field-jobs.md#geolab-iob): `DXYZ`, matrix in X, Y, Z (`CT`) or **north, east, up** (`LG`), upper triangle, covariance, correlation or weight |
| Leica SKI ASCII (`.asc`) | own section below |
| OPUS report, OPUS-Projects | below |
| CSRS-PPP, AUSPOS | below |

### Leica SKI ASCII (`.asc`): points and baselines

**Verdict:** partly specified: baseline lines read from a published example; no Leica document found

1. **Name and use.** SKI ASCII, from Leica SKI, SKI-Pro, Leica Geo Office and Infinity. "Baseline vector" is the point format plus baseline lines. Read by STAR*NET, Columbus, SurvNET.
2. **Status.** No public Leica description found. Tried on 2026-12-24: four web searches; Leica Infinity help (says only that vectors are always WGS 84); SurvNET manual, Columbus manual, MicroSurvey help desk. The table below is from an [example shown by Surveying Made Easy](https://easysurveying.wordpress.com/2017/03/03/extracting-variance-covariance-matrix-information-from-ski-pro-leica-geo-office-ascii-files-and-adjust-gps-baselines-in-linz-snap/) (2017), whose author labelled the matrix line.
3. **Container.** ASCII lines; the first two characters are the record type; values apart by blanks. Metres, WGS 84 Cartesian (when exported so).
4. **Records**

| Start | Content |
|---|---|
| `@%Unit:`, `@%Coordinate type:`, `@%Reference ellipsoid:` | header: `m`, `Cartesian`, `WGS 1984` |
| `@#` | point: name, X, Y, Z, an integer (12 in the example; meaning **unknown**) |
| `@+` | start of a baseline: reference point, X, Y, Z |
| `@-` | rover point, **dX, dY, dZ** |
| `@=` | **m0, then the cofactors qxx, qxy, qxz, qyy, qyz, qzz** |
| `@:`, `@;` | two numbers each; by value and place the antenna height and offset of the reference and of the rover (**our reading, not confirmed**) |
| `@*` | date and time `dd.mm.yyyy hh:mm:ss` (start or end: **unknown**) |
| `@E` | four numbers, all zero in the example: **unknown** |

   **Real** (read from the picture on that page):

```
@%Unit:               m
@%Coordinate type:    Cartesian
@%Reference ellipsoid: WGS 1984
@#JR18           -2929048.6785   5075284.3839  -2511418.2153              12
@+ROB23          -2933695.3479  5071128.2577 -2514423.3421
@-JR20              5694.3801     4918.5968     3321.9881
@=     1.6353  0.00000021 -0.00000021  0.00000009  0.00000044 -0.00000015  0.00000015
@;       1.6310         0.0000
@*18.11.2011 13:39:05
```

   Baseline ROB23 to JR20. **Covariance = m0² × cofactor:** variance of dX = 1.6353² × 0.21·10^-6 = 0.5616·10^-6 m², sigma 0.75 mm; dY 1.08 mm; dZ 0.63 mm. The page's own results are the same.
5. **Traps.** The matrix is **not** a covariance matrix: without m0² the sigmas here are 1.6 times too small. Even with it they are far too optimistic (the author scales by 5 and more). Only two digits are left of the cofactors; Infinity 2.3 has a form with more. Export with Cartesian WGS 84, covariance and antenna heights on, as [MicroSurvey advises](https://helpdesk.microsurvey.com/article/1344-importing-post-processed-vectors-from-infinity).
6. **Mapping.** `@+`, `@-`, `@=` to a GNSS vector with covariance; `@#` to approximate points.
7. **Open readers.** None found.
8. **Sample.** Only the picture (`untitled5.png`, 29 912 bytes, SHA-256 `57ff639256582ff9b8791821812c770841b481ce95ac50a1a54d95579ecb6875`). Test: ROB23 + vector = point JR18 to 0.1 mm; for JR20 the `@#` coordinates differ from it by 3.2, 3.9 and 6.0 m, so **`@#` lines are not always the end of the vector**. **Ask for one real file with known antenna heights before the reader is trusted.**
9. **Sources.** As named; read 2026-12-24.

### OPUS solution report: text, extended text, XML

**Verdict:** standard report and XML (standard and extended) specified here; the extended *text* was not seen, its content is the same as the extended XML

1. **Name.** NGS Online Positioning User Service: OPUS-S (static, 2 h or more) and OPUS-RS (rapid static). Sent by e-mail; the upload page offers standard, extended and XML output. Read by STAR*NET (extended text), opusxml.
2. **Status.** Public, US government; the text layout is shown in [About OPUS](https://geodesy.noaa.gov/OPUS/about.jsp). For the XML NGS wrote a schema, `opusXml.xsd`; no NGS address for it was found, a copy is in [opusxml](https://github.com/mrahnis/opusxml/tree/main/examples/opus) (not from the issuer). The text layout has changed over the years.
3. **Container.** Text: `LABEL: value` pairs, often two on one line, and two columns of coordinates: left NAD 83, right ITRF or IGS. XML: UTF-8, root `OPUS_SOLUTION`, no namespace. Metres and degrees.
4. **Records, text.**

| Label | Content | Class |
|---|---|---|
| USER, DATE, TIME, RINEX FILE, SOFTWARE, EPHEMERIS, NAV FILE | processing data; **USER is a personal e-mail address: drop it** | meta |
| START, STOP | first and last observation | meta |
| ANT NAME, ARP HEIGHT | antenna; height of the ARP over the mark in m | raw |
| OBS USED, # FIXED AMB, OVERALL RMS | used / total : percent; phase RMS in m. In OPUS-RS the last two are quality indicators and a unitless normalised RMS | quality |
| REF FRAME | left frame and epoch, right frame and epoch | meta |
| X, Y, Z | value(m) and accuracy(m), twice | coordinate + quality |
| LAT, E LON, W LON, EL HGT | degrees minutes seconds, or m; accuracy in m | coordinate + quality |
| ORTHO HGT | value, accuracy, `[NAVD88 (Computed using GEOID18)]` | coordinate |
| UTM and SPC block | zone; Northing (Y), Easting (X), Convergence [degrees], Point Scale, Combined Factor | coordinate |
| US NATIONAL GRID DESIGNATOR | grid reference | coordinate |
| BASE STATIONS USED | PID, designation, latitude, longitude, distance (m) | meta |
| NEAREST NGS PUBLISHED CONTROL POINT | same columns | meta |

   **Real** (About OPUS):

```text
 REF FRAME: NAD_83(2011)(EPOCH:2010.0000)          ITRF2014 (EPOCH:2022.1554)
         X:  1342663.281(m)   0.002(m)        1342662.331(m)   0.002(m)
         Y: -4680480.882(m)   0.006(m)       -4680479.449(m)   0.006(m)
         Z:  4105726.867(m)   0.005(m)        4105726.841(m)   0.005(m)
       LAT:   40 19 37.75141      0.003(m)       40 19 37.78518      0.003(m)
     W LON:   73 59 37.31975      0.004(m)       73 59 37.34171      0.004(m)
    EL HGT:          -30.128(m)   0.006(m)              -31.395(m)   0.006(m)
 ORTHO HGT:            2.554(m)   0.049(m) [NAVD88 (Computed using GEOID18)]
```

   NAD 83(2011) epoch 2010.00: X 1342663.281 m, accuracy 0.002; latitude 40°19'37.75141" N, longitude 73°59'37.31975" W, ellipsoid height -30.128 m. Right: the same point in ITRF2014 at epoch 2022.1554. Converting the left X, Y, Z with GRS 80 gives the left latitude, longitude and height (recomputed here).

   **Records, XML** (o = optional; attributes after `@`)

| Element | Content |
|---|---|
| root | `@SID`, o: solution number |
| `SOLUTION_TIME`, `OBSERVATION_TIME @START @END`, `SOFTWARE_VERSION @PAGES @OPUS` | times end in `Z` |
| `CONTRIBUTOR` | `EMAIL` (**personal: drop**), o `AGENCY @URL` |
| `DATA_SOURCES` | `RINEX_FILE`, `EPHEMERIS_FILE @TYPE`, `NAV_FILE`, `ANTENNA` (`NAME`, `ARP_HEIGHT @UNIT`) |
| `DATA_QUALITY` | `ACCURACY @UNIT` (`LAT LONG EL_HEIGHT`), `PERCENT_OBS_USED @TOTAL @USED`, `PERCENT_AMB_FIXED @TOTAL @FIXED`, `RMS @UNIT` |
| `POSITION` (exactly 2) | `REF_FRAME`, `EPOCH` (decimal year), `COORD_SET`: `RECT_COORD` with three `COORDINATE @AXIS @UNIT @UNCERTAINTY`; `ELLIP_COORD`: `LAT`, `EAST_LONG`, o `WEST_LONG` (each `DEGREES MINUTES SECONDS`), `EL_HEIGHT @UNIT` |
| `ORTHO_HGT @UNCERTAINTY @UNIT @SOURCE` | height; SOURCE names datum and geoid |
| `PLANE_COORD_INFO` | 2 `PLANE_COORD_SPEC @TYPE @ZONE` (`UTM`, `SPC`): `NORTHING EASTING CONVERGENCE SCALE CF` (combined factor); `USNG` |
| `BASE_STATION_USED` (3) | `PID STATION_ID DESIGNATION LATITUDE LONGITUDE` (`N395913.27663`, `W0764424.53717`) `DISTANCE` (m) |
| `NGS_PUBLISHED_CONTROL_POINT`; `NOTE` | nearest mark; disclaimer |
| extended: `BASE_STATION_INFORMATION`, `REMOTE_STATION_INFORMATION` | rows `XYZ`, `NEU`, `LLH`; the meaning is in `@ATTR`, the values are split by a vertical bar: mark, velocity, mark to ARP, ARP to L1 and L2 phase centre; per baseline (`BASELINE_NAME`, `BASELINE_STATS`) the new phase centre, ARP and `NEW MON @ epoch` |
| extended: `G_FILES` | per baseline the G-file records A, B, I, C, D ([01](01-total-station-and-field-jobs.md)), fields split by a vertical bar |
| extended: `OBSERVATIONS` | number of observations by satellite |
| extended: `COVARIANCE_MATRIX @PARM @UNIT` | `XYZ` and `ENU`, `ROW1` to `ROW3`, meters^2 |
| extended: `NETWORK_ACCURACY @DIR` | horizontal, vertical, m |
| `MARK_METADATA`, `MARK_HISTORY` | only for solutions shared with NGS: PID, designation, stamping, monument, stability, description |

   **Real**, from `JV4124_11132132452.xml` (indents and lines left out; vertical bars as in the file):

```
<COORDINATE AXIS="X" UNIT="m" UNCERTAINTY="0.007">1097642.684</COORDINATE>
<XYZ ATTR="NEW MON @ 2011.3553">1097642.6807|-4830731.4144|4004163.9863</XYZ>
<RECORD_TYPE_C>C00090005|145193625|7|-121221152|20|-186679589|15|X1301AOBS1X1301AUSN3</RECORD_TYPE_C>
<COVARIANCE_MATRIX PARM="XYZ" UNIT="meters^2">
<ROW1>0.0000007133|-0.0000001068|0.0000001158</ROW1>
```

   X = 1 097 642.684 m in IGS08 at 2011.3553, the mean of three baselines (…2.6807, .6834, .6876), and 0.007 is their **range** (0.0069). C record: from station 9 (OBS1) to station 5 (USN3) dX = 14 519.3625 m, sigma 0.7 mm; dY = -12 122.1152 m, 2.0 mm; dZ = -18 667.9589 m, 1.5 mm: **CORS minus user mark**, at the epoch of observation. Variance of X = 7.133·10^-7 m², sigma 0.84 mm.
5. **Lost or ambiguous.** The accuracies of OPUS-S are **peak-to-peak ranges** of three baselines, not standard deviations; those of OPUS-RS are standard deviations (About OPUS says both). The XML calls both `UNCERTAINTY`. The covariance matrix is of the opposite kind: formal and far too small (0.8 to 1.8 mm, where the ranges are 6 to 8.5 mm); STAR*NET offers a factor for it. `REF_FRAME` may hold the epoch too: `IGS08 (EPOCH:2011.3553)`. XML numbers are padded with blanks. The sample `PLANE_COORD_SPEC` gives metres; other units go by `@UNIT`.
6. **Mapping.** GNSS position with frame, epoch and quality of kind "range" (OPUS-S) or "standard deviation" (OPUS-RS); orthometric height with geoid model. From the extended form also three vectors with sigmas and correlations (the G-file records), which share the rover's data and so are not independent.
7. **Open readers.** [opusxml](https://github.com/mrahnis/opusxml) (Python, BSD 3-clause): standard XML. NGS's [web service](https://geodesy.noaa.gov/api/opus/meta) for shared solutions uses other names in JSON (`ellHt`, `ellHtP2p`, `orthoHt`, `refFrame`, `epoch`...).
8. **Samples, tested 2026-12-24** (from opusxml, BSD 3-clause; they hold e-mail addresses: do not copy them on):

   | File | Bytes | SHA-256 | Result |
   |---|---|---|---|
   | `2010096o.10o.xml` | 3 984 | `e48156eb227d472f714be907b90ffef3d7d7e54a46ac2b4f417e2a92acdbf6be` | standard; X, Y, Z and latitude, longitude, height agree to 0.3 mm in both frames (GRS 80) |
   | `JV4124_11132132452.xml` | 18 939 | `ad60ac9feeb247e191ddfc1f731efc58a355ea60246f6a9c6ef6ccd8b909683f` | extended and shared; means and ranges as printed (Z: 8.5 mm, printed 0.008); C record = CORS - mark to 0.1 mm; matrix `ENU` = turned `XYZ` to 10^-9 m² |
   | `opusXml.xsd` | 21 570 | `b61c8a5a9e0eff0d7c544320098c8d803b23fdca08b8db79df9e24049c279d21` | source of the element table |

   No real e-mail in text form was tested, and none of OPUS-RS.
9. **Sources.** About OPUS; [OPUS article by NGS authors](https://nweb.ngs.noaa.gov/TOOLS/Professional_Surveyor_Articles/OPUS.pdf) (mean and range); [MicroSurvey on OPUS stations](https://s3.microsurvey.com/support/Knowledgebase/SN_Troubleshooter/Opus.pdf); the schema and files above; read 2026-12-24.

### OPUS-Projects

**Verdict:** a set of known formats; its own XML report not specified

NGS network adjustment on the web. [User guide, 12.5](https://geodesy.noaa.gov/OPUS-Projects/user_guide/section12.5.html) (read 2026-12-24) lists eleven outputs, among them: report `.txt` and `.xml`, B-file `.bfile`, G-file `.gfile`, processing log `.sum`, SINEX `.snx`, Serfil `.serfil`. The log is PAGES output for a session, GPSCOM output for the preliminary network solution and for projects without a tracking ID, and ADJUST output for the later network solutions of a project with one. The SINEX comes only with a preliminary solution. **Import order:** SINEX (above), else G-file with the Serfil or B-file for the names ([01](01-total-station-and-field-jobs.md)); it imports GVX ([section 9](https://geodesy.noaa.gov/OPUS-Projects/user_guide/section9.html)). The layout of the `.xml` report is not in the guide's page, and no sample was found: projects are behind a login. Do not assume that it equals `OPUS_SOLUTION`.

### CSRS-PPP

**Verdict:** specified here (`.sum`, `.pos`, `.csv`, `.tro`, `.clk`)

1. **Name and use.** Precise point positioning service of Natural Resources Canada, Canadian Geodetic Survey; software SPARK, here 5.11.0 (version 5 of the program, "version 3" of the service since 2020). The user gets a ZIP with `.sum` (summary), `.pos` (each epoch), `.csv`, `.tro` (troposphere), `.clk` (receiver clock) and a PDF.
2. **Status.** Public: [service information](https://webapp.csrs-scrs.nrcan-rncan.gc.ca/geod/tools-outils/ppp-info.php) with a description of each file and full samples; no terms on the files.
3. **Container.** Text. `.sum` and `.pos`: blank separated, code in the first column. Metres, degrees, GPS time. NAD83(CSRS) or ITRF, as ordered; **the file says only `NAD83`**. GRS 80 (`ELL`).
4. **Records, `.sum`:**

| Code | Content |
|---|---|
| HDR, VER, NOW, RNX, MKR, MOD, BEG, END, INT, EPO, EXE | header, version, time, file, marker, `STATIC` or `KINEMATIC`, period, interval, epochs, run time |
| OBS, PAR | observables; estimated parameters with TYPE, SYS, SIG, SAT, INIT, NOISE |
| SP3, CLK, ERP, BIA, ATT, ADV, ATX, GIM, VMF, SNX | product files used |
| ELV, TZD, REC, ANT, ARP, ARO, PCO, OTL, YAW | mask, troposphere, receiver, antenna, ARP offset (**north, east, up**), orientation, phase centre, ocean loading, eclipses |
| IAR, AVF, APR, ELL | fixed ambiguities in percent, a posteriori variance factor (already applied to the covariance), source of the start position, ellipsoid |
| **POS** | CRD (`X Y Z LAT LON HGT`), SYST, EPOCH (`YY:DDD:SSSSS`), A_PRIORI, ESTIMATED, DIFF, SIG_PPP(95%), SIG_TOT(95%) (only after an epoch transformation: includes its error), CORRELATIONS (lower triangle) |
| PRJ, OHT, GHT, VLM | UTM or MTM zone, easting, northing, scale, combined scale, hemisphere; orthometric height with datum and geoid model; geoid height; velocity model |
| OFF, DRI, RES, FLG | receiver clock, residuals, counts by satellite |

   **Real**, from `Sample_Static.sum`:

```
POS CRD  SYST        EPOCH          A_PRIORI         ESTIMATED       DIFF SIG_PPP(95%) SIG_TOT(95%) CORRELATIONS
POS   X NAD83 02:001:00000       918130.0800       918130.0535    -0.0265       0.0062       0.0207   1.0000
POS   Y NAD83 02:001:00000     -4346072.6600     -4346072.6321     0.0279       0.0136       0.0196  -0.4199  1.0000
POS   Z NAD83 02:001:00000      4561977.9000      4561977.8980    -0.0020       0.0132       0.0174   0.3653 -0.7913  1.0000
POS LAT NAD83 02:001:00000    45 57 20.84716    45 57 20.84788     0.0222       0.0062       0.0207   1.0000
POS LON NAD83 02:001:00000   -78  4 16.90645   -78  4 16.90738    -0.0201       0.0055       0.0151  -0.0585  1.0000
POS HGT NAD83 02:001:00000          201.9921          201.9679    -0.0242       0.0181       0.0214  -0.1196  0.0166  1.0000
```

   Position at epoch 2002.0, X 918 130.0535 m, sigma 6.2/1.96 = 3.2 mm; correlation Y with X -0.4199; ellipsoid height 201.9679 m. The minus sign of the longitude stands on the degrees and holds for all three parts.

   **`.pos`:** three lines of text (one `NOTE:` with the epoch), then a title line that begins with `DIR`, then one line an epoch. **Read by the titles**: 26 fields in the static sample, 37 in the kinematic one.

| Column | Content |
|---|---|
| `DIR` | `FWD` forward, `BWD` backward smoothed, `FIX` final static with ambiguities, `FIN` final kinematic, **`SCA` final static with scaled sigmas: the result to use** |
| `FRAME STN DAYofYEAR YEAR-MM-DD HR:MN:SS.SS` | frame, station (4 characters), time |
| `NSV GDOP RMSC(m) RMSP(m)` | satellites, GDOP, residuals of code and phase |
| `DLAT(m) DLON(m) DHGT(m)`, `SDLAT(95%) SDLON(95%) SDHGT(95%)` | difference from the a priori position; sigmas at 95 % |
| `LATDD LATMN LATSS LONDD LONMN LONSS HGT(m)` | position |
| `UTMZONE UTM_EASTING UTM_NORTHING UTM_SCLPNT UTM_SCLCBN`, `MTM...` | kinematic only; MTM only inside Canada |
| `H:CGVD2013(m)` | orthometric height; the datum is in the title; kinematic only |
| `SIGLAT_TOT(95%) SIGLON_TOT(95%) SIGHGT_TOT(95%)` | only with an epoch transformation |

```
SCA NAD83 Samp   50.125000 2025-02-19 03:00:00.00   0  0.0   0.000  0.0000        0.0220       -0.0202       -0.0242     0.0062     0.0055     0.0181    45    57 20.84787   -78     4 16.90739   201.9679          0.0207          0.0151          0.0214
```

   (**Real.**) The same position as in `.sum`; 0 satellites and zero residuals here mean "summary line".

   **`.csv`:** title line `latitude_decimal_degree,longitude_decimal_degree,ellipsoidal_height_m,decimal_hour,day_of_year,year,rcvr_clk_ns`; no sigma, no frame. **Real:** `45.955791075,-78.07136316388889,201.9679,3.00000,50,2025,0.000`.
   **`.tro`:** `+TROP/SOLUTION` block: site, epoch, dry (a priori) and wet zenith delay, north and east gradients, all mm, sigmas at 95 %. **`.clk`:** RINEX clock 3.00 with `AR` lines (section above), but **sigma at 95 %**.
5. **Traps.** All sigmas are at **95 %**: divide by 1.96. **The correlations belong to SIG_PPP**, not to SIG_TOT: turned into north, east, up they give the printed LAT, LON, HGT sigmas with SIG_PPP (6.2, 5.5, 18.1 mm) and not with SIG_TOT. So a full covariance exists for SIG_PPP only; for SIG_TOT take the three values of LAT, LON, HGT as independent. In a static `.csv` or `.pos` the lines before the last are only the filter converging. The position is that of the marker: `ARP` is already applied.
6. **Mapping.** Static: one GNSS position with frame, epoch, covariance. Kinematic: trajectory. The realisation of NAD83(CSRS) must be asked.
7. **Open reader.** None searched out; the layout is short.
8. **Samples, tested 2026-12-24.** [`Sample_Stat_full_output.zip`](https://webapp.csrs-scrs.nrcan-rncan.gc.ca/geod/tools-outils/sample_doc_files/Sample_Stat_full_output.zip) (1 182 858 bytes) and `Sample_Kine_full_output.zip` (2 822 775 bytes), the first 1 000 000 bytes of each:

   | File | Bytes | SHA-256 | Result |
   |---|---|---|---|
   | `Sample_Static.sum` | 10 402 | `d441b0ec9bc7d777e0cedae28f349ac2f30a5611ff9a07dea84a96a8ac3c7408` | X, Y, Z and latitude, longitude, height agree to 0.1 mm |
   | `Sample_Static.pos` | 91 585 | `8aca7732fe3b90cc004380bd7f1feefa7456dcb55264487c1f5d8d2761ad9fb9` | 361 `FWD`, 1 `FIX`, 1 `SCA` |
   | `Sample_Static.csv` | 25 007 | `6fe00556c4dafec747d568bb4a91fa04b4d338e6877cd82b9ef4949c5a831503` | 363 lines of data |
   | `Sample_Kinematic.pos` | cut | | 11 135 whole lines of 37 fields, all `FIN` |
9. **Sources.** The service page, the descriptions `SUM_`, `POS_`, `TRO_`, `CLK_Description_en.txt` in the same folder, the samples; read 2026-12-24.

### AUSPOS

**Verdict:** the PDF report is not a data format; the SINEX file is specified here (above)

Geoscience Australia; GPS network solution with the Bernese software; version 3.1 since 20 October 2026. [Service page and questions](https://www.ga.gov.au/geodesy/sgc/wwwgps/) (read 2026-12-24): the result comes by e-mail as a PDF; quality figures are in sections 3 to 5; uncertainties are **95 %**; coordinates in ITRF, GDA2020 and GDA94; the antenna height is vertical, mark to ARP. A paper by NSW Spatial Services says that the user also gets SINEX files (search extract only: their server gave no PDF to a plain request). **Use the SINEX file; do not parse the PDF.** Divide sigmas typed from the PDF by 1.96. No sample: a report belongs to a user, and none is published by the agency.

### PTNL,PJK

**Verdict:** specified here

Trimble's NMEA-style sentence for local coordinates ([Trimble receiver help](https://receiverhelp.trimble.com/alloy-gnss/en-us/NMEA-0183messages_PTNL_PJK.html), read 2026-12-24). Printed by the maker:

```text
$PTNL,PJK,202831.50,011112,+805083.350,N,+388997.346,E,10,09,1.5,GHT+25.478,M*77
```

   UTC 20:28:31.50; date 01/11/12 (mmddyy); northing 805083.350 m; easting 388997.346 m; quality 10 (same list as GGK: 3 = RTK fixed, 2 = float); 9 satellites; DOP 1.5; height 25.478, `GHT` = with a geoid model, `EHT` = ellipsoid height ([Trimble](https://receiverhelp.trimble.com/alloy-gnss/en-us/NMEA-0183messages_PTNL_PJK.html): with a geoid model or inclined plane loaded it is always the orthometric height, `GHT`); unit M. The checksum 77 was recomputed and is right. The zone, datum and geoid are not in the sentence.

---

## IONEX 1.0: ionosphere maps

**Verdict:** specified here

1. **Name and use.** Ionosphere Map Exchange, S. Schaer, W. Gurtner, J. Feltens, 25 February 1998. Written by the IGS ionosphere centres; read by single-frequency and baseline software. Names: `cccedddh.yyI` (centre, `G` = global, day of year, sequence; `igrg3380.10i`), new `..._GIM.INX.gz`.
2. **Status.** Public [PDF](https://files.igs.org/pub/data/format/ionex1.pdf) (read before its robots.txt was seen), no terms printed. Its text cannot be extracted (bitmap fonts): it was read as images.
3. **Container.** ASCII, 80 columns, label in 61-80. Epochs in **UT**. Longitude positive east. Values are total electron content in units of 10^k TECU (1 TECU = 10^16 electrons/m²).
4. **Records** (*auxiliary*)

| Label | Format | Content |
|---|---|---|
| `IONEX VERSION / TYPE` | `F8.1,12X,A1,19X,A3` | 1.0, `I`, source: `GPS GLO GNS MIX GEO` (others: `BEN ENV ERS IRI NNS TOP`) |
| `PGM / RUN BY / DATE`; `DESCRIPTION`; `COMMENT` | `3A20`; `A60` | |
| `EPOCH OF FIRST MAP`, `EPOCH OF LAST MAP` | `6I6` | year ... second |
| `INTERVAL` | `I6` | seconds; 0 = varies |
| `# OF MAPS IN FILE` | `I6` | number of TEC maps |
| `MAPPING FUNCTION` | `2X,A4` | `NONE`, `COSZ` = 1/cos z, `QFAC` |
| `ELEVATION CUTOFF` | `F8.1` | degrees; 0 = unknown |
| `OBSERVABLES USED`; `# OF STATIONS`; `# OF SATELLITES` | `A60`; `I6` | |
| `BASE RADIUS` | `F8.1` | km |
| `MAP DIMENSION` | `I6` | 2 or 3 |
| `HGT1 / HGT2 / DHGT`, `LAT1 / LAT2 / DLAT`, `LON1 / LON2 / DLON` | `2X,3F6.1` | shell height in km; grid in degrees; DLAT is usually negative |
| `EXPONENT` | `I6` | k; default -1. May return later and then holds from there on |
| `START OF AUX DATA`, `END OF AUX DATA` | `A60` | block of another kind, e.g. `DIFFERENTIAL CODE BIASES` |
| `START OF TEC MAP`, `END OF TEC MAP` | `I6` | map number |
| `EPOCH OF CURRENT MAP` | `6I6` | |
| `LAT/LON1/LON2/DLON/H` | `2X,5F6.1` | one row of the grid; then values `16I5` a line, as many lines as needed; 9999 = no value |
| `START OF RMS MAP`, `START OF HEIGHT MAP` and their ends | `I6` | same layout: sigma of the TEC map with the same number; heights in 10^k km to be added to HGT1 |
| `END OF FILE` | | |

   In the bias block: `PRN / BIAS / RMS` = `3X,A1,I2.2,2F10.3` in ns, P1 - P2 (blank system = GPS). `STATION / BIAS / RMS`: in the sample system in 4, name 7-10, DOMES number 12-20, bias 27-36, rms 37-46.

   **Invented numbers** (lines left out):

```
  3600                                                      INTERVAL
  6371.0                                                    BASE RADIUS
   450.0 450.0   0.0                                        HGT1 / HGT2 / DHGT
    87.5 -87.5  -2.5                                        LAT1 / LAT2 / DLAT
  -180.0 180.0   5.0                                        LON1 / LON2 / DLON
    -1                                                      EXPONENT
   G05    -3.217     0.148                                  PRN / BIAS / RMS
     1                                                      START OF TEC MAP
  2021     8     9     0     0     0                        EPOCH OF CURRENT MAP
    87.5-180.0 180.0   5.0 450.0                            LAT/LON1/LON2/DLON/H
   57   57   58   58   59   60   60   61   61   62   62   61   60   59   58   57
```

   A map every hour on a shell at 450 km; bias of G05 = -3.217 ns; row of latitude 87.5° N with 73 values from 180° W to 180° E, the first 16 shown; the first is 57 × 10^-1 = 5.7 TECU.

   **Use.** TEC at the pierce point: four-point interpolation in latitude and longitude; in time, linear between two maps, each turned with the Sun by λ' = λ + (t - T_map)·15°/h (the method the document recommends). Slant TEC = vertical TEC × mapping function at the shell. Delay = 40.3·10^16·TEC/f² m: 0.162 m per TECU on L1; code late, phase early. See [M5, C.4](../math/05-gnss.md).
5. **Traps.** Do not multiply 9999 by the exponent. Rows join without blanks (`87.5-180.0`): read by columns. Longitude rows may hold -180 and +180 (equal) or end one step short. The P1-P2 biases are relative: their sum is set to zero.
6. **Mapping.** Auxiliary grid with epoch, shell height, radius, sigma. Never coordinates.
7. **Open readers.** RTKLIB `ionex.c` (BSD 2-clause): takes TEC and RMS maps and satellite biases; ignores height maps.
8. **Sample, tested 2026-12-24.** RTKLIB [`sp3/igrg3380.10i`](https://github.com/tomojitakasu/RTKLIB/tree/rtklib_2.4.3/test/data) (877 935 bytes, SHA-256 `dfba1f4144ad8594d0294a962547886b823d1eded85277e0f5f8d016f5282e7c`): 13 TEC and 13 RMS maps, 71 × 73 values each, none missing, maximum 48.1 TECU, values at -180° and +180° equal in every row. The file has **no** `END OF FILE` line: do not require one.
9. **Sources.** The PDF, ionex.c; read 2026-12-24.

---

## ERP version 2: Earth rotation parameters

**Verdict:** specified here

1. **Name and use.** IGS ERP format; version 2 since 12 July 1998. `igswwwwd.erp`, `IGS0OPSRAP_20262850000_01D_01D_ERP.ERP.gz`. Goes with an SP3 file: needed to turn orbits between the Earth-fixed and an inertial frame, and for the pole tide.
2. **Status.** Public [text](https://files.igs.org/pub/data/format/erp.txt) (read before its robots.txt was seen) (IGS Mail 1943); no terms.
3. **Container.** ASCII; the first line begins `version 2` in lower case. Then free text, column titles, unit line, data lines. The columns are **not fixed**: split at blanks and take the meaning from the title line that begins with `MJD`. Time: MJD, UTC day; 0.50 = noon.
4. **Fields** (*auxiliary*)

| No. | Title | Unit |
|---|---|---|
| 1 | MJD | day, 0.01 |
| 2, 3 | Xpole, Ypole | 10^-6 arc second |
| 4 | UT1-UTC (or UT1R-UTC, UT1-TAI, UT1R-TAI: read the title) | 10^-7 s |
| 5 | LOD (or LODR) | 10^-7 s/day |
| 6-9 | sigmas of 2, 3, 4, 5 | same units |
| 10-12 | Nr, Nf, Nt | receivers, receivers held fixed, satellites; 0 = not given |
| 13- | optional, any order: Xrt, Yrt (10^-6 arc second/day), Xrtsig, Yrtsig, correlations XYCorr (0.001), XUTCor, YUTCor (0.01); in practice also `dpsi`, `deps` (10^-6 arc second) | |

   `R` in UT1R, LODR = short tides removed. **Version 1** had 10^-5 arc second and 10^-6 s and no `version 2` line: a file without that line is read with the units in its own unit line, or refused.

   **Invented numbers** (the titles give the meaning; their places are free):

```
version 2
   MJD     Xpole   Ypole   UT1-UTC     LOD  Xsig  Ysig  UTsig  LODsig  Nr Nf Nt   Xrt   Yrt Xrtsig Yrtsig
           10**-6 arcsec   0.1 usec 0.1us/d  10**-6 as  0.1 usec 0.1us/d             10**-6 as/d  10**-6 as/d
59435.50  205317  398412   -118264   -3517     9     8    131      22   0  0  0   812 -1406     41     37
```

   2021-08-09 12:00: pole x = 0.205317", y = 0.398412"; UT1 - UTC = -0.0118264 s; day shorter by 0.3517 ms; sigmas 9 and 8 µas, 13.1 µs, 2.2 µs/day; pole rate 0.812 and -1.406 mas/day.
5. **Traps.** Units (10^-6 and 10^-7, not milli). The sub-daily part is not in the file. The pole refers to the frame of the matching SP3 file.
6. **Mapping.** Auxiliary time series.
7. **Open reader.** RTKLIB `readerp` (`rtkcmn.c`, BSD 2-clause): takes columns 1-5, 13 and 14 as MJD, X, Y, UT1-UTC, LOD, Xrt, Yrt, always in version 2 units; it reads neither the version nor the titles.
8. **Samples, tested 2026-12-24.**

   | File | Bytes | SHA-256 | Result |
   |---|---|---|---|
   | `IGS0OPSRAP_20262850000_01D_01D_ERP.ERP.gz` ([BKG](https://igs.bkg.bund.de/root_ftp/IGS/products/2440/) (read before its robots.txt was seen)) | 343 | `050c78312a7c09f6a189988070957eafa98674fa0b9fbc60c688ec38d6a14e85` | one line, columns as above |
   | `IGS0OPSULT_20262870600_02D_01D_ERP.ERP.gz` (same folder) | 376 | `52d2e20d6df077ac466d64208b95f32a5697ccfd5b5d0c447a9843ebc5c23ec7` | two lines, epochs at .75: the second is predicted, and nothing marks it but its sigma |
   | RTKLIB `tle/igs17127.erp` | 1 173 | `4deced2b92ce5449bb37e71b89fc3f069d55147c15a8677364aba2fbd1f44bf6` | 7 days; two more columns `dpsi`, `deps` |
9. **Sources.** erp.txt, the files; read 2026-12-24.

---

## Bias-SINEX 1.00 (`.BIA`) and Bernese DCB files

**Verdict:** specified here (Bias-SINEX); DCB see point 4

1. **Name and use.** Signal biases of satellites and receivers, S. Schaer, for the IGS bias committee; 1.00 of December 2016. Written by CODE, DLR, CAS, GFZ, WHU and others; read by PPP software. Name `AAAVPPPTTT_YYYYDDDHHMM_LEN_SMP_CNT.BIA[.gz]`, CNT = `OSB`, `DCB`, `REL`, `ABS`...
2. **Status.** Public [PDF](https://files.igs.org/pub/data/format/sinex_bias_100.pdf) (read before its robots.txt was seen).
3. **Container.** ASCII in SINEX style: column 1 is `%` (first and last line), `+` and `-` (start and end of a block), `*` (comment) or blank (data). Times `YYYY:DDD:SSSSS`: year, day of year, second of day; `0000:000:00000` = open end. Solution lines have up to 137 columns.
4. **Records**

   *First line:* `%=BIA`, version `1X,F4.2`, agency of the file `1X,A3`, creation time, agency of the data `1X,A3`, start, end, `1X,A1` = `R` relative or `A` absolute, number of biases `1X,I8.8`. *Last line:* `%=ENDBIA`.

| Block | Content |
|---|---|
| `FILE/REFERENCE`, `FILE/COMMENT`, `INPUT/ACKNOWLEDGMENTS` | key `1X,A18`, text `1X,A60`; free text |
| `BIAS/DESCRIPTION` | key `1X,A39`, value: `OBSERVATION_SAMPLING`, `PARAMETER_SPACING` (s), `DETERMINATION_METHOD`, `BIAS_MODE` (`RELATIVE`, `ABSOLUTE`), `TIME_SYSTEM` (`G`, `UTC`, `TAI`...), `RECEIVER_CLOCK_REFERENCE_GNSS`, `SATELLITE_CLOCK_REFERENCE_OBSERVABLES` (system, two codes) |
| `BIAS/RECEIVER_INFORMATION` | optional: receivers of the stations |
| `BIAS/SOLUTION` | the biases, below |

   | Columns of `BIAS/SOLUTION` | Content |
   |---|---|
   | 2-5 | `OSB` one signal, `DSB` difference OBS1 - OBS2, `ISB` ionosphere-free combination of the two |
   | 7-10 | SVN (`G063`), or the system letter alone |
   | 12-14 | PRN (`G01`), or the system letter alone |
   | 16-24 | station, or blank |
   | 26-29, 31-34 | RINEX 3 codes: `C..` = code bias, `L..` = phase bias; the second is blank for OSB |
   | 36-49, 51-64 | start, end |
   | 66-69 | unit: `ns`, or `cyc` for phases |
   | 71-91, 93-103 | value, sigma (0 = taken from elsewhere) |
   | 105-125, 127-137 | optional slope and its sigma, per second |

   Satellite filled and station blank = satellite bias; system letter and station = receiver bias; both filled = this pair; system letter only = whole system. With a slope the value holds for the middle of the interval.

   **Real**, from `CODE.BIA`:

```
%=BIA 1.00 COD 2026:358:29303 IGS 2026:328:00000 2026:358:00000 A 00000357
*BIAS SVN_ PRN STATION__ OBS1 OBS2 BIAS_START____ BIAS_END______ UNIT __ESTIMATED_VALUE____ _STD_DEV___
 OSB  G080 G01           C1C       2026:328:00000 2026:358:00000 ns                 -6.3068      0.0047
 OSB  G080 G01           C1W       2026:328:00000 2026:358:00000 ns                 -5.2558      0.0038
```

   Written by CODE, absolute mode, 357 biases. GPS satellite SVN 80, PRN 01, days 328 to 358 of 2026: C1C is measured 6.307 ns (1.891 m) too short; C1W 5.256 ns too short. C1W - C1C = +1.051 ns = 0.315 m.

   **Sign:** bias = observed - true; so **corrected = observed - bias**. C1W = C1C + DSB(C1W, C1C).
   With α1 = f1²/(f1² - f2²) = 2.546 and α2 = -1.546 (GPS L1, L2): ISB = α1·OSB1 + α2·OSB2 and DSB = OSB1 - OSB2; back: OSB1 = ISB + α2·DSB, OSB2 = ISB - α1·DSB. The document's own numbers fit: OSB 10.73 and 15.73 ns, DSB -5 ns, ISB 3 ns.

   **Bernese DCB files** (`P1C1.DCB`, `P1P2.DCB`, `P2C2.DCB`): no specification was found; the files explain themselves. Title line with the end day, a line of dashes, a heading that names the pair, two column title lines with `***` masks; then satellite 1-3 (or station 7-22), value `F9.3` 27-35, rms 39-47, both in ns.

```
PRN / STATION NAME        VALUE (NS)  RMS (NS)
***   ****************    *****.***   *****.***
G01                           0.956       0.003
```

   P1 - C1 of G01 = +0.956 ns: P1 = C1 + 0.956 ns. (The real line above from `P1C1.DCB`, 30 days to day 354.)
5. **Traps.** OSB values are only pseudo-absolute: use them with the clock file of the **same** centre, whose reference codes are in `SATELLITE_CLOCK_REFERENCE_OBSERVABLES`. The same bias from two files differs (0.956 and 1.051 ns above: other days, other method). The DCB heading "P1-C1" and the sign in some papers (C1-P1) are opposite. Dates with day 000 are open ends, not errors.
6. **Mapping.** Auxiliary: system, satellite or receiver, signal, interval, value, sigma, kind.
7. **Open readers.** RTKLIB reads Bernese DCB (`readdcb` in `preceph.c`, BSD 2-clause), not Bias-SINEX in version 2.4.3.
8. **Samples, tested 2026-12-24,** from [CODE](https://www.aiub.unibe.ch/download/CODE/CODE.BIA) (free, citation asked: DOI 10.7892/boris.75876):

   | File | Bytes | SHA-256 | Result |
   |---|---|---|---|
   | `CODE.BIA` | 42 363 | `e492be9a874e8d00192218313fdbaaf46fd8784a7dab2d03833db79e57a0c033` | 357 `OSB` lines, as the first line says; all `ns`, `C..` codes |
   | `P1C1.DCB` | 1 859 | `6d1ebd3cdd01a39c2d5290bed3a834b85cc0803b527859bc02d5542032b68154` | layout above |
   | `P1P2.DCB` | 3 059 | `da6061f569294dd753d5cf623b74c7af8d50334ceac3e455e9c72db64017ccf9` | same |

   These names are overwritten daily: the checksums hold for that day. No file with `DSB`, `ISB`, phase biases or slopes was tested.
9. **Sources.** The PDF, the files, preceph.c; read 2026-12-24.

---

## SINEX 2.02 (`.snx`): coordinates with full covariance

**Verdict:** specified here (station solutions); the VLBI and satellite blocks are only named

1. **Name and use.** Solution (Software/technique) INdependent EXchange format, IERS; 1.00 (1996), 2.00 (2002), 2.02 (1 December 2006). Written by IGS centres, ITRF, Bernese, GAMIT/GLOBK, AUSPOS, OPUS-Projects. **The best open carrier of a GNSS network solution**: geocentric coordinates, epoch, full covariance, antenna history.
2. **Status.** Public: [SINEX 2.02 at the IVS/BKG server](https://ccivs.bkg.bund.de/data/sinex_v202.pdf) (69 564 bytes; found from there because the page at iers.org that the [IGS pointer](https://files.igs.org/pub/data/format/sinex.txt) (read before its robots.txt was seen) names answers 404). No terms printed.
3. **Container.** ASCII, 80 columns, may be gzip. Column 1: `%` first and last line, `+NAME` and `-NAME` block limits, `*` comment, blank = data. Blocks in any order. Metres; milliseconds; milli-arc-seconds. Times `YY:DDD:SSSSS` UTC: year (00-50 = 20xx, 51-99 = 19xx), day of year, second; `00:000:00000` = open. A character field without content is filled with `-`.
4. **Records.** First line: `%=SNX`, version 7-10, agency 12-14, creation time 16-27, data agency 29-31, first and last data 33-44, 46-57, technique 59 (`P` GNSS, `R` VLBI, `L` SLR, `D` DORIS, `C` combined), number of parameters 61-65, constraint 67 (0 fixed or tight, 1 significant, 2 free), contents from 69 (`S` stations, `O` orbits, `E` Earth rotation, `T` troposphere, `C` celestial frame, `A` antenna). Last line `%ENDSNX`.

   *Common to the `SITE/...` blocks and `SOLUTION/EPOCHS`:* site code 2-5 (four characters, the station); point code 7-8 (a physical monument within the site, usually ` A`); solution number 10-13 (`----` = all); technique 15. **Key of a point = site + point code + solution number.** `SOLUTION/ESTIMATE`, `APRIORI`, the matrices, `SITE/GPS_PHASE_CENTER` and `STATISTICS` have their own columns, given in full in the table.

| Block | Fields after the common ones |
|---|---|
| `SITE/ID` | (no solution number) DOMES 10-18 (a worldwide number for the monument, given by the IERS; `---------` if none), technique 20, description 22-43, longitude 45-55 (0 to 360° E: degrees, minutes, seconds), latitude 57-67 (sign on the degrees only), height 69-75 (metres; the document does not name the kind of height). **Approximate** |
| `SITE/RECEIVER` | from 17-28, to 30-41, type 43-62, serial 64-68, firmware 70-80 |
| `SITE/ANTENNA` | from, to, type with radome 43-62, serial 64-68 |
| `SITE/GPS_PHASE_CENTER` | antenna type 2-21, serial 23-27; ARP to L1 up, north, east; to L2 up, north, east (`F6.4`, m); model 71-80 |
| `SITE/ECCENTRICITY` | from, to, `UNE` or `XYZ` 43-45, then marker to ARP 47-54, 56-63, 65-72 in m: **up, north, east** |
| `SOLUTION/EPOCHS` | first 17-28, last 30-41, mean epoch 43-54 of the data |
| `SOLUTION/STATISTICS` | name 2-31, value 33-54: `VARIANCE FACTOR`, `NUMBER OF DEGREES OF FREEDOM`... |
| `SOLUTION/ESTIMATE`, `SOLUTION/APRIORI` | index 2-6, type 8-13, site 15-18, point 20-21, solution 23-26, **reference epoch** 28-39, unit 41-44, constraint 46 (0 fixed or tight, 1 significant, 2 free), value 48-68, sigma 70-80 |
| `SOLUTION/MATRIX_ESTIMATE p t`, `..._APRIORI p t` | p = `L` or `U` triangle; t = `COVA`, `CORR` (diagonal holds the **sigmas**), `INFO` (inverse). Row 2-6 and column 8-12 are the index numbers of `SOLUTION/ESTIMATE`; then up to three values 14-34, 36-56, 58-78 for this and the next two columns. A missing element is zero |
| `SOLUTION/NORMAL_EQUATION_VECTOR`, `..._MATRIX` | normal equations |
| `FILE/REFERENCE`, `FILE/COMMENT`, `INPUT/...`, `SITE/DATA`, `SATELLITE/ID`, `SATELLITE/PHASE_CENTER`, `BIAS/EPOCHS`, `SOURCE/ID`, `NUTATION/DATA`, `PRECESSION/DATA` | text, history, satellites, other techniques |

   Parameter types that matter here: `STAX STAY STAZ` (m), `VELX VELY VELZ` (m/y); also `XPO YPO UT LOD`, `TROTOT`, `XGC YGC ZGC`, `SBIAS`, `SATA_X SATA_Y SATA_Z`.

   **Invented numbers** (lines and block ends left out):

```
%=SNX 2.02 TST 21:221:00000 TST 18:001:00000 20:365:86370 P     6 2 S
+SITE/ID
 TST1  A 99999M001 P Written by hand          8 15 45.6  47 30 12.3   456.7
+SOLUTION/EPOCHS
 TST1  A    1 P 18:001:00000 20:365:86370 19:183:43185
+SOLUTION/ESTIMATE
     1 STAX   TST1  A    1 20:001:00000 m    2  4.27208592431235e+06 1.23456e-03
     2 STAY   TST1  A    1 20:001:00000 m    2  6.20387317276543e+05 9.87650e-04
     4 VELX   TST1  A    1 20:001:00000 m/y  2 -1.23456789012345e-02 8.76540e-05
+SOLUTION/MATRIX_ESTIMATE L COVA
     1     1  1.52413839360000e-06
     2     1  4.87725273600000e-07  9.75452522500000e-07
```

   TST1, first solution (data from 2018 day 1 to 2020 day 365): X = 4 272 085.924 31 m at the reference epoch **2020.0**, sigma 1.2 mm, free; velocity in X -12.3 mm/year. Variance of parameter 1 = 1.524·10^-6 m², root 1.235 mm; covariance of parameters 2 and 1 = +4.877·10^-7 m². In general look the type up by the index.
5. **Traps.**
   - **The reference frame has no field.** It stands, if at all, in `FILE/COMMENT` or the file name: ask.
   - Coordinates hold for the epoch in the line; add velocity × time. One station has several solutions with different values: choose by date with `SOLUTION/EPOCHS`.
   - A position may be the marker or the ARP: the format means the marker, reached by `SITE/ECCENTRICITY`.
   - Sigmas and matrix share a scale factor; by the document the matrix should, "in principle", already be multiplied by the `VARIANCE FACTOR` of `SOLUTION/STATISTICS`: do not apply it again, and warn when the roots of the diagonal differ from the printed sigmas.
   - After earthquakes ITRF solutions need the separate `psd_*.snx` file.
   - The 2.02 document prints 2.10 as version number in its table. The number of parameters is padded with blanks or zeros. Station codes may be in lower case.
   - `L` with `COVA` in real files prints the row up to the diagonal, one to three values a line.
6. **Mapping.** Control or solution points: name, X, Y, Z, epoch, velocity, 3 × 3 blocks or the full covariance; frame asked from the user. Antenna and receiver history to station metadata.
7. **Open readers.** RTKLIB 2.4.3 has none. GNSSTk has classes for SINEX (LGPL-3.0; not read). A reader for the blocks above is short.
8. **Samples, tested 2026-12-24** (IGS, no login; no licence line):

   | File | Bytes | SHA-256 | Result |
   |---|---|---|---|
   | [`IGc20.snx.gz`](https://files.igs.org/pub/station/coord/IGc20/) (read before its robots.txt was seen), first 900 000 bytes of 405 MB | 900 000 | `6fb875b10961a839aee308e4aae0d87a7201188ed59c6fb2ada96c4f80b4e846` | 9 402 parameters as the first line says: 1 567 solutions (6 parameters each) of 346 stations, radius 6 357.2 to 6 381.1 km; 62 350 covariance values read; roots of the diagonal equal the printed sigmas to 0.004 % |
   | [`igs.snx.gz`](https://files.igs.org/pub/station/general/) (template with receivers, antennas, eccentricities; no solution) | 181 652 | `640c326cc29749c18161523a868e3e226798f439bbb882cd58dfb5e7d8cfdf1e` | blocks as in the table; reissued daily |

   No file with `CORR`, `INFO` or `U` was tested.
9. **Sources.** SINEX 2.02 (sections 2 to 4, 12, 14 to 17, 20, 23, 25 read against the files), the two files; read 2026-12-24.

---

## BLQ: ocean tide loading coefficients

**Verdict:** specified here

1. **Name and use.** The text format of the ocean tide loading provider of Onsala Space Observatory (H.-G. Scherneck, M. S. Bos). Read by RTKLIB, Bernese, GAMIT and PPP software. `.blq`.
2. **Status.** No formal specification; the comment lines in each file and the [example page](http://holt.oso.chalmers.se/loading/example_blq.html) define it. Coefficients for a station come from the web form of the [provider](http://holt.oso.chalmers.se/loading/), which sends them by mail: not used here.
3. **Container.** ASCII. `$$` in column 1-2 = comment.
4. **Records.** Station name (from column 3), comments, then six rows of 11 numbers, split at blanks:

| Row | Content |
|---|---|
| 1, 2, 3 | amplitude in m: radial, tangential east-west, tangential north-south |
| 4, 5, 6 | phase lag in degrees, same order |

   Columns: `M2 S2 N2 K2 K1 O1 P1 Q1 MF MM SSA`. **Positive up, south and west.** Lag relative to Greenwich, positive = late.

   **Real**, from `FES2014b.BLQ`:

```
$$ CMC:  NO (corr.tide centre of mass)
  0194
$$ 0194                    RADI TANG  lon/lat: 139.5477   39.1856    45.271
  .00540 .00320 .00060 .00090 .00767 .00591 .00250 .00119 .00059 .00019 .00017
  .00174 .00106 .00013 .00031 .00221 .00190 .00073 .00040 .00009 .00003 .00001
  .00114 .00037 .00023 .00011 .00136 .00103 .00044 .00020 .00003 .00002 .00003
    36.0   60.8   46.1   57.6 -139.4 -156.4 -141.6 -163.6    2.9  -14.2   -4.8
    -4.7   37.5  -14.3   33.6 -168.9  171.8 -170.7  161.1  -48.6  -34.3 -167.0
   -69.0  -61.8  -74.4  -61.9   96.7   76.0   94.0   57.8   58.6   41.7   -0.4
```

   Station 0194 at 139.5477° E, 39.1856° N, height 45.271 m (from the comment only). M2: 5.40 mm up with lag 36.0°; 1.74 mm **west**, lag -4.7°; 1.14 mm **south**, lag -69.0°.
   Displacement = Σ A·cos(ω t + χ - φ); for east and north change the sign ([M5, D.3](../math/05-gnss.md)).
5. **Traps.** The line `CMC: NO` or `YES`: whether the motion of the centre of mass is included; it must fit the orbit product, whose SP3 comment `OL/AL:` names the model and carries flags for this. Order of components and signs. The position is only in a comment. The ocean model is only in a comment.
6. **Mapping.** Auxiliary data per station and model.
7. **Open reader.** RTKLIB `readblq` (`rtkcmn.c`, BSD 2-clause): finds the station by its whole name (first 16 characters, case ignored).
8. **Samples, tested 2026-12-24.**

   | File | Bytes | SHA-256 | Result |
   |---|---|---|---|
   | [`FES2014b.BLQ`](https://www.aiub.unibe.ch/download/BSWUSER54/REF/FES2014b.BLQ) (AIUB) | 827 424 | `b882e7c5e69ca60eddc280bd2b485e60e6307371ee15a530b4672d001d57563e` | 1 294 stations, all 6 × 11; largest M2 up 49 mm |
   | example page | 4 228 | `e58f4c739260a16cf72fe7894baa44ad303ab57191bf79dd275b661850047305` | station Onsala, same layout |
9. **Sources.** The two files, rtkcmn.c; read 2026-12-24.

---

## Auxiliary products

| Format | Verdict | Known and source |
|---|---|---|
| RINEX clock | specified here | own section after SP3 |
| IONEX 1.0, ERP 2, Bias-SINEX 1.00 | specified here | own sections before this table |
| BLQ ocean loading, SINEX 2.02 | specified here | own sections before this table |
| YUMA, SEM almanacs | specified here | fields from CelesTrak ([YUMA](https://celestrak.org/GPS/almanac/Yuma/definition.php) (read before its robots.txt was seen), [SEM](https://celestrak.org/GPS/almanac/SEM/definition.php), read 2026-12-24); the Coast Guard pages answered 403. YUMA: labelled lines per satellite: ID, Health (000 usable), Eccentricity, Time of Applicability (s), Orbital Inclination, Rate of Right Ascension, SQRT(A), Right Ascension, Argument of Perigee, Mean Anomaly, Af0, Af1, week (0-1023, rolls over). SEM: file line with count and title, week and time, then per satellite PRN; SVN; URA; eccentricity, inclination **offset**, rate; root of A, longitude of the plane, perigee; anomaly, Af0, Af1; health; configuration. SEM angles are in **semicircles** and the inclination is the offset from 0.30; YUMA angles are in radians. Tested on the two CelesTrak files of the same week (`almanac.sem.txt`, 7 091 bytes, SHA-256 `c24346d349191fe48a0f59ed71b009899d390de804e30150cb984b64517a2a37`; `almanac.yuma.txt`, 19 008 bytes, `09516484253175725320ddcc9eb7c5471b179ed0a86c584d8f84f80c7fd9fd21`): for PRN 1 π × (0.30 + the SEM offset) equals the YUMA inclination, and so for the other angles. Only for planning |

---

## Index rows

| Format | Family | Maker | Text/binary | Specification status | Raw observations | Covariance/quality | Coordinate system | Open reader (licence) | Public samples (count) | Verdict |
|---|---|---|---|---|---|---|---|---|---|---|
| RINEX 2.10/2.11 | GNSS | IGS/RTCM | text | public | yes | signal strength, LLI | approximate XYZ, no epoch | RTKLIB (BSD-2), georinex (MIT) | 3+ | specified here |
| RINEX 3.00-3.05 | GNSS | IGS/RTCM | text | public | yes | signal strength, LLI | approximate XYZ, no epoch | RTKLIB (BSD-2), georinex (MIT) | 3+ | specified here |
| RINEX 4.00-4.02 | GNSS | IGS/RTCM | text | public | yes | signal strength, LLI | approximate XYZ, no epoch | georinex (MIT), nav-solutions/rinex (MPL-2.0) | 1 | specified here |
| RINEX met | GNSS | IGS/RTCM | text | public | weather | sensor accuracy | sensor position | none confirmed | 1 | specified here |
| CRINEX 1/3 | GNSS | GSI | text | public (source) | yes | as RINEX | as RINEX | hatanaka, georinex (MIT) | 3 | specified here |
| Trimble T01/T02/T04 | GNSS | Trimble | binary | closed | yes | unknown | unknown | none | 0 | closed: use export RINEX |
| Trimble RT17/RT27 | GNSS | Trimble | binary | not public | yes | unknown | unknown | RTKLIB, RT17 (BSD-2) | 0 | partly specified |
| Leica MDB, LB2 | GNSS | Leica | binary | closed | yes | unknown | unknown | none | 0 | closed: use export RINEX |
| GREIS (JPS, TPS) | GNSS | Javad, Topcon | binary | public manual | yes | C/N0, flags | not checked | RTKLIB (BSD-2) | 1 | partly specified |
| SBF | GNSS | Septentrio | binary | public manual | yes | full covariance blocks | datum code | RTKLIB (BSD-2), pysbf2 (BSD-3) | 3 | specified here (5 blocks) |
| UBX | GNSS | u-blox | binary | public manual | yes | sigmas, NED covariance | not checked | pyubx2 (BSD-3), RTKLIB | 2 | specified here (RXM-RAWX) |
| NovAtel OEM | GNSS | NovAtel | binary | public manual | yes | sigmas | not checked | RTKLIB (BSD-2) | 2 | partly specified |
| CHC HCN | GNSS | CHC | binary | closed | yes | unknown | unknown | none | 0 | closed: use export RINEX |
| BINEX | GNSS | EarthScope | binary | public | yes | C/N0 | site metadata | RTKLIB (BSD-2) | 0 | partly specified |
| RTCM 2/3, NTRIP | GNSS | RTCM | binary | sold | yes | MSM | reference ARP, no datum | RTKLIB, pyrtcm (BSD-3) | 5 | partly specified (frame, station messages, MSM header, NTRIP 1) |
| NMEA 0183 GGA/GST | GNSS | NMEA | text | sold; openly documented | no | GST sigmas, ellipse | not recorded | pynmeagps (BSD-3), pynmea2 (MIT) | 3 | specified here |
| SP3-c/d | GNSS | IGS | text | public | no | per satellite | frame named | RTKLIB, georinex | 4 | specified here |
| ANTEX 1.4 | GNSS | IGS | text | public | no | RMS blocks | n/a | RTKLIB (BSD-2) | 2+ | specified here |
| ANTEX 2.0 | GNSS | IGS | text | public (CC BY 4.0) | no | not stated here | frame named | none found | 2 | specified here |
| RTKLIB .pos/.stat | GNSS | RTKLIB | text | open source | no | sigmas and cross terms | that of the base, not recorded | RTKLIB (BSD-2), JOSM (GPL) | 2 | specified here |
| GNSS Vector Exchange | GNSS | NGS; written by Trimble | text (XML) | public (1.0, schema) | no | sigmas, correlations (ECEF) | geocentric deltas; frame named, see trap | none | 1 | specified here |
| NGS G-file | GNSS | NGS | text | public | vectors | yes | frame code | none confirmed | printed | specified here (in 01) |
| OPUS report | GNSS | NGS | text | public page | no | ranges (OPUS-S) or standard deviations (OPUS-RS), no covariance | NAD 83 and ITRF, epoch | none confirmed | 1 printed | specified here |
| OPUS extended, XML | GNSS | NGS | text, XML | schema through opusxml | no | ranges (OPUS-S) or standard deviations (OPUS-RS); formal covariance; G-file records | NAD 83 and IGS, epoch | opusxml (BSD-3) | 2 | specified here (XML); extended text not seen |
| CSRS-PPP .sum | GNSS | NRCan | text | public | no | 95 % sigmas, correlations | frame, epoch | none confirmed | 1 | specified here |
| CSRS-PPP .pos, .csv | GNSS | NRCan | text | public | no | 95 % sigmas (.pos only) | frame, epoch (.pos only) | none | 3 | specified here |
| AUSPOS | GNSS | Geoscience Australia | PDF, SINEX | PDF not a data format; SINEX public | no | 95 % in the PDF; SINEX full | ITRF, GDA2020, GDA94 | none | 0 | partly specified; use SINEX |
| PTNL,PJK | GNSS | Trimble | text | public | no | quality, DOP | not recorded | none confirmed | 2 printed | specified here |
| Leica SKI ASCII | GNSS | Leica | text | not found; read from an example | vectors | cofactors and m0, not covariances | WGS 84 | none | 1 printed | partly specified |
| Other NMEA (GSA, GSV, RMC, ZDA), PTNL,GGK | GNSS | NMEA, Trimble | text | sold / public help | no | DOP, quality | not recorded | pynmeagps (BSD-3), pynmea2 (MIT) | 3 | specified here |
| Emlid logs (UBX, RTCM3, RINEX; `.LLH`) | GNSS | Emlid | mixed | not found | yes | `.LLH`: no column list found | not recorded | RTKLIB (BSD-2) | 0 | partly specified: read the logs as UBX, RTCM3 or RINEX |
| ComNav raw | GNSS | ComNav | binary | no public description found | yes | unknown | unknown | none | 0 | partly specified; use RINEX |
| Leica M00 | GNSS | Leica | binary | not found | yes | unknown | WGS 84 | none | 0 | closed: use export RINEX |
| Trimble `.asc`, TDEF, TBC vector export | GNSS | Trimble | text | stylesheet, not laid out here | vectors | yes, layout not read | WGS 84 | none | 0 | partly specified; prefer GNSS Vector Exchange or JobXML |
| LandXML GPS observations | GNSS | LandXML.org | text (XML) | public schema, see 03 | vectors | covariance in GPSQCInfoLevel2, unit not stated | frame not stated | none confirmed | 0 | specified here (in 03), not tested |
| OPUS-Projects output | GNSS | NGS | text | G-file, SINEX, GVX public; XML report not | vectors | yes | frame code | none | 0 | partly specified: read as G-file or SINEX |
| YUMA, SEM | GNSS | US Coast Guard | text | field lists public | no | no | n/a | none confirmed | 2 | specified here |
| SINEX 2.x | GNSS | IERS | text | public (2.02) | no | full matrix | geocentric, epoch | none confirmed | 2 | specified here |
| BLQ | GNSS | Onsala | text | public | no | none | n/a | RTKLIB (BSD-2) | 2 | specified here |
| CLK, IONEX, ERP, Bias-SINEX | GNSS | IGS | text | public | no | sigmas | n/a | RTKLIB (part) | 1 or more each | specified here |

## Weak spots

- **Still without a layout or with holes:** Leica SKI ASCII (record types `@:`, `@;`, `@E`, `@*` and the integer in `@#`; no real file), OPUS extended *text* and the XML report of OPUS-Projects, Trimble TDEF, Emlid `.LLH` columns, ComNav raw, the observation cells of RTCM MSM, GREIS message bodies.
- **Closed on purpose of the maker:** Trimble T01/T02/T04, Leica MDB, CHC HCN. The lawful route is the maker's free converter to RINEX.
- **From open decoders, not from the standard or the maker's manual:** RTCM 3, SBF, UBX, GREIS, BINEX. Frames, checksums and one or more messages of each but BINEX were tested on real logs.
- **Not tested on a real file:** RINEX 3.05 and clock RINEX 3.04, CRINEX clock and escape lines, Bias-SINEX with `DSB`, `ISB` or phases, SINEX with `CORR`, `INFO` or an upper triangle, GVX with `SESSION`, OPUS-RS, `.stat`, the baseline form of `.pos`, NovAtel `RANGE` (the log has only `RANGECMP`), BINEX, RT17.
- **Frame traps that no format solves:** RTCM, NMEA, RTKLIB `.pos`, CSRS-PPP (`NAD83` without its realisation), SINEX and GVX (vector frame). The importer must ask.
- RTKLIB's and georinex's data files carry no licence of their own.
- Links were read on 2026-12-24; some are daily files whose checksums change.
