# M5: Mathematical reference — GNSS positioning and processing

Read date of every source: 2026-12-24, unless an entry says otherwise. No code is given here; formulas are restated in our own words and notation.

<!-- COVERAGE -->

## 0. Conventions used in the whole document

### 0.1 How to read the examples

- **published**: the inputs and the result are printed in the cited source. We also evaluated the formulas *as written here* on those inputs, and the text says how closely the result agrees.
- **derived**: we computed the result from the formulas written here with a short scratch script in double precision. It has not been checked by an independent program or person.

### 0.2 Notation

| Symbol | Meaning | Unit |
|---|---|---|
| $s, r, b$ | satellite; receiver (rover); base receiver | – |
| $i$ | frequency index | – |
| $P^s_{r,i}$ | code pseudorange | m |
| $\varphi^s_{r,i}$ | carrier phase as in RINEX (grows when the range grows) | cycle |
| $L^s_{r,i}=\lambda_i\varphi^s_{r,i}$ | carrier phase as a range | m |
| $D^s_{r,i}$ | Doppler, positive for an approaching satellite | Hz |
| $\rho^s_r$ | geometric range, satellite antenna at transmission to receiver antenna at reception | m |
| $dt_r, dT^s$ | receiver and satellite clock offsets, clock minus system time | s |
| $T^s_r$ | tropospheric delay along the path, positive | m |
| $I^s_{r,i}$ | first-order ionospheric delay of the **code** on frequency $i$, positive | m |
| $N^s_{r,i}$ | integer ambiguity | cycle |
| $f_i,\lambda_i=c/f_i$ | carrier frequency, wavelength | Hz, m |
| $\gamma_i=f_1^2/f_i^2$ | ionospheric scale factor relative to frequency 1 | – |
| $\mathbf r^s,\mathbf v^s,\mathbf r_r$ | Earth-fixed (ECEF) position and velocity of the satellite, position of the receiver | m, m/s |
| $\mathbf e^s_r$ | unit vector from receiver to satellite, ECEF | – |
| $El, Az$ | elevation above the horizon; azimuth clockwise from north | rad |
| $\phi,\lambda,h$ | geodetic latitude (north +), longitude (east +), ellipsoidal height | rad, rad, m |
| $H$ | height above mean sea level | m |
| $Q$ | covariance or cofactor matrix; subscripts name the parameters | – |
| $\Delta$, $\nabla\Delta$ | single difference; double difference | – |

$\lambda$ means wavelength when it has a frequency index, and longitude when it stands beside $\phi$. $\varphi$ is always phase.

Differences between sources: the ESA book writes $R$ for code and $\Phi$ for phase in metres, and points its line-of-sight vector from satellite to receiver in the wind-up formula. RTKLIB writes $\Phi$ for phase in metres. IS-GPS-200 gives angles in semicircles (1 semicircle = $\pi$ rad).

### 0.3 Constants

| Constant | Value | Source |
|---|---|---|
| $c$ | 299 792 458 m/s (exact) | [S1] |
| $\pi$ for GPS, Galileo and BeiDou ephemerides | 3.1415926535898 | [S1] §20.3.3.4.3.2, [S6] |
| $\mu$ GPS, QZSS | 3.986005 × 10¹⁴ m³/s² | [S1] Table 20-IV |
| $\mu$ Galileo, BeiDou | 3.986004418 × 10¹⁴ m³/s² | [S3] E.4, [S6] Table 5-11 |
| $\mu$ GLONASS (integration) | 3.9860044 × 10¹⁴ m³/s² | [S5] A.3.1 |
| $\omega_e$ GPS, Galileo, QZSS | 7.2921151467 × 10⁻⁵ rad/s | [S1] |
| $\omega_e$ BeiDou, GLONASS | 7.2921150 × 10⁻⁵ rad/s | [S6], [S5] |
| $a_e$, $J_2$ GLONASS | 6 378 136 m; 1 082 625.7 × 10⁻⁹ | [S5] A.3.1.2 |
| $a$, $1/f$ WGS 84 | 6 378 137.0 m; 298.257223563 | [S3] E.2 |
| Relativistic factor $F$ (GPS) | −4.442807633 × 10⁻¹⁰ s/√m | [S1] §20.3.3.3.3.1 |

Always use the $\mu$ and $\omega_e$ of the constellation that sent the ephemeris. They are part of the curve fit, not physical refinements.

### 0.4 Coordinate helpers

Geodetic to ECEF, with $e^2=f(2-f)$ and $\nu=a/\sqrt{1-e^2\sin^2\phi}$:
$$x=(\nu+h)\cos\phi\cos\lambda,\quad y=(\nu+h)\cos\phi\sin\lambda,\quad z=(\nu(1-e^2)+h)\sin\phi$$
Inverse: start with $\phi_0=\operatorname{atan2}(z,\,p(1-e^2))$, $p=\sqrt{x^2+y^2}$; repeat $h=p/\cos\phi-\nu$, $\phi=\operatorname{atan2}\!\big(z,\;p(1-e^2\nu/(\nu+h))\big)$ until $\phi$ changes by less than $10^{-12}$ rad (3 to 5 steps near the Earth). Within about 1° of a pole, take $h=|z|/|\sin\phi|-\nu(1-e^2)$ instead.

ECEF difference to local east, north, up:
$$\begin{bmatrix}E\\N\\U\end{bmatrix}=\mathbf R_L\,\mathbf d,\qquad
\mathbf R_L=\begin{bmatrix}-\sin\lambda&\cos\lambda&0\\-\sin\phi\cos\lambda&-\sin\phi\sin\lambda&\cos\phi\\\cos\phi\cos\lambda&\cos\phi\sin\lambda&\sin\phi\end{bmatrix}$$
$El=\arcsin(U/|\mathbf d|)$, $Az=\operatorname{atan2}(E,N)$, add $2\pi$ if negative. Frame rotation about the z-axis:
$$\mathbf R_3(\theta)=\begin{bmatrix}\cos\theta&\sin\theta&0\\-\sin\theta&\cos\theta&0\\0&0&1\end{bmatrix}$$
A covariance matrix is moved with the same matrix: $Q_{ENU}=\mathbf R_L Q_{XYZ}\mathbf R_L^T$.

**Example (published, [S7] t_coord.c):** ECEF (−3 517 319.7701, 4 131 667.9161, 3 341 265.1227) m gives $\phi$ = 31.796021375°, $\lambda$ = 130.40799917°, $h$ = 68.863206 m.

### 0.5 Sources

