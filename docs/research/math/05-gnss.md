# M5: Mathematical reference — GNSS positioning and processing

Read date of every source: 2026-12-24, unless an entry says otherwise. No code is given here; formulas are restated in our own words and notation.

## Coverage

*Published* examples have inputs and result printed in the cited source. One example is one marked block, even when it holds several cases (the first version of this file counted cases). An entry whose example stands in another entry shows 0.

| Group | Topic | Entry | State | Examples | Published |
|---|---|---|---|---|---|
| A | Constellations, frequencies, frames, time scales | A.1 | partial | 2 | 1 |
| A | Observation equations | A.2 | done | 0 | 0 |
| A | RINEX observation files | A.3 | done | 1 | 0 |
| A | RINEX navigation files | A.4 | done | 0 | 0 |
| A | SP3, CLK, IONEX, ANTEX, SINEX, BIA, ERP, RTCM, SSR (outline) | A.5 | partial | 1 | 0 |
| B | Keplerian broadcast orbit | B.1 | done | 1 | 1 |
| B | BeiDou GEO | B.2 | done | 1 | 0 |
| B | GLONASS integration | B.3 | done | 1 | 0 |
| B | Clock, relativity, TGD, BGD, ISC | B.4 | done | 2 | 1 |
| B | SP3 interpolation | B.5 | done | 1 | 0 |
| B | Transmission time, Earth rotation | B.6 | done | 1 | 1 |
| B | Satellite antenna, yaw (outline) | B.7 | done | 1 | 0 |
| B | Wind-up | B.8 | done | 1 | 0 |
| B | Whole code model | B.9 | done | 1 | 1 |
| C | Ionosphere, first and higher order | C.1 | done | 1 | 0 |
| C | Klobuchar | C.2 | done | 1 | 1 |
| C | NeQuick G (outline) | C.3 | done | 1 | 0 |
| C | IONEX interpolation | C.4 | done | 1 | 0 |
| C | Ionosphere-free combination (points to E.1) | C.5 | done | 0 | 0 |
| C | Zenith delays, standard atmosphere, GPT3; Hopfield | C.6 | partial (Hopfield only) | 4 | 3 |
| C | Mapping functions Niell, GMF, VMF1, VMF3 | C.7 | done | 3 | 2 |
| C | Wet delay and gradients | C.8 | done | 1 | 0 |
| D | Solid tide, steps 1 and 2 | D.1 | done | 2 | 2 |
| D | Sun and Moon | D.2 | done, coefficients of the Moon from source code | 2 | 2 |
| D | Pole tide, ocean loading (outline) | D.3 | partial | 1 | 0 |
| D | Receiver antenna and heights | D.4 | done | 1 | 0 |
| E | Two-frequency combinations | E.1 | done | 1 | 0 |
| E | Three frequencies | E.2 | done | 1 | 0 |
| E | Differences and covariance | E.3 | done | 1 | 0 |
| F | Point positioning, DOP | F.1 | done | 1 | 0 |
| F | Static float solution | F.2 | done | 1 | 0 |
| F | LAMBDA decorrelation, MLAMBDA | F.3 | done | 3 | 2 |
| F | LAMBDA search | F.4 | done | 3 | 2 |
| F | Validation, partial fixing, fixed solution | F.5 | partial (fixed failure rate tables) | 2 | 0 |
| F | Kalman, information, SRIF, RTS | F.6 | partial | 1 | 0 |
| F | Kinematic and RTK | F.7 | done | 1 | 0 |
| F | Network RTK (outline) | F.8 | not confirmed | 1 | 0 |
| F | PPP, PPP-AR, PPP-RTK | F.9 | partial | 1 | 0 |
| G | Cycle slips | G.1 | done | 1 | 0 |
| G | Multipath | G.2 | done | 1 | 0 |
| G | Weights, residual tests, RAIM | G.3 | partial | 1 | 0 |
| G | Covariance realism | G.4 | partial | 1 | 0 |
| H | Frame and epoch of products | H.1 | partial | 1 | 0 |
| H | NAD 83(2011) and 2022 frames | H.2 | done (points to M1) | 0 | 0 |
| H | OPUS, OPUS-Projects | H.3 | partial | 1 | 0 |
| H | Mission planning | H.4 | done | 1 | 0 |
| I | Inputs | I.1 | done | 1 | 0 |
| I | Signals, IFB, ISB | I.2 | partial (bias values) | 2 | 0 |
| I | Matching, positions | I.3 | done | 1 | 0 |
| I | Corrections and sizes | I.4 | done | 1 | 0 |
| I | Slips and outliers | I.5 | done | 1 | 0 |
| I | Reference, design, weights | I.6 | done | 1 | 0 |
| I | Float solution | I.7 | done | 0 | 0 |
| I | Ambiguity resolution | I.8 | done | 1 | 0 |
| I | Fixed solution, report | I.9 | done | 1 | 0 |
| I | Sessions | I.10 | done | 1 | 0 |
| I | Output, GVX, G-file | I.11 | done | 1 | 0 |
| I | Proof and test data | I.12 | partial | 0 | 0 |
| I | Scientific packages | I.13 | partial | 0 | 0 |
| I | One line through steps I.3 to I.9 | I.14 | done | 2 | 1 |
| | **Total** | 60 entries: 45 done, 14 partial, 1 not confirmed | | **69** | **20** |

What is missing in each *partial* and *not confirmed* entry, and what we tried, is in the last section.

## 0. Conventions used in the whole document

### 0.1 How to read the examples

- **published**: the inputs and the result are printed in the cited source. We also evaluated the formulas *as written here* on those inputs, and the text says how closely the result agrees.
- **derived**: we computed the result from the formulas written here with a short scratch script in double precision. It has not been checked by an independent program or person.

### 0.1a Parts of an entry

