//! The broadcast messages of RINEX navigation files, field by field.
//!
//! Reference: `docs/research/formats/02-gnss.md`, RINEX 2, 4.3; RINEX 3, 4.4; RINEX 4, 4.4 and 4.5.
//! A field that is blank in the file is `None`: blank means "not given", and for a group delay of
//! QZSS "do not use". Whole numbers, such as health bits, are kept as the file writes them; round
//! them before you look at bits, as [`whole`] does.

use super::base::Found;

/// A field of a message, with its place.
pub type Field = Option<Found<f64>>;

/// The whole number of a field, for issue numbers and bit fields (formats/02-gnss.md, RINEX 4, 4.4,
/// "Bit fields"). `None` when it is blank or more than 0.001 away from a whole number.
#[must_use]
pub fn whole(field: Field) -> Option<i64> {
    let value = field?.value;
    ((value - value.round()).abs() <= 1e-3 && value.abs() < 9e15).then(|| value.round() as i64)
}

/// The numbers of a record: up to four in each line.
pub(crate) struct Grid(pub Vec<[Field; 4]>);

impl Grid {
    /// Line and field as the tables of the document count them: line from 0, field from 1.
    pub fn get(&self, line: usize, field: usize) -> Field {
        self.0.get(line).and_then(|fields| fields.get(field - 1)).copied().flatten()
    }
}

