//! Runs the test vectors of this crate: an example of the documents, and files written by hand after
//! the format descriptions, with invented numbers.
//! Vectors: `testdata/vectors/formats/`.
#![allow(clippy::unwrap_used)]

use landsurvey_core::LeapSecondTable;
use landsurvey_formats::gnss::{
    Broadcast, Error, Ionosphere, KeplerFields, NavigationRecord, ObservationCode, ReadOptions, System,
    read_antennas, read_navigation, read_observations,
};
use landsurvey_testkit::{Actual, Vector, folder_of, load, run_all};
use serde_json::Value;

fn say(error: Error) -> String {
    format!("{}: {error}", error.name())
}

/// A list of texts.
fn texts(v: &Vector, name: &str) -> Result<Vec<String>, String> {
    let list = v.inputs.get(name).and_then(Value::as_array).ok_or(format!("no list `{name}`"))?;
    list.iter().map(|item| item.as_str().map(str::to_owned).ok_or("not a text".to_owned())).collect()
}

fn file(v: &Vector) -> Result<Vec<u8>, String> {
    Ok((texts(v, "lines")?.join("\n") + "\n").into_bytes())
}

fn observations(v: &Vector, options: &ReadOptions<'_>) -> Result<Actual, String> {
    let read = read_observations(&file(v)?, options).map_err(say)?;
    let header = &read.headers[0];
    let epoch = read.epochs().next().ok_or("no epoch")?;
    let repairs: Vec<&str> = read.report.repairs.iter().map(|repair| repair.kind.name()).collect();
    let mut out = Actual::new()
        .text("epoch", epoch.time.written.to_string())
        .text("scale", epoch.time.epoch.scale().name())
        .number("clock_offset_s", epoch.clock_offset_s.ok_or("no clock offset")?.value)
        .number("antenna_height_m", header.antenna_offset.ok_or("no antenna offset")?.height_m)
        .text("repairs", repairs.join(" "));
    if let Some(slots) = &header.glonass_slots {
        let pairs: Vec<String> = slots.channels.iter().map(|(slot, k)| format!("{slot}:{k}")).collect();
        out = out.text("glonass_channels", pairs.join(" "));
    }
    let wanted = v.text("satellite")?;
    let satellite =
        epoch.satellites.iter().find(|s| s.satellite.to_string() == wanted).ok_or("no satellite")?;
    for name in texts(v, "codes")? {
        let code = ObservationCode::parse(&name).ok_or("no code")?;
        let Some(value) = satellite.get(code) else {
            out = out.text(&name, "absent");
            continue;
        };
        out = out.number(&name, value.value);
        // Only the digits that the vector names; the others are in the sample tests.
        if v.expected.contains_key(&format!("{name}_lock")) {
            out = out.whole_number(&format!("{name}_lock"), value.lock.ok_or("no lock digit")?.digit.into());
        }
        if v.expected.contains_key(&format!("{name}_strength")) {
            out = out.whole_number(&format!("{name}_strength"), value.strength.ok_or("no strength")?.into());
        }
    }
    Ok(out)
}

fn crinex(v: &Vector, options: &ReadOptions<'_>) -> Result<Actual, String> {
    let read = read_observations(&file(v)?, options).map_err(say)?;
    let epochs: Vec<_> = read.epochs().collect();
    let [first, second, third] = epochs.as_slice() else {
        return Err(format!("{} epochs, {:?}", epochs.len(), read.report));
    };
    let get = |epoch: &landsurvey_formats::gnss::ObservationEpoch, name: &str| {
        let code = ObservationCode::parse(name).ok_or("no code")?;
        epoch.satellites[0].get(code).map(|value| value.value).ok_or(format!("no {name}"))
    };
    let mut out = Actual::new();
    for name in ["L1", "L2", "C1", "P2", "S1", "S2"] {
        out = out.number(&format!("{name}_1"), get(first, name)?);
    }
    Ok(out
        .text("epoch_2", second.time.written.to_string())
        .number("L1_2", get(second, "L1")?)
        .text("epoch_3", third.time.written.to_string())
        .number("L1_3", get(third, "L1")?))
}