Every entry has nine parts: (1) name and purpose; (2) inputs and outputs with units; (3) symbols, in 0.2 or beside the formula; (4) formulas in computation order, with iteration, inverse and partial derivatives where a solver needs them; (5) constants; (6) accuracy and limits; (7) numerical care; (8) an example; (9) sources. Parts 2, 5, 6, 7 and 9 are in the *data sheet* under the heading of the entry; the text of the entry gives details. Edition, link and terms of the keys S1 to S14 are in 0.5. Sources outside this list are linked where they are used. The read date is 2026-12-24 for everything we opened. A source that refused our request, or of which we saw only an abstract or a search extract, is marked where it is used and in "Not confirmed"; do not count it as read. "Our choice" or "common practice" marks a number without a source. A size in a data sheet that the text of the entry does not source is our working value, not a published one.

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
| S4 | [RINEX 4.02](https://files.igs.org/pub/data/format/rinex_4.02.pdf) (read before its robots.txt was seen); the copy read has page date 1 Sep 2025. [RINEX 2.11](https://files.igs.org/pub/data/format/rinex211.txt) | Open IGS/RTCM document |
| S5 | [GLONASS ICD L1/L2, edition 5.1](https://gge.ext.unb.ca/Resources/GLONASS%20ICD_2008_51en.pdf), 2008 | Public document, copyright of the institute; **read in a copy that is not the publisher's or issuer's** |
| S6 | [BeiDou SIS ICD 2.0](https://gge.ext.unb.ca/Resources/beidou_icd_english_ver2.0.pdf), Dec 2013 (superseded for B1I by 3.0) | Public document |
| S7 | [RTKLIB unit tests](https://github.com/tomojitakasu/RTKLIB/tree/master/test/utest) (t_atmos.c, t_lambda.c, t_ppp.c, t_coord.c), used for their printed test values only | BSD-2-Clause |
| S8 | [P. J. de Jonge, A processing strategy for the application of the GPS in networks](https://repository.tudelft.nl/file/File_c0822748-c66b-4471-98d8-02606e4af1b9), TU Delft thesis, 1998 | Open repository, author's copyright |
| S10 | IERS Conventions (2010), chapter 7, updated version of 1 Feb 2018 ([archived copy](https://web.archive.org/web/2020/https://iers-conventions.obspm.fr/content/chapter7/icc7.pdf)). The registered edition is IERS Technical Note 36, G. Petit and B. Luzum (eds.), 2010 | Free to read; cite the IERS |
| S11 | [IS-GPS-705J](https://www.gps.gov/sites/default/files/2025-07/IS-GPS-705J.pdf), 1 Aug 2022, with IRN-003 and IRN-004 on the gps.gov page | US government publication |
| S12 | [IS-GPS-800J](https://www.gps.gov/sites/default/files/2025-07/IS-GPS-800J.pdf), 1 Aug 2022 | US government publication |
| S13 | [Galileo OS SIS ICD 2.1](https://www.gsc-europa.eu/sites/default/files/sites/all/files/Galileo_OS_SIS_ICD_v2.1.pdf) | Free, European Union; terms in the document |
| S14 | BeiDou SIS ICDs from the [official English page](http://en.beidou.gov.cn/SYSTEMS/ICD/): B1I 3.0 (Feb 2019), B3I 1.0, B1C 1.0 and B2a 1.0 (Dec 2017), PPP-B2b 1.0 (2020) | Free, China Satellite Navigation Office |
| S9 | [Chang, Yang, Zhou, MLAMBDA](https://www.cs.mcgill.ca/~chang/pub/F2-3-Chang.pdf), 2005 | Author copy, publisher's copyright |

---

# A. Signals and observables

## A.1 Constellations, frequencies, frames and time scales

**Purpose.** Gives the wavelength of each observation, and the time scale and frame of each ephemeris.

| Data sheet | |
|---|---|
| In | system letter, satellite number, FDMA channel $k$ (−7 to +6) |
| Out | $f$ Hz, $\lambda$ m, time offsets s, frame name |
| Constants | frequencies in the table; 0.3 |
| Accuracy, limits | frame realisations change with the years: H.1 |
| Numerical care | keep $f$ as an exact integer in Hz; never store $\lambda$ rounded |
| Sources, terms | [S1], [S4], [S5], [S6], [S13], [S14] |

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

**Sources.** [S4] §4.1, Tables 1–3, 10–16; [S3] E.1. Second witness: RTKLIB (BSD-2-Clause). Not checked against the publisher's copy: [S5].

## A.2 Observation equations

**Purpose.** Links the measured code, phase and Doppler to the unknowns. Every later group starts here.

| Data sheet | |
|---|---|
| In | ranges and delays, m; clocks, s; ambiguity, cycles |
| Out | modelled $P,L$ (m), $D$ (Hz) |
| Constants | $c$ |
| Accuracy, limits | first-order ionosphere only; higher orders: C.1 |
| Numerical care | subtract a large common number first: a range of 2 × 10⁷ m leaves 4 × 10⁻⁹ m of double precision |
| Sources, terms | [S2] chapter 4, [S3] E.3 |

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

| Data sheet | |
|---|---|
| In | text file; code m, phase cycles, Doppler Hz, S/N dB-Hz |
| Out | one record per epoch, satellite and signal |
| Constants | phase shift table of RINEX |
| Accuracy, limits | decimals: 0.001 m and 0.001 cycle |
| Numerical care | fixed columns, not split at blanks; an empty field is "missing", not zero |
| Sources, terms | [S4] |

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

**Example (invented numbers, layout of [S4]):** `G09  21734508.915 7 114215640.73107 ...`: the first field is code 21 734 508.915 m with strength 7; the second is phase 114 215 640.731 cycles with LLI 0 and strength 7. Check (derived): 114 215 640.731 × 0.190 293 672 8 m = 21 734 513.766 m, close to the code as it should be when the receiver starts the count from the code.

**Sources.** [S4] §5, §6, Tables 9–18, A2, A3. Second witness: RTKLIB.

## A.4 RINEX navigation files

**Purpose.** Broadcast orbits, clocks, ionosphere and time offsets.

| Data sheet | |
|---|---|
| In | text file; SI units, angles in **radians** in RINEX |
| Out | one ephemeris record with its reference times |
| Constants | none |
| Accuracy, limits | GPS record: normally ±2 h around $t_{oe}$; GLONASS ±15 min |
| Numerical care | exponent letters D and E; week number of the *reference* time |
| Sources, terms | [S4], [S1], [S5] |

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

**Sources.** [S4] §5.4, Tables A9–A26. Second witness: RTKLIB. Not checked against the publisher's copy: [S5].

## A.5 Other formats, in outline

**Purpose.** To say which other files a baseline processor meets and where their formats are written down.

| Data sheet | |
|---|---|
| In | the named files |
| Out | positions, clocks, delays, antenna and bias values |
| Constants | none |
| Accuracy, limits | outline only: not enough to write a reader |
| Numerical care | check units in the header of each file: SP3 is in km and µs |
| Sources, terms | the linked format documents; RTCM is a paid standard |

| Format | Content | What to take care of | Specification |
|---|---|---|---|
| SP3-c, SP3-d | satellite centre-of-mass position in **km**, clock in **µs**, every 5 or 15 min | 0.000000 position or 999999.999999 clock = missing; the time system is in the `%c` line; frame name in line 1 | [sp3d.pdf](https://files.igs.org/pub/data/format/sp3d.pdf) (read before its robots.txt was seen) |
| RINEX CLK | clocks in s, 30 s or 5 min, records `AS`, `AR` | must come from the same centre as the orbit | [IGS formats](https://igs.org/formats-and-standards/) |
| IONEX | vertical TEC maps; stored value × 10^EXPONENT TECU | 9999 = missing; sun-fixed interpolation (C.4) | [ionex1.pdf](https://files.igs.org/pub/data/format/ionex1.pdf) |
| ANTEX 1.4 | antenna offsets and variations in **mm** | order north, east, up; validity dates for satellites (B.7), receivers (D.4) | [antex14.txt](https://files.igs.org/pub/data/format/antex14.txt) |
| SINEX | solutions with full covariance | upper or lower triangle; covariance, correlation or normal matrix | [IGS formats](https://igs.org/formats-and-standards/) |
| SINEX BIA, DCB | code and phase biases in ns | OSB is absolute, DSB is a difference | same |
| ERP | pole $x_p,y_p$ in 10⁻⁶ arcsec, UT1−UTC in 10⁻⁷ s, LOD | version 2 header names the columns | same |

**Example (derived).** An SP3 line `PG01  26560.000000 0.000000 0.000000 100.000000` means satellite G01 at $x$ = 26 560 000 m with $dT$ = 100 µs = 1 × 10⁻⁴ s, which is 29 979.246 m of range.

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

| Data sheet | |
|---|---|
| In | ephemeris (rad, m, s), time $t$ of the system, s |
| Out | ECEF position, m, at transmission, frame of the system |
| Constants | $\mu,\omega_e$ of the system, 0.3 |
| Accuracy, limits | about 1 m; inside the fit interval only |
| Numerical care | bring $t-t_{oe}$ into ±302 400 s; Kepler to 10⁻¹³ rad |
| Sources, terms | [S1] Table 20-IV, [S6], [S13], [S14] |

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

**BeiDou CNAV1, CNAV2, CNAV3** ([S14], B1C Table 7-9) use the same form with $A_{ref}$ = 27 906 100 m for MEO and 42 162 200 m for IGSO and GEO, $A_0=A_{ref}+\Delta A$, $A_k=A_0+\dot A\,t_k$, $n_A=\sqrt{\mu/A_0^3}+\Delta n_0+\tfrac12\Delta\dot n_0t_k$, and the BeiDou constants of 0.3.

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

| Data sheet | |
|---|---|
| In | D2 ephemeris of a GEO satellite |
| Out | ECEF position, m, BDCS |
| Constants | $\mu,\omega_e$ of BeiDou; tilt −5° |
| Accuracy, limits | as B.1 |
| Numerical care | the node formula differs from B.1: use one switch for GEO |
| Sources, terms | [S6] |

**Formulas** ([S6] Table 5-11). Steps 1 to 6 as in B.1 with the BeiDou constants and $t$ in BDT. Then
$$\Omega_k=\Omega_0+\dot\Omega\,t_k-\omega_et_{oe}$$
Form $\mathbf X_G$ with step 8 of B.1 and this $\Omega_k$, and rotate:
$$\mathbf r^s=\mathbf R_3(\omega_et_k)\,\mathbf R_1(-5^\circ)\,\mathbf X_G,\qquad
\mathbf R_1(\theta)=\begin{bmatrix}1&0&0\\0&\cos\theta&\sin\theta\\0&-\sin\theta&\cos\theta\end{bmatrix}$$

**Limits.** This applies to D2 messages of GEO satellites only. Using B.1 for a GEO satellite gives an error of thousands of kilometres.

**Numerical care.** $\cos(-5^\circ)$ = 0.9961946980917456, $\sin(-5^\circ)$ = −0.0871557427476582.

**Example (derived).** For $t_k$ = 3600 s and $\mathbf X_G$ = (−32 000 000, 27 400 000, 1 000 000) m: after $\mathbf R_1(-5^\circ)$ the vector is (−32 000 000.000, 27 208 578.985, 3 384 262.049) m. With $\omega_et_k$ = 0.262 516 14 rad, $\cos$ = 0.965 740 06 and $\sin$ = 0.259 511 31, the ECEF position is (−23 842 748.288, 34 580 776.805, 3 384 262.049) m.

**Sources.** [S6] §5.2.4.12. Second witness: RTKLIB.

## B.3 Broadcast orbit: GLONASS by numerical integration

**Purpose.** GLONASS sends position, velocity and lunisolar acceleration at $t_b$. The user integrates the motion.

| Data sheet | |
|---|---|
| In | position m, velocity m/s, acceleration m/s² at $t_b$ (RINEX: km) |
| Out | position m, velocity m/s, PZ-90 |
| Constants | 0.3 |
| Accuracy, limits | ±15 min; metres |
| Numerical care | step 60 s or less; integrate backwards also |
| Sources, terms | [S5] A.3.1.2 |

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

**Sources.** [S5] A.3.1; [S2] §3.3.2. Second witness: RTKLIB; ESA program GLOeph2sp3.f [S2b]. Not checked against the publisher's copy: [S5].

## B.4 Satellite clock, relativity and group delay

**Purpose.** The satellite clock offset for the signal in use.

| Data sheet | |
|---|---|
| In | $a_{f0},a_{f1},a_{f2}$, $T_{GD}$, $ISC$, $BGD$ (s); orbit |
| Out | satellite clock $dT^s$, s, for one named signal |
| Constants | $F$; $\gamma$ of the frequency pair |
| Accuracy, limits | ns level (broadcast) |
| Numerical care | use the clock with the group delay that belongs to the same message |
| Sources, terms | [S1], [S6], [S11], [S12], [S13], [S14] |

**Formulas** ([S1] §20.3.3.3.3):
$$dT^s=a_{f0}+a_{f1}(t-t_{oc})+a_{f2}(t-t_{oc})^2+\Delta t_{rel},\qquad\Delta t_{rel}=F\,e\sqrt A\sin E_k=-\frac{2\,\mathbf r^s\!\cdot\mathbf v^s}{c^2}$$
Here $F=-2\sqrt\mu/c^2$. The dot product is the same in an inertial and in an ECEF frame. With precise clocks (SP3, CLK) the second form **must** be added as well.

**Group delay.** The broadcast clock refers to an ionosphere-free code pair. A user of one code corrects the clock:

| System | Clock refers to | Single-frequency correction |
|---|---|---|
| GPS LNAV | L1 P(Y), L2 P(Y) | L1: $dT^s-T_{GD}$; L2: $dT^s-\gamma T_{GD}$, $\gamma=(77/60)^2$ |
| GPS CNAV | as above | $dT^s-T_{GD}+ISC_x$ for the L1 C/A, L2C and L5 codes (formulas below) |
| Galileo F/NAV | E1, E5a | E1: $dT^s-BGD_{E1E5a}$; E5a: $dT^s-(f_1/f_5)^2BGD_{E1E5a}$ |
| Galileo I/NAV | E1, E5b | the same with E5b |
| BeiDou D1/D2 | B3I | B1I: $dT^s-TGD1$; B2I: $dT^s-TGD2$; B3I: none |
| GLONASS | – | none sent |

In a code equation, subtracting $T_{GD}$ from the clock means adding $+c\,T_{GD}$ to the modelled range. Between two receivers that track the same code the group delay cancels.

**The formulas in full.** $\Delta t_{SV}$ is the clock polynomial plus relativity of above; the corrected value is used as $dT^s$ for the signal named.

*GPS, modernised messages* (CNAV message type 30; [S1] §30.3.3.3.1.1.1, [S11] §20.3.3.3.1.2.1, [S12] for L1C). By definition $ISC_x=t_{L1P(Y)}-t_x$, the difference of the transmission times:
$$(\Delta t)_{x}=\Delta t_{SV}-T_{GD}+ISC_x,\qquad x\in\{L1C/A,\ L2C,\ L5I5,\ L5Q5,\ L1C_P,\ L1C_D\}$$
There is **no** factor $\gamma$ for L2C and L5 here: it is inside the $ISC$. (An $ISC$ of L2 P(Y) would be $(1-\gamma_{12})T_{GD}$, which gives back the $-\gamma T_{GD}$ of LNAV.) Ionosphere-free pair of L1 C/A with $x$ = L2C, $\gamma=(77/60)^2$, or L5, $\gamma=(154/115)^2$:
$$PR=\frac{(PR_x-\gamma PR_{L1C/A})+c\,(ISC_x-\gamma\,ISC_{L1C/A})}{1-\gamma}-c\,T_{GD}$$

*Galileo* ([S13] §5.1.5 and Table 71). $BGD(E1,E5b)$ goes with the I/NAV clock, $BGD(E1,E5a)$ with the F/NAV clock:
$$(\Delta t)_{E1}=\Delta t_{SV}(E1,E5b)-BGD(E1,E5b),\quad(\Delta t)_{E5b}=\Delta t_{SV}(E1,E5b)-\tfrac{f_{E1}^2}{f_{E5b}^2}BGD(E1,E5b),\quad(\Delta t)_{E5a}=\Delta t_{SV}(E1,E5a)-\tfrac{f_{E1}^2}{f_{E5a}^2}BGD(E1,E5a)$$
An ionosphere-free pair E1/E5a with the F/NAV clock, or E1/E5b with the I/NAV clock, needs no $BGD$.

*BeiDou* ([S14]). All clocks refer to B3I.
- D1/D2 (B1I ICD 3.0 §5.2.4.10; the unit in the message is 0.1 ns): $(\Delta t)_{B1I}=\Delta t_{SV}-T_{GD1}$, $\ (\Delta t)_{B2I}=\Delta t_{SV}-T_{GD2}$, $\ (\Delta t)_{B3I}=\Delta t_{SV}$.
- CNAV1/CNAV2 (B1C and B2a ICD 1.0, chapter 7): pilots $(\Delta t)_{B1C_p}=\Delta t_{SV}-T_{GDB1Cp}$, $(\Delta t)_{B2a_p}=\Delta t_{SV}-T_{GDB2ap}$; data components subtract $ISC_{B1Cd}$ or $ISC_{B2ad}$ in addition. **The sign of the BeiDou $ISC$ is opposite to that of GPS.** Ionosphere-free pilots, eq. 7-18, $k_{12}=(1575.42/1176.45)^2$:
$$PR=\frac{PR_{B2ap}-k_{12}PR_{B1Cp}}{1-k_{12}}-\frac{c\,(T_{GDB2ap}-k_{12}T_{GDB1Cp})}{1-k_{12}}$$
- Ionosphere-free B1I/B3I: subtract $\frac{f_1^2}{f_1^2-f_3^2}T_{GD1}$ from the clock (derived from the first line).

*QZSS.* RINEX 4.02 gives QZSS the same fields as GPS ($T_{GD}$ and the ISCs). The interface document IS-QZSS-PNT-006 is offered only behind a page where the reader must accept terms; we did not accept them for the owner. So the QZSS formulas are **not confirmed**.

**In a baseline** all of these cancel when both receivers track the same signals. They matter for F.1 (approximate position, up to some metres) and for mixed code types in MW.

**Example 2 (derived).** GPS CNAV: $T_{GD}$ = −5.5 ns, $ISC_{L1C/A}$ = 0.3 ns, $ISC_{L2C}$ = −2.2 ns, $ISC_{L5Q5}$ = 4.1 ns. Clock corrections in metres: L1 C/A +1.7388, L2C +0.9893, L5Q +2.8780. With $PR_{L1C/A}$ = 22 000 000.000 m and $PR_{L5Q5}$ = 22 000 004.000 m: $PR$ = 21 999 995.2603 m.

**Size.** Clock up to 1 ms (300 km); relativity up to 13 m; $T_{GD}$ a few metres.

**Accuracy.** Precise clocks of 30 s may be interpolated linearly. Clocks of 5 or 15 min should not be interpolated for point positioning [S2 §3.3.3]. In double differences the satellite clock cancels.

**Example (published, same data as B.1).** Polynomial 9.400 468 48E-05 s = 28 181.895 51 m. Relativity from $\mathbf r\cdot\mathbf v$: −3.280 34E-09 s = −0.983 42 m (ours: −0.983 36 m; the last digits depend on the rounding of the numerical velocity). From $e\sqrt A\sin E$: −0.978 12 m, reproduced. $c\,T_{GD}$ = −2.233 63 m.

**Sources.** [S1]; [S2] §5.2, §5.3; [S6]. Second witness: RTKLIB.

## B.5 Precise orbits: SP3 interpolation

**Purpose.** Satellite centre-of-mass position between the epochs of an SP3 file.

| Data sheet | |
|---|---|
| In | SP3 epochs (km, µs), $t$ |
| Out | position m, clock s |
| Constants | none |
| Accuracy, limits | interpolation error below 1 mm with 9 to 11 points of 15 min; clocks need 30 s files |
| Numerical care | subtract the central epoch before the polynomial; no use at the file ends |
| Sources, terms | [S3], format SP3-d |

**Inputs.** $n+1$ epochs $t_0<\dots<t_n$ and coordinates in m (SP3 km × 1000). Use $n$ = 10 for 15 min files, with $t$ in the central interval. **Output.** Position at $t$ in the ECEF frame of the instant $t$.

**Formulas.** Rotate every node to the frame of the instant $t$ so that the curve is smooth: $\mathbf x_j\leftarrow\mathbf R_3(\omega_e(t-t_j))\,\mathbf x_j$. Then Neville's scheme ([S3] eq. E.4.34 and E.4.35): $p_{j,j}=x_j$ and
$$p_{j,k}(t)=\frac{(t_k-t)\,p_{j,k-1}(t)+(t-t_j)\,p_{j+1,k}(t)}{t_k-t_j},\qquad x(t)=p_{0,n}(t)$$
The Lagrange form gives the same number: $x(t)=\sum_jx_j\prod_{m\ne j}\dfrac{t-t_m}{t_j-t_m}$.

Clock sign: the SP3 value is satellite clock **minus** system time, the sign of $a_{f0}$; so it is $dT^s$ of B.4 without $\Delta t_{rel}$, and the corrected pseudorange is $P+c\,dT^s$. The format text does not state the sign; `docs/research/formats/02-gnss.md` tested it against the broadcast clocks of 32 GPS satellites.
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

| Data sheet | |
|---|---|
| In | receiver time tag s, code m, orbit and clock |
| Out | satellite position at transmission in the frame of reception, m; range, m |
| Constants | $c,\omega_e$ |
| Accuracy, limits | 0.1 mm after two iterations |
| Numerical care | never mix the Sagnac formula and the rotation |
| Sources, terms | [S2], [S3] |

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

| Data sheet | |
|---|---|
| In | satellite position m, Sun position m, ANTEX offsets (mm in the file) |
| Out | phase centre correction, m |
| Constants | none beyond the ANTEX file |
| Accuracy, limits | yaw wrong by up to 180° near noon and midnight |
| Numerical care | the offset is given from the mass centre in the satellite frame; watch mm to m |
| Sources, terms | [S2], ANTEX 1.4 |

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

| Data sheet | |
|---|---|
| In | satellite and receiver axes, line of sight |
| Out | correction, cycles; times $\lambda$: m |
| Constants | none |
| Accuracy, limits | exact but for the yaw model |
| Numerical care | keep continuity: add whole turns; limit the arccos argument to ±1 |
| Sources, terms | [S2], [S3] |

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

| Data sheet | |
|---|---|
| In | one ephemeris, one approximate position, one code value |
| Out | code residual, m |
| Constants | as B.1 to B.6 |
| Accuracy, limits | some metres |
| Numerical care | as in the entries used |
| Sources, terms | [S2b] |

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

---

# C. Atmosphere

## C.1 Ionosphere: first order and higher orders

**Purpose.** Links the electron content to the delay on each frequency.

| Data sheet | |
|---|---|
| In | TEC, el/m² (1 TECU = 10¹⁶); $f$, Hz |
| Out | delay, m, positive for code |
| Constants | 40.3 m³/s² |
| Accuracy, limits | second order: millimetres to 1 to 2 cm in range |
| Numerical care | sign: code plus, phase minus |
| Sources, terms | [S2] |

**Formulas** ([S2] §5.4.1). With STEC in electrons/m²:
$$I_i=\frac{40.3}{f_i^2}\,STEC,\qquad 1\ \text{TECU}=10^{16}\ \text{el/m}^2,\qquad I_i=\gamma_iI_1$$
Code is delayed by $+I_i$ and phase is advanced by $-I_i$. One TECU is 0.162 37 m on L1, 0.267 42 m on L2 and 0.291 18 m on L5.

Slant from vertical, thin shell at height $H_{ion}$ ([S3] eq. E.5.14 to E.5.19), $z$ the zenith angle at the receiver:
$$z'=\arcsin\Big(\frac{R_E\sin z}{R_E+H_{ion}}\Big),\quad\psi=z-z',\quad STEC=\frac{VTEC}{\cos z'}$$
$$\phi_{pp}=\arcsin(\sin\phi\cos\psi+\cos\phi\sin\psi\cos Az),\quad\lambda_{pp}=\lambda+\arcsin\frac{\sin\psi\sin Az}{\cos\phi_{pp}}$$
Near the poles use $\lambda_{pp}=\lambda+\operatorname{atan2}(\sin\psi\sin Az,\ \cos\phi\cos\psi-\sin\phi\sin\psi\cos Az)$, which is always in the right quadrant.

**Higher orders.** The second-order term depends on $1/f^3$ and on the magnetic field along the ray; it reaches centimetres in range in extreme cases, and its effect on a position is usually below 1 mm [S2]. For baselines below 100 km it may be dropped.

**Size.** 1 to 50 m on L1. In single differences on short lines it is commonly 1 to 2 mm per km in quiet conditions and more than 10 mm per km in storms (**not confirmed**).

**Example (derived).** STEC = 30 TECU: $I_{L1}$ = 4.8712 m, $I_{L2}$ = 8.0226 m; the phase difference $L_1-L_2$ changes by +3.1514 m.

**Sources.** [S2] §5.4.1; [S3] E.5. Second witness: RTKLIB.

## C.2 Klobuchar broadcast model

**Purpose.** L1 delay for a single-frequency user, from 8 broadcast coefficients. It removes about half of the RMS error [S1].

| Data sheet | |
|---|---|
| In | $\alpha,\beta$ (powers of semicircles), $\phi,\lambda$, $El,Az$, GPS seconds |
| Out | delay on L1, m |
| Constants | those of the ICD in the formulas |
| Accuracy, limits | removes about half of the delay (RMS) |
| Numerical care | the ICD works in semicircles; the amplitude is not below zero; the period not below 72 000 s |
| Sources, terms | [S1] §20.3.3.5.2.5 |

**Inputs.** $\phi,\lambda,El,Az$ **in semicircles** (radians divided by $\pi$); $t_{GPS}$ seconds; $\alpha_0..\alpha_3$ in s/semicircleⁿ, $\beta_0..\beta_3$ in s/semicircleⁿ. **Output.** L1 delay, m.

**Formulas** ([S1] Fig. 20-4), in order; trigonometric functions take the argument times $\pi$:
1. $\psi=0.0137/(El+0.11)-0.022$
2. $\phi_i=\phi+\psi\cos Az$, limited to ±0.416
3. $\lambda_i=\lambda+\psi\sin Az/\cos\phi_i$
4. $\phi_m=\phi_i+0.064\cos(\lambda_i-1.617)$
5. $t=43200\,\lambda_i+t_{GPS}$, reduced to $[0,86400)$
6. $F=1+16\,(0.53-El)^3$
7. $AMP=\max\big(0,\sum\alpha_n\phi_m^n\big)$; $PER=\max\big(72000,\sum\beta_n\phi_m^n\big)$
8. $x=2\pi(t-50400)/PER$
9. $T=F\,[5\times10^{-9}+AMP(1-x^2/2+x^4/24)]$ if $|x|<1.57$, otherwise $T=F\times5\times10^{-9}$; $I_1=cT$

For frequency $i$ multiply by $\gamma_i$. BeiDou D1/D2 uses a related model with other constants, referred to B1I: do not use this form with BeiDou coefficients.

**Limits.** No use for baselines except as a small correction for single-frequency lines; the difference between the two ends is what counts.

**Example (published, [S7] t_atmos.c).** 2007-01-16 01:00:00 GPST ($t_{GPS}$ = 176 400 s of week), $\phi$ = 35°, $\lambda$ = 140°, $Az$ = 60°, $El$ = 75°, $\alpha$ = (0.2E-7, −0.8E-8, −0.5E-7, 0.1E-6), $\beta$ = (0.2E6, 0.2E6, −0.1E6, −0.1E7). Our intermediate values: $\psi$ = 0.004 012 658; $\phi_i$ = 0.196 450 774; $\lambda_i$ = 0.782 038 939; $\phi_m$ = 0.140 862 236; $t$ = 37 384.0821 s; $F$ = 1.023 291 259; $AMP$ = 1.816 049E-08 s; $PER$ = 223 393.218 s; $x$ = −0.366 087 317; $T$ = 2.246 856E-08 s. Published result: **6.735 905 32 m**, reproduced. More published values: at 13:00, 5.217 969 55 m; at $\phi$ = −80°, $\lambda$ = −170°, 01:00: 3.568 953 82 m; at $Az$ = 190°, $El$ = 3°, first site: 21.634 541 51 m.

**Sources.** [S1] §20.3.3.5.2.5. Second witness: RTKLIB (BSD-2-Clause).

## C.3 NeQuick G, in outline

**Purpose.** The Galileo single-frequency model. **Inputs.** $a_{i0},a_{i1},a_{i2}$ from the navigation message, the month, UT, and both end points of the ray.

| Data sheet | |
|---|---|
| In | three coefficients, position, time |
| Out | STEC, TECU |
| Constants | in the document of the EU |
| Accuracy, limits | better than C.2 on the mean |
| Numerical care | a table of the model is needed: not given here |
| Sources, terms | [Galileo ionosphere document](https://www.gsc-europa.eu/sites/default/files/sites/all/files/Galileo_Ionospheric_Model.pdf), EU terms |

**Steps.** (1) Modified dip latitude $\mu$ from a grid file. (2) Effective ionisation level $Az=a_{i0}+a_{i1}\mu+a_{i2}\mu^2$, limited to 0…400 sfu; when all three are zero use 63.7. (3) Build the electron density profile with E, F1 and F2 layers from ITU-R coefficient maps. (4) Integrate the density along the ray for STEC. (5) $I_i=40.3\,STEC/f_i^2$.

The sunspot equivalent of $Az$ is $R_{12}=\sqrt{167273+1123.6\,(Az-63.7)}-408.99$ [S2 §5.4.1].

The full model needs the data files of the European Commission document and is not reproduced here: [Ionospheric Correction Algorithm for Galileo Single Frequency Users](https://www.gsc-europa.eu/sites/default/files/sites/all/files/Galileo_Ionospheric_Model.pdf), which also prints test vectors. It is not needed for survey baselines.

**Example (derived).** $Az$ = 150: $R_{12}$ = 105.052.

## C.4 IONEX maps

**Purpose.** Vertical TEC from global maps, for long single-frequency lines or as a pseudo-observation (I.7).

| Data sheet | |
|---|---|
| In | map file, $\phi,\lambda$ of the pierce point, time UT |
| Out | VTEC, TECU, and delay, m |
| Constants | shell height and Earth radius of the file header |
| Accuracy, limits | 2 to 8 TECU |
| Numerical care | rotate the maps with the Sun; exponent in the header |
| Sources, terms | IONEX 1.0, open IGS format |

**Formulas** ([IONEX 1.0](https://files.igs.org/pub/data/format/ionex1.pdf) (read before its robots.txt was seen); [S3] eq. E.5.20). Grid cell with $p,q\in[0,1]$ the fractions in longitude and latitude:
$$V=(1-p)(1-q)V_{00}+p(1-q)V_{10}+(1-p)q\,V_{01}+pq\,V_{11}$$
Between maps at $T_j$ and $T_{j+1}$, turn each map with the Sun:
$$V(t)=\frac{(T_{j+1}-t)\,V_j(\phi,\lambda+\omega_\odot(t-T_j))+(t-T_j)\,V_{j+1}(\phi,\lambda+\omega_\odot(t-T_{j+1}))}{T_{j+1}-T_j},\quad\omega_\odot=\frac{2\pi}{86400\ \text{s}}$$
Take $R_E$ and $H_{ion}$ from the file header (usually 6371 km and 450 km), pierce point and slant factor from C.1.

**Accuracy.** 2 to 8 TECU. **Care.** Stored values are integers: multiply by $10^{EXP}$ (default −1). Longitude wraps at ±180°. The value 9999 means no data.

**Example (derived).** $V_{00},V_{10},V_{01},V_{11}$ = 20, 24, 30, 36 TECU, $p$ = 0.35, $q$ = 0.60: 27.8200 TECU. If the next map gives 4 TECU more and $t$ is one quarter of the way: 28.8200 TECU. With $z$ = 50°: $z'$ = 45.6847°, factor 1.4314, $I_{L1}$ = 6.6984 m. For $\phi$ = 40°, $\lambda$ = −105°, $Az$ = 130° the pierce point is $\phi_{pp}$ = 37.1508°, $\lambda_{pp}$ = -100.8529°.

**Second witness.** RTKLIB.

## C.5 Ionosphere-free combination

**Purpose.** To name the combination that removes the first-order ionosphere.

| Data sheet | |
|---|---|
| In | $L_1,L_2$ or $P_1,P_2$, m |
| Out | $L_C,P_C$, m |
| Constants | frequencies |
| Accuracy, limits | noise three times that of L1 |
| Numerical care | see E.1 |
| Sources, terms | see E.1 |

See E.1 for the factors. What remains is the higher-order terms (C.1), a noise factor of about 3, and the loss of integer ambiguities.

## C.6 Troposphere: zenith delays

**Purpose.** The neutral atmosphere delays code and phase equally, by about 2.3 m in the zenith.

| Data sheet | |
|---|---|
| In | $\phi$, $h$ or $H$ (say which), pressure hPa, temperature K, humidity as a fraction, day of year |
| Out | $ZHD,ZWD$, m |
| Constants | in the formulas |
| Accuracy, limits | see the entry |
| Numerical care | Saastamoinen takes $H$ in km, GPT3 the ellipsoidal $h$ in m; Q in g/kg in the grid |
| Sources, terms | [S2], [S3]; TU Wien programs (no licence line); VMF data CC BY 4.0 |

**Standard atmosphere** ([S3] eq. E.5.1 to E.5.3), $H$ in m, $h_{rel}$ a fraction:
$$p=1013.25(1-2.2557\times10^{-5}H)^{5.2568},\quad T_K=15-6.5\times10^{-3}H+273.16,\quad e=6.108\,h_{rel}\exp\frac{17.15T_K-4684}{T_K-38.45}$$
$p,e$ in hPa. The manual prints 273.15; the program and its published test values use 273.16.

**Saastamoinen hydrostatic delay** (with the gravity term of Davis et al. 1985):
$$ZHD=\frac{0.0022768\,p}{1-0.00266\cos2\phi-0.00028\,H_{km}}$$
**Saastamoinen wet delay:** $ZWD=0.002277\Big(\dfrac{1255}{T_K}+0.05\Big)e$.

Simple slant form: $T=(ZHD+ZWD)/\cos z$, only for $El>15°$; use C.7 otherwise.

**Accuracy.** $ZHD$: 1 hPa of pressure error gives 2.3 mm; with measured pressure it is good to a few millimetres. $ZWD$ from surface values: 2 to 5 cm; it must be estimated for precise work (C.8).

**Example (published, [S7]).** $\phi$ = 35°, $H$ = 100 m, $h_{rel}$ = 0.5, $El$ = 75°. Ours: $p$ = 1001.292 664 hPa; $T_K$ = 287.51 K; $e$ = 8.226 528 hPa; $ZHD$ = 2.281 883 026 m; $ZWD$ = 0.082 702 142 m. Published slant delay **2.447 998 701 m**, reproduced. Also published: $\phi$ = −80°, $H$ = 1000 m: 2.172 958 173 m; first site at $El$ = 3°: 45.180 891 651 m, a warning about $1/\cos z$.

**SBAS (MOPS) model**, no meteorological input ([S2] eq. 5.60 to 5.64). For each of the five values
$$\xi=\xi_0(\phi)-\Delta\xi(\phi)\cos\frac{2\pi(D-D_{min})}{365.25},\quad D_{min}=28\ \text{(north)},\ 211\ \text{(south)}$$
with linear interpolation in $|\phi|$, constant below 15° and above 75°:

| $\lvert\phi\rvert$ | $P_0$ hPa | $T_0$ K | $e_0$ hPa | $\beta_0$ K/m | $\lambda_0$ | $\Delta P$ | $\Delta T$ | $\Delta e$ | $\Delta\beta$ | $\Delta\lambda$ |
|---|---|---|---|---|---|---|---|---|---|---|
| 15 | 1013.25 | 299.65 | 26.31 | 6.30E-3 | 2.77 | 0 | 0 | 0 | 0 | 0 |
| 30 | 1017.25 | 294.15 | 21.79 | 6.05E-3 | 3.15 | −3.75 | 7.00 | 8.85 | 0.25E-3 | 0.33 |
| 45 | 1015.75 | 283.15 | 11.66 | 5.58E-3 | 2.57 | −2.25 | 11.00 | 7.24 | 0.32E-3 | 0.46 |
| 60 | 1011.75 | 272.15 | 6.78 | 5.39E-3 | 1.81 | −1.75 | 15.00 | 5.36 | 0.81E-3 | 0.74 |
| 75 | 1013.00 | 263.65 | 4.11 | 4.53E-3 | 1.55 | −0.50 | 14.50 | 3.39 | 0.62E-3 | 0.30 |

$$Z_{d}=\frac{10^{-6}k_1R_dP}{g_m}\Big(1-\frac{\beta H}{T}\Big)^{\frac{g}{R_d\beta}},\qquad Z_{w}=\frac{10^{-6}k_2R_d}{(\lambda+1)g_m-\beta R_d}\frac eT\Big(1-\frac{\beta H}{T}\Big)^{\frac{(\lambda+1)g}{R_d\beta}-1}$$
$$T(El)=(Z_d+Z_w)\frac{1.001}{\sqrt{0.002001+\sin^2El}}$$
$k_1$ = 77.604 K/hPa, $k_2$ = 382 000 K²/hPa, $R_d$ = 287.054 J/(kg K), $g_m$ = 9.784 m/s², $g$ = 9.80665 m/s². Valid for $El>5°$.

**Example (published, [S2b]).** Data of B.6 with $D$ = 149, $\phi$ = 41.388 663°, $H$ = 166.4546 m (the program uses the ellipsoidal height). Ours: $Z_d$ = 2.265 776 m, $Z_w$ = 0.170 399 m, factor 1.833 133. Published delay **4.465 83 m**, reproduced.

**Hopfield, in short.** Two quartic layers: refractivity $N(h)=N_0\big((h_d-h)/h_d\big)^4$ with $h_d=40136+148.72(T_K-273.16)$ m for the dry part and $h_w$ = 11 000 m for the wet part, so $Z=10^{-6}N_0h/5$ for each. Dry surface refractivity $N_0=77.64\,p/T_K$. **Not confirmed** against an open source.

**GPT3, complete.** The model gives $p,T,e$, lapse rate, $T_m$, $\lambda$, $a_h,a_w$ and gradients for any place and day, without weather data. Reference: Landskron and Böhm 2018, J. Geodesy 92:349 ([open](https://link.springer.com/content/pdf/10.1007%2Fs00190-017-1066-2.pdf)). The steps below are taken from the authors' program [gpt3_5_fast.m](https://vmf.geo.tuwien.ac.at/codes/gpt3_5_fast.m) (source code only, no licence line in the file; formulas restated, no code copied).

1. *Grid.* [gpt3_5.grd](https://vmf.geo.tuwien.ac.at/codes/gpt3_5.grd), 5° × 5°, 1.1 MB, 2592 rows; or [gpt3_1.grd](https://vmf.geo.tuwien.ac.at/codes/gpt3_1.grd), 1° × 1°, 27 MB. Rows run from latitude 87.5° to −87.5°, and in each from longitude 2.5° eastward. One row: latitude, longitude, then groups of five numbers $A_0,A_1,B_1,A_2,B_2$ for $p$ (Pa), $T$ (K), $Q$ (g/kg), $dT$ (K/km); then $N$ (geoid height, m) and $H_s$ (grid height above the geoid, m); then groups of five for $a_h$, $a_w$ (both × 1000), $\lambda$, $T_m$ (K) and four gradients (× 10⁵ m). The scale factors are those of the authors' [reader](https://vmf.geo.tuwien.ac.at/codes/gpt3_5_fast_readGrid.m).
2. *Time.* $d$ = day of year with fraction, 1 January = 1. Each quantity:
$$r(d)=A_0+A_1\cos\tfrac{2\pi d}{365.25}+B_1\sin\tfrac{2\pi d}{365.25}+A_2\cos\tfrac{4\pi d}{365.25}+B_2\sin\tfrac{4\pi d}{365.25}$$
3. *Height, at each of the four grid points.* With the ellipsoidal height $h$: $H=h-N$, $\Delta=H-H_s$, and
$$T=T_0+dT\,\Delta,\quad T_v=T_0(1+0.6077\,Q),\quad p=p_0\exp\Big(-\frac{g\,M}{R\,T_v}\Delta\Big),\quad e_0=\frac{Q\,p_0}{0.622+0.378\,Q},\quad e=e_0\Big(\frac p{p_0}\Big)^{\lambda+1}$$
$g$ = 9.80665 m/s², $M$ = 0.028965 kg/mol, $R$ = 8.3143 J/(mol K); $Q$ in kg/kg here.
4. *Place.* Bilinear interpolation of the four results in latitude and longitude, **after** the height step. Within 2.5° of a pole take the nearest point.
5. *Delays.* $ZHD$ from $p$ by Saastamoinen. $ZWD$ by Askne and Nordius 1987, as in the authors' [asknewet.m](https://vmf.geo.tuwien.ac.at/codes/asknewet.m):
$$ZWD=10^{-6}\Big(k_2'+\frac{k_3}{T_m}\Big)\frac{R_d\,e}{(\lambda+1)g},\quad k_2'=64.79-77.604\,\frac{18.0152}{28.9644}\ \text{K/hPa},\quad k_3=377\,600\ \text{K}^2/\text{hPa},\quad R_d=R/M$$

GPT (2007) used spherical harmonics of degree 9 for $p$ and $T$; GPT2 and GPT2w are earlier grids of the same kind. All are at [vmf.geo.tuwien.ac.at/codes](https://vmf.geo.tuwien.ac.at/codes/). Use GPT3.

**Example (published, asknewet.m).** $e$ = 10.9621 hPa, $T_m$ = 273.8720 K, $\lambda$ = 2.8071: published $ZWD$ = 0.1176 m, ours 0.117 595 m.

**Example (derived): GPT3 in Ohio.** $\phi$ = 40°, longitude 83° W, $h$ = 250 m, $d$ = 15.

| Grid point | Weight | $N$, m | $H_s$, m | $p$, hPa | $T$, K | $e$, hPa | $T_m$, K | $\lambda$ |
|---|---|---|---|---|---|---|---|---|
| 37.5, 272.5 | 0.05 | −30.92 | 134.76 | 986.3200 | 274.5162 | 5.5909 | 267.6637 | 2.3102 |
| 37.5, 277.5 | 0.45 | −32.48 | 388.87 | 985.8682 | 275.9780 | 5.9372 | 266.8820 | 2.4068 |
| 42.5, 272.5 | 0.05 | −34.22 | 132.68 | 983.3508 | 269.2144 | 3.8805 | 262.2400 | 2.2512 |
| 42.5, 277.5 | 0.45 | −35.06 | 191.60 | 982.3883 | 269.5756 | 3.9558 | 261.6125 | 2.2137 |

Result: $p$ = 984.1990 hPa, $T$ = 272.6857 K, $e$ = 4.9254 hPa, $a_h$ = 0.001 217 614, $a_w$ = 0.000 574 012, $ZHD$ = 2.2420 m, $ZWD$ = 0.0630 m. In July ($d$ = 196): $p$ = 982.8392 hPa, $e$ = 19.4393 hPa, $ZHD$ = 2.2389 m, $ZWD$ = 0.1991 m.

**What "Saastamoinen with the standard atmosphere" costs a baseline.** Only the *difference* of the errors at the two ends counts. It grows with the height difference $\Delta H$ and with the distance.

| Source | Statement |
|---|---|
| [Erol and Sanli 2020](https://meetingorganizer.copernicus.org/EGU2020/EGU2020-2089.html) (EGU abstract; Topcon MAGNET 4.0.1; CORS in the western USA) | 2.59 mm in height per 10 km of length, and 1.24 mm per 100 m of $\Delta H$ |
| [Boico and Even-Tzur 2012](https://www.fig.net/resources/proceedings/fig_proceedings/fig2012/papers/ts07h/TS07H_boico_eventzur_5723.pdf) (FIG; they quote Satirapod and Chalermwattanachai 2005) | 2 to 5 mm per 100 m of $\Delta H$. Own tests: up to 4.5 cm between standard and measured weather data |
| [Bernese manual](https://www.bernese.unibe.ch/docs/DOCU52.pdf) eq. 12.1 | Height error = relative zenith error / $\cos z_{max}$: factor 2.9 for a 20° mask, 3.9 for 15°, 5.8 for 10° |
| Same, eq. 12.2 | A zenith error of 10 cm *common* to both ends changes the length by 0.05 ppm (20° mask), 0.3 ppm (3°) |

*Our own table (derived)*: zenith delay difference between a site at 200 m and a higher one in Ohio, standard atmosphere with 50 % humidity minus GPT3:

| $\Delta H$, m | 100 | 300 | 500 | 1000 |
|---|---|---|---|---|
| 15 January, mm | 0.9 | 2.5 | 3.7 | 5.4 |
| 15 July, mm | 4.5 | 12.7 | 19.8 | 33.4 |

With a 15° mask and no estimated troposphere, 100 m of height difference in summer can so give some 18 mm of height error (4.5 × 3.9, upper bound of eq. 12.1). GPT3 is a mean climate; the weather of the day adds its own error. **Rule for the program:** default to GPT3, not to the standard atmosphere. Warn when $\Delta H$ > 100 m and the relative zenith delay is not estimated.

**Sources.** [S3] E.5; [S2] §5.4.2. Second witness: RTKLIB; gLAB.

## C.7 Mapping functions

**Purpose.** Zenith to slant: $T=m_h(El)\,ZHD+m_w(El)\,ZWD$.

| Data sheet | |
|---|---|
| In | $El$, $\phi,\lambda$ rad, $h$ m, date |
| Out | $m_h,m_w$, no unit |
| Constants | in the tables |
| Accuracy, limits | see the entry |
| Numerical care | below 3° no model is safe; the hydrostatic height correction only once |
| Sources, terms | [S2]; TU Wien and IERS programs |

**Common form** (Marini, normalised; [S2] eq. 5.69):
$$m(El;a,b,c)=\frac{1+\dfrac{a}{1+\dfrac{b}{1+c}}}{\sin El+\dfrac{a}{\sin El+\dfrac{b}{\sin El+c}}}$$

**Niell** ([S2] eq. 5.67 to 5.70). Hydrostatic $a,b,c$ by linear interpolation in $|\phi|$, then $\xi=\xi_{avg}-\xi_{amp}\cos\big(2\pi(doy-28)/365.25+\kappa\big)$, where $\kappa=0$ in the north and $\pi$ in the south; $doy$ is counted from 0 January, with the day fraction.

| | 15° | 30° | 45° | 60° | 75° |
|---|---|---|---|---|---|
| $a_{avg}$ | 1.2769934E-3 | 1.2683230E-3 | 1.2465397E-3 | 1.2196049E-3 | 1.2045996E-3 |
| $b_{avg}$ | 2.9153695E-3 | 2.9152299E-3 | 2.9288445E-3 | 2.9022565E-3 | 2.9024912E-3 |
| $c_{avg}$ | 62.610505E-3 | 62.837393E-3 | 63.721774E-3 | 63.824265E-3 | 64.258455E-3 |
| $a_{amp}$ | 0 | 1.2709626E-5 | 2.6523662E-5 | 3.4000452E-5 | 4.1202191E-5 |
| $b_{amp}$ | 0 | 2.1414979E-5 | 3.0160779E-5 | 7.2562722E-5 | 11.723375E-5 |
| $c_{amp}$ | 0 | 9.0128400E-5 | 4.3497037E-5 | 84.795348E-5 | 170.37206E-5 |
| $a_{wet}$ | 5.8021897E-4 | 5.6794847E-4 | 5.8118019E-4 | 5.9727542E-4 | 6.1641693E-4 |
| $b_{wet}$ | 1.4275268E-3 | 1.5138625E-3 | 1.4572752E-3 | 1.5007428E-3 | 1.7599082E-3 |
| $c_{wet}$ | 4.3472961E-2 | 4.6729510E-2 | 4.3908931E-2 | 4.4626982E-2 | 5.4736038E-2 |

Height correction, added to the hydrostatic function, $H_{km}$ in km:
$$\Delta m=\Big(\frac1{\sin El}-m(El;\,2.53\text{E-}5,\,5.49\text{E-}3,\,1.14\text{E-}3)\Big)H_{km}$$

**GMF, complete** (Böhm et al. 2006, GRL 33, L07304; steps and numbers from the authors' [gmf.f](https://vmf.geo.tuwien.ac.at/codes/gmf.f) and the IERS version [GMF.F](https://web.archive.org/web/2023/https://iers-conventions.obspm.fr/content/chapter9/software/GMF.F)).
1. Unit vector $x=\cos\phi\cos\lambda$, $y=\cos\phi\sin\lambda$, $z=\sin\phi$. Harmonics up to $n$ = 9, not normalised: $V_{00}=1$, $W_{00}=0$,
$$V_{mm}=(2m-1)(xV_{m-1,m-1}-yW_{m-1,m-1}),\quad W_{mm}=(2m-1)(xW_{m-1,m-1}+yV_{m-1,m-1})$$
$$V_{nm}=\frac{(2n-1)\,z\,V_{n-1,m}-(n+m-1)V_{n-2,m}}{n-m},\ \text{the same for } W;\quad V_{n-2,m}=0\ \text{for}\ n=m+1$$
2. $\tau=\cos\big(2\pi\,(MJD-44239+1-28)/365.25\big)$.
3. $a_h=10^{-5}\sum_{nm}\big[(A^h_{nm}+\tau\,\bar A^h_{nm})V_{nm}+(B^h_{nm}+\tau\,\bar B^h_{nm})W_{nm}\big]$, and $a_w$ in the same way.
4. $b_h$ = 0.0029; $c_h=0.062+\big[\big(\cos(2\pi\frac{MJD-44239+1-28}{365.25}+\Psi)+1\big)\frac{c_{11}}2+c_{10}\big](1-\cos\phi)$; north $\Psi$ = 0, $c_{10}$ = 0.001, $c_{11}$ = 0.005; south $\Psi=\pi$, $c_{10}$ = 0.002, $c_{11}$ = 0.007. $b_w$ = 0.00146, $c_w$ = 0.04391.
5. $m_h,m_w$ by the common form; add Niell's height correction to $m_h$.

| $n,m$ | $A^h$ | $B^h$ | $\bar A^h$ | $\bar B^h$ | $A^w$ | $B^w$ | $\bar A^w$ | $\bar B^w$ |
|---|---|---|---|---|---|---|---|---|
| 0, 0 | 1.2517E2 | 0 | −2.738E−1 | 0 | 5.640E1 | 0 | 1.023E−1 | 0 |
| 1, 0 | 8.503E−1 | 0 | −2.837E0 | 0 | 1.555E0 | 0 | −2.695E0 | 0 |
| 1, 1 | 6.936E−2 | 3.249E−2 | 1.298E−2 | −1.136E−1 | −1.011E0 | 2.592E−1 | 3.417E−1 | −8.865E−2 |
| 2, 0 | −6.760E0 | 0 | −3.588E−1 | 0 | −3.975E0 | 0 | −1.405E−1 | 0 |
| 2, 1 | 1.771E−1 | 3.324E−2 | 2.413E−2 | −1.868E−1 | 3.171E−2 | 2.974E−2 | 3.175E−1 | −4.309E−1 |
| 2, 2 | 1.130E−2 | 1.850E−2 | 3.427E−2 | −1.399E−2 | 1.065E−1 | −5.471E−1 | 2.116E−1 | 6.340E−2 |
| 3, 0 | 5.963E−1 | 0 | −7.624E−1 | 0 | 6.175E−1 | 0 | 3.536E0 | 0 |
| 3, 1 | 1.808E−2 | −1.115E−1 | 7.272E−2 | −1.043E−1 | 1.376E−1 | −5.926E−1 | −1.505E−1 | 1.162E−1 |
| 3, 2 | 2.801E−3 | 2.519E−2 | 2.160E−2 | 1.175E−2 | 4.229E−2 | −1.030E−1 | −1.660E−2 | 6.176E−2 |
| 3, 3 | −1.414E−3 | 4.923E−3 | −3.385E−3 | −2.240E−3 | 3.028E−3 | −1.567E−2 | 2.967E−2 | −4.234E−3 |
| 4, 0 | −1.212E0 | 0 | 4.424E−1 | 0 | 1.688E0 | 0 | 3.819E−1 | 0 |
| 4, 1 | 9.300E−2 | 2.737E−2 | 3.722E−2 | −3.222E−2 | −1.692E−1 | 1.710E−1 | −1.695E−1 | 2.530E−1 |
| 4, 2 | 3.683E−3 | 1.595E−2 | 2.195E−2 | 1.333E−2 | 5.478E−2 | 9.025E−2 | −7.444E−2 | 4.017E−2 |
| 4, 3 | 1.095E−3 | −7.332E−4 | −1.503E−3 | −2.647E−3 | 2.473E−2 | 2.689E−2 | 7.409E−3 | −6.204E−3 |
| 4, 4 | 4.671E−5 | 1.933E−4 | 2.426E−4 | −2.316E−5 | 6.059E−4 | 2.243E−3 | −6.262E−3 | 4.977E−3 |
| 5, 0 | 3.959E−1 | 0 | 3.013E−1 | 0 | 2.278E0 | 0 | −1.836E0 | 0 |
| 5, 1 | −3.867E−2 | −4.796E−2 | 5.762E−2 | 5.339E−2 | 6.614E−3 | 3.439E−1 | −1.759E−2 | −1.737E−1 |
| 5, 2 | 5.413E−3 | 6.381E−3 | 1.019E−2 | 1.107E−2 | −3.505E−4 | 2.402E−2 | −6.256E−2 | −5.638E−3 |
| 5, 3 | −5.289E−4 | −1.599E−4 | −4.476E−4 | −3.116E−3 | −6.697E−3 | 5.410E−3 | −2.371E−3 | 1.488E−4 |
| 5, 4 | 3.229E−4 | −3.685E−4 | 6.790E−5 | −1.079E−4 | 8.402E−4 | 1.601E−3 | 7.947E−4 | 4.857E−4 |
| 5, 5 | 2.067E−5 | 1.815E−5 | 3.227E−5 | −1.299E−5 | 7.033E−4 | 9.669E−5 | 1.501E−4 | −1.809E−4 |
| 6, 0 | 3.000E−1 | 0 | 3.123E−1 | 0 | −3.236E0 | 0 | −8.603E−1 | 0 |
| 6, 1 | 2.031E−2 | 7.033E−2 | −3.535E−2 | 4.861E−3 | 2.184E−1 | 9.502E−2 | −1.360E−1 | −1.514E−1 |
| 6, 2 | 5.900E−3 | 2.426E−3 | 4.840E−3 | 8.891E−3 | −4.611E−2 | −3.063E−2 | −3.629E−2 | −1.685E−2 |
| 6, 3 | 4.573E−4 | −1.111E−3 | 3.025E−6 | −6.448E−4 | −1.613E−2 | −1.055E−3 | −3.706E−3 | 5.333E−3 |
| 6, 4 | −7.619E−5 | −1.357E−4 | −4.363E−5 | −1.279E−5 | −1.604E−3 | −1.067E−4 | −2.976E−4 | −7.611E−5 |
| 6, 5 | 2.327E−6 | −7.828E−6 | 2.854E−7 | 6.358E−6 | 5.420E−5 | −1.130E−4 | 1.857E−5 | 2.394E−5 |
| 6, 6 | 3.845E−6 | 2.547E−6 | −1.286E−6 | −1.417E−7 | 7.922E−5 | 2.124E−5 | 3.021E−5 | 8.195E−6 |
| 7, 0 | 1.182E−1 | 0 | −6.725E−1 | 0 | −2.711E−1 | 0 | 2.248E0 | 0 |
| 7, 1 | 1.158E−2 | 5.779E−3 | −3.730E−2 | 3.041E−2 | −4.406E−1 | −3.129E−1 | −1.178E−1 | 9.326E−2 |
| 7, 2 | 5.445E−3 | 3.133E−3 | 8.964E−4 | 1.150E−3 | −3.376E−2 | 8.463E−3 | 1.255E−2 | −1.275E−2 |
| 7, 3 | 6.219E−5 | −5.312E−4 | 1.399E−4 | −8.743E−4 | −2.801E−3 | 2.253E−4 | 1.134E−3 | −3.071E−4 |
| 7, 4 | 4.204E−6 | −2.028E−5 | −3.990E−6 | −2.781E−5 | −4.090E−4 | 7.413E−5 | −2.161E−4 | 5.374E−5 |
| 7, 5 | −2.093E−6 | 2.323E−7 | 7.431E−6 | 6.367E−7 | −2.056E−5 | −9.376E−5 | −5.817E−6 | −3.391E−5 |
| 7, 6 | 1.540E−7 | −9.100E−8 | −2.796E−7 | −1.140E−8 | 6.894E−6 | −1.606E−6 | 8.836E−7 | −7.436E−6 |
| 7, 7 | −4.280E−8 | −1.650E−8 | −1.601E−7 | −4.200E−8 | 2.317E−6 | 2.060E−6 | −1.769E−7 | 6.747E−7 |
| 8, 0 | −4.751E−1 | 0 | 4.068E−2 | 0 | 1.941E0 | 0 | 7.313E−1 | 0 |
| 8, 1 | −3.490E−2 | 3.688E−2 | −1.352E−2 | −2.982E−2 | −2.562E−1 | 2.739E−1 | −1.188E−1 | −8.637E−2 |
| 8, 2 | 1.758E−3 | −8.638E−4 | 7.282E−4 | −3.000E−3 | 1.598E−2 | 1.167E−3 | 1.145E−2 | −3.807E−3 |
| 8, 3 | 4.019E−4 | −8.514E−5 | 9.594E−5 | 1.394E−5 | 5.449E−3 | −2.246E−5 | 1.011E−3 | −6.833E−4 |
| 8, 4 | −2.799E−6 | −2.828E−5 | 2.070E−6 | −3.290E−5 | 3.544E−4 | −1.287E−4 | 1.083E−4 | −3.861E−5 |
| 8, 5 | −1.287E−6 | 5.403E−7 | −9.620E−8 | −1.705E−7 | 1.148E−5 | −2.438E−5 | 2.570E−6 | −2.268E−5 |
| 8, 6 | 5.468E−7 | 4.390E−7 | −2.742E−7 | 7.440E−8 | 7.503E−6 | −7.561E−7 | −2.140E−6 | 1.454E−6 |
| 8, 7 | 7.580E−8 | 1.350E−8 | −6.370E−8 | 2.720E−8 | −5.667E−7 | 1.158E−6 | −5.710E−8 | 3.860E−7 |
| 8, 8 | −6.300E−9 | 1.800E−9 | −6.300E−9 | −6.600E−9 | −3.660E−8 | 4.950E−8 | 2.000E−8 | −1.068E−7 |
| 9, 0 | −1.160E−1 | 0 | 8.625E−2 | 0 | 8.683E−1 | 0 | −1.632E0 | 0 |
| 9, 1 | 8.301E−3 | −2.736E−2 | −5.971E−3 | 1.236E−2 | −5.931E−2 | −1.344E−1 | −6.948E−3 | −2.658E−2 |
| 9, 2 | 8.771E−4 | −2.977E−4 | 4.705E−4 | −9.981E−4 | −1.864E−3 | 5.342E−3 | −3.893E−3 | −1.947E−3 |
| 9, 3 | 9.955E−5 | 8.113E−5 | 2.335E−5 | −3.792E−5 | −1.277E−4 | 3.775E−4 | 8.592E−4 | 7.131E−4 |
| 9, 4 | −1.718E−6 | 2.329E−7 | 4.226E−6 | −1.355E−5 | 2.029E−4 | −6.756E−5 | 7.577E−5 | −3.506E−5 |
| 9, 5 | −2.012E−6 | 8.451E−7 | 2.475E−7 | 1.162E−6 | 1.269E−5 | −1.686E−6 | 4.539E−6 | 1.885E−7 |
| 9, 6 | 1.170E−8 | 4.490E−8 | −8.850E−8 | −1.789E−7 | 1.629E−6 | −1.184E−6 | −3.852E−7 | 5.792E−7 |
| 9, 7 | 1.790E−8 | −8.100E−9 | −3.600E−8 | 1.470E−8 | 9.660E−8 | 2.768E−7 | −2.213E−7 | 3.990E−8 |
| 9, 8 | −1.300E−9 | −1.500E−9 | −2.900E−9 | −2.400E−9 | −1.015E−7 | 2.730E−8 | −1.370E−8 | 2.000E−8 |
| 9, 9 | 1.000E−10 | 2.000E−10 | 0 | −4.000E−10 | −5.000E−10 | 5.700E−9 | 5.800E−9 | −5.700E−9 |

**Example (published, IERS GMF.F).** $MJD$ = 55055, $\phi$ = 0.670 866 576 7 rad, $\lambda$ = −1.393 397 187 rad, $h$ = 844.715 m, zenith distance 1.278 564 131 rad. Published: $m_h$ = 3.425 245 519 339 139, $m_w$ = 3.449 589 116 182 419. Ours from the table: equal to 15 digits, with $a_h$ = 0.001 272 984 835, $c_h$ = 0.062 232 632, $a_w$ = 0.000 574 891 406.

**VMF1.** $b,c$ are the constants of step 4. $a_h,a_w$ are read from a file, by station or on a grid.

**VMF3.** $a_h,a_w$ from a file. $b_h,b_w,c_h,c_w$ from harmonics up to $n$ = 12 with annual and semi-annual terms:
$$b_h=\sum_{q=1}^{5}t_q\sum_{nm}\big(\alpha^{bh}_{nm,q}V_{nm}+\beta^{bh}_{nm,q}W_{nm}\big),\quad t=\Big(1,\cos\tfrac{2\pi d}{365.25},\sin\tfrac{2\pi d}{365.25},\cos\tfrac{4\pi d}{365.25},\sin\tfrac{4\pi d}{365.25}\Big)$$
and the same for the others, $V,W$ as in GMF, $d$ = day of year with fraction (1 January = 1, not shifted by 28). The tables have 8 × 91 × 5 = 3640 numbers and are only in the program text [vmf3.m](https://vmf.geo.tuwien.ac.at/codes/vmf3.m): link them, and load them as a data file.

**VMF3 grid files.**
- *Where:* [vmf.geo.tuwien.ac.at/trop_products/GRID](https://vmf.geo.tuwien.ac.at/trop_products/GRID/), folders `1x1/VMF3/VMF3_OP/<year>/` and `5x5/…`; file `VMF3_yyyymmdd.Hhh`, `hh` = 00, 06, 12, 18 UT; 3.4 MB each on 1°. OP = operational weather model, on the day after; EI = reanalysis; FC = forecast.
- *Format:* seven header lines with `!`, then one row per point: latitude, longitude, $a_h$, $a_w$, $ZHD$ (m), $ZWD$ (m). The first row has latitude 89.5° and longitude 0.5°; longitude runs fastest, latitude goes down. The values belong to the height of the grid point in [orography_ell_1x1](https://vmf.geo.tuwien.ac.at/station_coord_files/orography_ell_1x1) (ellipsoidal, m, same order).
- *Interpolation*, order of the authors' [vmf3_grid.m](https://vmf.geo.tuwien.ac.at/codes/vmf3_grid.m): (1) linear in time between two files, at each of the four points; (2) $ZHD_0\to p_0=\frac{ZHD_0}{0.0022768}(1-0.00266\cos2\phi-0.28\times10^{-6}h_0)$; (3) $p=p_0\,(1-0.0000226\,(h-h_0))^{5.225}$; (4) $p\to ZHD$ at $h$; (5) $ZWD=ZWD_0\,e^{-(h-h_0)/2000}$; (6) $b,c$ and $m_h,m_w$ at each grid *point*, with the elevation of the station, plus the height correction with $h$; (7) bilinear in longitude, then latitude, of $ZHD,ZWD,m_h,m_w$.
- *Terms* ([page](https://vmf.geo.tuwien.ac.at/terms.html)): free of charge. Products from operational and ERA-Interim data older than 24 h are under CC BY 4.0, commercial use included; cite the server and ECMWF. Forecast products are behind a password, for non-commercial scientific use only: **do not use them in the product.**

**Example (derived): VMF3 grid.** 15 January 2024, 03:00 UT, $\phi$ = 40°, $\lambda$ = 277°, $h$ = 250 m, $El$ = 10°. File rows of 00 h and 06 h, mean of both:

| Point | $h_0$, m | $a_h$ | $a_w$ | $ZHD_0$ | $p_0$, hPa | $p$, hPa | $ZHD$, m | $ZWD$, m | $m_h$ | $m_w$ |
|---|---|---|---|---|---|---|---|---|---|---|
| 40.5, 276.5 | 252.83 | 0.001 197 035 | 0.000 706 195 | 2.2552 | 989.985 | 990.316 | 2.2560 | 0.0193 | 5.559 90 | 5.635 50 |
| 40.5, 277.5 | 286.33 | 0.001 198 015 | 0.000 702 200 | 2.2444 | 985.235 | 989.469 | 2.2540 | 0.0197 | 5.559 74 | 5.636 18 |
| 39.5, 276.5 | 255.21 | 0.001 201 410 | 0.000 754 825 | 2.2554 | 990.094 | 990.704 | 2.2568 | 0.0281 | 5.559 19 | 5.627 23 |
| 39.5, 277.5 | 236.52 | 0.001 202 200 | 0.000 735 825 | 2.2599 | 992.053 | 990.475 | 2.2563 | 0.0288 | 5.559 07 | 5.630 47 |

First point: $b_h$ = 0.002 710 364, $b_w$ = 0.001 347 118, $c_h$ = 0.057 809 273, $c_w$ = 0.038 787 818. Result: $ZHD$ = 2.2558 m, $ZWD$ = 0.0240 m, $m_h$ = 5.559 48, $m_w$ = 5.632 34, slant delay 12.6759 m. GPT3 gives $ZHD$ = 2.2420 m for this day: the weather was 6 hPa above the mean.

**Accuracy.** Niell and GMF: good to 3° elevation, with height errors of up to about 1 cm in winter at high latitude from the 5° data. VMF is better by a factor of about 2. On lines below 100 km with a 10° mask the choice matters below 1 mm, unless the height difference is large.

**Example (published, [S7]).** 2007-01-16 06:00, $\phi$ = 35°, $H$ = 100 m ($doy$ = 16.25). Ours: $a_h$ = 1.244 100 089E-3, $b_h$ = 2.895 933 182E-3, $c_h$ = 6.305 912 049E-2. Published at 75°: $m_h$ = 1.035 184 526 466, $m_w$ = 1.035 233 787 449; at 3°: $m_h$ = 14.643 271 711 748, $m_w$ = 16.455 045 694 559. At $\phi$ = −80°, $H$ = 1000 m, $El$ = 75°: 1.035 186 155 749 and 1.035 230 548 304. All are reproduced to 12 digits.

**Sources.** [S2] §5.4.2.2; Niell 1996 cited there, not read. Second witness: RTKLIB; for GMF and VMF the IERS software of Chapter 9.

## C.8 Estimating the wet delay and gradients

**Purpose.** To let the data find the part of the delay that no model gives.

| Data sheet | |
|---|---|
| In | $m_h,m_w$, $ZHD$, $El,Az$ |
| Out | $ZWD$, m; gradients $G_N,G_E$, m |
| Constants | none |
| Accuracy, limits | see the entry |
| Numerical care | start sigma 0.1 to 0.3 m; without observations below 15° do not estimate gradients |
| Sources, terms | [S3] E.5 |

**Formula** ([S3] eq. E.5.5, E.5.6):
$$T=m_h\,ZHD+m_w\,ZWD+m_w\cot El\,(G_N\cos Az+G_E\sin Az)$$
**Partials:** $\partial T/\partial ZWD=m_w$; $\partial T/\partial G_N=m_w\cot El\cos Az$; $\partial T/\partial G_E=m_w\cot El\sin Az$.

**Process.** Random walk, or constant per 1 to 2 h in a batch solution. Usual values: $ZWD$ start 0.1 to 0.3 m, start sigma 0.1 to 0.3 m, noise 5 to 10 mm/√h ([S2] uses 1 cm²/h of variance); gradients 0.3 mm/√h, only for sessions of several hours.

**Limits.** On short lines the two $ZWD$ values are nearly inseparable: estimate only the difference, or fix the base value. An error of 1 mm in the *relative* zenith delay gives about 3 mm of height with a 20° mask and 6 mm with 10° (factor $1/\cos z_{max}$, Bernese manual eq. 12.1, see C.6).

**Example (derived).** $El$ = 30°, $Az$ = 45°, $m_w$ = 1.994, $ZWD$ = 0.150 m, $G_N$ = 0.5 mm, $G_E$ = −0.3 mm: wet part 0.299 100 m, gradient part 1.994 × 1.732 051 × 0.000 141 421 = 0.000 488 m.

---

# D. Site displacement and antenna

## D.1 Solid Earth tide, step 1

**Purpose.** The ground moves by up to 0.4 m each day. A baseline sees only the difference between its ends.

| Data sheet | |
|---|---|
| In | station m, Sun and Moon positions m, UTC and TT |
| Out | displacement of the mark, m, ECEF |
| Constants | Love numbers in the tables |
| Accuracy, limits | 1 mm (step 1 and 2) |
| Numerical care | degrees and radians; do not remove the permanent tide twice |
| Sources, terms | [S10] |

**Inputs.** Station $\mathbf r$, Sun and Moon positions in ECEF (m). **Output.** $\Delta\mathbf r$ in ECEF, m, to be **added** to the tide-free station position.

**Formulas** ([S2] eq. 5.83 to 5.85, from the IERS Conventions). $\hat{\mathbf r}$: station unit vector; $\hat{\mathbf R}_j,R_j$: unit vector and distance of body $j$; $k_j=\hat{\mathbf R}_j\cdot\hat{\mathbf r}$; $R_E$ = 6 378 136.6 m; mass ratios $M_\odot/M_E$ = 332 946.0, $M_M/M_E$ = 0.012 300 02; $\phi$ geocentric latitude, $P_2=(3\sin^2\phi-1)/2$; $h_2=0.6078-0.0006P_2$, $l_2=0.0847+0.0002P_2$; $h_3$ = 0.292, $l_3$ = 0.015.
$$\Delta\mathbf r_2=\sum_{j=M,\odot}\frac{M_j}{M_E}\frac{R_E^4}{R_j^3}\Big\{h_2\hat{\mathbf r}\Big(\tfrac32k_j^2-\tfrac12\Big)+3l_2k_j(\hat{\mathbf R}_j-k_j\hat{\mathbf r})\Big\}$$
$$\Delta\mathbf r_3=\frac{M_M}{M_E}\frac{R_E^5}{R_M^4}\Big\{h_3\hat{\mathbf r}\Big(\tfrac52k^3-\tfrac32k\Big)+l_3\Big(\tfrac{15}2k^2-\tfrac32\Big)(\hat{\mathbf R}_M-k\hat{\mathbf r})\Big\}$$
Largest step 2 term, the K1 wave, in the up direction: $\delta U=-0.012\sin2\phi\,\sin(\theta_g+\lambda)$ m, with $\theta_g$ the Greenwich sidereal angle (as in RTKLIB).

**Permanent tide.** These formulas give "conventional tide-free" coordinates, the convention of ITRF and IGS. Do **not** take out the permanent part. The mean tide position differs by $[-0.1206+0.0001P_2]P_2$ m up and $[-0.0252+0.0001P_2]\sin2\phi$ m north [S2 eq. 5.86].

**The remaining parts of step 1** ([S10] eq. 8 to 11). $\Phi_j,\lambda_j$: geocentric latitude and longitude of the body in the Earth-fixed frame; $\delta_j=\lambda-\lambda_j$; $F_j=\frac{M_j}{M_E}\frac{R_E^4}{R_j^3}$; $\hat{\mathbf n},\hat{\mathbf e}$: north (perpendicular to $\hat{\mathbf r}$, geocentric) and east unit vectors. Sum each line over Sun and Moon.

Transverse, latitude dependence, diurnal ($l^{(1)}$ = 0.0012) and semidiurnal ($l^{(1)}$ = 0.0024):
$$\Delta\mathbf r=-l^{(1)}\sin\phi\,F_j\,3\sin\Phi_j\cos\Phi_j\,[\sin\phi\cos\delta_j\,\hat{\mathbf n}-\cos2\phi\sin\delta_j\,\hat{\mathbf e}]$$
$$\Delta\mathbf r=-\tfrac12l^{(1)}\sin\phi\cos\phi\,F_j\,3\cos^2\Phi_j\,[\cos2\delta_j\,\hat{\mathbf n}+\sin\phi\sin2\delta_j\,\hat{\mathbf e}]$$
Out of phase, diurnal ($h^I$ = −0.0025, $l^I$ = −0.0007):
$$\Delta\mathbf r=-\tfrac34h^IF_j\sin2\Phi_j\sin2\phi\sin\delta_j\,\hat{\mathbf r}-\tfrac32l^IF_j\sin2\Phi_j\,[\cos2\phi\sin\delta_j\,\hat{\mathbf n}+\sin\phi\cos\delta_j\,\hat{\mathbf e}]$$
Out of phase, semidiurnal ($h^I$ = −0.0022, $l^I$ = −0.0007):
$$\Delta\mathbf r=-\tfrac34h^IF_j\cos^2\Phi_j\cos^2\phi\sin2\delta_j\,\hat{\mathbf r}+\tfrac34l^IF_j\cos^2\Phi_j\,[\sin2\phi\sin2\delta_j\,\hat{\mathbf n}-2\cos\phi\cos2\delta_j\,\hat{\mathbf e}]$$

**Step 2** ([S10] eq. 12, 13): corrections for the frequency dependence. $T$ in Julian centuries of TT from J2000.0, $t_h$ = hours of UT; angles in degrees:
- $s=218.31664563+481267.88194T-0.0014663889T^2+1.85139\times10^{-6}T^3$
- $\tau=15t_h+280.4606184+36000.7700536T+0.00038793T^2-2.58\times10^{-8}T^3-s$, formed with this $s$; **after** that add the precession to $s$: $s\leftarrow s+1.396971278T+0.000308889T^2+2.1\times10^{-8}T^3$
- $h=280.46645+36000.7697489T+0.00030322222T^2$
- $p=83.35324312+4069.01363525T-0.01032172222T^2-1.24991\times10^{-5}T^3$
- $N'=234.95544499+1934.13626197T-0.00207561111T^2-2.13944\times10^{-6}T^3$
- $p_s=282.93734098+1.71945766667T+0.00045688889T^2$

The $T^4$ terms of the program are below $10^{-7}$ degree in this century.

Diurnal: $\theta=\tau+k_1s+k_2h+k_3p+k_4N'+k_5p_s$, and with $\theta'=\theta+\lambda$:
$$\Delta\mathbf r=(R^{ip}\sin\theta'+R^{op}\cos\theta')\sin2\phi\,\hat{\mathbf r}+(T^{ip}\cos\theta'-T^{op}\sin\theta')\sin\phi\,\hat{\mathbf e}+(T^{ip}\sin\theta'+T^{op}\cos\theta')\cos2\phi\,\hat{\mathbf n}$$
Amplitudes in mm. The convention chapter prints the 11 terms with 0.05 mm and more; the IERS program uses all of these:

| $k_1$ | $k_2$ | $k_3$ | $k_4$ | $k_5$ | $R^{ip}$ | $R^{op}$ | $T^{ip}$ | $T^{op}$ |
|---|---|---|---|---|---|---|---|---|
| −3 | 0 | 2 | 0 | 0 | −0.01 | 0 | 0 | 0 |
| −3 | 2 | 0 | 0 | 0 | −0.01 | 0 | 0 | 0 |
| −2 | 0 | 1 | −1 | 0 | −0.02 | 0 | 0 | 0 |
| −2 | 0 | 1 | 0 | 0 | −0.08 | 0 | −0.01 | 0.01 |
| −2 | 2 | −1 | 0 | 0 | −0.02 | 0 | 0 | 0 |
| −1 | 0 | 0 | −1 | 0 | −0.10 | 0 | 0 | 0 |
| −1 | 0 | 0 | 0 | 0 | −0.51 | 0 | −0.02 | 0.03 |
| −1 | 2 | 0 | 0 | 0 | 0.01 | 0 | 0 | 0 |
| 0 | −2 | 1 | 0 | 0 | 0.01 | 0 | 0 | 0 |
| 0 | 0 | −1 | 0 | 0 | 0.02 | 0 | 0 | 0 |
| 0 | 0 | 1 | 0 | 0 | 0.06 | 0 | 0 | 0 |
| 0 | 0 | 1 | 1 | 0 | 0.01 | 0 | 0 | 0 |
| 0 | 2 | −1 | 0 | 0 | 0.01 | 0 | 0 | 0 |
| 1 | −3 | 0 | 0 | 1 | −0.06 | 0 | 0 | 0 |
| 1 | −2 | 0 | −1 | 0 | 0.01 | 0 | 0 | 0 |
| 1 | −2 | 0 | 0 | 0 | −1.23 | −0.07 | 0.06 | 0.01 |
| 1 | −1 | 0 | 0 | −1 | 0.02 | 0 | 0 | 0 |
| 1 | −1 | 0 | 0 | 1 | 0.04 | 0 | 0 | 0 |
| 1 | 0 | 0 | −1 | 0 | −0.22 | 0.01 | 0.01 | 0 |
| 1 | 0 | 0 | 0 | 0 | 12.00 | −0.80 | −0.67 | −0.03 |
| 1 | 0 | 0 | 1 | 0 | 1.73 | −0.12 | −0.10 | 0 |
| 1 | 0 | 0 | 2 | 0 | −0.04 | 0 | 0 | 0 |
| 1 | 1 | 0 | 0 | −1 | −0.50 | −0.01 | 0.03 | 0 |
| 1 | 1 | 0 | 0 | 1 | 0.01 | 0 | 0 | 0 |
| 0 | 1 | 0 | 1 | −1 | −0.01 | 0 | 0 | 0 |
| 1 | 2 | −2 | 0 | 0 | −0.01 | 0 | 0 | 0 |
| 1 | 2 | 0 | 0 | 0 | −0.11 | 0.01 | 0.01 | 0 |
| 2 | −2 | 1 | 0 | 0 | −0.01 | 0 | 0 | 0 |
| 2 | 0 | −1 | 0 | 0 | −0.02 | 0 | 0 | 0 |

(O1 is the row −1 0 0 0 0, P1 is 1 −2 0 0 0, K1 is 1 0 0 0 0. For K1 the chapter prints $R^{op}$ = −0.78, the program uses −0.80: a difference of 0.02 mm. The third-diurnal rows of the program have zero amplitude and are left out.)

Long period: $\theta=k_1s+k_2h+k_3p+k_4N'+k_5p_s$, $P_2=(3\sin^2\phi-1)/2$:
$$\Delta\mathbf r=(R^{ip}\cos\theta+R^{op}\sin\theta)P_2\,\hat{\mathbf r}+(T^{ip}\cos\theta+T^{op}\sin\theta)\sin2\phi\,\hat{\mathbf n}$$

| Wave | $k_1$ | $k_2$ | $k_3$ | $k_4$ | $k_5$ | $R^{ip}$ | $R^{op}$ | $T^{ip}$ | $T^{op}$ |
|---|---|---|---|---|---|---|---|---|---|
| 18.6 years | 0 | 0 | 0 | 1 | 0 | 0.47 | 0.16 | 0.23 | 0.07 |
| Ssa | 0 | 2 | 0 | 0 | 0 | −0.20 | −0.11 | −0.12 | −0.05 |
| Mm | 1 | 0 | −1 | 0 | 0 | −0.11 | −0.09 | −0.08 | −0.04 |
| Mf | 2 | 0 | 0 | 0 | 0 | −0.13 | −0.15 | −0.11 | −0.07 |
| Mf side | 2 | 0 | 0 | 1 | 0 | −0.05 | −0.06 | −0.05 | −0.03 |

With this full step 2, leave out the single K1 term given above: it is the short form of the same correction (its argument is $\theta_g$, and $\tau+s=\theta_g$ up to 180° in the usual definition of $\tau$; the sign is fixed by the published test below).

**A printing difference.** For the permanent tide [S10] eq. 14b has $[-0.0252-0.0001P_2]\sin2\phi$ in the north component; the ESA book prints $+0.0001P_2$. The Conventions are the primary source. The effect is below 0.1 mm.

**How large the difference between two ends is.** We evaluated the full model every 2 h over 28 days in March 2025 at latitudes 0°, 30°, 45° and 60°, for lines to the north and to the east (**derived**, vector length):

| Length | 10 km | 50 km | 100 km | 500 km |
|---|---|---|---|---|
| Largest | 0.73 mm | 3.7 mm | 7.3 mm | 37 mm |
| RMS | 0.29 mm | 1.5 mm | 2.9 mm | 15 mm |

A paper on kinematic and static GPS in Denmark reports more than 5 mm for lines under 80 km and asks for the correction even in small networks ([Xu and Knudsen, DTU Orbit](https://orbit.dtu.dk/en/publications/earth-tide-effects-on-kinematicstatic-gps-positioning-in-denmark-/), abstract seen in a search result; the page refused our request). This agrees with the table: 5.9 mm at 80 km. RTKLIB's manual asks for the tide only above 500 km. **For survey work this limit is wrong**: always apply the tide. If it must be left out, do so only below about 10 km. In a 24 h session most of it averages out; in a rapid static session it does not.

**Example 1 (published, IERS program DEHANTTIDEINEL, test case 1).** $\mathbf r$ = (4 075 578.385, 931 852.890, 4 801 570.154) m; Sun (137 859 926 952.015, 54 228 127 881.4350, 23 509 422 341.6960) m; Moon (−179 996 231.920 342, −312 468 450.131 567, −169 288 918.592 160) m; 2009-04-13 0 h UT (TT − UTC = 66.184 s); mass ratios 332 946.0482 and 0.012 300 037 1. (The Sun and Moon of this test are not at their real Earth-fixed places for that hour: it tests the arithmetic only.) Angles: $T$ = 0.092 799 473 402; $\tau$ = 141.590 482°, $s$ = 239.852 283°, $h$ = 21.318 927°, $p$ = 100.955 477°, $N'$ = 54.442 254°, $p_s$ = 283.096 910°.

| Part (mm) | X | Y | Z |
|---|---|---|---|
| Degree 2 | 72.1328 | 61.6745 | 49.4081 |
| Degree 3 | 0.1333 | −0.0978 | 0.1770 |
| Out of phase, diurnal | −0.2836 | 0.1125 | −0.2471 |
| Out of phase, semidiurnal | −0.2801 | 0.0294 | −0.0605 |
| $l^{(1)}$ diurnal | 0.1565 | 0.0720 | −0.1468 |
| $l^{(1)}$ semidiurnal | 0.0802 | 0.4461 | −0.1547 |
| Step 2 diurnal | 5.1278 | 0.8182 | 6.0479 |
| Step 2 long period | −0.0626 | −0.0143 | 0.1418 |

**Published result:** (0.077 004 203 571 081 26, 0.063 040 563 218 249 68, 0.055 165 681 525 972 47) m. Our evaluation of the formulas above agrees to better than $10^{-11}$ mm, and so do test cases 2 and 3 of the program: 2012-07-13 0 h, result (−0.020 368 314 795 920 76, 0.056 582 547 762 259 72, −0.075 976 796 768 717 42) m, and 2015-07-15 0 h, result (0.005 095 708 691 723 64, 0.082 866 302 598 352 87, −0.063 663 492 540 418 96) m; their inputs are in the head of the program. With only the 11 printed terms of the chapter's table the largest error is 0.04 mm.

**Example 2 (published result, [S7] t_ppp.c, tolerance 1 mm), with the short model (step 1 in phase and K1 only).** TSKB, $\mathbf r$ = (−3 957 198.431, 3 310 198.621, 3 737 713.474) m, 2010-06-07 01:02:03 UTC. With the Sun and Moon of D.2: $R_\odot$ = 1.518 185E11 m, $k_\odot$ = 0.908 530; $R_M$ = 3.971 248E8 m, $k_M$ = 0.662 325.

| Part | X | Y | Z (m) |
|---|---|---|---|
| Sun, degree 2 | −0.055 625 | 0.028 688 | 0.036 111 |
| Moon, degrees 2 and 3 | −0.002 175 | 0.051 066 | 0.004 982 |
| K1 term (−0.008 85 m up) | 0.005 499 | −0.004 599 | −0.005 194 |
| Our sum | −0.052 301 | 0.075 154 | 0.035 899 |
| Published | −0.052 94 | 0.075 607 | 0.036 44 |

The largest difference is 0.64 mm. The **full** model gives (−0.051 799, 0.074 415, 0.035 187) m, which is 2.06 mm away from the printed values, all of it in the up direction. The size is that of the other diurnal terms of step 2, so the printed values were evidently made with the short model. The file does not name their origin. The IERS test cases decide: the full model is right.

**Sources.** [S10] §7.1.1 (IERS Conventions, chapter 7, updated text of 1 Feb 2018), read in the copy of the [Internet Archive](https://web.archive.org/web/2020/https://iers-conventions.obspm.fr/content/chapter7/icc7.pdf), because the IERS address did not resolve. Test values and the full term list: header and data of the IERS program [DEHANTTIDEINEL](https://github.com/rtklibexplorer/RTKLIB/tree/main/lib/iers/src) (IERS Conventions software licence: free use, changed copies must be renamed). [S2] §5.7.1. Second witness: this IERS program; RTKLIB for the short model.

## D.2 Positions of the Sun and the Moon

**Purpose.** For D.1, B.7 and B.8. A precision of 1 % is enough.

| Data sheet | |
|---|---|
| In | time TT or UT1, Julian centuries |
| Out | positions m, ECEF |
| Constants | in the series |
| Accuracy, limits | on the one tested date: Sun 6 × 10⁻⁵, Moon 7 × 10⁻⁴ relative; this changes the tide by up to 0.26 mm at a station and 0.007 mm in a 100 km line |
| Numerical care | rotate from the equator of date with sidereal time; reduce angles before the sine |
| Sources, terms | USNO page (US government); Orekit source, Apache-2.0 |

**Formulas** (the low-precision series as programmed in RTKLIB, `sunmoonpos`; its published test compares with JPL DE405). $T$ = Julian centuries of TT from J2000.0; angles in degrees; '' terms divided by 3600:

$l=134.96340251+1717915923.2178''T$; $\ l'=357.52910918+129596581.0481''T$; $\ F=93.27209062+1739527262.8478''T$; $\ D=297.85019547+1602961601.2090''T$; $\ \varepsilon=23.439291-0.0130042T$.

Sun: $\lambda_\odot=280.460+36000.770T+1.914666471\sin l'+0.019994643\sin2l'$; $R_\odot=149597870691\,(1.000140612-0.016708617\cos l'-0.000139589\cos2l')$ m; $\mathbf r=R_\odot(\cos\lambda_\odot,\ \cos\varepsilon\sin\lambda_\odot,\ \sin\varepsilon\sin\lambda_\odot)$.

Moon: $\lambda_M=218.32+481267.883T+6.29\sin l-1.27\sin(l-2D)+0.66\sin2D+0.21\sin2l-0.19\sin l'-0.11\sin2F$; $\beta_M=5.13\sin F+0.28\sin(l+F)-0.28\sin(F-l)-0.17\sin(F-2D)$; $R_M=6378137/\sin\big(0.9508+0.0518\cos l+0.0095\cos(l-2D)+0.0078\cos2D+0.0028\cos2l\big)$ m;
$$\mathbf r=R_M\begin{bmatrix}\cos\beta\cos\lambda_M\\\cos\varepsilon\cos\beta\sin\lambda_M-\sin\varepsilon\sin\beta\\\sin\varepsilon\cos\beta\sin\lambda_M+\cos\varepsilon\sin\beta\end{bmatrix}$$
To ECEF: $\mathbf R_3(\theta_g)$ with $\theta_g=280.46061837+360.98564736629\,(JD_{UT1}-2451545.0)+0.000387933\,T_u^2$ degrees.

**Example (published reference, [S7]).** 2010-12-31 08:09:10 UTC, DE405: Sun (70 842 740 307.08, 115 293 403 265.15, −57 704 700 666.97) m, Moon (350 588 081.15, 29 854 134.64, −136 870 369.17) m. The series above agrees to 7 parts in 10⁵ for the Sun and 1.1 parts in 10³ for the Moon.

This first series is witnessed by **library code only** (RTKLIB, BSD-2-Clause).

**Published formulas, to be preferred.**

*Sun* (US Naval Observatory, [approximate solar coordinates](https://aa.usno.navy.mil/faq/sun_approx), about 1′ within two centuries of 2000; US government). $D$ = JD − 2451545.0, degrees:
$$g=357.529+0.98560028D,\quad q=280.459+0.98564736D,\quad L=q+1.915\sin g+0.020\sin2g$$
$$R=1.00014-0.01671\cos g-0.00014\cos2g\ \text{au},\quad\varepsilon=23.439-0.00000036D$$
$\mathbf r_\odot=R(\cos L,\cos\varepsilon\sin L,\sin\varepsilon\sin L)$, 1 au = 149 597 870 700 m.

*Moon* (Montenbruck and Gill, *Satellite Orbits*, Springer 2000, low-precision model of chapter 3; the coefficients were read in the source of [Orekit](https://github.com/CS-SI/Orekit), Apache-2.0, which cites the book; the book itself was not read). $T$ in centuries, degrees; ″ = arc seconds:
- $L_0=218.31617+481267.88088T$ (equinox of date; for J2000.0 subtract $1.3972T$); $l=134.96292+477198.86753T$; $l'=357.52543+35999.04944T$; $F=93.27283+483202.01873T$; $D=297.85027+445267.11135T$
- $\Delta\lambda''=22640\sin l+769\sin2l-4586\sin(l-2D)+2370\sin2D-668\sin l'-412\sin2F-212\sin(2l-2D)-206\sin(l+l'-2D)+192\sin(l+2D)-165\sin(l'-2D)+148\sin(l-l')-125\sin D-110\sin(l+l')-55\sin(2F-2D)$; $\ \lambda_M=L_0+\Delta\lambda$
- $\beta_M''=18520\sin(F+\Delta\lambda+412''\sin2F+541''\sin l')-526\sin(F-2D)+44\sin(l+F-2D)-31\sin(-l+F-2D)-25\sin(-2l+F)-23\sin(l'+F-2D)+21\sin(-l+F)+11\sin(-l'+F-2D)$
- $R_M/\text{km}=385000-20905\cos l-3699\cos(2D-l)-2956\cos2D-570\cos2l+246\cos(2l-2D)-205\cos(l'-2D)-171\cos(l+2D)-152\cos(l+l'-2D)$

Orekit's code prints 297.85207 for the constant of $D$. The first series above has 297.85020 for the same angle. So we take 297.85027 and read the digits in the code as swapped; that is our conclusion, the book was not read. The effect is 0.0018°. To ECEF as above.

**Example (published reference, [S7]).** Same instant, 2010-12-31 08:09:10 UTC: $T$ = 0.109 975 098; $L$ = 279.528 811°, $R$ = 0.983 321 696 au; $\lambda_M$ = 230.231 147°, $\beta_M$ = −3.581 075°, $R_M$ = 377 514 553 m; $\theta_g$ = 221.939 755°. ECEF Sun (70 845 633.9, 115 284 564, −57 702 760.6) km, Moon (350 601.288, 29 584.217, −136 823.789) km. Against DE405: 6 parts in 10⁵ (Sun), 7 parts in 10⁴ (Moon). With the degree-2 tide of D.1 (step 1) on a 3° grid of the whole Earth, this difference changes the displacement by at most 0.26 mm (of 262 mm), and the vector of a 100 km line by at most 0.007 mm (computed by us, for this date only).

## D.3 Pole tide and ocean loading, in outline

**Purpose.** To say how large the smaller site motions are and how they are applied.

| Data sheet | |
|---|---|
| In | pole coordinates arcsec, date; ocean loading file in BLQ form, m and degrees |
| Out | displacement, m (E, N, U) |
| Constants | secular pole of the IERS |
| Accuracy, limits | pole below 25 mm; ocean loading up to 5 cm at coasts |
| Numerical care | signs of BLQ: up, west, south |
| Sources, terms | [S10] |

**Pole tide** ([S2] eq. 5.89), pole coordinates $x_p,y_p$ in arcsec **relative to the mean pole**, with $m_1=x_p-\bar x_p$ and $m_2=-(y_p-\bar y_p)$. In mm, geocentric latitude:
$$\delta U=-32\sin2\phi\,(m_1\cos\lambda+m_2\sin\lambda),\quad\delta E=-9\sin\phi\,(-m_1\sin\lambda+m_2\cos\lambda)$$
$$\delta N=-9\cos2\phi\,(m_1\cos\lambda+m_2\sin\lambda)$$
These signs are confirmed by [S10] eq. 26, which uses the colatitude $\theta$ and the directions south and east: $S_r=-33\sin2\theta(m_1\cos\lambda+m_2\sin\lambda)$, $S_\theta=-9\cos2\theta(m_1\cos\lambda+m_2\sin\lambda)$, $S_\lambda=9\cos\theta(m_1\sin\lambda-m_2\cos\lambda)$. The current radial factor is **−33**, not −32 (Love number $h_2$ = 0.6207, chapter version of 2018). The reference pole is now the *secular pole*, in milliarcseconds, $t$ in years:
$$x_s=55.0+1.677(t-2000),\qquad y_s=320.5+3.460(t-2000)$$
which replaces the older mean pole ($m_1=x_p-x_s$, $m_2=-(y_p-y_s)$). Below 25 mm; it cancels in baselines under 1000 km.

**Example (derived).** $\phi$ = 45°, $\lambda$ = 0°, $m_1$ = 0.1″, $m_2$ = 0: $\delta U$ = −3.3 mm (−3.2 mm with the older factor), $\delta E$ = 0, $\delta N$ = 0.

**Ocean loading** ([S2] eq. 5.87): $\Delta c=\sum_{j=1}^{11}f_jA_{cj}\cos(\omega_jt+\chi_j+u_j-\Phi_{cj})$ for $c$ = up, west, south, waves M2, S2, N2, K2, K1, O1, P1, Q1, Mf, Mm, Ssa. A BLQ block has 6 lines of 11 values: amplitudes up, west, south (m), then phases in the same order (degrees, lag positive). Coefficients come from the [free ocean tide loading provider, Chalmers](http://holt.oso.chalmers.se/loading/). [S10] warns that the 11 waves alone, without nodal corrections and minor waves, may leave errors of several mm, up to 5 mm RMS at high latitudes; the IERS routine HARDISP interpolates 342 waves. Up to 10 cm in extreme places ([S10]). Within 100 km the difference is mostly below 5 mm, but near a coast it should be applied.

## D.4 Receiver antenna: phase centre, variation, height

**Purpose.** Reduces the measured range to the mark. An antenna height error goes fully into the height.

| Data sheet | |
|---|---|
| In | ANTEX values mm, height reading m, $El,Az$ |
| Out | correction of the range, m; vector mark to phase centre, m |
| Constants | antenna dimensions of the maker or IGS |
| Accuracy, limits | calibration 1 to 2 mm |
| Numerical care | azimuth pattern turns with the antenna: orient it north |
| Sources, terms | ANTEX 1.4 (open IGS format), [S3] |

**Chain.** $\mathbf r_{APC,i}=\mathbf r_{mark}+\mathbf R_L^T(\boldsymbol\Delta_{ARP}+\mathbf d_{PCO,i})$, both vectors in (E, N, U), and the variation by direction.

**Model for the range** (added to the modelled range of the ARP), ANTEX sign:
$$\delta\rho_i=-\mathbf d_{PCO,i}\cdot\mathbf e_{ENU}+PCV_i(z,Az),\qquad\mathbf e_{ENU}=(\cos El\sin Az,\ \cos El\cos Az,\ \sin El)$$
**ANTEX order is north, east, up.** Change it to E, N, U first.

**Interpolation.** Linear in zenith angle $z=90°-El$ for the `NOAZI` line; bilinear in $(Az,z)$ for a grid. With fractions $p$ in azimuth and $q$ in zenith use the four-point formula of C.4. Azimuth wraps at 360°, counted from the antenna north mark, so an antenna turned by $\alpha_0$ uses $Az-\alpha_0$.

**Rules.** Never mix absolute and relative calibrations. Offset and variation belong together: use both from the same file. If a type has no values for L5, use those of L2 and say so. Without a radome match, use radome `NONE` and flag it. For an ionosphere-free pair, combine offset and variation with $\alpha,\beta$ of E.1.

**Slant height.** For a height $s$ measured to the edge of a ground plane of radius $R$ whose edge lies $v$ above the ARP: $h_{ARP}=\sqrt{s^2-R^2}-v$.

**Size.** Offset 50 to 160 mm; variation up to 10 to 20 mm at low elevation. Same type at both ends of a short line: the effect cancels. Different types without a model: centimetres in height.

**Example (derived).** ANTEX G01: north 1.10, east −0.45, up 89.25 mm. $El$ = 35°, $Az$ = 60°, `NOAZI` value at $z$ = 55°: −2.30 mm. $\mathbf e$ (N, E, U) = (0.409 576, 0.709 406, 0.573 576). Offset part -51.3230 mm; total -53.6230 mm. Slant height: $s$ = 1.8320 m, $R$ = 0.1698 m, $v$ = 0.0345 m: $h_{ARP}$ = 1.789 614 m.

**Sources.** [ANTEX 1.4](https://files.igs.org/pub/data/format/antex14.txt) (read before its robots.txt was seen); [S2] §5.6; [S3] E.8(2). Calibrations: [NGS](https://geodesy.noaa.gov/ANTCAL/), [IGS](https://files.igs.org/pub/station/general/). Second witness: RTKLIB.

---

# E. Linear combinations and differencing

## E.1 Two-frequency combinations

**Purpose.** Remove or isolate one term. Used for long lines, slip detection and wide-lane fixing.

| Data sheet | |
|---|---|
| In | $P,L$ on two frequencies, m or cycles |
| Out | combinations m or cycles, and their noise |
| Constants | frequencies |
| Accuracy, limits | table of noise in the entry |
| Numerical care | build the factors from $f$, not from rounded numbers |
| Sources, terms | [S2], [S3] |

**Formulas** ([S2] eq. 4.4 to 4.19), $f_1>f_2$:

| Name | Definition | Wavelength of the ambiguity |
|---|---|---|
| Ionosphere-free (IF) | $L_C=\alpha L_1+\beta L_2$, $\alpha=\frac{f_1^2}{f_1^2-f_2^2}$, $\beta=-\frac{f_2^2}{f_1^2-f_2^2}$; the same for code | not integer: $B_C=\lambda_N\big(N_1+\frac{\lambda_W}{\lambda_2}N_W\big)$ |
| Geometry-free (GF) | $L_I=L_1-L_2=(\gamma_2-1)I_1+\lambda_1N_1-\lambda_2N_2$; code $P_I=P_2-P_1$ | – |
| Wide-lane (WL) | $L_W=\frac{f_1L_1-f_2L_2}{f_1-f_2}$, $N_W=N_1-N_2$ | $\lambda_W=c/(f_1-f_2)$ |
| Narrow-lane (NL) | $P_N=\frac{f_1P_1+f_2P_2}{f_1+f_2}$ | $\lambda_N=c/(f_1+f_2)$ |
| Melbourne–Wübbena (MW) | $L_W-P_N=\lambda_WN_W+$ biases | $\lambda_W$ |

The ionosphere in $L_W$ and in $P_N$ is $+\frac{f_1}{f_2}I_1$ in both, so it cancels in MW, together with geometry, clocks and troposphere.

Noise for equal and independent errors $\sigma$ in metres: $n=\sqrt{a^2+b^2}$ for $aL_1+bL_2$.

**Values (wavelengths published in [S2] Table 4.1 for GPS and Galileo; factors derived):**

| Pair | $\alpha$ | $\beta$ | $n_{IF}$ | $\lambda_W$ (m) | $n_{WL}$ | $\lambda_N$ (m) | $n_{NL}$ | MW noise, 0.3 m code (cycle) |
|---|---|---|---|---|---|---|---|---|
| L1/L2 | 2.5457 | −1.5457 | 2.978 | 0.8619 | 5.742 | 0.1070 | 0.713 | 0.248 |
| L1/L5, E1/E5a, B1C/B2a | 2.2606 | −1.2606 | 2.588 | 0.7514 | 4.928 | 0.1089 | 0.714 | 0.285 |
| L2/L5 | 12.2553 | −11.2553 | 16.640 | 5.8610 | 33.242 | 0.1247 | 0.707 | 0.036 |
| E1/E5b | 2.4220 | −1.4220 | 2.809 | 0.8140 | 5.389 | 0.1077 | 0.713 | 0.263 |
| E5b/E5a | 19.9199 | −18.9199 | 27.473 | 9.7684 | 54.923 | 0.1258 | 0.707 | 0.022 |
| B1I/B3I | 2.9437 | −1.9437 | 3.527 | 1.0247 | 6.875 | 0.1059 | 0.711 | 0.208 |

**Numerical care.** Take $\alpha,\beta$ from the integer frequency multiples (154, 120, 115 × 10.23 MHz) to avoid rounding. Form combinations from observed-minus-computed values, not from full ranges.

**Example (derived).** $N_1$ = 5, $N_2$ = 3, no errors, L1/L2: $L_1$ = 0.951 468 m, $L_2$ = 0.732 631 m. $L_C$ = 2.545 728 × 0.951 468 − 1.545 728 × 0.732 631 = 1.289 732 m. From the formula: $\lambda_N(5+\frac{0.861918}{0.244210}\times2)$ = 0.106 953 × 12.058 82 = 1.289 73 m.

**Sources.** [S2] §4.1. Second witness: gLAB, RTKLIB.

## E.2 Three frequencies

**Purpose.** Faster wide-lane fixing, [S2] §6.3.1.2. For $f_1>f_2>f_3$ with $f_2,f_3$ close:

| Data sheet | |
|---|---|
| In | $P,L$ on three frequencies |
| Out | wide-lanes and their ambiguities |
| Constants | frequencies |
| Accuracy, limits | fixing in one epoch for the extra wide-lane |
| Numerical care | use one tracking code per frequency |
| Sources, terms | [S2]; the rest derived |

1. Extra-wide lane: $N_{EW}=\operatorname{nint}\big[(L_{W,23}-P_{N,23})/\lambda_{EW}\big]$; one epoch is enough.
2. Wide lane: from the now unambiguous $L_{W,23}-\lambda_{EW}N_{EW}$ and $L_{W,12}$: $N_W=\operatorname{nint}\big[(L_{W,12}-L_{W,23}+\lambda_{EW}N_{EW}-\delta_I)/\lambda_W\big]$, with $\delta_I=(f_1/f_2-f_1^2/(f_2f_3))I_1$ the difference of the two ionospheric terms.
3. $N_1$: by LAMBDA, or on short lines $N_1=\operatorname{nint}\big[(L_1-L_2-\lambda_2N_W)/(\lambda_1-\lambda_2)\big]$.

General combination of phases in cycles $\varphi=\sum j_i\varphi_i$: frequency $\sum j_if_i$, wavelength $c/\sum j_if_i$, integer ambiguity $\sum j_iN_i$, ionosphere factor relative to $I_1$: $f_1^2\sum(j_i/f_i)\big/\sum j_if_i$ (as an advance).

In a processor that puts all frequencies into LAMBDA, these steps are done by the decorrelation itself; they stay useful for slip detection and long lines.

**Example (derived).** GPS L1, L2, L5, $I_1$ = 2 m: $\delta_I$ = (1.283 333 − 1.718 551) × 2 = −0.870 435 m, about one wide-lane cycle: step 2 needs an ionosphere estimate good to 0.9 m in double difference. (Derivation: the ionospheric part of $L_{W,ij}$ is $+I_1f_1^2/(f_if_j)$.)

## E.3 Single, double and triple differences and their covariance

**Purpose.** Removes clocks and hardware delays; makes ambiguities integer.

| Data sheet | |
|---|---|
| In | zero-difference values and sigmas |
| Out | differences and full covariance matrix |
| Constants | none |
| Accuracy, limits | none: exact algebra |
| Numerical care | never treat double differences as independent |
| Sources, terms | [S3], [S8] |

**Formulas.** For $m$ satellites, base $b$, rover $r$, reference satellite 1:
$$\Delta L^s=L^s_r-L^s_b,\qquad\nabla\Delta L^{s1}=\Delta L^s-\Delta L^1=\mathbf D\,\Delta\mathbf L,\qquad\mathbf D=[-\mathbf 1_{m-1}\ \ \mathbf I_{m-1}]$$
The single difference removes $dT^s$ and $\delta^s$. The double difference removes $dt_r$ and $\delta_r$ too, for signals of the same frequency and type:
$$\nabla\Delta L^{s1}_i=\nabla\Delta\rho+\nabla\Delta T-\gamma_i\nabla\Delta I_1+\lambda_i\nabla\Delta N_i+\epsilon$$

**Covariance.** With $\sigma^2_{s}=\sigma^2_{r,s}+\sigma^2_{b,s}$ and $\mathbf S=\operatorname{diag}(\sigma_1^2,\dots,\sigma_m^2)$: $\ Q_{DD}=\mathbf D\mathbf S\mathbf D^T$, that is $\sigma_s^2+\sigma_1^2$ on the diagonal and $\sigma_1^2$ everywhere else. With equal zero-difference variance $\sigma^2$:
$$Q_{DD}=2\sigma^2\begin{bmatrix}2&1&\cdots\\1&2&\\\vdots&&\ddots\end{bmatrix},\qquad Q_{DD}^{-1}=\frac1{2\sigma^2}\Big(\mathbf I-\tfrac1m\mathbf 1\mathbf 1^T\Big)$$
General inverse without a matrix inversion, $w_s=1/\sigma_s^2$, $W=\sum_{s=1}^mw_s$: $\ (Q_{DD}^{-1})_{jk}=w_j\delta_{jk}-w_jw_k/W$.

**Triple difference** between epochs $t_1,t_2$ with the same satellites: ambiguities cancel. $Q_{TD}=Q_{DD}(t_1)+Q_{DD}(t_2)$; the covariance of neighbouring triple differences is $-Q_{DD}(t_{common})$. For a series the matrix is block tridiagonal: $2Q$ on the diagonal, $-Q$ beside it (equal weights).

**Choice of reference.** It has no influence on the result if the full covariance is used. Neglecting the off-diagonal terms gives wrong weights and a wrong ambiguity covariance.

**Numerical care.** Keep single-difference ambiguities in the state and transform at the end (RTKLIB does so); then a change of reference satellite needs no special step.

**Example (derived).** $m$ = 6, $\sigma$ = 3 mm: $Q_{DD}$ has 36 mm² on the diagonal and 18 mm² elsewhere. Its inverse is (1/18) × (0.833 333 on the diagonal, −0.166 667 elsewhere) mm⁻².

**Sources.** [S3] E.7(2), (3); [S2] §6.3.1. Second witness: RTKLIB.

---

# F. Positioning models

## F.1 Single point positioning and DOP

**Purpose.** Approximate coordinates (needed to about 10 m for a baseline) and the receiver clock.

| Data sheet | |
|---|---|
| In | codes m, satellite positions m, clocks s, 4 or more satellites |
| Out | position m, ECEF; receiver clock s; DOP |
| Constants | none |
| Accuracy, limits | 1 to 5 m (single frequency code) |
| Numerical care | start at the Earth centre works; iterate to 1 mm |
| Sources, terms | [S2], [S3] |

**Formulas** ([S2] §6.1; [S3] E.6). For each satellite, $y_s=P^s-\big(\rho^s_0-c\,dT^s+T^s+I^s\big)-c\,dt_{r,0}$, row $[-\mathbf e^{sT}\ \ 1]$, plus one more column of 0/1 for each further constellation (inter-system bias).
$$\hat{\mathbf x}=(\mathbf G^T\mathbf W\mathbf G)^{-1}\mathbf G^T\mathbf W\mathbf y,\qquad\mathbf W=\operatorname{diag}(1/\sigma_s^2)$$
Start at the Earth's centre or the RINEX header; update, recompute $El$, $T$, $I$, and repeat until the position changes by less than 0.1 mm. From the Earth's centre 5 to 8 rounds are needed; leave out $T$ and $I$ in the first two.

**DOP.** $\mathbf Q=(\mathbf G^T\mathbf G)^{-1}$ with rows $[-\cos El\sin Az,\ -\cos El\cos Az,\ -\sin El,\ 1]$ in E, N, U, clock:
$$GDOP=\sqrt{q_{EE}+q_{NN}+q_{UU}+q_{tt}},\ PDOP=\sqrt{q_{EE}+q_{NN}+q_{UU}},\ HDOP=\sqrt{q_{EE}+q_{NN}},\ VDOP=\sqrt{q_{UU}},\ TDOP=\sqrt{q_{tt}}$$
From an ECEF solution rotate first: $Q_{ENU}=\mathbf R_LQ_{XYZ}\mathbf R_L^T$.

**Limits.** At least 4 satellites (plus one per extra system). The matrix is singular when all satellites lie on one cone around the receiver.

**Example (derived).** Six satellites, $(Az,El)$ in degrees: (40,70), (120,35), (200,50), (290,25), (330,60), (75,15).
Cofactors: $q_{EE}$ = 0.508 287, $q_{NN}$ = 1.117 369, $q_{UU}$ = 3.081 795, $q_{tt}$ = 1.478 759, $q_{EN}$ = 0.154 481, $q_{EU}$ = 0.352 504, $q_{Et}$ = 0.276 851, $q_{NU}$ = 0.212 087, $q_{Nt}$ = 0.194 145, $q_{Ut}$ = 2.005 860.
GDOP 2.4872, PDOP 2.1697, HDOP 1.2750, VDOP 1.7555, TDOP 1.2160.

**Second witness.** gLAB, RTKLIB.

## F.2 Static baseline: the float solution

**Purpose.** Baseline vector and real-valued ambiguities with their covariance.

| Data sheet | |
|---|---|
| In | double differences m, satellite positions, base coordinates m (good to 5 m) |
| Out | $\hat{\mathbf b}$ m, $\hat{\mathbf a}$ cycles, full covariance |
| Constants | $\sigma_L,\sigma_P$ of G.3 |
| Accuracy, limits | decimetres after minutes, millimetres after hours |
| Numerical care | $\mathbf N$ mixes m and cycles: scale to unit diagonal before the Cholesky step |
| Sources, terms | [S3] E.7, [S8]; tutorial of I.14 |

**Model.** Parameters $\mathbf b$ (3 coordinates of the rover, base held) and $\mathbf a$ (double-difference ambiguities, cycles). For epoch $k$, with $\mathbf A_k=-\mathbf D\,[\mathbf e^1_r\dots\mathbf e^m_r]^T$ and $\mathbf y$ observed minus computed:
$$\begin{bmatrix}\mathbf y_L\\\mathbf y_P\end{bmatrix}_k=\begin{bmatrix}\mathbf A_k&\lambda\mathbf I\\\mathbf A_k&\mathbf 0\end{bmatrix}\begin{bmatrix}\mathbf b\\\mathbf a\end{bmatrix},\qquad Q_k=\begin{bmatrix}\mathbf D\mathbf S_L\mathbf D^T&0\\0&\mathbf D\mathbf S_P\mathbf D^T\end{bmatrix}$$
$$\mathbf N=\sum_k\mathbf H_k^TQ_k^{-1}\mathbf H_k,\quad\mathbf u=\sum_k\mathbf H_k^TQ_k^{-1}\mathbf y_k,\quad\hat{\mathbf x}=\mathbf N^{-1}\mathbf u,\quad\mathbf N^{-1}=\begin{bmatrix}Q_{\hat b}&Q_{\hat b\hat a}\\Q_{\hat a\hat b}&Q_{\hat a}\end{bmatrix}$$
Iterate for the non-linear range: two rounds from metre-level coordinates. The base coordinates must be good to about 5 m for 1 mm in 5 km: an absolute error $\delta$ scales the line by about $\delta/r_E$ to $\delta/\rho$ (1 ppm for about 6 to 20 m).

**Example (derived).** The line PLAN to GARR of I.14, Part 2: three epochs, 5 double differences of phase and code each, unknowns $dX,dY,dZ$ (m) and five ambiguities (cycles). With the start 1 to 2 m away the first solution moves the rover by (−1.509 957, 1.162 831, −1.621 692) m, the second by less than 1 µm. The normal matrix at the solution:
$$\mathbf N=\begin{bmatrix}38615.816&2675.619&-18472.239&-7248.506&1613.291&4116.143&-97.242&5939.688\\2675.619&114835.469&-12468.895&-5144.537&-6936.075&5672.247&12516.361&-8251.673\\-18472.239&-12468.895&25410.496&6621.594&2503.779&-1081.497&-189.081&-5228.634\\-7248.506&-5144.537&6621.594&3670.817&-358.546&-314.820&-900.311&-807.374\\1613.291&-6936.075&2503.779&-358.546&1517.504&-111.397&-316.045&-280.551\\4116.143&5672.247&-1081.497&-314.820&-111.397&1331.138&-277.661&-237.038\\-97.242&12516.361&-189.081&-900.311&-316.045&-277.661&3341.525&-711.085\\5939.688&-8251.673&-5228.634&-807.374&-280.551&-237.038&-711.085&3078.329\end{bmatrix}$$
$$Q_{\hat b}=\begin{bmatrix}1074.049&258.408&498.452\\258.408&4257.723&853.654\\498.452&853.654&705.039\end{bmatrix}\ \text{mm}^2,\qquad Q_{\hat b\hat a}=\begin{bmatrix}0.000327&-0.001638&-0.004658&-0.001647&-0.001336\\0.004778&0.017305&-0.016165&-0.011930&0.011194\\0.000332&0.001654&-0.004691&-0.002920&0.001726\end{bmatrix}\ \text{m·cycle}$$
Check of the symmetry of roles: the ambiguity block of $\mathbf N$ is $\lambda^2\sum_kQ_{L,k}^{-1}$ and does not depend on the position.

**Example (published).** Two epochs 15 s apart on an 18 m line, only phase: float result 1.3 m wrong and still good enough for LAMBDA. See I.14, Part 1. A second derived example is in F.5.

## F.3 LAMBDA: decorrelation

**Purpose.** Finds the integer vector $\check{\mathbf a}=\arg\min_{\mathbf a\in\mathbb Z^n}(\hat{\mathbf a}-\mathbf a)^TQ_{\hat a}^{-1}(\hat{\mathbf a}-\mathbf a)$. Direct search is slow because the ambiguities of short sessions are strongly correlated.

| Data sheet | |
|---|---|
| In | $\hat{\mathbf a}$ cycles, $Q_{\hat a}$ cycle² |
| Out | $\mathbf Z$ (integers), $\mathbf L,\mathbf D,\hat{\mathbf z}$ |
| Constants | none |
| Accuracy, limits | exact; the search time depends on it |
| Numerical care | subtract whole cycles from $\hat{\mathbf a}$ first; test $\det\mathbf Z=\pm1$; swap only for a gain over 10⁻⁶ relative |
| Sources, terms | [S8], [S9] |

**Inputs.** $\hat{\mathbf a}$ (cycle), $Q_{\hat a}$ (cycle², symmetric, positive definite). **Outputs.** Integer $\mathbf Z$ with $|\det\mathbf Z|=1$, $\hat{\mathbf z}=\mathbf Z^T\hat{\mathbf a}$, $Q_{\hat z}=\mathbf Z^TQ_{\hat a}\mathbf Z=\mathbf L^T\mathbf D\mathbf L$.

**Step 1. Factorisation** $Q=\mathbf L^T\mathbf D\mathbf L$, $\mathbf L$ unit lower triangular. For $i=n,\dots,1$: $d_i=Q_{ii}$; $l_{ij}=Q_{ij}/d_i$ for $j\le i$; for $j<i$ and $k\le j$: $Q_{jk}\leftarrow Q_{jk}-l_{ik}l_{ij}d_i$. $d_i$ is the variance of ambiguity $i$ when $i+1..n$ are known. If any $d_i\le0$, stop: the float solution is not valid.

**Step 2. Reduction.** Start with $\mathbf Z=\mathbf I$, $j=k=n-1$. While $j\ge1$:
1. If $j\le k$: for $i=j+1..n$ apply the integer Gauss step $\mu=\operatorname{nint}(l_{ij})$; if $\mu\ne0$, $l_{pj}\leftarrow l_{pj}-\mu l_{pi}$ for $p\ge i$, and column $\mathbf Z_{\cdot j}\leftarrow\mathbf Z_{\cdot j}-\mu\mathbf Z_{\cdot i}$.
2. $\delta=d_j+l_{j+1,j}^2d_{j+1}$.
3. If $\delta<d_{j+1}$ (use $\delta+10^{-6}<d_{j+1}$): swap $j$ and $j+1$:
   - $\eta=d_j/\delta$; $\ \lambda=d_{j+1}l_{j+1,j}/\delta$; $\ d_j\leftarrow\eta\,d_{j+1}$; $\ d_{j+1}\leftarrow\delta$;
   - for $p<j$, with old values $a_0=l_{jp}$, $a_1=l_{j+1,p}$: $\ l_{jp}\leftarrow-l_{j+1,j}a_0+a_1$; $\ l_{j+1,p}\leftarrow\eta a_0+\lambda a_1$ (old $l_{j+1,j}$ on the right);
   - $l_{j+1,j}\leftarrow\lambda$; swap $l_{pj}$ and $l_{p,j+1}$ for $p>j+1$; swap columns $j,j+1$ of $\mathbf Z$; set $k=j$, $j=n-1$.
4. Else $j\leftarrow j-1$.

**MLAMBDA reduction in full** ([S9], Algorithms 2.1, 2.2, 3.1, 3.2). It gives a reduction as good as step 2 with fewer operations.

*M1. Factorisation with symmetric pivoting.* $\mathbf Z=\mathbf I$. For $k=n,n-1,\dots,1$:
1. $q=$ index of the smallest $Q_{jj}$, $1\le j\le k$. Swap rows $k,q$ and columns $k,q$ of $\mathbf Q$ (whole rows and columns, so that the parts of $\mathbf L$ already stored move along), columns $k,q$ of $\mathbf Z$, and $\hat a_k,\hat a_q$.
2. $d_k=Q_{kk}$; $l_{kj}=Q_{kj}/d_k$ for $j<k$; $Q_{ij}\leftarrow Q_{ij}-l_{ki}l_{kj}d_k$ for $i,j<k$.

*M2. Operations.*
- GAUSS$(i,j)$, $i>j$: $\mu=\operatorname{nint}(l_{ij})$. If $\mu\ne0$: $l_{pj}\leftarrow l_{pj}-\mu l_{pi}$ for $p=i..n$; $\mathbf Z_{\cdot j}\leftarrow\mathbf Z_{\cdot j}-\mu\mathbf Z_{\cdot i}$; $\hat a_j\leftarrow\hat a_j-\mu\hat a_i$.
- PERMUTE$(k)$ with $\delta$: the swap of step 2.3 above for the pair $(k,k+1)$, including columns of $\mathbf Z$ and $\hat a_k\leftrightarrow\hat a_{k+1}$.

*M3. Loop.* Set flags $c_1..c_{n+1}=1$. Repeat:
1. $best=1$, $i=$ none. For $k=1..n-1$: if $d_k<d_{k+1}$ (Criterion 1): if $c_{k+1}=1$ (Criterion 2) do GAUSS$(k+1,k)$, $\delta_{k+1}=d_k+l_{k+1,k}^2d_{k+1}$, $c_{k+1}=0$. Then if $\delta_{k+1}/d_{k+1}<best$: $best=\delta_{k+1}/d_{k+1}$, $i=k$.
2. If $i=$ none, leave the loop.
3. PERMUTE$(i)$ with $\delta_{i+1}$; set $c_i=c_{i+1}=c_{i+2}=1$.

*M4.* For $k=1..n-1$ and $i=k+1..n$: GAUSS$(i,k)$.

The loop ends because every swap lowers a $d_{k+1}$. The swap condition $\delta<d_{k+1}$ is the same as in LAMBDA; new are the choice of the pair with the largest gain, and Gauss steps only where a swap may follow. (The printed algorithm passes $\delta_{k+1}$ to PERMUTE after the loop over $k$; it must be $\delta_{i+1}$ of the chosen pair.)

**Example (published, [S9] §3.1.2).** $\mathbf D$ = (1, 999, 1001), $l_{21}$ = 0, $l_{31}=l_{32}$ = 0.04, started without pivoting. The paper states 4 permutations for the sequential LAMBDA order and 2 for the greedy choice. Our run of both procedures as written here: 4 and 2, with the same result $\mathbf D$ = (999, 384.763 223, 2.6016).

**Step by step on the matrix above (derived; the matrix is published).** $\hat{\mathbf a}$ = (5.45, 3.10, 2.97).

| Step | $\mathbf D$ | $l_{21}$, $l_{31}$, $l_{32}$ | $\hat{\mathbf a}$ |
|---|---|---|---|
| M1, pivots $q=3,2,1$ (no swap) | 0.089 858, 5.421 198, 6.288 000 | 1.065 365, 0.086 514, 0.372 137 | 5.45, 3.10, 2.97 |
| M3, pair 1: $\mu=1$, $\delta_2$ = 0.113 020, ratio 0.0208; pair 2: $\mu=0$, $\delta_3$ = 6.292, no gain. Swap 1 | 4.310 158, 0.113 020, 6.288 000 | 3.135 354, 0.372 137, −0.285 623 | 3.10, 2.35, 2.97 |
| Pair 1: order is right; pair 2: $\mu=0$, $\delta_3$ = 0.626 000, ratio 0.0996. Swap 2 | 4.310 158, 1.135 259, 0.626 000 | 1.267 668, −0.501 597, −2.869 010 | 3.10, 2.97, 2.35 |
| M4 | the same | 0.267 668, 0.367 412, 0.130 990 | −4.57, 10.02, 2.35 |

**Example (matrices published, [S8] eq. 5.56 to 5.60).**
$$Q_{\hat a}=\begin{bmatrix}6.290&5.978&0.544\\5.978&6.292&2.340\\0.544&2.340&6.288\end{bmatrix},\quad
Q_{\hat z}(\text{published})=\begin{bmatrix}0.626&0.230&0.082\\0.230&4.476&0.334\\0.082&0.334&1.146\end{bmatrix}$$
Our run: before the reduction $\mathbf D$ = (0.089 858, 5.421 198, 6.288 000), $l_{21}$ = 1.065 365, $l_{31}$ = 0.086 514, $l_{32}$ = 0.372 137. After it
$$\mathbf Z^T=\begin{bmatrix}-2&3&-1\\3&-3&1\\1&-1&0\end{bmatrix},\quad Q_{\hat z}=\begin{bmatrix}4.476&0.334&0.230\\0.334&1.146&0.082\\0.230&0.082&0.626\end{bmatrix},\quad\mathbf D=(4.310158,\ 1.135259,\ 0.626000)$$
which is the published matrix in another order. Order and sign of the rows of $\mathbf Z^T$ are free.

## F.4 LAMBDA: search and back-transformation

**Purpose.** To find the integer vector nearest to the float vector.

| Data sheet | |
|---|---|
| In | $\mathbf L,\mathbf D,\hat{\mathbf z}$, number of candidates $p$ |
| Out | $p$ best vectors, distances (no unit) |
| Constants | none |
| Accuracy, limits | exact |
| Numerical care | see the entry |
| Sources, terms | [S8], [S9] |

**Recursion.** From level $n$ down to 1, with $\bar z_n=\hat z_n$:
$$\bar z_k=\hat z_k+\sum_{i>k}(z_i-\bar z_i)\,l_{ik},\qquad dist_k=\sum_{i\ge k}\frac{(z_i-\bar z_i)^2}{d_i}$$
**Trap:** the bracket holds the *conditional* value $\bar z_i$, not the float value $\hat z_i$. With $\hat z_i$ the result looks sensible and is wrong; it failed the published tests below.

**Search with shrinking** for the best $p$ candidates ($p$ = 2): 
1. $\chi^2=\infty$, $k=n$, $z_n=\operatorname{nint}(\bar z_n)$, $step_n=\operatorname{sgn}(\bar z_n-z_n)$ (use +1 or −1, never 0).
2. $new=dist_{k+1}+(\bar z_k-z_k)^2/d_k$. If $new<\chi^2$:
   - $k>1$: go down: store $dist_k=new$, $k\leftarrow k-1$, compute $\bar z_k$, $z_k=\operatorname{nint}(\bar z_k)$, $step_k$.
   - $k=1$: store the candidate; when $p$ are stored, drop the worst and set $\chi^2$ to the largest stored distance. Then take the next integer at level 1.
3. Else: if $k=n$ stop; otherwise $k\leftarrow k+1$ and take the next integer there.
4. Next integer (zig-zag): $z_k\leftarrow z_k+step_k$; $step_k\leftarrow-step_k-\operatorname{sgn}(step_k)$.

**Details of the MLAMBDA search** ([S9] Algorithm 3.3). The order at one level is $\operatorname{nint}(\bar z)$, then alternately to both sides by growing distance: $+1,-1,+2$ or $-1,+1,-2$, by the sign of $\bar z-\operatorname{nint}(\bar z)$; $\operatorname{sgn}(0)=-1$. The first $p$ candidates come from the first visit of level 1, so $\chi^2$ is finite after $p$ steps. The sums are kept in a triangular array so that nothing is added twice: when going down from $k+1$ to $k$, $S_{k,j}=S_{k+1,j}+(z_{k+1}-\bar z_{k+1})\,l_{k+1,j}$ for $j\le k$, and $\bar z_k=\hat z_k+S_{k,k}$.

For the 3 × 3 case the candidates are found in the order $\mathbf z$ = (−5, 10, 2) with 0.218 331 and (−4, 10, 2) with 0.307 273; the search ends after 7 tests.

**Back:** $\check{\mathbf a}=\mathbf Z^{-T}\check{\mathbf z}$; round the solution of the linear system to integers.

**Numerical care.** Subtract the integer part of $\hat{\mathbf a}$ before everything and add it at the end; raw ambiguities reach 10⁹ cycles. Limit the loop count (10 000) and report a failure.

**Examples.**
- **Derived** (matrix of F.3, $\hat{\mathbf a}$ = (5.45, 3.10, 2.97)): $\hat{\mathbf z}$ = (−4.57, 10.02, 2.35). Best (5, 3, 4) with 0.218 331; second (6, 4, 4) with 0.307 273; third (4, 2, 4) with 0.593 410. Plain rounding gives (5, 3, 3), which is wrong. Ratio 1.407.
- **Published** ([S7] t_lambda.c, test 1): $\hat{\mathbf a}$ = (1 585 184.171, −6 716 599.430, 3 915 742.905, 7 627 233.455, 9 565 990.879, 989 457 273.200); $Q$: diagonal 0.227134 for 1–5 and 0.434339 for 6; off-diagonal 0.112202 among 1–5, and 0.103473 between 6 and the others. Best (…184, …599, …743, …234, …991, …273) with 3.507 984; second (…184, …600, …743, …233, …991, …273) with 3.708 456. Reproduced to 10⁻⁶; a brute-force search over 4096 vectors agrees.
- **Published**, test 2 of the same file ($n$ = 10): 1506.435 789 and 1612.811 795, reproduced to 2 × 10⁻⁵.

**Sources.** [S8] Ch. 5; [S9]; Teunissen 1995 cited there. Second witness: RTKLIB; [LAMBDA software, TU Delft](https://www.tudelft.nl/citg/over-faculteit/afdelingen/geoscience-remote-sensing/research/lambda/lambda).

## F.5 Validation and the fixed solution

**Purpose.** To decide whether the integers may be trusted, and to use them.

| Data sheet | |
|---|---|
| In | candidates, distances, float solution and covariance |
| Out | decision; fixed vector m and covariance m² |
| Constants | thresholds: ratio 3 and $P_0$ are conventions |
| Accuracy, limits | no test proves a fix; systematic errors spoil all of them |
| Numerical care | use the scaled $Q$ for the difference test |
| Sources, terms | [S3], [S8]; Verhagen et al. 2011 (author copy) |

**Fixed solution.**
$$\check{\mathbf b}=\hat{\mathbf b}-Q_{\hat b\hat a}Q_{\hat a}^{-1}(\hat{\mathbf a}-\check{\mathbf a}),\qquad Q_{\check b}=Q_{\hat b}-Q_{\hat b\hat a}Q_{\hat a}^{-1}Q_{\hat a\hat b}$$
$Q_{\check b}$ is valid only if the integers are right with near certainty.

**Success rate (bootstrapping, a lower bound for LAMBDA):**
$$P_B=\prod_{i=1}^n\Big(2\Phi\big(\tfrac1{2\sqrt{d_i}}\big)-1\Big)=\prod_i\operatorname{erf}\Big(\frac{1}{2\sqrt{2d_i}}\Big)$$
with $d_i$ **after** the reduction. $ADOP=\big(\prod d_i\big)^{1/(2n)}$ cycles; $P\approx\big(2\Phi(\frac1{2ADOP})-1\big)^n$. ADOP below 0.12 cycle goes with a rate above 99.9 % (usual statement, not confirmed).

**Ratio test.** $R=\dfrac{\|\hat{\mathbf a}-\check{\mathbf a}_2\|^2_{Q^{-1}}}{\|\hat{\mathbf a}-\check{\mathbf a}\|^2_{Q^{-1}}}\ge R_{min}$. The fixed threshold is usually 3 (RTKLIB default), from 1.5 to 3 in other programs. The test judges closeness, not correctness: with many satellites 3 is too strict, with few it is too loose. Accept only if **both** $P_B\ge0.99$ (0.999 for control work) and the ratio pass, and the fixed residuals pass G.3.

**Difference test.** Accept if $\|\hat{\mathbf a}-\check{\mathbf a}_2\|^2_{Q^{-1}}-\|\hat{\mathbf a}-\check{\mathbf a}\|^2_{Q^{-1}}\ge\delta_{min}$. It compares the likelihoods of the two best vectors: with correct $Q$, the odds of the best against the second are $\exp(\text{difference}/2)$, so 13.8 stands for 1000 : 1 (derived from the normal density). It depends on the right scale of $Q$; the ratio does not.

**Fixed failure rate.** The threshold of the ratio is chosen from $1-P_B$ and $n$, so that wrong fixes happen with a set rate, for example 0.1 %. The method is from Teunissen and Verhagen; the critical values are tables made by simulation and are part of the TU Delft software. We found no open table: not confirmed. The published criticism is clear: a constant threshold is "ad hoc", because it takes no account of the strength of the model ([Verhagen, Teunissen, van der Marel, Li 2011](https://gnss.curtin.edu.au/wp-content/uploads/sites/21/2016/04/Verhagen2011GNSS.pdf), section 2).

**Partial ambiguity resolution, as steps** (success rate criterion, Teunissen et al. 1999, as described in the paper just named):
1. Reduce: $\hat{\mathbf z},\mathbf L,\mathbf D$. Choose $P_0$, for example 0.999.
2. $P=1$. For $k=n,n-1,\dots$: $P\leftarrow P\cdot\operatorname{erf}\big(1/\sqrt{8d_k}\big)$; stop at the first $k$ with $P<P_0$. The subset is $S=\{k+1..n\}$. The order from $n$ down is right because $d_k$ is the variance *given* $k+1..n$.
3. If $S$ is empty, keep the float solution.
4. Search (F.4) with the lower right block of $\mathbf L$, $\mathbf D$ and $\hat{\mathbf z}_S$. Apply the ratio or difference test to the subset.
5. If it fails, take the smallest index out of $S$ and repeat step 4.
6. Update the rest with $\check{\mathbf z}_S$: $\ \mathbf x\leftarrow\hat{\mathbf x}-Q_{xz_S}Q_{z_S}^{-1}(\hat{\mathbf z}_S-\check{\mathbf z}_S)$ and $Q_x\leftarrow Q_x-Q_{xz_S}Q_{z_S}^{-1}Q_{z_Sx}$, where $\mathbf x$ holds $\mathbf b$ and the other $\hat{\mathbf z}$, and $Q_{\hat b\hat z}=Q_{\hat b\hat a}\mathbf Z$.
7. Report the number of fixed ambiguities. The solution is "partly fixed".

**Example of partial fixing (derived).** $Q$ of F.3 divided by 40, $\hat{\mathbf a}$ = (5.12, 3.05, 3.96), $P_0$ = 0.99. $\mathbf D$ = (0.107754, 0.028381, 0.015650), $\hat{\mathbf z}$ = (−5.0500, 10.1700, 2.0700). Factors for $k$ = 3, 2, 1: 0.999936, 0.997002, 0.872288; products 0.999936, 0.996938, 0.869617. So $S$ = {2, 3}. $\check{\mathbf z}_S$ = (10, 2), distances 1.22449 and 25.12524, ratio 20.52. The free one moves from −5.0500 to −5.1188, and its variance falls from 0.111900 to 0.107754.

**Example (derived): a complete small baseline.** L1 code and phase, two epochs 20 min apart, satellites in E, N, U geometry; base at the origin; reference satellite 1; $\sigma_L$ = 3 mm, $\sigma_P$ = 0.3 m per zero difference. True vector (1.234, −2.345, 0.567) m, true ambiguities (3, −7, 12, 5, −4). Satellites $(Az,El)$: epoch 1 as in F.1; epoch 2 (43,78), (118,41), (207,53), (287,29), (322,57), (80,22).

| | sat 2−1 | 3−1 | 4−1 | 5−1 | 6−1 |
|---|---|---|---|---|---|
| Phase, epoch 1 (m) | −1.3993 | −2.7226 | 4.0119 | 1.9729 | −1.2824 |
| Code, epoch 1 (m) | −1.761 | −1.540 | 2.048 | 0.753 | −0.412 |
| Phase, epoch 2 (m) | −1.0819 | −2.3312 | 4.0125 | 2.2696 | −1.3491 |
| Code, epoch 2 (m) | −1.832 | −0.750 | 1.650 | 1.618 | −0.809 |

First row of $\mathbf A_1$: (−0.489 56, 0.671 579, 0.366 116).

- Float: $\hat{\mathbf b}$ = (1.2581, −2.3455, 0.5758) m, $\sigma$ = (85.4, 36.9, 70.4) mm; $\hat{\mathbf a}$ = (3.051, −7.060, 11.845, 4.933, −3.932); variances (0.121 69, 0.052 94, 0.142 54, 0.038 33, 0.263 59) cycle².
- Reduced: $\mathbf D$ = (0.015 44, 0.012 04, 0.008 71, 0.010 96, 0.006 36); $P_B$ = 0.999 936.
- Best (3, −7, 12, 5, −4), distance 0.231 42; second 61.045; ratio 263.8.
- Fixed: $\check{\mathbf b}$ = (1.233 61, −2.344 83, 0.567 93) m; $\sigma$ = (2.15, 3.41, 5.65) mm; covariance EE 4.629, NN 11.602, UU 31.893, EN 1.685, EU 3.319, NU 2.576 mm². Errors against the truth: (−0.4, +0.2, +0.9) mm.

**Sources.** [S3] E.7(5); [S8]. Second witness: RTKLIB.

## F.6 Kalman filter, information and square-root forms, smoothing

**Purpose.** Sequential estimation: long static sessions with changing atmosphere, kinematic lines, RTK, PPP.

| Data sheet | |
|---|---|
| In | state, covariance, observations with covariance |
| Out | updated state and covariance |
| Constants | process noise: C.8, I.7 |
| Accuracy, limits | equal to the batch solution when $\mathbf Q=0$ |
| Numerical care | Joseph form or square-root form; keep the matrix symmetric |
| Sources, terms | standard formulas; [S3] in part |

**Filter** ([S3] eq. E.7.1 to E.7.5):
$$\hat{\mathbf x}^-_k=\mathbf F\hat{\mathbf x}_{k-1},\ \ \mathbf P^-_k=\mathbf F\mathbf P_{k-1}\mathbf F^T+\mathbf Q;\quad\mathbf K=\mathbf P^-\mathbf H^T(\mathbf H\mathbf P^-\mathbf H^T+\mathbf R)^{-1};\quad\hat{\mathbf x}=\hat{\mathbf x}^-+\mathbf K(\mathbf y-h(\hat{\mathbf x}^-))$$
$$\mathbf P=(\mathbf I-\mathbf K\mathbf H)\mathbf P^-(\mathbf I-\mathbf K\mathbf H)^T+\mathbf K\mathbf R\mathbf K^T\quad\text{(Joseph form, stays symmetric)}$$
**Information form.** $\mathbf\Lambda=\mathbf P^{-1}$, $\boldsymbol\eta=\mathbf\Lambda\hat{\mathbf x}$: $\ \mathbf\Lambda=\mathbf\Lambda^-+\mathbf H^T\mathbf R^{-1}\mathbf H$, $\ \boldsymbol\eta=\boldsymbol\eta^-+\mathbf H^T\mathbf R^{-1}\mathbf y$. An unknown start is $\mathbf\Lambda=0$. It equals the batch normal equations of F.2 when $\mathbf Q=0$.

**Square-root information (SRIF).** With $\mathbf P^{-1}=\mathbf S^T\mathbf S$, $\mathbf s=\mathbf S\hat{\mathbf x}$ and observations scaled to unit variance, an orthogonal (Householder) transformation gives
$$\mathbf T\begin{bmatrix}\mathbf S^-&\mathbf s^-\\\mathbf H&\mathbf y\end{bmatrix}=\begin{bmatrix}\mathbf S&\mathbf s\\0&\mathbf r\end{bmatrix},\qquad\hat{\mathbf x}=\mathbf S^{-1}\mathbf s$$
and $\mathbf r^T\mathbf r$ adds to the weighted sum of squares. It has twice the effective precision.

**Fixed-interval smoother (RTS)**, backwards from the last epoch:
$$\mathbf C_k=\mathbf P_k\mathbf F^T(\mathbf P^-_{k+1})^{-1},\ \ \hat{\mathbf x}^s_k=\hat{\mathbf x}_k+\mathbf C_k(\hat{\mathbf x}^s_{k+1}-\hat{\mathbf x}^-_{k+1}),\ \ \mathbf P^s_k=\mathbf P_k+\mathbf C_k(\mathbf P^s_{k+1}-\mathbf P^-_{k+1})\mathbf C_k^T$$
**Forward–backward combination:** $\mathbf P=(\mathbf P_f^{-1}+\mathbf P_b^{-1})^{-1}$, $\hat{\mathbf x}=\mathbf P(\mathbf P_f^{-1}\hat{\mathbf x}_f+\mathbf P_b^{-1}\hat{\mathbf x}_b)$, where one of the two must be the *predicted* state, so that no observation counts twice.

**Example (derived).** Scalar random walk, $Q$ = 0.01, $R$ = 0.04, $x_0$ = 0, $P_0$ = 100 (prediction for the first epoch), $y$ = 1.2, 0.9, 1.1.

| $k$ | $P^-$ | $K$ | $\hat x$ | $P$ | $\hat x^s$ | $P^s$ |
|---|---|---|---|---|---|---|
| 1 | 100 | 0.999 600 160 | 1.199 520 192 | 0.039 984 006 | 1.082 883 670 | 0.017 842 970 |
| 2 | 0.049 984 006 | 0.555 476 561 | 1.033 143 746 | 0.022 219 062 | 1.053 712 876 | 0.015 383 101 |
| 3 | 0.032 219 062 | 0.446 129 614 | 1.062 970 301 | 0.017 845 185 | 1.062 970 301 | 0.017 845 185 |

**Sources.** [S3] E.7(1); [S2] §6.1.2. The SRIF and RTS formulas are standard (Bierman; Rauch, Tung, Striebel) and were not read in an open source: "Not confirmed". Second witness: RTKLIB, Ginan.

## F.7 Kinematic and RTK

**Purpose.** To position a moving rover against a base.

| Data sheet | |
|---|---|
| In | as F.2, epoch by epoch; base data with their age |
| Out | rover position per epoch, m |
| Constants | process noise of the motion |
| Accuracy, limits | 1 cm + 1 ppm horizontally is the usual claim of receiver makers (common practice, no source cited) |
| Numerical care | start the ambiguities again after every loss of lock |
| Sources, terms | [S3] E.7 |

**State** ([S3] eq. E.7.7): rover position, velocity, single-difference ambiguities of each frequency; on long lines also $ZWD$ and gradients of both ends and one vertical ionosphere per satellite (eq. E.7.25).
**Transition:** $\mathbf r\leftarrow\mathbf r+\mathbf v\tau$; everything else constant. Velocity noise $\mathbf Q_v=\mathbf R_L^T\operatorname{diag}(\sigma_{ve}^2\tau,\sigma_{vn}^2\tau,\sigma_{vu}^2\tau)\mathbf R_L$. Without dynamics, reset the position each epoch to the code solution with variance 10⁴ m². Static: no noise on the position.
**Fixing:** transform to double differences with $\mathbf G$, then F.3 to F.5. *Fix and hold*: feed the fixed integers back as observations with $\sigma$ = 0.001 cycle. It lowers noise but keeps a wrong fix alive; do not use it for control work.
**Slip:** reset the ambiguity state and its variance.
**Moving base:** base position from F.1; optional length constraint $y=|\mathbf r_r-\mathbf r_b|$, row $(\mathbf r_r-\mathbf r_b)^T/|\cdot|$.

**Example (derived).** $\tau$ = 1 s, $\sigma_v$ = 1 m/s/√s, start $\sigma_r$ = 0.01 m, $\sigma_v$ = 0.1 m/s, one axis: predicted $P_{rr}$ = 0.0001 + 0.01 = 0.0101 m², $P_{rv}$ = 0.01, $P_{vv}$ = 1.01 m²/s².

**Usual tuning** (defaults of [S3], chapter 3.5, options "Statistics"):

| Setting | Default |
|---|---|
| Code/phase error ratio | 100 |
| Phase error, constant and $1/\sin El$ part | 3 mm, 3 mm |
| Phase error per 10 km of baseline | 0 |
| Doppler error | 1 Hz |
| Acceleration noise, horizontal and vertical | 1 and 0.1 m/s²/√s |
| Ambiguity noise | 10⁻⁴ cycle/√s |
| Vertical ionosphere noise per 10 km | 10⁻³ m/√s |
| Zenith troposphere noise | 10⁻⁴ m/√s |
| Satellite clock stability | 5 × 10⁻¹² s/s |

**Second witness.** RTKLIB.

## F.8 Network RTK, in outline

**Purpose.** To explain what a network correction service does.

| Data sheet | |
|---|---|
| In | observations of three or more reference stations |
| Out | corrections at the rover, m |
| Constants | none |
| Accuracy, limits | outline: not enough to write a server |
| Numerical care | needs integer ambiguities between the stations first |
| Sources, terms | general knowledge: not confirmed |

**VRS:** the service interpolates the corrections to the user's place and sends observations of a virtual base: $L_V=L_A+(\rho_V-\rho_A)+\delta_{int}$. **MAC:** full observations of a master and ambiguity-levelled correction differences for auxiliaries, split into dispersive and non-dispersive parts; the rover interpolates. **FKP:** the service sends gradients:
$$\delta r_0=6.37\,\big[N_0(\phi-\phi_R)+E_0(\lambda-\lambda_R)\cos\phi_R\big],\qquad\delta r_I=6.37\,H\,\big[N_I(\phi-\phi_R)+E_I(\lambda-\lambda_R)\cos\phi_R\big],\ H=1+16(0.53-El/\pi)^3$$
with gradients in ppm, differences in rad, results in m; then $\delta L_1=\delta r_0-(120/154)\delta r_I$ and $\delta L_2=\delta r_0-(154/120)\delta r_I$. **Not confirmed** from an open source.

**Example (derived).** Reference stations at $(\Delta E,\Delta N)$ = (30, 0) and (0, 40) km from the master with corrections 24 mm and −20 mm: $a$ = 0.8 mm/km, $b$ = −0.5 mm/km. At the user (10, 10) km: 8 − 5 = 3 mm.

Interpolation at the user: plane fit $\delta(\Delta E,\Delta N)=a\Delta E+b\Delta N$ by least squares over the reference stations.

A vector to a virtual base has no physical mark at its base end. In a network it must be entered as a vector to the real master station, or as an observed position.

## F.9 Precise point positioning

**Purpose.** To position one receiver without a base.

| Data sheet | |
|---|---|
| In | code and phase of two frequencies, precise orbits and clocks, all of B to D |
| Out | position m in the frame of the orbits |
| Constants | none |
| Accuracy, limits | 1 cm after hours; 30 min and more to converge |
| Numerical care | a missing correction goes fully into the position |
| Sources, terms | [S2], [S3] |

**Model** ([S2] §6.2; [S3] E.8), ionosphere-free, with precise orbits and clocks:
$$P_C=\rho+c\,dt_r-c\,dT^s+m_hZHD+m_wZWD,\qquad L_C=P_C\text{ model}+B_C+\lambda_N\omega$$
Row: $[-\mathbf e^T,\ 1,\ m_w,\ m_w\cot El\cos Az,\ m_w\cot El\sin Az,\ (0..1..0)]$. All corrections of groups B to D are needed in full: relativity, wind-up, Shapiro, tides, both antennas.
**Estimated:** position, clock (white noise), one bias per further system, $ZWD$ (random walk), gradients, one $B_C$ per satellite arc.
**Convergence:** 20 to 60 min to 10 cm, some hours to 1 cm. Daily static solutions reach a few mm horizontally.
**PPP-AR:** the satellite phase biases come from a product (OSB, FCB or integer clocks). Fix $N_W$ from MW between satellites, then $N_1=(B_C/\lambda_N)-\frac{\lambda_W}{\lambda_2}N_W$ by LAMBDA. **PPP-RTK** adds local ionosphere and troposphere corrections; convergence falls to seconds.

The solution is in the frame and epoch of the orbits; see H.

**Example (derived).** $\hat B_C$ (between satellites, biases removed) = 1.302 m, $N_W$ = 2, L1/L2: 1.302/0.106 953 − 3.529 412 × 2 = 12.173 53 − 7.058 82 = 5.114 70, so $N_1$ = 5 and the fixed $B_C$ is 1.289 73 m.

**Second witness.** RTKLIB, gLAB, [Ginan](https://github.com/GeoscienceAustralia/ginan) (Apache-2.0 according to its project page; not checked today), PRIDE PPP-AR.

---

# G. Quality control

## G.1 Cycle slip detection

**Purpose.** A missed slip of one cycle spoils a static line by centimetres.

| Data sheet | |
|---|---|
| In | phase and code per receiver and arc |
| Out | list of slips: epoch, satellite, cycles |
| Constants | thresholds in the entry |
| Accuracy, limits | GF alone misses (77,60); MW alone misses (n,n) |
| Numerical care | reset the mean after each slip |
| Sources, terms | [S2], [S3] |

**Geometry-free test** ([S2] §4.3.1.1). $L_I=L_1-L_2$ per satellite and receiver. Fit a second-degree polynomial to the last $N_I$ = 10 values, predict, and flag if
$$|L_I(k)-p(t_k)|>a_0-a_1e^{-\Delta t/T_0},\qquad a_1=a_0/2,\ T_0=60\ \text{s},\ a_0\approx\tfrac32(\lambda_2-\lambda_1)=0.081\ \text{m (our choice for L1/L2)}$$
Flag also after a gap over 60 s. **Blind spot:** $(\Delta N_1,\Delta N_2)$ = (9,7) gives 3.2 mm; (77,60) gives exactly zero.

**Melbourne–Wübbena test** ([S2] §4.3.1.2). $B_W=L_W-P_N$; running mean and variance over the arc:
$$m_k=m_{k-1}+\frac{B_k-m_{k-1}}{k},\qquad S_k^2=S_{k-1}^2+\frac{(B_k-m_{k-1})^2-S_{k-1}^2}{k},\qquad S_0=\lambda_W/2$$
Flag if $|B_k-m_{k-1}|>4\,S_{k-1}$, with a lower limit of about 0.8 m for the threshold and a window of at most 300 s. **Blind spot:** equal slips on both frequencies. The two tests together see all but rare pairs.

**Doppler test.** $|\varphi_k-\varphi_{k-1}+\tfrac12(D_k+D_{k-1})\Delta t|>$ 0.5 to 5 cycles, depending on $\Delta t$ and the oscillator. Take the median over satellites off first, which removes clock jumps.

**Triple-difference test** (best for baselines). With coordinates known to a few decimetres, $\nabla\Delta L(t_k)-\nabla\Delta L(t_{k-1})-[\text{computed}]$ is near zero; a slip shows as $\lambda_i\times$ an integer. On short lines a limit of 0.05 to 0.07 m finds every slip on L1.

**Repair.** Solve $\Delta N_W=\operatorname{nint}(\Delta B_W/\lambda_W)$ and $\Delta N_1=\operatorname{nint}\big[(\Delta L_I-\lambda_2\Delta N_W)/(\lambda_1-\lambda_2)\big]$, $\Delta N_2=\Delta N_1-\Delta N_W$. If either value is more than 0.2 from an integer, start a new ambiguity instead. A new ambiguity is always safe; a wrong repair is not.

**Example (derived).** L1/L2, a jump $\Delta B_W$ = 0.87 m and $\Delta L_I$ = 0.1905 m: $\Delta N_W$ = nint(1.009) = 1; $(0.1905-0.244\,210)/(-0.053\,917)$ = 0.996, so $\Delta N_1$ = 1, $\Delta N_2$ = 0.

**Second witness.** gLAB, RTKLIB (LLI and geometry-free jump over 0.05 m).

## G.2 Multipath indicators

**Purpose.** To see code multipath and noise per satellite.

| Data sheet | |
|---|---|
| In | $P_1$ or $P_2$, $L_1,L_2$, m |
| Out | $MP_1,MP_2$, m |
| Constants | frequencies |
| Accuracy, limits | one constant per arc is unknown |
| Numerical care | take the mean off per arc, not per day |
| Sources, terms | derived from E.1 |

$$MP_1=P_1-\Big(1+\frac{2}{\gamma-1}\Big)L_1+\frac{2}{\gamma-1}L_2,\qquad MP_2=P_2-\frac{2\gamma}{\gamma-1}L_1+\Big(\frac{2\gamma}{\gamma-1}-1\Big)L_2,\quad\gamma=\frac{f_1^2}{f_2^2}$$
Geometry, clocks, troposphere and first-order ionosphere cancel. A constant from the ambiguities remains: take off the mean of each arc between slips and report the RMS. L1/L2: $\gamma$ = 1.646 944, $2/(\gamma-1)$ = 3.091 457. A good geodetic site has 0.2 to 0.5 m.

Check: ionosphere in $MP_1$: $I_1[1+(1+a)-a\gamma]$ with $a=2/(\gamma-1)$ equals $I_1[2-2]=0$.

**Example (derived).** $P_1$ = 100.80, $L_1$ = 100.00, $L_2$ = 99.75 m: $MP_1$ = 100.80 − 409.1457 + 308.3727 = 0.0271 m.

## G.3 Weights, residual tests and RAIM

**Purpose.** To weight observations and to find wrong ones.

| Data sheet | |
|---|---|
| In | $El$ or S/N, residuals and covariance |
| Out | $\sigma$ m; test values |
| Constants | critical values of the normal and χ² tables |
| Accuracy, limits | tests assume normal errors without correlation in time |
| Numerical care | test one observation at a time, the largest first |
| Sources, terms | [S3]; the rest standard statistics |

**Weights** for a zero-difference phase or code, common forms:
$$\sigma^2=a^2+\frac{b^2}{\sin^2El}\ (a=b=3\ \text{mm phase, code 100 times}),\quad\sigma=a+b\,e^{-El/c}\ [S2\ 6.25],\quad\sigma^2=C\cdot10^{-(C/N_0)/10}$$
For the last (SIGMA-ε) model, $C$ is about 0.224 m²Hz for L1 phase and depends on the receiver: **not confirmed**. RTKLIB multiplies GLONASS sigmas by 1.5 [S3 eq. E.6.24].

**Global test.** $T=\mathbf v^TQ^{-1}\mathbf v$ (a-priori variance 1) against $\chi^2_{1-\alpha}(n-u)$; $\hat\sigma_0^2=T/(n-u)$ is the reference variance.

**Local test (Baarda).** $Q_v=Q-\mathbf H(\mathbf H^TQ^{-1}\mathbf H)^{-1}\mathbf H^T$. For uncorrelated data $w_i=v_i/\sqrt{(Q_v)_{ii}}$. For correlated data such as double differences use $w_i=\dfrac{\mathbf c_i^TQ^{-1}\mathbf v}{\sqrt{\mathbf c_i^TQ^{-1}Q_vQ^{-1}\mathbf c_i}}$, with $\mathbf c_i$ the unit vector of observation $i$. Remove the largest $|w|>3.29$ ($\alpha$ = 0.001), solve again, repeat; at most one at a time. See the M3 document for the theory.

**RAIM** for point positions: the global test needs 5 satellites, exclusion needs 6 (plus one per extra system). RTKLIB removes satellites one by one and keeps the set with the smallest normalised sum. Slope for the protection level: $\sqrt{S_{Ei}^2+S_{Ni}^2}/\sqrt{(Q_v)_{ii}/\sigma_i^2}$, with $\mathbf S=(\mathbf G^T\mathbf W\mathbf G)^{-1}\mathbf G^T\mathbf W$.

**Example (derived).** Geometry of F.1, $\sigma$ = 2 m, prefit residuals (0.8, −1.1, 0.5, 0.9, −0.4, 25.0) m, so satellite 6 has a fault. $T$ = 33.198 against $\chi^2_{0.999}(2)$ = 13.816: rejected. $w$ = (0.136, −5.697, 5.742, −3.980, −0.193, 5.730). Satellites 3 and 6 are nearly tied: with a redundancy of 2 the fault **cannot** be placed with confidence. This is the normal state of a weak geometry, and the reason to report "fault detected, not identified".

**Sources.** [S3] E.6(5); [S2] §6.1.1.

## G.4 Realism of baseline covariances

**Purpose.** Formal baseline sigmas are too small, because epoch-to-epoch correlation (multipath, atmosphere) is not modelled. With 1 s data the formal sigma falls with $1/\sqrt n$; the real error does not.

| Data sheet | |
|---|---|
| In | formal covariance, session length, repeated vectors |
| Out | scale factor |
| Constants | correlation time, estimated from the data |
| Accuracy, limits | a factor of 2 stays open |
| Numerical care | scale the covariance, not the coordinates |
| Sources, terms | derived; [Eckl et al. 2001](https://www.ngs.noaa.gov/CORS/Articles/Time_v_Distance.pdf) for the check |

**Ways to scale**, from best to simplest:
1. **From repeats and loops.** With $m$ repeated components, difference $d$ and formal sigma $\sigma_d$: $k^2=\frac1m\sum(d/\sigma_d)^2$. Multiply all covariances by $k^2$.
2. **Variance component estimation** in the network adjustment (M3 document), one factor per receiver type or session length.
3. **Thinning.** Compute the covariance as if the data had an interval equal to the correlation time, 30 s to several minutes: $k^2=\Delta t_{corr}/\Delta t$ for $\Delta t<\Delta t_{corr}$.
4. **Fixed factor.** Factors of 3 to 10 on sigma are commonly met (**not confirmed**).

Then add the centring and height errors: $Q'=k^2Q+\mathbf R_L^T\operatorname{diag}(\sigma_c^2,\sigma_c^2,\sigma_h^2)\mathbf R_L$ for each end (usually 1 to 2 mm), and a length part, for example $(0.1\text{ to }0.5\ \text{ppm}\cdot B)^2$.

**Example (derived).** Formal sigmas of F.5 (2.15, 3.41, 5.65) mm, $k$ = 3, centring 1.5 mm and height 2 mm at both ends: E: $\sqrt{41.67+4.5}$ = 6.79 mm; N: $\sqrt{104.41+4.5}$ = 10.44 mm; U: $\sqrt{287.04+8}$ = 17.18 mm.

---

# H. From a GNSS solution to a survey coordinate

## H.1 Frame and epoch of each product

**Purpose.** A coordinate without frame and epoch is not a survey coordinate. A computed vector is in the frame of the **orbits** and at the epoch of the **observations**.

| Data sheet | |
|---|---|
| In | name of the orbit or correction source, date |
| Out | frame and epoch of the result |
| Constants | none |
| Accuracy, limits | realisations of a frame differ by mm to cm |
| Numerical care | write frame *and* epoch in every result |
| Sources, terms | [S4], IGS and NGS pages linked in the entry |

| Product | Frame | Source |
|---|---|---|
| GPS broadcast | WGS 84 (G2296), aligned to ITRF2020; used by NGA since 2024-01-07 | [NGS frame list](https://geodesy.noaa.gov/FGCS/BlueBook/pdf/Annex_N.pdf), code 41; [IGSMAIL-8444](https://lists.igs.org/pipermail/igsmail/2024/008440.html) (read before its robots.txt was seen) |
| IGS orbits and clocks, name `IGc20` | IGc20, "an update of IGS20" in the words of the IGS clock file. Found in line 1 of the IGS rapid SP3 of 2026-10-12; NRCan's PPP service uses it since 2026-01-11. The day IGS changed from IGb20 was not found; the NGS code list read here has no code for it | `docs/research/formats/02-gnss.md`, SP3 and RINEX clock |
| IGS orbits and clocks from 2025-02-02, until `IGc20` | IGb20, aligned to ITRF2020-u2023 at epoch 2015.0 | same list, code 42 |
| IGS 2022-11-27 to 2025-02-01 | IGS20 | code 40 |
| IGS 2020-05-17 to 2022-11-26 | IGb14 (ITRF2014) | code 37 |
| IGS 2017-01-29 to 2020-05-16 | IGS14 | code 33 |
| GLONASS broadcast | PZ-90.11 | not confirmed today |
| Galileo broadcast | GTRF, aligned to ITRF | current realisation not confirmed |
| BeiDou broadcast | BDCS / CGCS2000 | current realisation not confirmed |
| RTK or CORS network service | the frame **and epoch of the base coordinates**, whatever the orbits are | ask the operator |

Read the frame name from line 1 of the SP3 file, not from the date. A name that is not in the table must stop the transformation, not fall back to a neighbour.

**Rules for a baseline processor.**
1. Bring the base coordinates to the orbit frame at the observation epoch: $\mathbf X(t)=\mathbf X(t_0)+\mathbf V(t-t_0)$, then the 14-parameter transformation if the frames differ (formulas: M1 document).
2. Compute the vector there and store frame and epoch with it.
3. Move the **vector** to the target frame: $\Delta\mathbf X'=(1+s)\mathbf R\,\Delta\mathbf X+(\mathbf V_r-\mathbf V_b)(t'-t)$. Translations cancel. Rotations and scale matter: 1 mas turns a line of 100 km by 0.5 mm. The sign of the rotations in $\mathbf R$ depends on the publisher: NGS (HTDP) gives them in the coordinate frame form, IERS and ITRF in the position vector form, with opposite signs; matrices in `01-geodesy.md` D.2.

**Example (derived).** 1 mas = 4.848 137E-9 rad; × 100 000 m = 0.485 mm. ITRF to NAD 83 has rotations of the order of 25 mas, so about 12 mm on 100 km: the vector **must** be transformed (the exact parameters are in M1).

## H.2 To NAD 83(2011) epoch 2010.0 and the 2022 frames

**Purpose.** To send the reader to the frame formulas of document M1.

| Data sheet | |
|---|---|
| In | ITRF2020 or IGS20 position m, epoch |
| Out | NAD 83(2011) epoch 2010.0 |
| Constants | see M1 |
| Accuracy, limits | the 2022 frames: see M1 for their state |
| Numerical care | transform the coordinates, or the vector by rule 3 of H.1 with rotation, scale and velocities; never carry a vector over unchanged |
| Sources, terms | M1 document of this project |

**Steps today.** (1) Position in the current ITRF/IGS frame at the epoch of observation. (2) To NAD 83(2011) at the same epoch by the 14-parameter transformation of NGS. (3) From the observation epoch to 2010.0 with the velocity model in HTDP. OPUS uses this route, but transforms the *vectors* and recomputes the point from the NAD 83 coordinates of the CORS, so that the result fits the surrounding network ([OPUS](https://geodesy.noaa.gov/OPUS/about.jsp)).

**2022 frames.** NATRF2022, PATRF2022, CATRF2022 and MATRF2022 are plate-fixed frames tied to ITRF2020 by an Euler pole rotation of each plate. NGS and NRCan publish that rotation with opposite signs, and the equation printed by NGS does not fit its own table: use `01-geodesy.md` D.1. On the read date they are published as **beta** and are not the official reference system of the United States: see [NGS New Datums](https://geodesy.noaa.gov/datums/newdatums/index.shtml) and a [2026 notice of the test period](https://iowadot.gov/announcement/2026-10-08/natfr2022-beta-testing). Program frame and epoch as data, not as constants. Formulas and parameters: M1 document.

## H.3 What OPUS and OPUS-Projects do

**Purpose.** To compare our results with those of NGS.

| Data sheet | |
|---|---|
| In | RINEX file, antenna, height |
| Out | coordinates, peak-to-peak, m |
| Constants | $1.6926=3/\sqrt\pi$ |
| Accuracy, limits | see the entry |
| Numerical care | peak-to-peak is not a sigma |
| Sources, terms | NGS pages, US government |

**OPUS static** (2 to 48 h; [OPUS](https://geodesy.noaa.gov/OPUS/about.jsp)): dual-frequency file; software PAGES; three independent single baselines, each to one CORS, from ionosphere-free double differences; the answer is the **mean** of the three. **OPUS rapid static** (15 min to 2 h): software RSGPS. NGS uses its own CORS coordinates at the epoch of the data.

**Peak-to-peak.** For every component $c$ of the three results: $P2P_c=\max(c_1,c_2,c_3)-\min(c_1,c_2,c_3)$. It includes errors of the CORS coordinates. For three normal values the expected range is $1.6926\,\sigma$ ($3/\sqrt\pi$), so
$$\hat\sigma_{single}=P2P/1.6926,\qquad\hat\sigma_{mean}=\hat\sigma_{single}/\sqrt3$$
**Limits named by NGS:** peak-to-peak below 5 cm. Usual companions (from NGS teaching material, not repeated on the page read): over 90 % of observations used, over 50 % of ambiguities fixed, overall RMS below 3 cm.

**OPUS-Projects** ([User Guide v2.0](https://www.ngs.noaa.gov/OPUS-Projects/user_guide/section11.html), US government; the [program page](https://geodesy.noaa.gov/OPUS-Projects/OpusProjects.shtml) itself shows only the user interface). What the guide says:
- Session processing computes the baselines with PAGES, produces a covariance matrix with the *correlations between baselines*, and ends with a minimally constrained adjustment tied to the NSRS at the hubs (section 11).
- A **hub** is a mark that is preferred as an end of baselines. Every other mark gets one direct baseline to its nearest hub. Only marks observed at the same time can be joined (section 11).
- The hub lies in the centre, at most 100 km from the user marks. 4 to 5 CORS within 250 km control the project ([section 8.2](https://www.ngs.noaa.gov/OPUS-Projects/user_guide/section8.2.html)).
- One **distant CORS**, 375 to 800 km away, is added to separate the wet zenith delay of the marks from the heights. It is not held fixed (section 8.2).

This hub design is the model for I.10. The distant station is a rule worth copying: on a short line the two $ZWD$ are nearly inseparable (C.8). How PAGES weights, fixes and models the troposphere inside is not in the pages read: not confirmed.

**Example (derived).** Ellipsoidal heights 1600.012, 1600.031, 1600.019 m: mean 1600.020 67 m, $P2P$ = 0.019 m, $\hat\sigma_{single}$ = 11.2 mm, $\hat\sigma_{mean}$ = 6.5 mm.

## H.4 Mission planning

**Purpose.** Finds when a site has enough satellites with good geometry, behind its own obstructions.

| Data sheet | |
|---|---|
| In | almanac or broadcast orbit, site, mask, time |
| Out | satellite count, DOP by time |
| Constants | as B.1 |
| Accuracy, limits | almanac: some km, enough for the plan |
| Numerical care | rise and set: step 5 min or less |
| Sources, terms | as B.1 |

**Almanac.** Orbit values per satellite: $e$, $t_{oa}$, $\delta i$, $\dot\Omega$, $\sqrt A$, $\Omega_0$, $\omega$, $M_0$, and the week. The position uses B.1 with all missing terms zero and $i=0.30\ \text{semicircle}+\delta i$ ([S1] §20.3.3.5.2.1). In YUMA files $i$ is the full inclination in radians; in SEM files it is $\delta i$ in semicircles relative to 0.30.

**Steps.** For each time (every 5 or 10 min) and satellite:
1. $\mathbf r^s$ from the almanac; no light time is needed.
2. $Az,El$ by 0.4.
3. Mask: the obstruction diagram is a list $(Az_j,El_j)$ sorted by azimuth. Interpolate linearly, with wrap at 360°: $El_{mask}(Az)=El_j+(El_{j+1}-El_j)\frac{Az-Az_j}{Az_{j+1}-Az_j}$. Visible if $El>\max(El_{mask},El_{cutoff})$ and healthy.
4. DOP by F.1 with the visible satellites, one clock column per constellation.
5. For a **baseline** use only the satellites visible at both ends.

An obstruction of height $\Delta h$ at distance $d$ has $El=\arctan(\Delta h/d)$, with $\Delta h$ above the antenna.

**Quality of a planned session.** Compute the predicted covariance of the baseline from F.2 with assumed sigmas, and $P_B$ from F.5. This needs no data and says more than PDOP. Usual rules: PDOP below 6, at least 5 satellites (not confirmed; the 2022-era multi-constellation sky makes both easy).

**Accuracy.** An almanac some weeks old is good to a few kilometres: far below 0.1° in direction.

**Example (derived).** $e$ = 0.01, $\delta i$ = 0.02 rad, $\dot\Omega$ = −8E-9 rad/s, $\sqrt A$ = 5153.7, $\Omega_0$ = 1.0, $\omega$ = 0.5, $M_0$ = −1.0 rad, $t_{oa}$ = 405 504 s, $t$ = 410 400 s. $E$ = −0.288 757 658; $\Phi$ = 0.208 380 942; $r$ = 26 306 013.980 m; $i$ = 0.962 477 796; $\Omega_k$ = −28.926 879 730 rad; $\mathbf r^s$ = (−22 337 522.206, 13 156 664.613, 4 465 831.330) m. Site $\phi$ = 40°, $\lambda$ = 140° E, $h$ = 100 m: (−3 748 090.151, 3 145 021.064, 4 078 049.851) m; $Az$ = 161.768 946°, $El$ = 49.624 900°, distance 21 117 536.910 m. A tree 14 m above the antenna at 10 m in that direction has $El$ = 54.46°: the satellite is hidden.

**Second witness.** RTKLIB (RTKPLOT), GNSSTk for almanac files (its site refused our request, so its licence was not checked).

---

# I. The static baseline processor, end to end

This section puts the entries in program order. Each step has a test, so that the program can be built and proven step by step. Base $b$, rover $r$.

## I.1 Read and check the inputs

**Purpose.** To stop bad input before it spoils a solution.

| Data sheet | |
|---|---|
| In | two RINEX files, orbits, antenna file, field heights |
| Out | one checked session, or a list of faults |
| Constants | none |
| Accuracy, limits | finds formal faults only |
| Numerical care | compare names of antennas as 20 characters with the dome |
| Sources, terms | A.3 to A.5 |

| Input | Check | Stop or warn |
|---|---|---|
| Two observation files (A.3) | common time over 5 min; same or matching signals; time system | stop without overlap |
| Orbits (A.4, A.5) | cover the session with 5 epochs of SP3 before and after; frame name | warn when broadcast is used on lines over 100 km |
| Antenna type and radome (D.4) | in the ANTEX file | warn; never replace silently |
| Antenna height | type of height (vertical to ARP, slant), units | warn below 0 or above 5 m |
| Approximate coordinates | recompute both by F.1; compare with the header | warn over 100 m |
| Base coordinates | frame, epoch; difference to F.1 | warn over 10 m |
| Movement | epoch flags 2 to 5 | split the file |

**Example (derived).** File A runs 08:00:00 to 09:10:00 at 15 s, file B 08:20:00 to 09:30:00 at 5 s: common time 50 min, common interval 15 s, 201 common epochs. The slant height 1.500 m to the edge of an antenna of radius 0.150 m, entered as a vertical height, would be wrong by $1.500-\sqrt{1.500^2-0.150^2}$ = 7.5 mm.

**Test.** Read a file, write it again, compare. Count epochs, satellites and gaps.

## I.2 Signals, GLONASS and inter-system biases

| Data sheet | |
|---|---|
| In | signals of both receivers, receiver types and firmware |
| Out | list of signals; $\kappa_{rb}$ m per channel; reference satellite per system |
| Constants | bias tables in the entry |
| Accuracy, limits | see the entry |
| Numerical care | sum up: sign rule in the entry |
| Sources, terms | papers named in the entry: CC BY-NC (Wanninger 2012), CC BY (Paziewski 2015); [S3] |

**Choice.** For each constellation choose two (or three) frequencies seen by both receivers, and one tracking code per frequency. Equal codes at both ends are best. L1C/A–L2W against L1C/A–L2C is allowed: after the RINEX phase alignment (A.3) the phases match, while the codes keep a bias that only disturbs MW.

**One reference satellite per constellation** (loose combination). All inter-system biases then cancel. With few satellites one reference for signals of the *same* frequency (L1/E1/B1C, L5/E5a/B2a) is possible (tight combination), but only with a known or estimated inter-system bias $d^{AB}$ per receiver pair:
$$\nabla\Delta L^{s1}=\nabla\Delta\rho+\dots+\lambda\nabla\Delta N^{s1}+d^{AB},\qquad s\in B,\ 1\in A$$
Its whole cycles go into the ambiguities; only the fraction must be known. It is zero for equal receiver types (table below).

**GLONASS FDMA.** Each satellite has its own wavelength, so
$$\nabla\Delta L^{s1}=\nabla\Delta\rho+\dots+\lambda^s\nabla\Delta N^{s1}+(\lambda^s-\lambda^1)\Delta N^1_{rb}+\kappa_{rb}\,(k^s-k^1)$$
- The third term needs the *single-difference* ambiguity $\Delta N^1$ of the reference satellite. Take it from code minus phase: an error of 5 cycles gives 5 × 13 × 0.066 mm = 4 mm at worst.
- $\kappa_{rb}=\kappa_r-\kappa_b$ is the inter-frequency phase bias, metres per channel.

**Sign convention.** $\kappa$ is a term of the *observation equation*: $\Delta L^k=\Delta\rho+c\,\Delta t_{GLO}+k\,\kappa_{rb}+\lambda^k\Delta N^k+\dots$ (Wanninger 2012, eq. 2, written there with a delay per channel $\Delta h$ in seconds, $\kappa=c\,\Delta h$). So the observation is corrected by **subtracting** $k\,\kappa$. The same rule holds in Bias-SINEX: *true = observed − bias* ([format 1.00](https://files.igs.org/pub/data/format/sinex_bias_100.pdf) (read before its robots.txt was seen), eq. 3). Only differences between receivers can be observed; the tables set Javad and Topcon to zero.

**What is known about $\kappa$.** 133 receivers of 9 makes, EUREF and IGS stations, week 1599 ([Wanninger 2012, J. Geodesy 86:139](https://acc.igs.org/biases/glonass-phase-biases_jog11.pdf) (read before its robots.txt was seen)):
- It is linear in $k$. The values of L1 and L2 are similar in metres. So the ionosphere-free combination has a similar value.
- Receivers of one type agree closely, with exceptions (one Leica of 44 stood out; it had an antenna not made for GLONASS).
- It is stable over 1.5 years, without a visible temperature effect. A restart may change some types by about 2 mm.
- Between makes it reaches 5 cm per channel, 73 cm over the whole band.

| Make | cm per channel, 2012 paper (Table 2) | cm per channel, zero baselines, [IGS Workshop 2017, Macleod et al., slide 12](https://files.igs.org/pub/resource/pubs/workshop/2017/W2017-PY03-03%20-%20Macleod.pdf) (read before its robots.txt was seen) |
|---|---|---|
| Trimble | −0.7 | −0.41 |
| Javad, JPS | 0.0 | −0.01 |
| Topcon (TPS) | 0.0 | 0.10 |
| Ashtech (old) | 0.0 | — |
| Ashtech (new) | 0.4 | — |
| Leica | 2.3 | — |
| NovAtel | 2.3 | 2.46 |
| Septentrio | 4.9 | **0.00** |

**Trap.** The Septentrio value changed from 4.9 to 0.0 between the two sources. The slide does not say why; a correction inside newer firmware is our reading (not confirmed). So the table must be keyed by receiver type **and firmware** (RINEX `REC # / TYPE / VERS`; official type names in the IGS file [rcvr_ant.tab](https://files.igs.org/pub/station/general/rcvr_ant.tab) (read before its robots.txt was seen)), and must serve as a start value only.

**A likely cause (derived).** An offset $\tau$ between the code and phase time inside the receiver gives a phase error $c\,\tau\,(f^k-f^0)/f^0$, which is linear in $k$ and equal in metres on both bands. For 4.9 cm per channel $\tau$ = 465 ns. [Sleewaegen et al. 2012](https://www.insidegnss.com/auto/mayjune12-Sleewaegen.pdf) name the signal processing as the cause; that page refused our request, so only a search extract was seen.

**Code biases.** GLONASS code also has a bias per channel. It is not linear and belongs to the single receiver and antenna ([Reußner and Wanninger 2011](https://tu-dresden.de/die_tu_dresden/fakultaeten/fakultaet_forst_geo_und_hydrowissenschaften/fachrichtung_geowissenschaften/gi/gg/veroeffentlichungen/ION%200712.pdf)). Therefore MW must not be used to fix GLONASS wide-lanes; use the phase wide-lane. The Bernese software estimates one code bias per satellite and receiver ([DOCU52](https://www.bernese.unibe.ch/docs/DOCU52.pdf) §14.4.1).

**Procedure with estimation of $\kappa$** (Wanninger 2012, section 2, in steps):
1. Apply the start value from the table: $\kappa_{rb}^0=\kappa_r-\kappa_b$. Without a value for the type and firmware, leave GLONASS float.
2. Use single differences per satellite, or the double differences above with $\Delta N^1$ from the code.
3. In the float solution do **not** estimate $\kappa$: it cannot be separated from the ambiguities. The matrix is singular.
4. Fix at least one more GLONASS ambiguity, best with the smallest $|k^s-k^1|$, because the error of the start value grows with this difference.
5. Now add $\kappa_{rb}$ as one unknown per band. Its partial derivative is $(k^s-k^1)$. Solve, and fix the others.
6. Check: $|\hat\kappa-\kappa^0|$ should be some millimetres. A set of integers shifted by $m\,(k^s-k^1)$ gives nearly the same fit with $\kappa$ changed by $m\lambda$ = 187 mm per channel (derived), so only the start value tells the two apart.

**What open and scientific programs do.**

| Program | Treatment |
|---|---|
| RTKLIB 2.4.2 ([manual](https://github.com/tomojitakasu/RTKLIB/blob/master/doc/manual_2.4.2.pdf), GLONASS ambiguity options) | OFF: float. ON: fix, meant for equal receiver types. Auto-calibration: estimates a linear term |
| RTKLIB-EX ([rtkpos.c](https://github.com/rtklibexplorer/RTKLIB/blob/main/src/rtkpos.c), BSD 2-clause) | Auto-calibration: one state per band, partial $(f^s-f^1)$ divided by the channel step. Fix-and-hold: after a held fix of the other systems, the *fraction* of each GLONASS ambiguity is moved, with a gain, to a bias per satellite |
| Bernese 5.2 (DOCU52 §2.3.7) | Uses the single-difference bias term of our equation; says that it destroys the integer nature |
| TU Dresden Wa1 | The procedure above |

**Galileo, BeiDou and QZSS against GPS.** The phase bias $d^{AB}$ on a shared frequency, zero baselines:

| Receivers | L1/E1 phase, cycles | L1/E1 code, m | Source |
|---|---|---|---|
| Javad ALPHA – Javad ALPHA (equal type) | 0.00 | −0.05 | [Paziewski and Wielgosz 2015](https://link.springer.com/content/pdf/10.1007/s00190-014-0763-3.pdf), Table 1, CC BY |
| Javad ALPHA – Leica GR25 | −0.50 | −16.9 | same |
| Trimble NetR9 – Septentrio PolaRxS | 0.20 | −1.6 | same, Table 2 |
| Javad DELTA – Trimble NetR9 | −0.22 | 2.5 | same, Table 2 |
| Leica GR10 – Trimble NetR9 | −0.70 | 18.2 | same, Table 3 |
| Septentrio – NovAtel, Trimble, Javad | 0.0 | — | Macleod 2017, slides 15 and 16; also E5a/L5 |
| Septentrio – Topcon | 0.5 | — | same, L1/E1 |

Signs are for the pair in the order of the paper. In the 2015 paper the bias was stable for more than a year and equal types gave zero. Trimble – Septentrio was 0.2 cycles in 2014 and 0.0 in 2017, so here too the firmware matters. **Rule:** one reference satellite per constellation is always safe and is our default.

**Still open.** (a) No official list of $\kappa$ by firmware was found, and no IGS product of receiver phase biases for GLONASS: the Bias-SINEX products hold satellite and station *code* biases and satellite phase biases. (b) No values for low-cost receivers were found. (c) RTCM message 1230 carries GLONASS code-phase biases of a base station; its text must be bought and was not read.

**Example 1 (derived).** NovAtel (2.3) against Trimble (−0.7): $\kappa_{rb}$ = 3.0 cm. Channels 5 and −4: 27 cm, more than one wavelength. Without the correction no fix is possible.

**Example 2 (derived): the estimation.** Reference $k^1$ = −4, $\Delta N^1$ = 1234, L1, all geometry removed. True $\kappa$ = 28.7 mm.

| $k^s$ | $\lambda^s$, m | $\nabla\Delta L$, m | minus $(\lambda^s-\lambda^1)\Delta N^1$, m | ambiguity with $\kappa^0$ = 0 | with $\kappa^0$ = 30 mm |
|---|---|---|---|---|---|
| 5 | 0.186808 | −1.7789 | −1.0494 | −5.617 | −7.063 |
| 1 | 0.187071 | 1.9825 | 2.3883 | 12.767 | 11.965 |

With $\kappa^0$ = 0 both would round to wrong integers. With the table value the integers are −7 and 12. Then $\hat\kappa=\sum(k^s-k^1)\,r^s/\sum(k^s-k^1)^2$ = 28.7 mm, where $r^s$ is the reduced phase minus $\lambda^sN^s$.

**Test.** GPS only, then each constellation alone, then all: the vectors must agree within their covariances.

## I.3 Epoch matching, mask, satellite positions

**Purpose.** To compute both receivers at the same epochs with the right satellite positions.

| Data sheet | |
|---|---|
| In | time tags s, codes m, orbits |
| Out | satellite positions per receiver, m; list of used satellites |
| Constants | 0.3 |
| Accuracy, limits | 0.1 mm |
| Numerical care | one common position for both receivers is a fault |
| Sources, terms | B.6 |

1. Match time tags within half the smaller interval, at most 5 ms; with different rates use the common multiples.
2. Compute B.6 **separately for each receiver** with its own $P$ and clock. The clocks differ by up to 1 ms, in which a satellite range changes by up to 0.8 m.
3. Keep the receiver clock error below 1 µs (F.1), or use step 1 of B.6, which does not need it.
4. Mask: 10° for the position (GLONASS and long lines 10 to 15°), 5° to 7° only with estimated troposphere and elevation weights.
5. Drop unhealthy satellites, and satellites with an SP3 gap.

**Example (derived), data of I.14, epoch 0.** Rover codes give travel times $P/c$ of 67.485 ms (satellite 1) and 70.137 ms (satellite 2); base codes give 67.520 and 70.193 ms, longer by the clock difference of 35 µs and the geometry. When the satellite position of the base is used for the rover too, the rover ranges change by +3.3, +21.4, +10.4, +16.5, +17.4 and −4.3 mm (satellites 1 to 6), and the double differences to satellite 1 by +18.1, +7.0, +13.1, +14.1 and −7.6 mm. This is the fault that rule 2 forbids. The published case is the 7 m line IND1 to IND2 of the tutorial in I.14: with a rover clock off by up to 1 ms the ambiguities could not be fixed (ratios 1.61, 1.10, 1.37); with ranges computed per receiver the ratio was 2.26 and the vector right to 12 mm.

**Test.** B.1 to B.9 examples. Zero baseline: identical satellite positions to 1 mm.

## I.4 Corrections in order, with their sizes

**Purpose.** To apply every correction once, with the right sign.

| Data sheet | |
|---|---|
| In | all models of B to D |
| Out | computed range per receiver, satellite, frequency, m |
| Constants | as in the entries |
| Accuracy, limits | table in the entry |
| Numerical care | log each term on its own; compare with the size column |
| Sources, terms | entries named in the table; Bernese manual (free to read, copyright AIUB) |

The computed range for one receiver, satellite and frequency:
$$\hat L=\underbrace{|\mathbf R_3(\omega_e\tau)\mathbf r^s-\mathbf r_r|}_{1,2}-\underbrace{c\,dT^s}_{3}+\underbrace{T}_{4}\mp\underbrace{I_i}_{5}+\underbrace{\delta\rho_{r,i}}_{6}+\underbrace{\delta\rho^s_i}_{7}+\underbrace{\lambda_i\omega}_{8},\qquad\mathbf r_r=\mathbf r_{mark}+\Delta\mathbf r_{tide}\ (9)$$

| # | Correction | Entry | Size, one receiver | What is left in the vector when it is missing | May be dropped |
|---|---|---|---|---|---|
| 1 | Transmission time | B.6 | to 60 m | about 13 mm/km (satellite 270 m wrong) | never |
| 2 | Earth rotation | B.6 | to 30 m | the vector turns by 5.6E-6 rad: 5.6 mm/km | never |
| 3 | Satellite clock with relativity | B.4 | to 300 km; 13 m | cancels in the difference; needed for the transmission time (1 ms = 4 m of orbit, 0.2 mm/km) | relativity: yes, in double differences |
| 4 | Troposphere | C.6, C.7 | 2.3 m zenith, 13 m at 10° | about 0.27 mm of zenith delay per metre of height difference, times about 3 in height | never, unless both ends are at the same height and under 1 km |
| 5 | Ionosphere | C.1, E.1 | 1 to 50 m | 1 to 10 ppm, mostly scale | under 10 km in calm conditions (sources in I.7) |
| 6 | Receiver antenna | D.4 | 50 to 160 mm, plus 20 mm | centimetres in height for mixed types | only for equal types, equal orientation, short lines |
| 7 | Satellite antenna | B.7 | 1 to 3 m (precise orbits) | 0.1 mm/km | with broadcast orbits: must be left out |
| 8 | Wind-up | B.8 | to 1 cycle | under 1 mm below 100 km | yes, below some hundred km |
| 9 | Solid tide | D.1 | to 0.4 m | up to 0.07 mm/km, 7 mm at 100 km | not above 10 km. [S3] says below 500 km, which is too generous: see D.1 |
| 10 | Ocean loading | D.3 | to 5 cm | under 5 mm below 100 km | inland |
| 11 | Pole tide, Shapiro | D.3, B.6 | 25 mm; 20 mm | below 0.1 mm at 100 km | yes |
| – | Orbit error | B.1, B.5 | 1 m broadcast; 25 mm IGS | 0.05 mm/km; 0.001 mm/km | broadcast orbits: under 100 km [S3]; NGS-58 asks for precise orbits always |

The numbers of the fifth column are **derived** estimates: orbit-like errors as $\delta/\rho$ with $\rho$ = 20 000 km (published form: Bauersima's rule, Bernese §2.2, with 25 000 km: 2.5 m gives 0.1 ppm); rotation as $\omega_e\tau$ = 7.292E-5 × 0.0763 = 5.6E-6; the height rule as 2.277 mm/hPa × 0.12 hPa/m.

**Example (derived), data of I.14, epoch 0, satellite 3 ($El$ = 28.35°).** Terms 1 and 2 at the base: the distance without Earth rotation is 22 931 957.887 m, with it 22 931 935.195 m (−22.692 m). Term 4: 4.8378 m at the base and 4.6464 m at the rover, which is 314 m higher; satellite 1 has 2.3213 and 2.2293 m. The double difference 3−1 of the troposphere is (4.6464 − 4.8378) − (2.2293 − 2.3213) = −0.0994 m, half a cycle of L1: why the published night session in I.14 fixed wrong integers without this term.

**Test.** Switch each correction off, one at a time, on a 50 km line. The change must have the size of the table. This finds sign errors: a wrong sign doubles the effect.

## I.5 Cycle slips and outliers

**Purpose.** To give each unbroken phase arc its own ambiguity.

| Data sheet | |
|---|---|
| In | phases m, codes m |
| Out | list of arcs; slips; removed data |
| Constants | limits in the entry |
| Accuracy, limits | half cycles can stay hidden for minutes |
| Numerical care | repair only when the integer is certain, else start a new ambiguity |
| Sources, terms | G.1; limits are our choice |

Per receiver: LLI flag, gap over 60 s, geometry-free and MW tests (G.1). Then per baseline: triple differences with the code or triple-difference solution, with limits of 0.07 m + 2 ppm. Then after the float solution: any normalised phase residual over 3.29, or a residual series that steps by a multiple of $\lambda$ (or $\lambda/2$), starts a new ambiguity.

Drop arcs shorter than 5 min or 10 epochs; they carry an ambiguity but little geometry.

**Triple-difference solution** as a robust start: observations $\nabla\Delta L(t_k)-\nabla\Delta L(t_{k-1})$, design $\mathbf A_k-\mathbf A_{k-1}$, no ambiguities; reject over $4\hat\sigma$ (median-based $\hat\sigma=1.4826\,\text{MAD}$), repeat. It gives decimetres in an hour, enough to find slips.

**Example (derived).** I.14, Part 2: a slip of one cycle at satellite 5 found with a triple-difference residual of 0.1912 m (1.005 cycles) and repaired; without the repair $\mathbf v^TQ^{-1}\mathbf v$ rises from 13.13 to 390.55 with 22 degrees of freedom ($\chi^2_{0.999}$ = 48.27).

**Test.** Add slips of (1,0), (0,1), (1,1), (9,7), (77,60) cycles to clean data at known epochs. All must be found; (9,7) by MW, (1,1) by the geometry-free or triple-difference test.

## I.6 Reference satellite, design matrix, weights

**Purpose.** To build the equations of one epoch.

| Data sheet | |
|---|---|
| In | corrected ranges, unit vectors, sigmas |
| Out | $\mathbf H_k,\mathbf y_k,Q_k$ |
| Constants | $\sigma_L,\sigma_P$ of G.3 |
| Accuracy, limits | as E.3 |
| Numerical care | same satellite order in all matrices |
| Sources, terms | E.3, F.2 |

**Reference.** Per constellation and epoch, the satellite with the highest elevation among those without a slip; change it only when it sets below 30° or is lost. With single-difference ambiguities in the state (E.3) a change needs no action. With double-difference ambiguities transform: new reference $q$: $\ \nabla\Delta N^{sq}=\nabla\Delta N^{s1}-\nabla\Delta N^{q1}$, $\ \nabla\Delta N^{1q}=-\nabla\Delta N^{q1}$, as an integer matrix $\mathbf T$ applied to $\hat{\mathbf a}$ and $\mathbf TQ\mathbf T^T$.

**Design row** for satellite $s$, frequency $i$: $-(\mathbf e^s_r-\mathbf e^1_r)^T$ for the rover; $m_{w,r}^s-m_{w,r}^1$ for its $ZWD$, minus the same for the base; $\mp\gamma_i$ for $\nabla\Delta I_1$; $\lambda_i$ for the ambiguity.

**Weights.** Zero-difference $\sigma$ from G.3, 3 mm phase and 0.3 m code at the zenith; $\mathbf S$ and $\mathbf D$ of E.3. No correlation between frequencies, between code and phase, or in time; the last point is repaired by G.4.

**Accumulation.** Add $\mathbf H^TQ^{-1}\mathbf H$ per epoch. Eliminate a finished ambiguity $a$ from the normal equations at once: $\mathbf N_{xx}\leftarrow\mathbf N_{xx}-\mathbf N_{xa}\mathbf N_{aa}^{-1}\mathbf N_{ax}$, $\mathbf u_x\leftarrow\mathbf u_x-\mathbf N_{xa}\mathbf N_{aa}^{-1}\mathbf u_a$; keep the eliminated blocks if it is to be fixed later.

**Example (derived).** I.14, Part 2, prints $\mathbf A_0$ and $\mathbf D\mathbf S\mathbf D^T$ of the first epoch. Check of one element: satellites 1 and 2 have $1/\sin^2El$ summed over both receivers of 2.0419 and 2.9228; the diagonal is their sum 4.9647, every off-diagonal element 2.0419.

**Test.** Change the reference satellite: the float vector must not change by more than 0.01 mm.

## I.7 Float solution

**Purpose.** To solve vector and real ambiguities with the parameters that the length asks for.

| Data sheet | |
|---|---|
| In | all epochs |
| Out | float vector m, ambiguities, covariance, residuals |
| Constants | limits in the table |
| Accuracy, limits | see the table |
| Numerical care | iterate until the vector moves less than 0.1 mm |
| Sources, terms | sources in the entry: NGS (US government), Bernese and GAMIT manuals (free to read) |

**Batch:** F.2. **Sequential:** F.6 with $\mathbf Q=0$ for position and ambiguities. Both must give the same answer to 0.01 mm: a strong test.

**Extra parameters by length:**

| Length | Observations | Ionosphere | Troposphere |
|---|---|---|---|
| under 10 km | L1 + L2 (+L5) separately | **fixed**: $\nabla\Delta I=0$ | model only; estimate one relative $ZWD$ when the height difference is over about 100 m |
| 10 to 50 km | separately | **weighted** | relative $ZWD$ of the rover |
| 50 to 100 km and more | IF, or separately | **float** | $ZWD$ at both ends, or the rover's only with the base value from a model; gradients over 4 h |

**Where the limits come from.** No source gives a sharp limit: the ionosphere of the day decides. The published values:

| Decision | Published limit | Source |
|---|---|---|
| L1 and L2 separate, ionosphere fixed to zero | under 10 km | [S3] §E.7 (short baseline model); [NGS-58](https://geodesy.noaa.gov/PUBS_LIB/NGS-58.pdf) processing rule 5: under 10 km the L1 fixed solution "may be the best choice" |
| | "less than a few kilometers"; the limit must be found by trying both | [GAMIT manual, observations](https://geoweb.mit.edu/gg/docs/10.71/intro/gnss/obs.html) |
| | shorter than 20 km, direct L1/L2 fixing | [Bernese 5.2 manual](https://www.bernese.unibe.ch/docs/DOCU52.pdf), processing example, option `V_BL_L12` |
| Separate frequencies no longer give good float ambiguities without an ionosphere model | longer than about 10 km | Bernese §8.3.4.2 |
| Ionosphere parameter per satellite and epoch, tied to zero with a few decimetres | up to 500 km | Bernese §8.3.4.2 |
| Ionosphere-free final solution | above a few km (GAMIT); above 30 km ([NGS real-time guidelines](https://geodesy.noaa.gov/PUBS_LIB/UserGuidelinesForSingleBaseRealTimeGNSSPositioningv.3.1APR2014-1.pdf), seen in a search extract) | as named |
| Phase-only wide-lane (L5), then narrow lane | up to about 100 km (§8.4), 200 km (`V_BL_L53`) | Bernese |
| Fixing L1 and L2 together with weighted ionosphere (QIF) | up to 1000 to 2000 km | Bernese §8.5, Table 8.1; `V_BL_QIF` |
| Code wide-lane (MW), then narrow lane | up to 6000 km | Bernese Table 8.1; `V_BL_AMB` |
| Fixed integers demanded | all lines; partly fixed or float allowed over 40 km | NGS-58 rule 5 and note 4 |
| Relative troposphere estimated | over 15 km, or with "large" height differences | NGS-58 rule 5 |
| | medium lines from 2 to 4 h | Bernese Table 8.1 |
| Precise orbits | always (NGS-58 rule 2); over 100 km ([S3]) | as named |

So our bands are a choice inside the published ranges: 10 km (range: a few km to 20 km), 50 km for the change to a free ionosphere (range: a few km to 500 km). **The 50 km and the 100 m of height difference are our own choice.** The size of the 100 m rule is in C.6: up to 4.5 mm of zenith delay in summer. The 4 h for gradients is common practice; GAMIT's default is two gradient parameters per day and direction. The program must let the user change every limit, and must write the used model in the report.

**Session length by baseline length** (NGS-58, note 1, for 2 cm ellipsoid heights, two days): 30 min under 10 km, 1 h from 10 to 15 km. Bernese Table 8.1: 1 to 5 min only under 5 to 10 km (rapid static), over 1 h without precise code on short lines, over 8 h on long lines.

**Ionosphere weighted.** One parameter $\nabla\Delta I_1^s$ per epoch and satellite, with a pseudo-observation of 0 (or the value of C.4) and single-difference sigma $\sigma_{\Delta I}=\kappa B$, $\kappa\approx$ 1 to 2 mm/km (our choice; in calm conditions Bernese §13 gives a scale error of 0.10 ppm per TECU for L1, so 1 mm/km for 10 TECU). $\sigma=0$ gives the fixed model, $\sigma=\infty$ the float model, which equals the IF combination for the vector. As a filter state use a random walk; RTKLIB's default is 1 mm/√s per 10 km.

**Troposphere.** $ZHD$ at both ends from C.6 with the *same* source for both; $ZWD$ as a random walk, RTKLIB default 0.1 mm/√s (6 mm/√h). Constrain to $0.1\pm0.1$ m.

**Examples.** Published: the 18 m and 15 km lines of I.14, Part 1. Derived: I.14, Part 2, and the normal matrix in F.2.

**Test.** On a 5 km line fixed, weighted and float models must agree within their sigmas, and the float model must have the largest sigma.

## I.8 Ambiguity resolution

**Purpose.** To choose, find and check the integers.

| Data sheet | |
|---|---|
| In | float ambiguities and covariance |
| Out | integers, success rate, ratio, decision |
| Constants | thresholds in the entry |
| Accuracy, limits | a wrong set can pass: see test 9 of I.12 |
| Numerical care | wide-lane first on long lines |
| Sources, terms | F.3 to F.5; Bernese manual Table 8.1 |

**Short lines:** all $\nabla\Delta N_1,\nabla\Delta N_2$ (and $N_5$) of all constellations together in F.3 to F.5.

**Long lines:**
1. $N_W$ per satellite pair and arc: mean of the double-difference MW over the arc. Round if $|\bar N_W-\operatorname{nint}|<0.25$ and $\sigma_{mean}<0.1$ cycle. With three frequencies start with E.2.
2. Float IF solution: $\nabla\Delta B_C$.
3. $\hat N_1=\nabla\Delta B_C/\lambda_N-\frac{\lambda_W}{\lambda_2}N_W$, covariance $Q_{B_C}/\lambda_N^2$; LAMBDA on all $\hat N_1$ whose wide lane is fixed.
4. Put the integers back: $\nabla\Delta B_C=\lambda_N(N_1+\frac{\lambda_W}{\lambda_2}N_W)$ as known.

**Bootstrapped rounding probability** for one value: $P=\operatorname{erf}\big(1/(2\sqrt2\,\sigma)\big)$.

**Which method for which length** (Bernese Table 8.1): short, under 20 to 40 km and over 1 h: L1 and L2 directly. Under 5 to 10 km and 1 to 5 min: search on L1 and L2, no troposphere estimate. Medium, under 100 to 200 km: phase wide-lane, then narrow lane. Up to 6000 km with good code: MW wide-lane, then narrow lane. The two thresholds of step 1 (0.25 and 0.1 cycle) are our choice. GAMIT's defaults for the narrow lane are 0.15 cycle for the deviation and 0.15 cycle for the sigma ([sestbl.](https://geoweb.mit.edu/gg/docs/10.71/intro/proc/control/sestbl.html)).

**Partial resolution** (F.5): first drop satellites that are new or low, then fix the largest decorrelated subset. Report the share of fixed ambiguities.

**Decision.** *Fixed*: $P_B\ge0.99$, ratio $\ge$ 3 (or a fixed failure rate threshold), $|\check{\mathbf b}-\hat{\mathbf b}|$ within 3.29 sigma of the float solution, and the global test of the fixed solution passed. Otherwise *float*. Then a safety check: solve the two halves of the session separately; the integers must agree.

**Example (derived).** Double-difference MW noise with 0.3 m code is 2 × 0.248 = 0.497 cycle per epoch. The mean of 20 min with a correlation time of 60 s has 20 independent values: 0.111 cycle; $P$ = erf(3.181) = 0.999 99. One epoch alone: $P$ = erf(0.711) = 0.686.

## I.9 Fixed solution and the report

**Purpose.** To give the final vector and an honest report.

| Data sheet | |
|---|---|
| In | fixed integers, float solution |
| Out | vector m, covariance m², quality figures |
| Constants | none |
| Accuracy, limits | table in the entry |
| Numerical care | antenna reductions before the report: mark to mark |
| Sources, terms | F.5, G.4; the choice of figures is ours |

Vector and covariance: F.5; covariance scaled by G.4. Quality figures:

| Figure | Definition |
|---|---|
| Ratio | F.5 |
| Success rate | $P_B$, F.5 |
| RMS | $\sqrt{\sum v^2/n}$ of the phase residuals (say which: double-difference or per satellite), m |
| Reference variance | $\hat\sigma_0^2=\mathbf v^TQ^{-1}\mathbf v/(n-u)$, expected 1 |
| PDOP, minimum and maximum | F.1 from the common satellites |
| Observations used | used / available double differences above the mask, % |
| Ambiguities fixed | fixed / all, % |
| Solution | fixed, partly fixed, float; frequencies; constellations |
| Session | start, end, interval, mask, orbits, antenna models, frame and epoch |
| Precision | horizontal $\sqrt{q_{EE}+q_{NN}}$ and vertical $\sqrt{q_{UU}}$, 1 sigma and 95 % |

Definitions of commercial programs differ and are partly not public. State ours in the report.

**Vector components.** Mark to mark: subtract the antenna reductions (D.4). Length, geodetic azimuth, height difference: M1 and M2 documents.

**Example (derived).** The fixed vector of F.5 at a site $\phi$ = 40°, $\lambda$ = −105°: ECEF (0.688 875, −2.195 387, −1.431 186) m; $\sigma$ = (2.2348, 4.5396, 4.7458) mm; correlations XY 0.278 099, XZ 0.057 102, YZ −0.509 174; length 2.709 717 m.

## I.10 Several receivers in one session

**Purpose.** To solve all receivers of a session at once, so that vectors carry their correlations.

| Data sheet | |
|---|---|
| In | $n$ receivers, common epochs |
| Out | $n-1$ vectors and one full covariance matrix |
| Constants | none |
| Accuracy, limits | trivial vectors must not be added |
| Numerical care | any set of independent lines gives the same answer when the covariance is full |
| Sources, terms | [S8]; OPUS-Projects guide |

$n$ receivers give $n(n-1)/2$ baselines, but only $n-1$ are **independent**; the others are **trivial**. Entering all of them as if independent makes the network look better than it is.

**Rigorous.** Use one base and form double differences for all receivers. For satellites with single-difference operator $\mathbf D$ and receivers with $\mathbf C=[-\mathbf 1\ \mathbf I_{n-1}]$, zero-difference covariance $\operatorname{diag}(\sigma_{r,s}^2)$:
$$Q_{session}=(\mathbf C\otimes\mathbf D)\,\operatorname{diag}(\sigma^2_{r,s})\,(\mathbf C\otimes\mathbf D)^T$$
and with equal weights $Q_{session}=\sigma^2(\mathbf C\mathbf C^T)\otimes(\mathbf D\mathbf D^T)$, $\ \mathbf C\mathbf C^T=\mathbf I+\mathbf 1\mathbf 1^T$. The normal equations with this matrix give all $n-1$ vectors with a full $3(n-1)$ covariance.

**Simple case.** Same satellites, equal weights, short lines: every vector has the same covariance $Q$, and two vectors that share the base have cross-covariance $\frac12Q$. For a common *middle* point (A→B, B→C) it is $-\frac12Q$.

**Choice of independent lines** when only single baselines are computed: a spanning tree of the receivers, with weights such as length or minus the number of common observations (Kruskal's algorithm). Mark the others as trivial and use them only as a check. A loop closure inside **one** session tests the software and the ambiguities, not the setup or the antenna height. Only loops of **different** sessions do that.

**Example (derived).** Three receivers, $Q$ of F.5 (EE 4.629 mm²). Vectors AB, AC: cross-covariance EE 2.315 mm². BC = AC − AB: $4.629+4.629-2\times2.315$ = 4.629 mm², the same as a direct solution, and no new information. Treated as independent, AB would get weight from the way over C and its variance would fall to 3.086 mm², a factor of 1.5 too small.

## I.11 Output and hand-over

**Purpose.** To hand vectors to the network adjustment and to other programs.

| Data sheet | |
|---|---|
| In | vectors, covariance, frame, epoch, marks |
| Out | GVX, G-file and our own record |
| Constants | field widths of the formats |
| Accuracy, limits | rounding: 0.1 mm for the vector |
| Numerical care | sign: from base to rover; write covariance, not only sigmas |
| Sources, terms | NGS format pages, US government |

**To the network adjustment** (M3 document): $\Delta\mathbf X$ mark to mark in ECEF, $3\times3$ or session covariance after scaling (G.4), frame and epoch, solution type, both mark names, both antenna heights. A setup error at a mark is common to all vectors of the session from this mark.

**GVX 1.0** ([description](https://nweb.ngs.noaa.gov/data/formats/GVX/gvx_documentation.pdf), 4 Feb 2021; [page](https://geodesy.noaa.gov/data/formats/GVX/); US government). XML, metres and decimal degrees, GPS time. Elements in order: `SOURCE_DATA`, `PROJECT_INFORMATION`, `REFERENCE_SYSTEM` (ID of the ISO Geodetic Register, for example 126 = NAD 83(2011)), `EQUIPMENT`, `SURVEY_SETUP` (`SOLUTION_TYPE` = `Post-processed`), `POINT`, `GNSS_VECTOR`, `SESSION`. A `GNSS_VECTOR` has:
- `ID`, `INITIAL_POINT_ID`, `TERMINAL_POINT_ID`, `SURVEY_SETUP_ID`; `OBSERVATION_TIME` (`START`, `END`);
- `QUALITY_CONTROL` with `EPOCHS_USED`, `MASK`, `RMS`, `DILUTION_PRECISION`, `SATELLITE_USED`, `ORBIT` (`TYPE` one of `Final`, `Rapid`, `Ultra-rapid observed half`, `Ultra-rapid predicted half`, `Broadcast`);
- `ECEF_DELTAS` `DX DY DZ`, mark to mark in the frame of the orbit, at least 4 decimals;
- `CORRELATION_MATRIX` `SDX SDY SDZ PXY PXZ PYZ`: sigmas in m (at least 4 decimals) and correlations (at least 6).

**Trap: the frame of the vector.** The description puts the deltas in the frame of the `ORBIT`. In the sample file of NGS the `ORBIT` names IGS14, but every vector equals the difference of its two points in **NAD 83(2011)** to 0.0001 mm. The two frames are turned by about 0.03″, some 7 mm on 50 km. When reading, compare the delta with the difference of the points: if they agree, the vector is in the frame of the points. When writing, state one frame and use it for both. Details: `docs/research/formats/02-gnss.md`, GVX, "Traps".

Write more than 4 decimals for the sigmas: with 4, a sigma of 2 mm is rounded by up to 2.5 %. A `SESSION` holds one `CCM_BLOCK` of 9 correlations for each pair of vectors, $n(n-1)/2$ blocks.

**G-file** ([Annex N](https://geodesy.noaa.gov/FGCS/BlueBook/pdf/Annex_N.pdf); older full text in the [Blue Book archive](https://www.ngs.noaa.gov/FGCS/BlueBook/OLD/NGS_BlueBook.pdf); US government). 80-column records: A project, B session header, C vector, D correlation *or* E covariance, F long vector, then optional coordinate and station records. Implied decimal point:

| Record | Columns |
|---|---|
| C | 2–5 origin number; 6–9 end number; 10–20 $\Delta X$ (4 decimals); 21–25 sigma; 26–36 $\Delta Y$; 37–41 sigma; 42–52 $\Delta Z$; 53–57 sigma; 58 `R` = rejected; 59–68, 69–78 data media identifiers |
| D | five groups of 15 from column 2: row (3), column (3), correlation (9, 7 decimals) |
| E | four groups of 18 from column 2: row (3), column (3), covariance in m² (12, 8 decimals) |

Row and column count the components through the session: vector $j$ has the rows $3j-2,3j-1,3j$. Only off-diagonal elements are written, one triangle. Prefer D: an E covariance has a resolution of only 10⁻⁸ m² = 0.01 mm². The column table was read from the archive's text layer: check it against the PDF before programming. The B record holds the code of the solution frame (Annex N: 42 = IGb20, 41 = WGS 84 (G2296), 34 = NAD 83(2011)).

**Example (derived from published values).** The sample file of the GVX page has $\Delta$ = (43 963.2117, −9932.1209, −23 217.5306) m, SD = (0.005 626, 0.016 016, 0.014 790) m, $P$ = (−0.453 171, 0.361 800, −0.782 677). Covariance in mm²: XX 31.654, XY −40.836, XZ 30.105, YY 256.527, YZ −185.397, ZZ 218.730. Its eigenvalues 24.34, 52.19, 430.38 are positive, as they must be. Length 50 699.7509 m.

**Test.** Write, read again, and rebuild the covariance to 10⁻⁶ relative.

## I.12 Proof of the processor

**Purpose.** To prove that the program is right.

| Data sheet | |
|---|---|
| In | examples, public data, second program |
| Out | pass or fail for each test |
| Constants | tolerances: our proposal |
| Accuracy, limits | see the tables |
| Numerical care | never tune the program on the data that prove it |
| Sources, terms | named in the entry |

**Expected accuracy (published).** Eckl, Snay, Soler, Cline, Mader, J. Geodesy 75 (2001) 633, [abstract](https://link.springer.com/article/10.1007/s001900100204) (paper paywalled); a [summary by the authors](https://www.ngs.noaa.gov/CORS/Articles/Time_v_Distance.pdf) is open. IGS final orbits, ambiguities fixed, neutral atmosphere estimated, 26 to 300 km, 4 to 24 h, $T$ in hours:
$$S_N=\frac{9.5\pm2.1}{\sqrt T},\qquad S_E=\frac{9.9\pm3.1}{\sqrt T},\qquad S_U=\frac{36.5\pm9.1}{\sqrt T}\ \ \text{mm}$$
with no significant growth with length. Example (derived): $T$ = 4 h gives 4.8, 5.0, 18.3 mm; $T$ = 24 h gives 1.9, 2.0, 7.5 mm.

**Comparisons in open papers.** Each line says what was compared; the numbers must not be mixed.

| Programs | Data | Agreement | Source |
|---|---|---|---|
| Four agencies with scientific programs (Bernese, GAMIT/GLOBK, GIPSY as named in the report) | Nordic-Baltic network, 7 days of 24 h, lines of hundreds of km | RMS about the mean solution 1.4 (N), 1.5 (E), 4.7 mm (U); after a common frame alignment 0.9, 1.2, 2.5 mm | [Lantmäteriet report 2005:7](https://www.lantmateriet.se/globalassets/geodata/gps-och-geodetisk-matning/rapporter/lmv-rapport_2005_07.pdf) |
| GAMIT against Bernese | 8 IGS stations in East Asia, one day, lines over 1000 km | lengths within 1 cm; coordinates 1 to 2 cm | [Coordinates magazine, May 2014](https://mycoordinates.org/precision-analysis-of-igs-long-baseline-processing-based-on-gamitglobk/) |
| Trimble Business Center (TBC), RTKLIB static and services against known CORS coordinates | 5 CORS in Iraq, 24 h files on 15 days; line lengths not given | mean 2D / height error: TBC 30 / 35 mm; RTKLIB static 61 / 58 mm; OPUS 10 / 6 mm; AUSPOS 9 / 6 mm; CSRS-PPP 8 / 6 mm | [Geomatics and Env. Engineering 15(4), 2021](https://bibliotekanauki.pl/articles/1837998.pdf), Table 2 |
| Topcon MAGNET | CORS, western USA | 2.59 mm of height per 10 km, 1.24 mm per 100 m of height difference | [Erol and Sanli 2020](https://meetingorganizer.copernicus.org/EGU2020/EGU2020-2089.html) |
| Static (commercial) against network RTK and PPP | 1 h, 15 to 20 km, Sicily | scatter of about 20, 40, 70 mm (N, E, h) against network RTK; RTKLIB was used there for **PPP**, with over 100 mm | [Remote Sensing 13:1406, 2021](https://www.mdpi.com/2072-4292/13/7/1406), CC BY |
| Course programs (LAMBDA) against PPP | 15.2 km, 25 to 33 min | 3 to 17 mm horizontal, about 40 to 60 mm in height without $ZWD$ and antenna correction | I.14, Part 1 |

**Reading of the table.** Two scientific programs with the same data and models agree to 1 to 2 mm horizontally and 3 to 5 mm in height for a week of data. In the Iraqi study the frames are not clean (it treats WGS 84 as equal to ITRF2014), so its errors of TBC and RTKLIB cannot be blamed on the mathematics alone. They are **not** a target for us.

**Not found** (searched twice, 2026-12-24): any open paper with TBC, Infinity, GAMIT, Bernese and RTKLIB on the same lines; any result for Leica Infinity or Emlid Studio by line and session length. The NOAA study of 490 files with five services ([DS1](https://repository.library.noaa.gov/view/noaa/51701)) refused our request; from its search extract: sessions of 2 to 10 h on six marks. The paper on [commercial packages up to 30 km](https://www.researchgate.net/publication/290495843_Comparison_of_GPS_commercial_software_packages_to_processing_static_baselines_up_to_30_km) and [Younes and Handousa 2026](https://reference-global.com/article/10.2478/arsa-2026-0002) could not be opened in full; the second reports sub-centimetre accuracy in static use, with the choice of software still visible. So agreement *by line and session length* rests on Eckl et al. only.

**Data (link only, nothing downloaded):**

| Data | Use | Terms |
|---|---|---|
| [NOAA CORS Network](https://geodesy.noaa.gov/CORS/) | lines of 1 to 500 km, published coordinates and velocities | free of charge, US government |
| [IGS stations and products](https://igs.org/data-access/) (read before its robots.txt was seen) | long lines, multi-constellation, orbits, ANTEX | open access; IGS terms of use, citation asked |
| [gAGE/UPC tutorials](https://gage.upc.edu/en/learning-materials/software-tools/glab-tool-suite-links/glab-tutorials/gnss-tutorials), Tutorial 9: files PLAN, GARR, IND1, IND2, IND3 of 2013-02-23 | the lines of I.14 with published answers: 7 m, 18 m, 15 km | free to read; no licence line, so ask gAGE before files go into our repository |
| Two IGS or CORS receivers on one antenna or one site | zero and very short baselines, known by local tie | as above |
| [RTKLIB test data](https://github.com/tomojitakasu/RTKLIB/tree/master/test/data), [RTKLIB-EX](https://github.com/rtklibexplorer/RTKLIB) | small files with known results | BSD-2-Clause for the first; read the licence file of the second |
| [ESA book, Vol. II](https://gssc.esa.int/navipedia/GNSS_Book/ESA_GNSS-Book_TM-23_Vol_II.pdf) and gLAB data | model values term by term | ESA copyright, open access |
| [OPUS](https://geodesy.noaa.gov/OPUS/about.jsp), OPUS-Projects | independent processor. **Uploading data sends it to an outside service: the owner decides** | free |

**Proposed test ladder and tolerances. This is a proposal, not a published standard**; the numbers are ours, chosen from the tables above:

| # | Test | Tolerance |
|---|---|---|
| 1 | Every example of this document | last printed digit, or as stated |
| 2 | Simulated baseline without noise, all models on both sides | 0.01 mm, integers exact |
| 3 | Zero baseline, 1 h | 0.5 mm per component; double-difference RMS under 2 mm on L1 |
| 4 | Short line under 1 km with known tie, 1 h | 2 mm horizontal, 4 mm vertical |
| 5 | 1 to 20 km, 2 h, against 24 h solutions | 5 mm, 12 mm |
| 6 | 26 to 300 km, $T$ = 4, 8, 24 h | RMS over 10 days within $S_N,S_E,S_U$ + their uncertainty |
| 7 | Same data in RTKLIB with the same settings | 1 mm horizontal, 2 mm vertical, same integers |
| 8 | Covariance: errors of test 6 divided by scaled sigmas | RMS between 0.8 and 1.2 |
| 9 | Sessions cut to 5, 10, 20, 30 min | share of wrong fixes that pass the tests under 0.1 % |
| 10 | Loops of different sessions | closure within 3 sigma of the propagated covariance |

**Second witness: what a later unit would do with RTKLIB-EX.** Nothing was downloaded for this plan.
- *Program:* `rnx2rtkp` (command line) of [RTKLIB-EX](https://github.com/rtklibexplorer/RTKLIB/releases), version 2.5.1 of 22 June 2026. The source files carry the BSD 2-clause text; GitHub shows the licence as "other": read it first.
- *Input:* the two RINEX files, navigation file or SP3 and CLK, ANTEX file.
- *Options* (names from its `options.c`): `pos1-posmode` = static; `pos1-frequency` = L1, then L1+L2; `pos1-soltype` = combined; `pos1-elmask` = ours; `pos1-ionoopt` = off, then dual-freq (ionosphere-free) and est-stec; `pos1-tropopt` = saas, then est-ztd; `pos1-sateph` = precise; `pos1-tidecorr` = off, then on; `pos2-armode` = continuous (not fix-and-hold); `pos2-gloarmode` = off; `pos2-arthres` = 3; `stats-errphase`, `stats-errphaseel` and `stats-eratio1` set to our weights; `ant2-pos1..3` = the held base; `ant1-anttype`, `ant2-anttype` and heights as in the field notes; `out-outstat` = residual.
- *Compare:* X, Y, Z of the last epoch; the six covariance numbers; the ratio; the fix flag and the residual series per satellite (`$SAT` lines of the status file). The manual lists no integers in these lines, so equal integers are proved through the vector: one wrong cycle moves it by centimetres; troposphere estimates.
- *Order:* I.14 Part 2 written as RINEX (exact answer known); then the UPC lines; then two CORS lines of 5 and 50 km.
- *Expected differences:* RTKLIB is a filter with its own troposphere and weight model. With equal settings expect 1 to 2 mm; more needs an explanation.

Test 9 matters most: a wrong fix that looks good is the worst fault a baseline processor can have.

## I.13 What scientific packages do beyond commercial processors

| Data sheet | |
|---|---|
| In | – |
| Out | – |
| Constants | none |
| Accuracy, limits | state of the pages on the read date |
| Numerical care | – |
| Sources, terms | the linked pages |

| Package | What it does more | Terms |
|---|---|---|
| [Bernese GNSS Software](https://www.bernese.unibe.ch/features/) | ambiguity resolution on double and zero differences; free handling of parameters on normal equation level; orbit, Earth rotation and network products | commercial licence for research and agencies |
| [GAMIT/GLOBK](https://geoweb.mit.edu/gg/docs/10.71/intro/) (manual 10.71, control file page [sestbl.](https://geoweb.mit.edu/gg/docs/10.71/intro/proc/control/sestbl.html)) | choice between fixed orbits (BASELINE) and estimated orbits (RELAX, ORBIT); observable LC, L1 and L2, or one alone; wide-lanes from the code in the cleaning program AUTCLN, or with an ionosphere constraint; zenith delay as a process with 0.02 m/√h, gradients, tides as a list of switches. GLOBK, a Kalman filter, combines the solutions of sessions | free for universities and government agencies for non-commercial use; commercial use by licence of MIT ([page](https://geoweb.mit.edu/gg/license.php)) |
| [GipsyX/RTGx](https://ar5iv.labs.arxiv.org/html/2004.13124) (Bertiger et al. 2020, Adv. Space Res. 66:469) | square-root information filter and smoother (Bierman); static point positioning with ambiguity resolution for a single receiver; double-difference fixing for several receivers; also SLR and DORIS | licence of Caltech/JPL on [request](https://gipsyx.jpl.nasa.gov/index.php?page=software); no fee for academic users, by the paper |
| [PRIDE PPP-AR](https://github.com/PrideLab/PRIDE-PPPAR) | open PPP with ambiguity resolution, multi-constellation | GPL-3.0 |
| [Ginan](https://github.com/GeoscienceAustralia/ginan) | open network and PPP engine, estimates orbits, clocks and biases in one filter | Apache-2.0 |

The lines of Bernese, GAMIT/GLOBK and GipsyX follow the linked pages. For PRIDE PPP-AR and Ginan only the licence and the project page were read.

**What matters under 100 km**, in order of effect:
1. Full session processing with correlations (I.10): honest covariances.
2. Estimated zenith delay, with a good $ZHD$ (GPT3 pressure) and VMF or GMF mapping: the height.
3. Absolute antenna models for every frequency and constellation, both ends: the height.
4. Precise orbits and consistent frames: small below 100 km, but free.
5. Rigorous solid tide and ocean loading: 1 to 10 mm at 100 km, near the coast most.
6. Realistic noise models: the covariance only.

**Does not matter under 100 km:** orbit and Earth rotation estimation, higher-order ionosphere in normal conditions, wind-up, satellite antenna variations, atmospheric loading.


## I.14 One line through steps I.3 to I.9

**Purpose.** To follow one baseline with numbers from the observations to the report. Part 1 is a real data set with published results. Part 2 is a simulated data set on the same line, small enough to be printed in full.

| Data sheet | |
|---|---|
| In | printed in the entry |
| Out | printed in the entry |
| Constants | C.6; $\omega_e$ and $c$ of 0.3 |
| Accuracy, limits | last digit: rounding of the input, some 0.1 mm |
| Numerical care | add the observations in double precision |
| Sources, terms | gAGE/UPC tutorial (open to read, no licence line); own simulation |

### Part 1: real lines (published)

Source: J. Sanz Subirana, J. M. Juan Zornoza, A. Rovira Garcia, *Tutorial 9, Differential positioning with carrier*, gAGE/UPC Barcelona ([slides](https://server.gage.upc.edu/TEACHING_MATERIAL/MASTER_UPC/LABORATORY_SLIDES/T9.%20Differential%20positioning%20with%20carrier.pdf), about 230 pages, open to read, no licence line; the data come with the course). GPS, 23 February 2013 (day 54). The stations were computed by PPP with IGS orbits (slide 14), phase centre of the ionosphere-free combination, m:

| Station | X | Y | Z | h |
|---|---|---|---|---|
| IND2 | 4 787 678.9809 | 183 402.5915 | 4 196 171.6833 | 109.5751 |
| IND3 | 4 787 689.5146 | 183 392.8859 | 4 196 160.1653 | 109.5743 |
| PLAN | 4 787 328.7916 | 166 086.0719 | 4 197 602.8893 | 320.0721 |
| GARR | 4 796 983.5170 | 160 309.1774 | 4 187 340.3887 | 634.5682 |

**Short line IND2 to IND3, 18.380 m, L1, no atmosphere.** Published vector E, N, U: (−10.1017, −15.3551, −0.0008) m; we get the same from the coordinates. Session 14 500 to 16 500 s of day, mask 10°, reference satellite G06.

| Step | Published result |
|---|---|
| I.6 design rows for C/A code, first epoch: $\nabla\Delta P$; row E, N, U | −3.3762; 0.3398, −0.1028, 0.0714. −7.1131; 0.1725, 0.5972, 0.0691. 4.3881; −0.6374, 0.0227, 0.2725 |
| Code solution, whole session | (−10.2909, −15.3856, −0.6511) m; two epochs only: (−10.9525, −14.7363, −1.7780) m |
| I.6 covariance | $\mathbf I+\mathbf 1\mathbf 1^T$ times 2 × 10⁻⁴ m² |
| I.7 float, phase of two epochs 15 s apart, 7 double differences | (−8.9463, −15.9102, −0.7864) m: 1.3 m wrong |
| I.8 float ambiguities, rounded | −10, 21, −4, −11, −4, 5, −3: all wrong |
| I.8 LAMBDA | −8, 20, −9, −8, −10, 0, −8; ratio 3.319 69 |
| I.9 fixed, whole session | (−10.1144, −15.3615, 0.0031) m; difference to the reference (−12.7, −6.4, +3.9) mm |

This is the best short proof of F.3: rounding fails in all seven values, LAMBDA finds the right set from two epochs. The three code rows leave residuals of −1.52, +3.80 and −1.70 m with the known vector (ours): code multipath of metres.

**Long line PLAN to GARR, 15.228 km, height difference 314 m.**

| Session, model | Epochs, s | Float minus reference X, Y, Z, m | Ratio | Fixed minus reference X, Y, Z, mm |
|---|---|---|---|---|
| Night, L1, no troposphere | 14 500, 14 590 | 0.6879, −0.2712, −0.7924 | 1.193 | not fixed |
| Night, L1, model troposphere | same | 0.2140, −0.1732, 0.1535 | 2.470 | −2.9, 3.5, 42.8 |
| Day, L1, model troposphere | 39 000, 40 500 | −0.3262, 0.0268, 0.0901 | 3.542 | 2.2, 9.5, 40.7 |
| Day, L2, model troposphere | same | −0.2949, 0.0163, 0.0567 | 15.36 | 3.1, 16.8, 63.0 |

What it teaches: without the troposphere model of step I.4 the search gives wrong integers. The fixed answers are too high by some 3 to 4 cm; the tutorial explains 1.7 cm of it by the antennas: the reference is the LC phase centre, the solution L1. With up offsets of PLAN 66.73 and 57.69 mm (L1, L2) and GARR 55.91 and 58.00 mm, LC lies at 81 and 53 mm (E.1, D.4), so L1 of GARR against PLAN is +3 − (−14) = 17 mm. The rest is the wet troposphere, not estimated.

**What the source does not print:** single observations, satellite positions and residuals. So the steps between are shown in Part 2.

### Part 2: every step with all numbers (derived)

Simulated by us, with our own orbits and noise; **not** a measurement. Base PLAN and true rover GARR from the table above. GPS L1 phase and code, three epochs $t$ = 0, 900, 1800 s, 6 satellites; ionosphere zero; antenna corrections zero; satellite clocks zero; troposphere as in C.6: standard atmosphere, 50 % humidity, $(ZHD+ZWD)/\sin El$, $\phi$ = 41.35°, heights as above. Local axes E, N, U at $\phi$ = 41.35°, $\lambda$ = 1.95°. $\sigma_L$ = 3 mm / sin El, $\sigma_P$ = 0.3 m / sin El.

**Input 1.** Satellite position (m) and velocity (m/s) at the time tag $t$, Earth-fixed; within a second the motion is a straight line.

| t | Sat | X | Y | Z | VX | VY | VZ |
|---|---|---|---|---|---|---|---|
| 0 | 1 | 18 653 352.454 | −1 570 342.953 | 18 841 694.225 | 1 741.3929 | 1 647.3846 | −1 586.6862 |
| 0 | 2 | 24 958 048.070 | 5 210 360.663 | 7 441 166.196 | −945.0311 | 268.0455 | 2 981.9946 |
| 0 | 3 | 15 769 818.758 | 20 034 091.894 | 7 441 166.196 | −896.2321 | −402.1195 | 2 981.9946 |
| 0 | 4 | 4 785 606.576 | −18 097 278.924 | 18 841 694.225 | 1 319.9674 | 2 001.0025 | 1 586.6862 |
| 0 | 5 | 18 653 352.454 | −12 724 004.314 | 13 984 817.929 | −698.8012 | 1 647.3846 | 2 430.9443 |
| 0 | 6 | 13 176 551.875 | 8 528 110.050 | 21 425 984.125 | −2 052.6510 | 1 787.0392 | 551.0503 |
| 900 | 1 | 20 189 895.267 | −182 236.542 | 17 255 662.693 | 1 664.8317 | 1 435.6482 | −1 932.7655 |
| 900 | 2 | 23 965 201.309 | 5 479 464.306 | 10 053 236.950 | −1 257.4263 | 336.1571 | 2 814.2690 |
| 900 | 3 | 14 836 277.527 | 19 602 047.648 | 10 053 236.950 | −1 179.3221 | −550.7467 | 2 814.2690 |
| 900 | 4 | 6 059 641.803 | −16 265 082.821 | 20 103 502.135 | 1 509.5065 | 2 062.0073 | 1 213.3035 |
| 900 | 5 | 18 007 884.181 | −11 120 380.323 | 16 046 065.712 | −728.2115 | 1 913.0278 | 2 143.0266 |
| 900 | 6 | 11 356 259.776 | 10 197 926.748 | 21 736 159.504 | −1 985.2122 | 1 918.1893 | 137.2382 |
| 1800 | 1 | 21 635 120.155 | 1 012 254.202 | 15 372 699.612 | 1 538.5683 | 1 218.6793 | −2 245.5862 |
| 1800 | 2 | 22 702 942.288 | 5 825 931.828 | 12 492 313.871 | −1 542.3156 | 439.1778 | 2 598.1161 |
| 1800 | 3 | 13 646 625.988 | 19 056 092.709 | 12 492 313.871 | −1 463.7803 | −654.9516 | 2 598.1161 |
| 1800 | 4 | 7 498 266.944 | −14 400 864.761 | 21 019 373.516 | 1 684.2208 | 2 072.4103 | 819.0426 |
| 1800 | 5 | 17 355 422.176 | −9 287 665.553 | 17 831 196.418 | −714.8445 | 2 154.9901 | 1 818.2322 |
| 1800 | 6 | 9 615 340.214 | 11 969 939.426 | 21 672 303.956 | −1 877.2530 | 2 013.0096 | −278.9356 |

**Input 2.** Observations, m.

| t | Sat | L1 base | P1 base | L1 rover | P1 rover |
|---|---|---|---|---|---|
| 0 | 1 | 20 241 899.3486 | 20 241 893.094 | 20 231 602.9146 | 20 231 597.580 |
| 0 | 2 | 21 043 457.1153 | 21 043 454.989 | 21 026 551.8840 | 21 026 555.990 |
| 0 | 3 | 22 932 005.6558 | 22 932 003.215 | 22 923 217.8634 | 22 923 224.891 |
| 0 | 4 | 23 409 538.3749 | 23 409 531.765 | 23 400 831.9836 | 23 400 834.885 |
| 0 | 5 | 21 312 324.0578 | 21 312 323.185 | 21 296 645.7719 | 21 296 648.996 |
| 0 | 6 | 20 907 442.4335 | 20 907 438.090 | 20 903 725.3900 | 20 903 719.911 |
| 900 | 1 | 20 195 940.8168 | 20 195 934.016 | 20 183 938.0740 | 20 183 933.152 |
| 900 | 2 | 20 744 020.0375 | 20 744 017.863 | 20 728 290.2588 | 20 728 293.919 |
| 900 | 3 | 22 650 148.6494 | 22 650 145.520 | 22 642 291.2096 | 22 642 298.125 |
| 900 | 4 | 22 904 271.0825 | 22 904 265.734 | 22 895 533.8482 | 22 895 538.141 |
| 900 | 5 | 21 037 049.0813 | 21 037 047.901 | 21 022 483.5036 | 21 022 486.493 |
| 900 | 6 | 21 245 956.4712 | 21 245 952.309 | 21 242 996.4963 | 21 242 991.197 |
| 1800 | 1 | 20 234 846.7720 | 20 234 840.319 | 20 220 978.3832 | 20 220 973.780 |
| 1800 | 2 | 20 537 960.3684 | 20 537 958.681 | 20 523 531.3225 | 20 523 535.255 |
| 1800 | 3 | 22 452 703.9791 | 22 452 700.949 | 22 445 797.8864 | 22 445 803.670 |
| 1800 | 4 | 22 417 013.1009 | 22 417 006.957 | 22 408 045.6386 | 22 408 048.634 |
| 1800 | 5 | 20 813 665.1215 | 20 813 663.572 | 20 800 191.5699 | 20 800 195.038 |
| 1800 | 6 | 21 633 454.3438 | 21 633 450.077 | 21 631 002.9704 | 21 630 997.298 |

**Step I.3, positions.** For each receiver: $\tau_P=P/c$, $\mathbf r=\mathbf r(t)-\mathbf v\tau_P$ (this needs no receiver clock), then rotation by $\omega_e\rho/c$. **Step I.4, corrections.** $T$ as above. Epoch 0, with the final float rover position:

| Receiver | Sat | ρ, m | El, ° | Az, ° | T, m | L − ρ − T, m | P − ρ − T, m |
|---|---|---|---|---|---|---|---|
| base | 1 | 20 241 827.4104 | 81.7700 | 310.3741 | 2.3213 | 69.6169 | 63.362 |
| base | 2 | 21 043 389.4795 | 55.8011 | 158.3961 | 2.7777 | 64.8581 | 62.732 |
| base | 3 | 22 931 935.1953 | 28.3518 | 105.1182 | 4.8378 | 65.6227 | 63.182 |
| base | 4 | 23 409 463.6773 | 23.1593 | 301.9982 | 5.8415 | 68.8561 | 62.246 |
| base | 5 | 21 312 256.9993 | 50.9014 | 263.5127 | 2.9603 | 64.0981 | 63.225 |
| base | 6 | 20 907 372.6090 | 58.8338 | 48.2432 | 2.6849 | 67.1395 | 62.796 |
| rover | 1 | 20 242 148.4609 | 81.7575 | 310.6620 | 2.2293 | −10 547.7756 | −10 553.110 |
| rover | 2 | 21 037 106.1338 | 55.8248 | 158.3437 | 2.6668 | −10 556.9166 | −10 552.811 |
| rover | 3 | 22 933 772.7947 | 28.3485 | 105.0755 | 4.6464 | −10 559.5777 | −10 552.550 |
| rover | 4 | 23 411 382.1067 | 23.1564 | 302.0383 | 5.6105 | −10 555.7336 | −10 552.832 |
| rover | 5 | 21 307 199.0697 | 50.9168 | 263.5689 | 2.8423 | −10 556.1402 | −10 552.916 |
| rover | 6 | 20 914 270.0120 | 58.8009 | 48.2097 | 2.5793 | −10 547.2013 | −10 552.680 |

The last column is the receiver clock in metres: about 63 m (0.21 µs) and −10 553 m (−35.2 µs).

**Step I.5, cycle slips.** Triple differences of the phase, observed minus computed with the start position (4 796 985, 160 308, 4 187 342) m, epochs 1−0 and 2−1, satellites 2 to 6: (0.2300, 0.2377, 0.2011, 0.1489, −0.1380) and (0.2030, 0.2393, 0.2236, 0.3197, −0.1259) m. Least squares for the position alone: RMS 57 mm, largest residual 119 mm at satellite 5, epoch 2−1. Without this value: RMS 6.5 mm, and its residual is 0.1912 m = 1.005 cycles. So satellite 5 has a slip of +1 cycle at the rover before $t$ = 1800 s: subtract 0.1903 m from its last rover phase. The triple-difference position is 33 mm from the truth.

**Step I.6, reference satellite, design, weights.** Satellite 1 is the highest. Epoch 0:
$$\mathbf A_0=\begin{bmatrix}-0.273837&-0.325555&0.569297\\0.206059&-0.952078&0.582089\\0.685019&0.694360&0.098013\\0.034211&0.519196&0.264146\\0.283853&-0.485598&-0.100293\end{bmatrix},\quad \mathbf D\mathbf S\mathbf D^T=\begin{bmatrix}4.965&2.042&2.042&2.042&2.042\\2.042&10.911&2.042&2.042&2.042\\2.042&2.042&14.974&2.042&2.042\\2.042&2.042&2.042&5.362&2.042\\2.042&2.042&2.042&2.042&4.774\end{bmatrix}$$
$\mathbf S$ is the sum of $1/\sin^2El$ of both receivers; multiply by $\sigma^2$ = 9 × 10⁻⁶ m² for phase and 0.09 m² for code. Observed minus computed double differences at the float position, after the repair, m:

| t |  | 2−1 | 3−1 | 4−1 | 5−1 | 6−1 |
|---|---|---|---|---|---|---|
| 0 | phase | −4.3822 | −7.8079 | −7.1971 | −2.8458 | 3.0517 |
|  | code | 0.930 | 0.740 | 1.394 | 0.331 | 0.996 |
| 900 | phase | −4.3764 | −7.8035 | −7.2057 | −2.8395 | 3.0472 |
|  | code | −0.420 | 0.363 | 0.557 | −0.549 | 0.031 |
| 1800 | phase | −4.3849 | −7.8053 | −7.2088 | −2.8418 | 3.0495 |
|  | code | −0.615 | −0.841 | 0.081 | 0.516 | −0.206 |

**Step I.7, float solution.** Normal equations: example in F.2. Two rounds; the second changes less than 1 µm. $\hat{\mathbf r}$ = (4 796 983.4900, 160 309.1628, 4 187 340.3783) m, errors (−27.0, −14.6, −10.4) mm, $\sigma$ = (32.8, 65.3, 26.6) mm. $\hat{\mathbf a}$ = (−23.0233, −41.0175, −37.8631, −14.9355, 16.0255) cycles. $\mathbf v^TQ^{-1}\mathbf v$ = 13.13 with 30 − 8 = 22 degrees of freedom. *Without* the slip repair it is 390.55: the global test fails.
$$Q_{\hat a}=\begin{bmatrix}0.006936&0.020759&-0.018287&-0.012992&0.012041\\0.020759&0.079282&-0.056393&-0.045700&0.050127\\-0.018287&-0.056393&0.075054&0.048627&-0.035236\\-0.012992&-0.045700&0.048627&0.034695&-0.029574\\0.012041&0.050127&-0.035236&-0.029574&0.034022\end{bmatrix}\ \text{cycle}^2$$

**Step I.8, ambiguities.** Reduced (F.3): $\mathbf D$ = (0.008232, 0.007077, 0.004692, 0.003282, 0.002551), $\hat{\mathbf z}$ = (−49.0508, −11.9313, 24.0175, 47.0408, −34.0196), $P_B$ = 0.999 999 96. Search: best $\check{\mathbf a}$ = (−23, −41, −38, −15, 16) at distance 1.208; second (−23, −40, −39, −16, 17) at 120.609; ratio 99.9. Right.

**Step I.9, fixed solution.** $\check{\mathbf r}$ = (4 796 983.5131, 160 309.1768, 4 187 340.3826) m; vector (9 654.7215, −5 776.8951, −10 262.5067) m, length 15 228.4342 m (truth 15 228.4323 m). Errors E, N, U: (−0.4, −2.0, −6.9) mm; $\sigma$: (3.0, 4.9, 9.0) mm. Covariance, mm²: EE 9.21, NN 23.64, UU 81.38, EN 3.09, EU 4.46, NU 15.88. Phase residuals, mm:

| t | 2−1 | 3−1 | 4−1 | 5−1 | 6−1 |
|---|---|---|---|---|---|
| 0 | 3.0 | 0.2 | 8.1 | −0.6 | 7.6 |
| 900 | 6.4 | 1.8 | −0.5 | 4.2 | −0.3 |
| 1800 | −4.6 | −3.0 | −2.8 | 0.9 | −1.2 |

RMS 4.0 mm; $\hat\sigma_0^2$ = 14.34/27 = 0.53. Report: fixed, 5 of 5 ambiguities, ratio 99.9, one slip repaired.

**Sources.** Part 1: named above, read 2026-12-24. Part 2: ours, computed with a scratch program; the second witness is still open (I.12).

---

# Not confirmed

What we could not take from an open source on the read date, or have from one weak witness. Do not program these points without a check. The last column says whether the point touches static or rapid static baselines.

| # | Entry | What is missing | What was tried, and why it stays open | Touches static lines |
|---|---|---|---|---|
| 1 | A.1 | NavIC values come from the RINEX tables only; the BeiDou documents were read in part | RINEX 4.02 read; BeiDou ICDs B1I, B3I, B1C, B2a read for clock, group delay and frequency. The NavIC ICD was not read. NavIC is not needed for a static line in North America | no |
| 2 | A.5 | RTCM 3 message contents; HAS, CLAS, MADOCA, B2b only named; the formats were not read field by field, except ANTEX in part | RTCM is sold, so not read. The other formats are linked with their free documents; a programmer needs those documents to write a reader | yes: SP3, CLK and ANTEX readers |
| 3 | B.4 | QZSS group delays from its own document | IS-QZSS-PNT-006 stands behind a page with terms to accept; not accepted | no |
| 4 | B.7 | Yaw models for noon and midnight turns | outline by plan; cancels in lines under 100 km | no |
| 5 | C.1 | Ionosphere of 1 to 2 mm per km (quiet) and over 10 mm per km (storm) | common statement; no source for these two numbers. The length limits in I.7 are sourced | yes: size only |
| 6 | C.6 | Hopfield constants checked against an open source | not needed: Saastamoinen is the recommended model | no |
| 7 | C.6, C.7 | GPT3, VMF3, VMF1 and GMF: formulas and coefficients read in the source code of TU Wien and IERS, not in a paper | code published by the authors of the models; GMF agrees with the IERS test value to 15 digits; the GPT3 and VMF3 examples are ours | yes: height on long lines |
| 8 | D.1 | A paper on tides in short lines (DTU) seen only as an abstract | the page refused the request; our own table agrees with its number. Steps 1 and 2 agree with the IERS test cases | yes: size only |
| 9 | D.2 | The book of Montenbruck and Gill, source of the Moon series; one digit pair read as swapped | book not open; read in the Orekit source, tested against DE405 on one date only | yes: under 0.01 mm in 100 km |
| 10 | D.3 | Nodal factors and arguments of ocean loading are not given | IERS chapter 7 read; it points to the routines ARG2.F and HARDISP, which we did not restate | yes: under 5 mm below 100 km, coasts |
| 11 | F.5 | Tables of critical values for the fixed failure rate ratio test | searched; the tables belong to the TU Delft software. The entry gives the bootstrapped success rate, which needs no table | yes: use ratio 3 and success rate |
| 12 | F.5 | ADOP below 0.12 cycle means a rate above 99.9 % | usual statement; the formula beside it can be computed instead | yes: convenience only |
| 13 | F.6 | SRIF and RTS formulas | standard (Bierman; Rauch, Tung, Striebel); no open source read. The batch solution of F.2 does not need them | no, when solved as a batch |
| 14 | F.8 | FKP formulas; network RTK as a whole | outline by plan | no |
| 15 | F.9 | PPP-AR and PPP-RTK in outline; convergence times are common statements | outline by plan | no |
| 16 | G.3 | Constant of the SIGMA-ε model | receiver-dependent; the elevation model with sourced forms is recommended | no, when elevation weights are used |
| 17 | G.4 | Factors of 3 to 10 on formal sigmas | common practice, no source; Eckl et al. give the external check. Repeats and loops give the factor without a source | yes: honest covariance |
| 18 | H.1 | Current realisations of PZ-90, GTRF and BDCS; the day on which IGS products changed from IGb20 to IGc20, and the NGS code and parameters of IGc20 | broadcast orbits only; the frame of an IGS orbit stands in its file | PZ-90, GTRF, BDCS: no, with IGS orbits. IGc20: yes |
| 19 | H.3 | How PAGES weights, fixes and models inside | NGS pages, OPUS-Projects guide and NGS-58 read; the program itself is not described there | yes: explains differences to OPUS |
| 20 | I.2 | GLONASS code-phase bias: no official list; values change with receiver type **and firmware**; low-cost receivers missing; the reading of the Septentrio change 4.9 to 0.0 cm is ours | papers of Wanninger and others read; one page (Sleewaegen) refused; RTCM message 1230 is in the paid standard. The entry gives an estimation from the data instead | yes: only for GLONASS with mixed brands |
| 21 | I.4, I.7 | NGS real-time guidelines (30 km limit) seen only in a search extract; the limits 50 km and 100 m of height are our choice | the other limits are read in NGS, Bernese and GAMIT pages | yes: rule of thumb only |
| 22 | I.12 | A comparison of TBC, Infinity, GAMIT, Bernese and RTKLIB on the same lines; any result for Infinity and Emlid Studio by length and session; the NOAA study of 490 files | two searches; the NOAA page refused; two papers could not be opened in full. The tolerances are our proposal | yes: tolerances need a decision |
| 23 | I.13 | PRIDE PPP-AR and Ginan beyond licence and project page | not read further: PPP packages | no |
| 24 | I.14 | No published source prints observations, satellite positions, residuals and results of one real line together | the gAGE/UPC course prints results of real lines, not the steps between. The full chain is our simulation, recomputed from the printed text by a second script of ours | yes |
| 25 | 0.1a | Working values in the data sheets that the entry does not source | ours; marked there as a rule | yes: sizes only, no formulas |
| 26 | whole | Derived examples come from the author of this document | I.14 was recomputed with separate code from the printed text. No other person or program has checked them; the plan for RTKLIB-EX is in I.12 | yes |