| Key | Source | Terms |
|---|---|---|
| S1 | [IS-GPS-200N](https://www.gps.gov/sites/default/files/2025-07/IS-GPS-200N.pdf), 1 Aug 2022, current base revision. Change notices [IRN-003](https://www.gps.gov/sites/default/files/2025-07/IRN-IS-200N-003.pdf) and [IRN-004](https://gps.gov/sites/default/files/2026-09/IRN-IS-200N-004_RFC519_20260616.pdf) are listed on the [gps.gov page](https://www.gps.gov/interface-control-documents-icds-interface-specifications-iss) | US government publication |
| S2 | [ESA GNSS Data Processing, Vol. I, TM-23/1](https://gssc.esa.int/navipedia/GNSS_Book/ESA_GNSS-Book_TM-23_Vol_I.pdf), 2013 | Open access, ESA copyright |
| S2b | [Vol. II, TM-23/2, laboratory exercises](https://gssc.esa.int/navipedia/GNSS_Book/ESA_GNSS-Book_TM-23_Vol_II.pdf), 2013 | Open access, ESA copyright |
| S3 | [RTKLIB 2.4.2 manual](https://github.com/tomojitakasu/RTKLIB/blob/master/doc/manual_2.4.2.pdf), Appendix E, 2013 | Published with the BSD-2-Clause library |
| S4 | [RINEX 4.02](https://files.igs.org/pub/data/format/rinex_4.02.pdf); the copy read has page date 1 Sep 2025. [RINEX 2.11](https://files.igs.org/pub/data/format/rinex211.txt) | Open IGS/RTCM document |
| S5 | [GLONASS ICD L1/L2, edition 5.1](https://gge.ext.unb.ca/Resources/GLONASS%20ICD_2008_51en.pdf), 2008 | Public document, copyright of the institute |
| S6 | [BeiDou SIS ICD 2.0](https://gge.ext.unb.ca/Resources/beidou_icd_english_ver2.0.pdf), Dec 2013 (superseded for B1I by 3.0) | Public document |
| S7 | [RTKLIB unit tests](https://github.com/tomojitakasu/RTKLIB/tree/master/test/utest) (t_atmos.c, t_lambda.c, t_ppp.c, t_coord.c), used for their printed test values only | BSD-2-Clause |
| S8 | [P. J. de Jonge, A processing strategy for the application of the GPS in networks](https://repository.tudelft.nl/file/File_c0822748-c66b-4471-98d8-02606e4af1b9), TU Delft thesis, 1998 | Open repository, author's copyright |
| S9 | [Chang, Yang, Zhou, MLAMBDA](https://www.cs.mcgill.ca/~chang/pub/F2-3-Chang.pdf), 2005 | Author copy, publisher's copyright |

---

# A. Signals and observables

## A.1 Constellations, frequencies, frames and time scales

**Purpose.** Gives the wavelength of each observation, and the time scale and frame of each ephemeris.

**Input and output.** Input: a RINEX satellite letter, a band digit and, for GLONASS, the channel $k$. Output: $f$ in Hz, and the frame and time scale.

| Letter | System | Bands: RINEX digit = MHz | Broadcast frame | Time scale |
|---|---|---|---|---|
| G | GPS | 1 = 1575.42; 2 = 1227.60; 5 = 1176.45 | WGS 84 | GPST |
| R | GLONASS FDMA | 1 = 1602 + 9k/16; 2 = 1246 + 7k/16 | PZ-90 (.11 since end of 2013) | UTC(SU) in RINEX; UTC + 3 h in the ICD |
| R | GLONASS CDMA | 4 = 1600.995; 6 = 1248.06; 3 = 1202.025 | PZ-90 | as above |
| E | Galileo | 1 = 1575.42; 5 = 1176.45 (E5a); 7 = 1207.14 (E5b); 8 = 1191.795 (E5); 6 = 1278.75 | GTRF | GST |
| C | BeiDou | 2 = 1561.098 (B1I); 1 = 1575.42 (B1C); 5 = 1176.45 (B2a); 7 = 1207.14 (B2I, B2b); 8 = 1191.795; 6 = 1268.52 (B3) | CGCS2000 / BDCS | BDT |
| J | QZSS | 1 = 1575.42; 2 = 1227.60; 5 = 1176.45; 6 = 1278.75 | aligned to WGS 84 | QZSST |
| I | NavIC | 1 = 1575.42; 5 = 1176.45; 9 = 2492.028 | WGS 84 | IRNSST |
| S | SBAS | 1 = 1575.42; 5 = 1176.45 | WGS 84 | GPST |

RINEX allows $k=-7\ldots+12$. Take $k$ from the `GLONASS SLOT / FRQ #` header record or from the ephemeris.

**Time scales.** Neglecting offsets below one microsecond, and with $\Delta t_{LS}$ = 18 s since 2017-01-01:
$$GPST=GST=QZSST=IRNSST=UTC+\Delta t_{LS},\qquad BDT=GPST-14\ \text{s},\qquad GLO_{RINEX}=UTC$$
The GPS week starts on Sunday at 00:00; week 0 began on 1980-01-06. BDT week 0 is GPS week 1356. RINEX gives continuous week numbers for Galileo, aligned to the GPS week.

Calendar to GPS time. For $m\le2$ replace $y\to y-1$, $m\to m+12$; then
$$JD=\lfloor365.25y\rfloor+\lfloor30.6001(m+1)\rfloor+d+1720981.5+\tfrac{h}{24},\quad week=\Big\lfloor\tfrac{JD-2444244.5}{7}\Big\rfloor$$
$$tow=(JD-2444244.5-7\,week)\times86400$$
Compute $tow$ from the integer day number and the seconds separately, not from a floating Julian date.

**Accuracy and limits.** The sub-microsecond differences between system times reach metres in range. Absorb them with one receiver clock per constellation (inter-system bias), or with the broadcast GGTO or `STO` records.

**Numerical care.** Seconds of week held in a double resolve only about 1.3 × 10⁻¹⁰ s, or 0.04 m of range [S3 E.1]. Keep time as an integer second plus a fraction. After every time difference, bring the result into ±302 400 s.

**Example (published, [S2b] 5.2 ex. 5):** 2005-05-29 00:00:18 GPST is week 1325, second 18.
**Example (derived):** GLONASS $k=-4$: $f_1$ = 1599.750 MHz, $\lambda_1$ = 0.187 399 6 m; $f_2$ = 1244.250 MHz, $\lambda_2$ = 0.240 942 3 m.

**Sources.** [S4] §4.1, Tables 1–3, 10–16; [S3] E.1. Second witness: RTKLIB (BSD-2-Clause).

## A.2 Observation equations

**Purpose.** Links the measured code, phase and Doppler to the unknowns. Every later group starts here.

**Inputs and outputs.** All terms are in metres except where stated.

**Formulas** ([S2] eq. 4.2 and 4.3; [S3] eq. E.3.2 to E.3.6):
$$P^s_{r,i}=\rho^s_r+c(dt_r-dT^s)+T^s_r+I^s_{r,i}+d_{r,i}-d^s_i+M_P+\epsilon_P$$
$$L^s_{r,i}=\rho^s_r+c(dt_r-dT^s)+T^s_r-I^s_{r,i}+\delta_{r,i}-\delta^s_i+\lambda_iN^s_{r,i}+\lambda_i\omega^s_r+M_L+\epsilon_L$$
$$-\lambda_iD^s_{r,i}=\dot\rho^s_r+c(\dot{dt}_r-\dot{dT}^s)+\dot T-\dot I_i+\epsilon_D$$

- $d_{r,i},d^s_i$: code hardware delays of the receiver and the satellite. $\delta_{r,i},\delta^s_i$: the same for phase.
- $M$: multipath. $\epsilon$: noise. $\omega$: phase wind-up in cycles (B.8).
- The ionosphere has the **opposite sign** in phase and code.
- The satellite clock $dT^s$ contains the relativistic term (B.4).
- Antenna offsets, tides and other displacements enter through $\rho$.

**Partial derivatives** (design matrix rows): $\partial\rho/\partial\mathbf r_r=-\mathbf e^{sT}_r$; $\partial/\partial(c\,dt_r)=1$; $\partial/\partial ZWD=m_w(El)$; $\partial P_i/\partial I_1=\gamma_i$; $\partial L_i/\partial I_1=-\gamma_i$; $\partial L_i/\partial N_i=\lambda_i$.

**Range rate**, with the Earth-rotation term, [S3] eq. F.6.29:
$$\dot\rho=\mathbf e^{T}(\mathbf v^s-\mathbf v_r)+\frac{\omega_e}{c}\left(v^s_yx_r+y^sv_{r,x}-v^s_xy_r-x^sv_{r,y}\right)$$

**Usual noise.** Code 0.3 m and phase 3 mm at the zenith, a ratio near 100. Multipath of the phase cannot exceed $\lambda/4$ in theory (about 5 cm on L1) and is usually below 1 cm.

**Example (published):** the full chain of B.9.

**Sources.** [S2] §4.1; [S3] E.3. Second witness: gLAB (Apache-2.0 according to its project page; not checked today), RTKLIB (BSD-2-Clause).

## A.3 RINEX observation files

**Purpose.** The input format of every baseline.

**Version 3 and 4 structure.** The header has the label in columns 61–80 of each line and ends with `END OF HEADER`. Records a processor must use:

| Label | Use |
|---|---|
| `RINEX VERSION / TYPE` | first line: version, type `O`, system letter or `M` |
| `MARKER NAME`, `MARKER TYPE` | site; whether the antenna moved |
| `ANT # / TYPE` | serial and 20-character IGS antenna name with radome (columns 17–20 of the name) |
| `ANTENNA: DELTA H/E/N` | mark to antenna reference point (ARP): **up, east, north**, m |
| `APPROX POSITION XYZ` | starting coordinates of the marker |
| `SYS / # / OBS TYPES` | ordered list of codes per system, continued over lines |
| `SYS / SCALE FACTOR` | divide the stored values by this factor |
| `SYS / PHASE SHIFT` | phase alignment, version 3; the alignment is fixed by table A45 in version 4 |
| `GLONASS SLOT / FRQ #` | channel $k$ of each slot |
| `GLONASS COD/PHS/BIS` | code-phase bias of the receiver, m |
| `INTERVAL`, `TIME OF FIRST OBS` | rate; time system of all tags |
| `RCV CLOCK OFFS APPL` | 1 if the clock offset was already removed |
| `LEAP SECONDS` | $\Delta t_{LS}$ |

An epoch line is `> yyyy mm dd hh mm ss.sssssss flag nsat [clock]`. Then follows one line per satellite: a 3-character satellite name, then for each declared code a 16-column field, being the value (F14.3), the loss-of-lock indicator LLI (1 digit) and the signal strength (1 digit). A blank or 0.0 value means that the observation is missing.

Epoch flags: 0 good; 1 power failure since the last epoch; 2 antenna starts to move; 3 new site; 4 header lines follow; 5 external event; 6 cycle slip records. For flags 2 to 5 the count is the number of lines to read or skip.

**Observation code** `tna`: type `C` code (m), `L` phase (cycle), `D` Doppler (Hz), `S` C/N0 (dB-Hz); then the band digit (A.1); then the tracking attribute, for example `C1C`, `L2W`, `L5Q`. Common survey choices: GPS 1C, 2W, 2L, 2S, 2X, 5Q, 5X; Galileo 1C, 1X, 5Q, 5X, 7Q, 7X; GLONASS 1C, 2C, 2P; BeiDou 2I, 6I, 1P, 5P, 7I.

**LLI bits.** Bit 0 set: lock lost, a cycle slip is possible. Bit 1 set: half-cycle ambiguity not resolved. Bit 2 in version 3: BOC tracking of a mixed signal.

**Version 2.11.** Fixed columns. Observation types have two characters (`C1`, `P2`, `L1`, `D1`, `S1`) and are the same for all systems. The epoch line lists up to 12 satellites (then continuation lines), and the year has two digits (80–99 → 19yy, 00–79 → 20yy). Observation lines hold 5 values of 16 columns each. The attribute is unknown: treat `P1`, `P2` of a modern receiver as `1W`, `2W`, and `C2` as L2C.

**What a reader must handle.** Free header order; lines cut after the last value; mixed line ends; header changes in the middle of the file (flag 4), which includes a new antenna height; observation codes that differ between the two receivers; 1 ms clock jumps; compact RINEX (Hatanaka `.crx`), which must be expanded first.

**Clock jump rule.** If the file is not corrected for the receiver clock, a corrected set is ([S4] Table 5): $t'=t-dT$, $P'=P-c\,dT$, $\varphi'=\varphi-f\,dT$. Time tag, code and phase must be treated together.

**Limits.** Time tags have 10⁻⁷ s resolution; version 4.02 adds picoseconds in an optional field.

**Example (published, [S4] Table 18):** `G02 22187868.655 7 116598092.03507 ...`: the first field is code 22 187 868.655 m with strength 7; the second is phase 116 598 092.035 cycles with LLI 0 and strength 7. Check (derived): 116 598 092.035 × 0.190 293 672 8 m = 22 187 879.166 m, close to the code as it should be when the receiver starts the count from the code.

**Sources.** [S4] §5, §6, Tables 9–18, A2, A3. Second witness: RTKLIB.

## A.4 RINEX navigation files

**Purpose.** Broadcast orbits, clocks, ionosphere and time offsets.

**GPS LNAV record** (one line of clock data, then seven lines of four values, format D19.12):

| Line | Value 1 | Value 2 | Value 3 | Value 4 |
|---|---|---|---|---|
| 0 | satellite, $t_{oc}$ | $a_{f0}$ s | $a_{f1}$ s/s | $a_{f2}$ s/s² |
| 1 | IODE | $C_{rs}$ m | $\Delta n$ rad/s | $M_0$ rad |
| 2 | $C_{uc}$ rad | $e$ | $C_{us}$ rad | $\sqrt A$ √m |
| 3 | $t_{oe}$ s of week | $C_{ic}$ rad | $\Omega_0$ rad | $C_{is}$ rad |
| 4 | $i_0$ rad | $C_{rc}$ m | $\omega$ rad | $\dot\Omega$ rad/s |
| 5 | $IDOT$ rad/s | codes on L2 | GPS week of $t_{oe}$ | L2 P flag |
| 6 | accuracy m | health | $T_{GD}$ s | IODC |
| 7 | transmission time s | fit interval h | spare | spare |

Galileo uses the same grid. Line 5 value 2 holds the data source bits (F/NAV E5a or I/NAV E5b clock); line 6 values 3 and 4 are $BGD_{E5a/E1}$ and $BGD_{E5b/E1}$. BeiDou D1/D2: line 5 value 3 is the BDT week, line 6 values 3 and 4 are $TGD1$ (B1/B3) and $TGD2$ (B2/B3).

GLONASS record: line 0 has $-\tau_n$, $+\gamma_n$ and the message frame time; lines 1 to 3 have $x,\dot x,\ddot x$, health; $y,\dot y,\ddot y$, channel $k$; $z,\dot z,\ddot z$, age — **in km, km/s and km/s²**. Time tags are UTC.

**Version 4** starts each block with `> EPH G01 LNAV` and similar, with record types `EPH`, `STO`, `EOP`, `ION`, and message types `LNAV, CNAV, CNV1, CNV2, CNV3, L1NV, FDMA, L1OC, L3OC, INAV, FNAV, D1, D2, SBAS`. Read the block length from the type. Skip unknown types up to the next `>`.

**Selection rule.** Take the healthy record of the wanted message type with the smallest $|t-t_{oe}|$, not above the limit: 2 h for GPS (half of the 4 h fit), 15 min for GLONASS. For Galileo, the clock must match the frequency pair in use.

**Numerical care.** Exponent letters `D`, `d`, `E`. Values are already in radians, unlike the ICD.

**Example (published):** the PRN 25 record in B.1.

**Sources.** [S4] §5.4, Tables A9–A26. Second witness: RTKLIB.

## A.5 Other formats, in outline

| Format | Content | What to take care of | Specification |
|---|---|---|---|
| SP3-c, SP3-d | satellite centre-of-mass position in **km**, clock in **µs**, every 5 or 15 min | 0.000000 position or 999999.999999 clock = missing; the time system is in the `%c` line; frame name in line 1 | [sp3d.pdf](https://files.igs.org/pub/data/format/sp3d.pdf) |
| RINEX CLK | clocks in s, 30 s or 5 min, records `AS`, `AR` | must come from the same centre as the orbit | [IGS formats](https://igs.org/formats-and-standards/) |
| IONEX | vertical TEC maps; stored value × 10^EXPONENT TECU | 9999 = missing; sun-fixed interpolation (C.4) | [ionex1.pdf](https://files.igs.org/pub/data/format/ionex1.pdf) |
| ANTEX 1.4 | antenna offsets and variations in **mm** | order north, east, up; validity dates for satellites (D.3) | [antex14.txt](https://files.igs.org/pub/data/format/antex14.txt) |
| SINEX | solutions with full covariance | upper or lower triangle; covariance, correlation or normal matrix | [IGS formats](https://igs.org/formats-and-standards/) |
| SINEX BIA, DCB | code and phase biases in ns | OSB is absolute, DSB is a difference | same |
| ERP | pole $x_p,y_p$ in 10⁻⁶ arcsec, UT1−UTC in 10⁻⁷ s, LOD | version 2 header names the columns | same |

RTCM 3 stream: preamble 0xD3, 6 reserved bits, 10-bit length, message, 24-bit CRC. Message groups: 1005/1006 base position (ARP, with height in 1006); 1007/1008/1033 antenna and receiver; 1019, 1020, 1042, 1044, 1045/1046 ephemerides; 1230 GLONASS code-phase biases; MSM 1071–1077 GPS, 1081–1087 GLONASS, 1091–1097 Galileo, 1111–1117 QZSS, 1121–1127 BeiDou. The last digit gives the content: 4 = full code and phase plus C/N0; 5 adds Doppler; 7 = 5 at high resolution. State-space corrections (SSR): RTCM 1057–1068 for GPS and GLONASS orbits, clocks and code biases; IGS SSR in message 4076; Galileo HAS on E6-B; QZSS CLAS on L6D and MADOCA-PPP on L6E; BeiDou PPP-B2b.

An SSR orbit correction $(\delta O_r,\delta O_a,\delta O_c)$ is applied by [S3] eq. E.4.42 to E.4.48:
$$\mathbf e_a=\frac{\mathbf v}{|\mathbf v|},\quad\mathbf e_c=\frac{\mathbf r\times\mathbf v}{|\mathbf r\times\mathbf v|},\quad\mathbf e_r=\mathbf e_a\times\mathbf e_c,\quad
\mathbf r'=\mathbf r-[\mathbf e_r\ \mathbf e_a\ \mathbf e_c]\,\delta\mathbf O,\quad dT'=dT+\delta C/c$$
with $\delta C=C_0+C_1(t-t_0)+C_2(t-t_0)^2$ in metres. The signs hold for the RTCM convention.

The RTCM standard is sold, not open; the message list above is common knowledge from open decoders and is listed under "Not confirmed". This entry is an outline, as the topic list asks.

---

# B. Satellite position and clock

## B.1 Broadcast orbit: GPS, Galileo, QZSS, NavIC and BeiDou MEO/IGSO

**Purpose.** ECEF position of the satellite antenna phase centre at a given system time.

**Inputs.** The ephemeris of A.4 (radians, metres, seconds) and $t$, the system time of **transmission**. **Output.** $\mathbf r^s$ in the ECEF frame of the instant $t$, m.

**Formulas** ([S1] Table 20-IV; [S6] Table 5-11). In order:
1. $A=(\sqrt A)^2$; $n_0=\sqrt{\mu/A^3}$; $t_k=t-t_{oe}$, brought into ±302 400 s.
2. $n=n_0+\Delta n$; $M_k=M_0+n\,t_k$.
3. Kepler's equation $M_k=E_k-e\sin E_k$. Start $E=M_k$; repeat $E\leftarrow E+\dfrac{M_k-E+e\sin E}{1-e\cos E}$. Stop when the change is below $10^{-13}$ rad. IS-GPS-200 asks for at least 3 steps; 3 to 4 are enough for $e<0.03$.
4. $\nu_k=\operatorname{atan2}\!\big(\sqrt{1-e^2}\sin E_k,\ \cos E_k-e\big)$; $\Phi_k=\nu_k+\omega$.
5. $\delta u=C_{us}\sin2\Phi_k+C_{uc}\cos2\Phi_k$; $\delta r=C_{rs}\sin2\Phi_k+C_{rc}\cos2\Phi_k$; $\delta i=C_{is}\sin2\Phi_k+C_{ic}\cos2\Phi_k$.
6. $u=\Phi_k+\delta u$; $r=A(1-e\cos E_k)+\delta r$; $i=i_0+\delta i+IDOT\,t_k$.
7. $x'=r\cos u$; $y'=r\sin u$; $\Omega_k=\Omega_0+(\dot\Omega-\omega_e)t_k-\omega_et_{oe}$.
8. $x=x'\cos\Omega_k-y'\cos i\sin\Omega_k$; $y=x'\sin\Omega_k+y'\cos i\cos\Omega_k$; $z=y'\sin i$.

**Velocity** ([S1] Table 20-IV sheet 3):
$$\dot E=\frac{n}{1-e\cos E},\quad\dot\nu=\frac{\dot E\sqrt{1-e^2}}{1-e\cos E},\quad\dot\Omega_k=\dot\Omega-\omega_e$$
$$\dot u=\dot\nu\,[1+2(C_{us}\cos2\Phi-C_{uc}\sin2\Phi)],\quad\dot r=eA\dot E\sin E+2\dot\nu(C_{rs}\cos2\Phi-C_{rc}\sin2\Phi)$$
$$\tfrac{di}{dt}=IDOT+2\dot\nu(C_{is}\cos2\Phi-C_{ic}\sin2\Phi),\quad\dot x'=\dot r\cos u-r\dot u\sin u,\quad\dot y'=\dot r\sin u+r\dot u\cos u$$
$$\dot x=-x'\dot\Omega_k\sin\Omega_k+\dot x'\cos\Omega_k-\dot y'\sin\Omega_k\cos i-y'\big(\dot\Omega_k\cos\Omega_k\cos i-\tfrac{di}{dt}\sin\Omega_k\sin i\big)$$
$$\dot y=x'\dot\Omega_k\cos\Omega_k+\dot x'\sin\Omega_k+\dot y'\cos\Omega_k\cos i-y'\big(\dot\Omega_k\sin\Omega_k\cos i+\tfrac{di}{dt}\cos\Omega_k\sin i\big)$$
$$\dot z=\dot y'\sin i+y'\tfrac{di}{dt}\cos i$$

**CNAV and CNAV-2 differences** ([S1] Table 30-II): $A_k=A_{ref}+\Delta A+\dot A\,t_k$ with $A_{ref}$ = 26 559 710 m; $n=n_0+\Delta n_0+\tfrac12\Delta\dot n_0t_k$, where $n_0$ uses $A_0=A_{ref}+\Delta A$; $\dot\Omega=\dot\Omega_{ref}+\Delta\dot\Omega$ with $\dot\Omega_{ref}=-2.6\times10^{-9}$ semicircle/s. RINEX has already joined some of these terms: read its table notes.

**Accuracy and limits.** Broadcast orbits are good to about 1 m. The error grows fast outside the fit interval. In a baseline of length $B$ an orbit error $\delta r$ gives about $\delta b\approx B\,\delta r/\rho$: 1 m on 20 km is 1 mm.

**Numerical care.** Use atan2. Angles lose about 10⁻⁹ m only in double arithmetic. The angular sensitivity is 10⁸ m per semicircle [S1], so the $\pi$ of 0.3 matters when semicircles are converted.

**Example (published, [S2b] session 5.2 exercise 5).** GPS PRN 25, 2005-05-29, GPS week 1325:

$t_{oe}=t_{oc}$ = 7200 s; $\sqrt A$ = 5153.704689026; $e$ = 1.204112719279E-02; $M_0$ = −2.255215633503; $\Delta n$ = 4.825915304457E-09; $\omega$ = −1.460408709553; $\Omega_0$ = −2.689273653419; $\dot\Omega$ = −8.100337411567E-09; $i_0$ = 0.9492799505545; $IDOT$ = −3.643008888800E-11; $C_{uc}$ = −5.284324288368E-06; $C_{us}$ = 5.686655640602E-06; $C_{rc}$ = 262.5625; $C_{rs}$ = −106.1875; $C_{ic}$ = 2.011656761169E-07; $C_{is}$ = 1.396983861923E-07; $a_{f0}$ = 9.401096031070E-05; $a_{f1}$ = 9.094947017729E-13; $a_{f2}$ = 0; $T_{GD}$ = −7.450580596924E-09.

At $t$ = 299.92366224 s (intermediate values are ours, final position published):

| Quantity | Value | Quantity | Value |
|---|---|---|---|
| $t_k$ | −6900.07633776 s | $\delta u$ | 5.361311E-06 rad |
| $A$ | 26 560 672.0217 m | $\delta r$ | −263.9849 m |
| $n$ | 1.458561348211E-04 rad/s | $\delta i$ | −1.992437E-07 rad |
| $M_k$ | −3.261634098100 rad | $u$ | 1.563989302906 rad |
| $E_k$ | −3.260209168481 rad | $r$ | 26 877 981.1866 m |
| $\nu_k$ | 3.024392651148 rad | $i$ | 0.949280002681 rad |
| $\Phi_k$ | 1.563983941595 rad | $\Omega_k$ | −2.711088539275 rad |

$\mathbf r^s$ = (6 364 868.618, −14 298 233.062, 21 851 197.941) m, **published**; the formulas above give the same millimetres. The published velocity, from a 1 ms difference, is (2443.422, 1116.567, 25.641) m/s, which is also reproduced.

**Sources.** [S1] §20.3.3.4.3; [S2] §3.3.1. Second witness: RTKLIB (BSD-2-Clause).

## B.2 Broadcast orbit: BeiDou GEO

**Purpose.** BeiDou GEO satellites (C01–C05, C59 and up) have a near-zero inclination, so the fit is made in a plane tilted by 5°.

**Formulas** ([S6] Table 5-11). Steps 1 to 6 as in B.1 with the BeiDou constants and $t$ in BDT. Then
$$\Omega_k=\Omega_0+\dot\Omega\,t_k-\omega_et_{oe}$$
Form $\mathbf X_G$ with step 8 of B.1 and this $\Omega_k$, and rotate:
$$\mathbf r^s=\mathbf R_3(\omega_et_k)\,\mathbf R_1(-5^\circ)\,\mathbf X_G,\qquad
\mathbf R_1(\theta)=\begin{bmatrix}1&0&0\\0&\cos\theta&\sin\theta\\0&-\sin\theta&\cos\theta\end{bmatrix}$$

**Limits.** This applies to D2 messages of GEO satellites only. Using B.1 for a GEO satellite gives an error of thousands of kilometres.

**Numerical care.** $\cos(-5^\circ)$ = 0.9961946980917456, $\sin(-5^\circ)$ = −0.0871557427476582.

**Example (derived).** For $t_k$ = 3600 s and $\mathbf X_G$ = (−32 000 000, 27 400 000, 1 000 000) m: after $\mathbf R_1(-5^\circ)$ the vector is (−32 000 000.000, 27 208 578.985, 3 384 262.049) m. With $\omega_et_k$ = 0.262 516 14 rad, $\cos$ = 0.965 740 06 and $\sin$ = 0.259 511 98, the ECEF position is about (−23 842 730, 34 580 800, 3 384 262) m; the first two values are rounded to 100 m because the sine and cosine shown have eight digits.

**Sources.** [S6] §5.2.4.12. Second witness: RTKLIB.

## B.3 Broadcast orbit: GLONASS by numerical integration

**Purpose.** GLONASS sends position, velocity and lunisolar acceleration at $t_b$. The user integrates the motion.

**Inputs.** $\mathbf r,\mathbf v$ (m, m/s; convert from km) and $\mathbf a_{LS}$ (m/s²) at $t_b$ in PZ-90 ECEF. **Output.** Position and velocity at $t$, $|t-t_b|\le15$ min.

**Formulas** ([S5] A.3.1.2 with the two misprints corrected as noted in [S3] E.4(2)). With $r=|\mathbf r|$ and $k=\tfrac32J_2\mu a_e^2/r^5$:
$$\dot v_x=-\frac{\mu}{r^3}x-k\,x\Big(1-\frac{5z^2}{r^2}\Big)+\omega_e^2x+2\omega_ev_y+a_x$$
$$\dot v_y=-\frac{\mu}{r^3}y-k\,y\Big(1-\frac{5z^2}{r^2}\Big)+\omega_e^2y-2\omega_ev_x+a_y$$
$$\dot v_z=-\frac{\mu}{r^3}z-k\,z\Big(3-\frac{5z^2}{r^2}\Big)+a_z$$
and $\dot{\mathbf r}=\mathbf v$. The printed ICD shows $+2\omega_eV_x$ in the second line; the Coriolis term must be $-2\omega_eV_x$.

Fourth-order Runge–Kutta for the state $\mathbf y=(\mathbf r,\mathbf v)$ and step $h$ (negative when going back):
$$\mathbf k_1=f(\mathbf y),\ \mathbf k_2=f(\mathbf y+\tfrac h2\mathbf k_1),\ \mathbf k_3=f(\mathbf y+\tfrac h2\mathbf k_2),\ \mathbf k_4=f(\mathbf y+h\mathbf k_3),\ \mathbf y\leftarrow\mathbf y+\tfrac h6(\mathbf k_1+2\mathbf k_2+2\mathbf k_3+\mathbf k_4)$$
Use $|h|$ = 60 s and make the last step the remainder.

**Inertial form** ([S5] A.3.1.1; [S2] eq. 3.16 to 3.24): rotate the state by the sidereal angle, leave out the two $\omega_e$ terms, integrate, rotate back. Both forms agree; the rotating form needs no sidereal time.

**Clock.** $dT^s(t)=-\tau_n+\gamma_n(t-t_b)$, where RINEX already stores $-\tau_n$. The relativistic term is **included**: do not add B.4.

**Frame.** PZ-90.11 agrees with ITRF2008 at the centimetre level and needs no transformation for broadcast use. For data between 2007-09-20 and the end of 2013 (PZ-90.02), add (−0.36, +0.08, +0.18) m to reach WGS 84 (ITRF2000) [S2 §3.3.2].

**Accuracy.** About 3 m in total. The step makes little difference: see the example.

**Example (derived).** $\mathbf r$ = (7 003 008.789, −12 206 626.953, 21 280 765.625) m, $\mathbf v$ = (783.5417, 2804.2530, 1352.5150) m/s, $\mathbf a_{LS}$ = (0, 1.7E-6, −5.41E-6) m/s².

- First acceleration: (0.278 171 66, 0.113 732 00, −0.510 766 31) m/s².
- After one step of 60 s: (7 050 522.061, −12 038 170.405, 21 360 995.988) m.
- After 900 s with $h$ = 60 s: (7 820 583.6246, −9 648 082.0330, 22 287 577.3536) m; velocity (1032.41734, 2868.77452, 881.23393) m/s.
- Step control: $h$ = 1 s changes the result by less than 0.6 mm, $h$ = 300 s by 0.38 m, one step of 900 s by 31 m.

**Sources.** [S5] A.3.1; [S2] §3.3.2. Second witness: RTKLIB; ESA program GLOeph2sp3.f [S2b].

## B.4 Satellite clock, relativity and group delay

**Purpose.** The satellite clock offset for the signal in use.

**Formulas** ([S1] §20.3.3.3.3):
$$dT^s=a_{f0}+a_{f1}(t-t_{oc})+a_{f2}(t-t_{oc})^2+\Delta t_{rel},\qquad\Delta t_{rel}=F\,e\sqrt A\sin E_k=-\frac{2\,\mathbf r^s\!\cdot\mathbf v^s}{c^2}$$
Here $F=-2\sqrt\mu/c^2$. The dot product is the same in an inertial and in an ECEF frame. With precise clocks (SP3, CLK) the second form **must** be added as well.

**Group delay.** The broadcast clock refers to an ionosphere-free code pair. A user of one code corrects the clock:

| System | Clock refers to | Single-frequency correction |
|---|---|---|
| GPS LNAV | L1 P(Y), L2 P(Y) | L1: $dT^s-T_{GD}$; L2: $dT^s-\gamma T_{GD}$, $\gamma=(77/60)^2$ |
| GPS CNAV | as above | $dT^s-T_{GD}+ISC_x$ for the L1 C/A, L2C and L5 codes (L2 and L5 forms as in [S1] §30.3.3.3.1.1) |
| Galileo F/NAV | E1, E5a | E1: $dT^s-BGD_{E1E5a}$; E5a: $dT^s-(f_1/f_5)^2BGD_{E1E5a}$ |
| Galileo I/NAV | E1, E5b | the same with E5b |
| BeiDou D1/D2 | B3I | B1I: $dT^s-TGD1$; B2I: $dT^s-TGD2$; B3I: none |
| GLONASS | – | none sent |

In a code equation, subtracting $T_{GD}$ from the clock means adding $+c\,T_{GD}$ to the modelled range. Between two receivers that track the same code the group delay cancels.

**Size.** Clock up to 1 ms (300 km); relativity up to 13 m; $T_{GD}$ a few metres.

**Accuracy.** Precise clocks of 30 s may be interpolated linearly. Clocks of 5 or 15 min should not be interpolated for point positioning [S2 §3.3.3]. In double differences the satellite clock cancels.

**Example (published, same data as B.1).** Polynomial 9.400 468 48E-05 s = 28 181.895 51 m. Relativity from $\mathbf r\cdot\mathbf v$: −3.280 34E-09 s = −0.983 42 m (ours: −0.983 36 m; the last digits depend on the rounding of the numerical velocity). From $e\sqrt A\sin E$: −0.978 12 m, reproduced. $c\,T_{GD}$ = −2.233 63 m.

**Sources.** [S1]; [S2] §5.2, §5.3; [S6]. Second witness: RTKLIB.

## B.5 Precise orbits: SP3 interpolation

**Purpose.** Satellite centre-of-mass position between the epochs of an SP3 file.

**Inputs.** $n+1$ epochs $t_0<\dots<t_n$ and coordinates in m (SP3 km × 1000). Use $n$ = 10 for 15 min files, with $t$ in the central interval. **Output.** Position at $t$ in the ECEF frame of the instant $t$.

**Formulas.** Rotate every node to the frame of the instant $t$ so that the curve is smooth: $\mathbf x_j\leftarrow\mathbf R_3(\omega_e(t-t_j))\,\mathbf x_j$. Then Neville's scheme ([S3] eq. E.4.34 and E.4.35): $p_{j,j}=x_j$ and
$$p_{j,k}(t)=\frac{(t_k-t)\,p_{j,k-1}(t)+(t-t_j)\,p_{j+1,k}(t)}{t_k-t_j},\qquad x(t)=p_{0,n}(t)$$
The Lagrange form gives the same number: $x(t)=\sum_jx_j\prod_{m\ne j}\dfrac{t-t_m}{t_j-t_m}$.

Clock: linear, $dT(t)=\dfrac{(t_{j+1}-t)\,dT_j+(t-t_j)\,dT_{j+1}}{t_{j+1}-t_j}$, plus $\Delta t_{rel}$ of B.4. Velocity: difference of two interpolations 1 ms apart, or the derivative of the polynomial.

**Accuracy and limits.** At the ends of a file the error grows quickly: read the files of the day before and after. Do not bridge a missing epoch. IGS final orbits have about 2.5 cm accuracy [S2 Table 3.10]. The position is that of the centre of mass: apply B.7.

**Numerical care.** Subtract $t$ from all node times first.

**Example (derived).** Nodes are the B.1 orbit of PRN 25 at $t$ = 2700, 3600, …, 11 700 s, so the exact answer is known. Three of the nodes:

| $t$ (s) | x (m) | y (m) | z (m) |
|---|---|---|---|
| 6300 | 20 042 660.4402 | −10 449 088.5066 | 14 391 196.4085 |
| 7200 | 21 511 858.3382 | −10 293 311.6109 | 12 152 028.0160 |
| 8100 | 22 728 698.8194 | −10 185 039.7772 | 9 708 501.6210 |

At $t$ = 7650 s the orbit gives (22 153 293.9831, −10 235 277.6244, 10 953 358.2737) m. Largest coordinate error:

| Degree | Nodes rotated | Nodes not rotated |
|---|---|---|
| 10 | 0.004 mm | 0.007 mm |
| 8 | 0.22 mm | 0.80 mm |
| 6 | 30 mm | 110 mm |

**Sources.** [S3] E.4(6); [S2] §3.3.3. Second witness: RTKLIB.

## B.6 Transmission time, Earth rotation and geometric range

**Purpose.** $\rho^s_r$ between the satellite at transmission and the receiver at reception, in one frame.

**Formulas** ([S2] §5.1.1; [S3] eq. E.3.7, E.3.8):
1. $t^s=t_r-P/c-dT^s(t^s)$, where $t_r$ is the receiver time tag. Use the clock from $t_r-P/c$ first; one repetition is enough. This needs no receiver clock.
2. $\mathbf r^s(t^s)$ from B.1 to B.5, in the frame of the instant $t^s$.
3. $\tau=|\mathbf r^s-\mathbf r_r|/c$; $\ \mathbf r^{s\prime}=\mathbf R_3(\omega_e\tau)\,\mathbf r^s$; repeat once with the new distance.
4. $\rho=|\mathbf r^{s\prime}-\mathbf r_r|$, $\ \mathbf e=(\mathbf r^{s\prime}-\mathbf r_r)/\rho$.

Equivalent to 1 mm: $\rho=|\mathbf r^s-\mathbf r_r|+\dfrac{\omega_e}{c}(x^sy_r-y^sx_r)$. Apply **one** of the two, never both.

**Path relativity (Shapiro)**, to add to $\rho$:
$$\Delta\rho=\frac{2\mu}{c^2}\ln\frac{r^s+r_r+\rho}{r^s+r_r-\rho}$$
It is below 2 cm, and below 0.1 mm in double differences on lines under 100 km.

**Size when forgotten.** Transmission time: up to 60 m of range. Earth rotation: up to about 30 m. Receiver clock not known to 1 µs: 1 mm of satellite range error at most, because the range rate is below 1 km/s.

**Partial derivatives.** $\partial\rho/\partial\mathbf r_r=-\mathbf e^T$; $\partial\rho/\partial\mathbf r^s=+\mathbf e^T$.

**Example (published, same data).** $P$ = C1 = 22 857 303.996 m at $t_r$ = 300 s; $\mathbf r_r$ = (4 789 032.6277, 176 595.0498, 4 195 013.2503) m. $t^s$ = 299.923 662 24 s; $\tau$ = 0.076 337 713 s; $\mathbf r^{s\prime}$ = (6 364 789.025, −14 298 268.493, 21 851 197.941) m; $\rho$ = 22 885 487.5548 m. All are reproduced. Derived additions: without the rotation the range is 22 885 470.6257 m; the short formula gives +16.9291 m, and the sum is 22 885 487.5548 m. The Shapiro term is 0.014 99 m. $El$ = 32.971 684°, $Az$ = 310.849 573°.

**Sources.** [S2] §5.1; [S1] §20.3.3.4.3.4. Second witness: gLAB, RTKLIB.

## B.7 Satellite antenna offset and yaw attitude

**Purpose.** Moves the centre-of-mass position of a precise orbit to the antenna phase centre. Broadcast orbits already refer to the phase centre.

**Formulas** ([S2] eq. 5.76 to 5.81). With $\mathbf r_\odot$ the Sun in ECEF (D.2):
$$\hat{\mathbf k}=-\frac{\mathbf r^s}{|\mathbf r^s|},\quad\hat{\mathbf j}=\frac{\hat{\mathbf k}\times\hat{\mathbf e}_\odot}{|\hat{\mathbf k}\times\hat{\mathbf e}_\odot|},\ \ \hat{\mathbf e}_\odot=\frac{\mathbf r_\odot-\mathbf r^s}{|\mathbf r_\odot-\mathbf r^s|},\quad\hat{\mathbf i}=\hat{\mathbf j}\times\hat{\mathbf k}$$
$$\mathbf r^s_{APC}=\mathbf r^s_{CoM}+[\hat{\mathbf i}\ \hat{\mathbf j}\ \hat{\mathbf k}]\,\mathbf d_{PCO}$$
$\mathbf d_{PCO}$ is read from ANTEX in the order X, Y, Z of the satellite body, in mm. For an ionosphere-free pair combine the offsets with the factors of E.1. The variation depends on the nadir angle $\alpha=\arccos(\mathbf e^T\mathbf r^s/|\mathbf r^s|)$, at most 14° for GPS.

**Eclipse test** (cylinder model, [S2] eq. 5.14): shadow when $\cos\psi=\hat{\mathbf r}^s\!\cdot\hat{\mathbf r}_\odot<0$ and $r^s\sqrt{1-\cos^2\psi}<a_e$.

**Limits.** Near noon and midnight the real yaw lags the nominal one. For point positioning, drop the satellite in shadow and for 30 min after. For baselines under 1000 km the error cancels almost fully.

**Size.** Offset 1 to 3 m; in double differences about $B/\rho$ times that: 0.1 mm per km for 2 m.

**Example (derived).** $\mathbf r^s$ = (26 560 000, 0, 0) m, Sun direction (0, 1, 0) taken as infinitely far, $\mathbf d$ = (0.394, 0, 1.600) m. $\hat{\mathbf k}$ = (−1, 0, 0), $\hat{\mathbf j}$ = (0, 0, −1), $\hat{\mathbf i}$ = (0, 1, 0). Phase centre: (26 559 998.400, 0.394, 0) m.

**Sources.** [S2] §5.6.3. Second witness: RTKLIB.

## B.8 Phase wind-up

**Purpose.** Turning either antenna about the line of sight changes the phase. Needed for point positioning and for baselines above a few hundred kilometres.

**Formulas** ([S2] eq. 5.71 to 5.74, after Wu et al. 1993). $\hat{\mathbf a},\hat{\mathbf b}$: receiver east and north; $\hat{\mathbf a}',\hat{\mathbf b}'$: satellite $\hat{\mathbf i},\hat{\mathbf j}$ of B.7; $\hat{\boldsymbol\rho}$: unit vector **from satellite to receiver**.
$$\mathbf d=\hat{\mathbf a}-\hat{\boldsymbol\rho}(\hat{\boldsymbol\rho}\cdot\hat{\mathbf a})+\hat{\boldsymbol\rho}\times\hat{\mathbf b},\qquad\mathbf d'=\hat{\mathbf a}'-\hat{\boldsymbol\rho}(\hat{\boldsymbol\rho}\cdot\hat{\mathbf a}')-\hat{\boldsymbol\rho}\times\hat{\mathbf b}'$$
$$\zeta=\hat{\boldsymbol\rho}\cdot(\mathbf d'\times\mathbf d),\quad\delta=\operatorname{sign}(\zeta)\arccos\frac{\mathbf d'\cdot\mathbf d}{|\mathbf d'||\mathbf d|},\quad\omega=\frac{\delta}{2\pi}+\operatorname{nint}\Big(\omega_{prev}-\frac{\delta}{2\pi}\Big)$$
$\omega$ is in cycles and is multiplied by $\lambda_i$ for the range. Start with $\omega_{prev}$ = 0.

**Size.** Up to 1 cycle per pass for one receiver; in a double difference below 4 cm up to 4000 km, and under 1 mm for lines of tens of kilometres.

**Numerical care.** Limit the arccos argument to [−1, 1]. Keep $\omega_{prev}$ per satellite and receiver, and restart it with the ambiguity.

**Example (derived).** Satellite straight above, $\hat{\boldsymbol\rho}$ = (0, 0, −1) in local axes, $\hat{\mathbf a}$ = (1,0,0), $\hat{\mathbf b}$ = (0,1,0), satellite body turned by 30°: $\hat{\mathbf a}'$ = (0.866 025, 0.5, 0), $\hat{\mathbf b}'=\hat{\mathbf k}\times\hat{\mathbf a}'$ with $\hat{\mathbf k}$ = (0,0,−1), so $\hat{\mathbf b}'$ = (0.5, −0.866 025, 0). Then $\hat{\boldsymbol\rho}\times\hat{\mathbf b}$ = (1, 0, 0), $\mathbf d$ = (2, 0, 0); $\hat{\boldsymbol\rho}\times\hat{\mathbf b}'$ = (−0.866 025, −0.5, 0), $\mathbf d'$ = (1.732 051, 1, 0). $\mathbf d'\times\mathbf d$ = (0, 0, −2), $\zeta$ = +2, $\delta$ = +30°, $\omega$ = +0.083 333 cycle = 15.858 mm on L1.

**Sources.** [S2] §5.5; Wu et al. 1993 cited there, not read. Second witness: RTKLIB, gLAB.

## B.9 The whole code model for one satellite

**Purpose.** An end-to-end test of groups A to C. Published in [S2b] session 5.2 exercise 5.

| Term | Value (m) | Entry |
|---|---|---|
| $\rho$ | 22 885 487.554 79 | B.6 |
| $-c\,dT^s$, with $c\,dT^s$ = 28 181.895 51 − 0.983 42 | −28 180.912 09 | B.4 |
| $T$ | +4.465 83 | C.6 |
| $I_1$ | +2.472 64 | C.2 |
| $c\,T_{GD}$ | −2.233 63 | B.4 |
| Modelled C1 | 22 857 311.347 54 | |
| Observed C1 | 22 857 303.996 | |
| Observed − modelled | −7.351 54 | |

The remaining −7.35 m contains the receiver clock.