fn navigation(v: &Vector, options: &ReadOptions<'_>) -> Result<Actual, String> {
    let read = read_navigation(&file(v)?, options).map_err(say)?;
    let record = read.ephemerides().next().ok_or(format!("no ephemeris, {:?}", read.report))?;
    let Broadcast::Kepler { clock, orbit, reference_time, fields } = &record.broadcast else {
        return Err("no Kepler elements".into());
    };
    let KeplerFields::Galileo(galileo) = fields.as_ref() else { return Err("not Galileo".into()) };
    let week = reference_time.ok_or("no reference time")?.to_week().map_err(|e| e.to_string())?;
    let value = |field: landsurvey_formats::gnss::Field| field.map(|f| f.value).ok_or("a blank field");
    let mut out = Actual::new()
        .whole_number("ephemerides", read.ephemerides().count() as i64)
        .text("message", record.message.name())
        .text("clock_reference_time", record.clock_time.written.to_string())
        // The file numbers Galileo weeks like GPS weeks; the library counts from Galileo week 0.
        .whole_number("orbit_week", week.week + 1024)
        .text("orbit_second", week.time_of_week.to_string())
        .number("bias_s", value(clock.bias_s)?)
        .number("sqrt_a", orbit.sqrt_a.value)
        .number("eccentricity", orbit.eccentricity.value)
        .number("m0_rad", orbit.m0_rad.value)
        .number("data_source", value(galileo.data_source)?)
        .number("accuracy_m", value(galileo.accuracy_m)?)
        .number("health", value(galileo.health)?)
        .number("bgd_e5a_e1_s", value(galileo.bgd_e5a_e1_s)?)
        .whole_number("gps_minus_utc_s", read.header.leap_seconds.ok_or("no leap seconds")?.gps_minus_utc());
    for record in &read.records {
        match record {
            NavigationRecord::Ionosphere(ion) => {
                if let Ionosphere::Klobuchar { alpha, .. } = &ion.model {
                    out = out.number("klobuchar_alpha_0", value(alpha[0])?);
                }
            }
            NavigationRecord::TimeOffset(offset) => {
                out = out
                    .text("offset_label", offset.label.value.as_str())
                    .number("offset_a0_s", value(offset.offset.a0_s)?)
                    .number("offset_a1", value(offset.offset.a1)?);
            }
            _ => {}
        }
    }
    Ok(out)
}

fn antenna(v: &Vector, options: &ReadOptions<'_>) -> Result<Actual, String> {
    let line = |text: String, label: &str| format!("{text:60}{label}\n");
    let text = |variation: f64| {
        [
            line("     1.4            M".into(), "ANTEX VERSION / SYST"),
            line("A".into(), "PCV TYPE / REFANT"),
            line(String::new(), "END OF HEADER"),
            line(String::new(), "START OF ANTENNA"),
            line("TESTANT 1       NONE".into(), "TYPE / SERIAL NO"),
            line("     0.0".into(), "DAZI"),
            line("    50.0  60.0   5.0".into(), "ZEN1 / ZEN2 / DZEN"),
            line("     1".into(), "# OF FREQUENCIES"),
            line("   G01".into(), "START OF FREQUENCY"),
            line(
                format!(
                    "{:10.2}{:10.2}{:10.2}",
                    v.number("north_mm").unwrap(),
                    v.number("east_mm").unwrap(),
                    v.number("up_mm").unwrap()
                ),
                "NORTH / EAST / UP",
            ),
            format!("   NOAZI{:8.2}{variation:8.2}{:8.2}\n", 9.0, 9.0),
            line("   G01".into(), "END OF FREQUENCY"),
            line(String::new(), "END OF ANTENNA"),
        ]
        .concat()
    };
    let zenith = (90.0 - v.number("elevation_degrees")?).to_radians();
    let azimuth = v.number("azimuth_degrees")?.to_radians();
    let correction = |variation: f64| {
        let read = read_antennas(text(variation).as_bytes(), options).map_err(say)?;
        let antenna = read.antennas.first().ok_or(format!("no antenna, {:?}", read.report))?;
        let value = antenna.range_correction_m(System::Gps, 1, zenith, azimuth);
        value.map(|metres| metres * 1000.0).ok_or("no value".to_owned())
    };
    Ok(Actual::new()
        .number("range_correction_mm", correction(v.number("variation_mm")?)?)
        .number("offset_part_mm", correction(0.0)?))
}

fn compute(v: &Vector) -> Result<Actual, String> {
    let table = LeapSecondTable::built_in();
    let options = ReadOptions::new("vector", &table);
    match v.operation.as_str() {
        "read-observations" => observations(v, &options),
        "expand-crinex" => crinex(v, &options),
        "read-navigation" => navigation(v, &options),
        "antenna-correction" => antenna(v, &options),
        other => Err(format!("unknown operation {other}")),
    }
}

#[test]
fn examples_of_the_documents() {
    let summary = run_all("formats", compute).unwrap();
    println!("{summary}");
    assert!(summary.failures.is_empty(), "{summary}");
    assert!(summary.run >= 5, "only {} vectors were found", summary.run);
}

/// One unit more in the last digit of an expected value must make the vector fail: one of each kind.
#[test]
fn a_changed_last_digit_is_found() {
    for (file, name, last_digit) in [
        ("rinex2-observation-first-satellite.json", "L1", 1e-3),
        ("rinex3-observation-glab-columns.json", "clock_offset_s", 1e-12),
        ("crinex1-three-epochs.json", "L1_3", 1e-3),
        ("rinex3-navigation-galileo-fnav.json", "bias_s", 1e-15),
        ("antex-range-correction.json", "range_correction_mm", 1e-4),
    ] {
        let mut vector = load(&folder_of("formats").join(file)).unwrap();
        assert_eq!(vector.differences(&compute(&vector).unwrap()), Vec::<String>::new(), "{file}");
        let right = vector.expected[name].as_f64().unwrap();
        vector.expected.insert(name.to_owned(), (right + last_digit).into());
        assert_eq!(vector.differences(&compute(&vector).unwrap()).len(), 1, "{file}");
    }
}
