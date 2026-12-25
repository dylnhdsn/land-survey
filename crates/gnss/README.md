# landsurvey-gnss

GNSS positioning and baseline processing.

State: empty. The unit that fills it adds its code and its tests here.

**Implements:**

- `docs/research/math/05-gnss.md`

**May depend on:** `core`, `geodesy`, `observations`, `adjust`. Tests may also use `testkit`. The order is in the root `README.md`.

**Conventions:** `docs/dev/CONVENTIONS.md`. **Test vectors:** `testdata/vectors/gnss/`, form in `docs/dev/TEST-VECTORS.md`.

## Accuracy with real files

Expected, written down on 2026-12-25 **before** the comparison was computed. Files of 2010-07-01 (GPS week 1590, day 4): precise orbit `igs15904.sp3` (samples folder), broadcast messages `brdc1820.10n` and observations of station 1LSU `1lsu1820.10d` (NOAA CORS Network, bucket `noaa-cors-pds`; not in the repository), published coordinates of 1LSU from NGS (ITRF2020, epoch 2020.0, with velocity; antenna reference point).

| Compared | Expected |
|---|---|
| Orbit, broadcast minus precise | 1 to 2 m RMS in space; the radial part has an offset of 0.5 to 3 m on top, because the broadcast orbit is that of the antenna and the precise one that of the centre of mass |
| Clock, broadcast minus precise | after the common offset of all satellites is taken off: 1 to 2 m RMS (3 to 7 ns) |
| Station, one epoch, L1 C/A with Klobuchar | 1 to 3 m horizontal, 2 to 6 m vertical |
| Station, mean of the day | below 1 m horizontal, below 3 m vertical |
| Frames | WGS 84 of 2010 (G1150) against ITRF2020 at the same epoch: some centimetres, not seen here. NAD 83(2011) differs from ITRF by 1 to 2 m and is not used |