macro_rules! message {
    ($(#[$meta:meta])* $name:ident { $($(#[doc = $doc:literal])* $field:ident = $line:literal, $column:literal;)* }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq)]
        pub struct $name { $($(#[doc = $doc])* pub $field: Field,)* }

        impl $name {
            /// Reads the fields; `shift` lines are added to every line number.
            pub(crate) fn read(grid: &Grid, shift: usize) -> Self {
                Self { $($field: grid.get($line + shift, $column),)* }
            }

            /// All fields with their names, for programs that show them.
            #[must_use]
            pub fn fields(&self) -> Vec<(&'static str, Field)> {
                vec![$((stringify!($field), self.$field),)*]
            }
        }
    };
}

message! {
    /// Satellite clock: offset is `bias + drift dt + drift_rate dt²` from the reference time.
    /// Without the periodic relativistic term and without group delays.
    ClockPolynomial {
        /// Satellite minus system time, seconds.
        bias_s = 0, 1;
        /// Drift, s/s.
        drift = 0, 2;
        /// Drift rate, s/s².
        drift_rate_per_s = 0, 3;
    }
}

message! {
    /// The rest of a GPS LNAV or QZSS LNAV message.
    GpsLnav {
        /// Issue of the ephemeris.
        iode = 1, 1;
        /// Reference time of the orbit, seconds of the week.
        toe_s = 3, 1;
        /// Codes on L2.
        codes_on_l2 = 5, 2;
        /// GPS week of `toe_s`, without rollover.
        week = 5, 3;
        /// L2 P data flag.
        l2_p_flag = 5, 4;
        /// Accuracy, metres.
        accuracy_m = 6, 1;
        /// Health; 0 is good.
        health = 6, 2;
        /// Group delay, seconds. Blank for QZSS: do not use.
        tgd_s = 6, 3;
        /// Issue of the clock.
        iodc = 6, 4;
        /// Transmission time, seconds of the week of the reference time of the clock; may be negative.
        transmission_s = 7, 1;
        /// GPS: fit interval in hours, 0 unknown. QZSS: a flag, 0 or 1. Some writers mix them.
        fit_interval = 7, 2;
    }
}

message! {
    /// The rest of a Galileo I/NAV or F/NAV message.
    GalileoNav {
        /// Issue of the data.
        iodnav = 1, 1;
        /// Reference time of the orbit, seconds of the week.
        toe_s = 3, 1;
        /// Bits of the source: 0 I/NAV E1-B, 1 F/NAV E5a-I, 2 I/NAV E5b-I, 8 clock for E5a/E1, 9 clock
        /// for E5b/E1.
        data_source = 5, 2;
        /// Week, numbered like GPS weeks.
        week = 5, 3;
        /// Accuracy, metres; -1: none.
        accuracy_m = 6, 1;
        /// Health bits: 0 E1B DVS, 1-2 E1B HS, 3 E5a DVS, 4-5 E5a HS, 6 E5b DVS, 7-8 E5b HS.
        health = 6, 2;
        /// Group delay E5a/E1, seconds.
        bgd_e5a_e1_s = 6, 3;
        /// Group delay E5b/E1, seconds; not valid in F/NAV.
        bgd_e5b_e1_s = 6, 4;
        /// Transmission time, seconds of the week.
        transmission_s = 7, 1;
    }
}

message! {
    /// The rest of a BeiDou D1 or D2 message.
    BeidouD1D2 {
        /// Age of the ephemeris.
        aode = 1, 1;
        /// Reference time of the orbit, seconds of the BeiDou week.
        toe_s = 3, 1;
        /// BeiDou week, GPS week minus 1356.
        week = 5, 3;
        /// Accuracy, metres.
        accuracy_m = 6, 1;
        /// Health, `SatH1`; 0 is good.
        health = 6, 2;
        /// Group delay B1/B3, seconds.
        tgd1_s = 6, 3;
        /// Group delay B2/B3, seconds.
        tgd2_s = 6, 4;
        /// Transmission time, seconds of the week.
        transmission_s = 7, 1;
        /// Age of the clock.
        aodc = 7, 2;
    }
}

message! {
    /// The rest of a NavIC LNAV message.
    NavIcLnav {
        /// Issue of ephemeris and clock.
        iodec = 1, 1;
        /// Reference time of the orbit, seconds of the week.
        toe_s = 3, 1;
        /// Week, counted like GPS weeks.
        week = 5, 3;
        /// Accuracy, metres.
        accuracy_m = 6, 1;
        /// 0 both signals good, 1 S bad, 2 L5 bad, 3 both bad.
        health = 6, 2;
        /// Group delay, seconds.
        tgd_s = 6, 3;
        /// Transmission time, seconds of the week.
        transmission_s = 7, 1;
    }
}

message! {
    /// The rest of a GPS or QZSS CNAV message. The reference time of the orbit is that of the clock;
    /// `prediction_s` is not it.
    Cnav {
        /// Change of the semi-major axis, m/s.
        a_dot_m_per_s = 1, 1;
        /// Time of the prediction, seconds of the week. Not the reference time of the orbit.
        prediction_s = 3, 1;
        /// Change of the mean motion difference, rad/s².
        delta_n_dot_rad_per_s2 = 5, 2;
        /// Accuracy index NED0.
        urai_ned0 = 5, 3;
        /// Accuracy index NED1.
        urai_ned1 = 5, 4;
        /// Accuracy index ED.
        urai_ed = 6, 1;
        /// Health bits.
        health = 6, 2;
        /// Group delay, seconds.
        tgd_s = 6, 3;
        /// Accuracy index NED2.
        urai_ned2 = 6, 4;
        /// Correction of L1 C/A, seconds.
        isc_l1ca_s = 7, 1;
        /// Correction of L2C, seconds.
        isc_l2c_s = 7, 2;
        /// Correction of L5 I5, seconds.
        isc_l5i5_s = 7, 3;
        /// Correction of L5 Q5, seconds.
        isc_l5q5_s = 7, 4;
        /// CNAV-2 only: correction of L1C data, seconds.
        isc_l1cd_s = 80, 1;
        /// CNAV-2 only: correction of L1C pilot, seconds.
        isc_l1cp_s = 80, 2;
        /// Transmission time, seconds of the week.
        transmission_s = 8, 1;
        /// Week of the prediction.
        prediction_week = 8, 2;
        /// Flags, version 4.02.
        flags = 8, 3;
    }
}

message! {
    /// The rest of a BeiDou CNV1, CNV2 or CNV3 message. A field that the message does not have is
    /// `None`.
    BeidouCnv {
        /// Change of the semi-major axis, m/s.
        a_dot_m_per_s = 1, 1;
        /// Reference time of the orbit, seconds of the BeiDou week.
        toe_s = 3, 1;
        /// Change of the mean motion difference, rad/s².
        delta_n_dot_rad_per_s2 = 5, 2;
        /// 1 geostationary, 2 inclined geosynchronous, 3 medium orbit.
        satellite_type = 5, 3;
        /// Time of the prediction, seconds.
        prediction_s = 5, 4;
        /// Accuracy index of the orbit.
        sisai_oe = 6, 1;
        /// Accuracy index of the clock, bias.
        sisai_ocb = 6, 2;
        /// Accuracy index of the clock, drift.
        sisai_oc1 = 6, 3;
        /// Accuracy index of the clock, drift rate.
        sisai_oc2 = 6, 4;
        /// CNV1: correction of B1C data, seconds.
        isc_b1cd_s = 80, 1;
        /// CNV2: correction of B2a data, seconds.
        isc_b2ad_s = 80, 2;
        /// CNV1 and CNV2: group delay of B1C pilot, seconds.
        tgd_b1cp_s = 80, 3;
        /// CNV1 and CNV2: group delay of B2a pilot, seconds.
        tgd_b2ap_s = 80, 4;
        /// CNV3: group delay of B2b, seconds.
        tgd_b2bi_s = 81, 4;
        /// Accuracy index of the integrity.
        sismai = 82, 1;
        /// 0 good, 1 bad or in test.
        health = 82, 2;
        /// Integrity flags: 3 bits, 6 bits in CNV2.
        integrity_flags = 82, 3;
        /// CNV1 and CNV2: issue of the clock.
        iodc = 83, 4;
        /// Transmission time, seconds of the week.
        transmission_s = 84, 1;
        /// CNV1 and CNV2: issue of the ephemeris.
        iode = 85, 4;
    }
}

message! {
    /// The rest of a NavIC L1NV message. Its reference time of the orbit is that of the clock.
    NavIcL1nv {
        /// Change of the semi-major axis, m/s.
        a_dot_m_per_s = 1, 1;
        /// Issue of ephemeris and clock.
        iodec = 3, 1;
        /// Change of the mean motion difference, rad/s².
        delta_n_dot_rad_per_s2 = 5, 2;
        /// Reference signal flag; it says which group delays hold.
        reference_signal_flag = 5, 4;
        /// Accuracy index.
        urai = 6, 1;
        /// Health of L1.
        health = 6, 2;
        /// Group delay L1P-L5, seconds; flag 0.
        tgd_l1p_l5_s = 6, 3;
        /// Group delay S-L5, seconds; flag 1.
        tgd_s_l5_s = 6, 4;
        /// Correction of S, seconds; flag 0.
        isc_s_s = 7, 1;
        /// Correction of L1 data, seconds; flag 0.
        isc_l1d_flag0_s = 7, 2;
        /// Correction of L1 pilot, seconds; flag 1.
        isc_l1p_s = 7, 3;
        /// Correction of L1 data, seconds; flag 1.
        isc_l1d_flag1_s = 7, 4;
        /// Transmission time, seconds of the week.
        transmission_s = 8, 1;
    }
}

message! {
    /// The rest of a GLONASS FDMA message.
    GlonassFdma {
        /// Minus TauN, seconds: used like the clock bias of GPS.
        minus_tau_n_s = 0, 1;
        /// Plus GammaN.
        gamma_n = 0, 2;
        /// Time of the message frame, seconds of UTC: of the day in version 2, of the week from
        /// version 3 on.
        frame_time_s = 0, 3;
        /// Health; 0 is good.
        health = 1, 4;
        /// Frequency number.
        frequency_number = 2, 4;
        /// Age of the information, days.
        age_days = 3, 4;
        /// Status flags, 9 bits, from version 3.05: 7-8 type M, 6 P4, 5 P3, 4 P2, 2-3 P1, 0-1 P. P4, P
        /// and the accuracy index hold only when M is 1.
        status_flags = 4, 1;
        /// Group delay L1/L2, seconds; .999999999999E+09: unknown.
        group_delay_s = 4, 2;
        /// Accuracy index; 15: unknown.
        urai = 4, 3;
        /// Health flags, 3 bits; bit 0 holds only when bit 1 is set.
        health_flags = 4, 4;
    }
}

message! {
    /// The rest of a GLONASS L1OC or L3OC message.
    GlonassCdma {
        /// Minus TauN, seconds.
        minus_tau_n_s = 0, 1;
        /// Plus GammaN.
        gamma_n = 0, 2;
        /// Beta, half of the drift rate as the format defines it, s/s².
        beta_per_s = 0, 3;
        /// Health of the signal.
        health = 1, 4;
        /// Validity of the data; 0 is valid.
        validity = 2, 4;
        /// L1OC: TGD L2OCp. L3OC: ISC L3OCp. Seconds.
        group_delay_s = 3, 4;
        /// Type of the satellite.
        satellite_type = 4, 1;
        /// Source flags: bits 0-1 RT, 2-3 RE.
        source_flags = 4, 2;
        /// Age of the ephemeris, days.
        aode_days = 4, 3;
        /// Age of the clock, days.
        aodc_days = 4, 4;
        /// Attitude flag; 1: a yaw turn at limited rate.
        attitude_flag = 5, 1;
        /// Begin of the turn, seconds of the day.
        turn_begin_s = 5, 2;
        /// Tau1, seconds.
        tau1_s = 5, 3;
        /// Tau2, seconds.
        tau2_s = 5, 4;
        /// Yaw angle, radians.
        yaw_rad = 6, 1;
        /// Sign flag of the turn.
        yaw_sign = 6, 2;
        /// Yaw rate, rad/s.
        yaw_rate_rad_per_s = 6, 3;
        /// Yaw acceleration, rad/s².
        yaw_acceleration_rad_per_s2 = 6, 4;
        /// Largest yaw rate, rad/s.
        largest_yaw_rate_rad_per_s = 7, 1;
        /// Phase centre, X, metres.
        phase_centre_x_m = 7, 2;
        /// Phase centre, Y, metres.
        phase_centre_y_m = 7, 3;
        /// Phase centre, Z, metres.
        phase_centre_z_m = 7, 4;
        /// Accuracy index of the orbit.
        urai_orbit = 8, 1;
        /// Accuracy index of the clock.
        urai_clock = 8, 2;
        /// Transmission time, seconds.
        transmission_s = 8, 4;
    }
}

message! {
    /// The rest of a message of a geostationary satellite.
    SbasNav {
        /// Clock bias aGf0, seconds.
        bias_s = 0, 1;
        /// Clock drift aGf1.
        drift = 0, 2;
        /// Transmission time, seconds of the GPS week; in version 2.10 the time of the message frame
        /// in seconds of the day.
        transmission_s = 0, 3;
        /// Health; 0 is good.
        health = 1, 4;
        /// Accuracy, metres; 32767: index 15.
        accuracy_m = 2, 4;
        /// Issue of the data; not in version 2.10.
        iodn = 3, 4;
    }
}

message! {
    /// `STO`, offset between two time scales, and the offsets of the headers of versions 2 and 3:
    /// first minus second system, `a0 + a1 dt + a2 dt²`, without whole leap seconds.
    TimeOffset {
        /// Transmission time, seconds of the week.
        transmission_s = 1, 1;
        /// A0, seconds.
        a0_s = 1, 2;
        /// A1, s/s.
        a1 = 1, 3;
        /// A2, s/s².
        a2_per_s = 1, 4;
    }
}

message! {
    /// `EOP`, orientation of the Earth. The angles are in arc seconds, as in the file.
    EarthOrientation {
        /// Pole x, arc seconds.
        xp_arcsec = 0, 1;
        /// Its rate, arc seconds a day.
        xp_rate_arcsec_per_day = 0, 2;
        /// Its acceleration, arc seconds a day².
        xp_acceleration_arcsec_per_day2 = 0, 3;
        /// Pole y, arc seconds.
        yp_arcsec = 1, 2;
        /// Its rate, arc seconds a day.
        yp_rate_arcsec_per_day = 1, 3;
        /// Its acceleration, arc seconds a day².
        yp_acceleration_arcsec_per_day2 = 1, 4;
        /// Transmission time, seconds of the week.
        transmission_s = 2, 1;
        /// UT1 minus UTC, or minus GPS time when it is larger than 1 s; seconds.
        delta_ut1_s = 2, 2;
        /// Its rate, seconds a day.
        delta_ut1_rate_s_per_day = 2, 3;
        /// Its acceleration, seconds a day².
        delta_ut1_acceleration_s_per_day2 = 2, 4;
    }
}

/// Parameters of an ionosphere model. The numbers are in the order and unit of the broadcast
/// message: for Klobuchar seconds and semicircles, for NeQuick G solar flux units and degrees.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Ionosphere {
    /// Klobuchar. Versions 2 and 3 write α and β in two header lines.
    Klobuchar {
        /// α0 to α3: s, s/semicircle, s/semicircle², s/semicircle³.
        alpha: [Field; 4],
        /// β0 to β3, the same units.
        beta: [Field; 4],
        /// NavIC L1NV only: longitude from, to, latitude from, to; degrees.
        region_degrees: Option<Box<[Field; 4]>>,
        /// NavIC L1NV only: issue of the data.
        issue: Field,
    },
    /// NeQuick G of Galileo.
    NeQuickG {
        /// ai0 sfu, ai1 sfu/degree, ai2 sfu/degree².
        effective_ionisation: [Field; 3],
        /// Disturbance flags: bit 4 is region 1, bit 0 region 5. Not in version 3.
        disturbance_flags: Field,
    },
    /// BDGIM of BeiDou: α1 to α9, TECu.
    Bdgim(Vec<Field>),
    /// NeQuick of NavIC: three regions, each a0, a1, a2, IDF, then longitude from, to, and modified
    /// dip latitude from, to in degrees.
    NeQuickN {
        /// Issue of the data.
        issue: Field,
        /// The regions.
        regions: Box<[[Field; 8]; 3]>,
    },
    /// GLONASS: c_A, c_F10.7, c_Ap.
    Glonass([Field; 3]),
}
