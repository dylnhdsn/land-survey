//! Finds the sample files (`docs/dev/SAMPLES.md`) and checks their hashes.
#![allow(clippy::unwrap_used, clippy::expect_used, dead_code)]

use std::path::PathBuf;

/// SHA-256 (FIPS 180-4), so that the tests need no crate for it.
#[allow(clippy::many_single_char_names)]
pub fn sha256(data: &[u8]) -> String {
    // The constants are the first 32 bits of the fractions of the roots of the first primes.
    let primes: Vec<u32> =
        (2_u32..).filter(|n| (2..*n).take_while(|d| d * d <= *n).all(|d| n % d != 0)).take(64).collect();
    let root = |prime: u32, cube: bool| {
        // Largest x with (x / 2^32)^k <= prime, by bisection in whole numbers.
        let (mut low, mut high) = (0_u128, 1_u128 << 37);
        while high - low > 1 {
            let middle = u128::midpoint(low, high);
            let fits = if cube {
                // Exact: the product stays below 2^111. Rounding here gives wrong constants.
                middle * middle * middle <= u128::from(prime) << 96
            } else {
                middle * middle <= u128::from(prime) << 64
            };
            if fits { low = middle } else { high = middle }
        }
        low as u32
    };
    let k: Vec<u32> = primes.iter().map(|p| root(*p, true)).collect();
    let mut h: Vec<u32> = primes.iter().take(8).map(|p| root(*p, false)).collect();
    let mut message = data.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend((data.len() as u64 * 8).to_be_bytes());
    for block in message.chunks(64) {
        let mut w: Vec<u32> = block.chunks(4).map(|c| u32::from_be_bytes(c.try_into().unwrap())).collect();
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w.push(w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1));
        }
        let mut v = h.clone();
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(k[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let t2 = s0.wrapping_add((v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]));
            v.rotate_right(1);
            v[0] = t1.wrapping_add(t2);
            v[4] = v[4].wrapping_add(t1);
        }
        h.iter_mut().zip(v).for_each(|(h, v)| *h = h.wrapping_add(v));
    }
    h.iter().map(|word| format!("{word:08x}")).collect()
}

/// The example of FIPS 180-4 for the text "abc".
#[test]
fn sha256_of_the_standard() {
    assert_eq!(sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
}

fn folder() -> PathBuf {
    std::env::var_os("LANDSURVEY_SAMPLES").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../land-survey-samples"),
        PathBuf::from,
    )
}

/// The bytes of a sample, or `None` with a message when it is not here. A sample that is marked
/// `barred`, is not in the index or has another hash than the index is an error, not a skip.
pub fn sample(path: &str) -> Option<Vec<u8>> {
    let Ok(bytes) = std::fs::read(folder().join(path)) else {
        println!("SKIPPED: the sample {path} is not here; set LANDSURVEY_SAMPLES to the samples folder");
        return None;
    };
    let index = std::fs::read_to_string(folder().join("INDEX.tsv")).unwrap();
    let mut rows = index.lines().map(|row| row.split('\t').collect::<Vec<_>>());
    let head = rows.next().unwrap();
    let column = |name: &str| head.iter().position(|title| *title == name).unwrap();
    let row = rows.find(|row| row[column("path")] == path).expect("no row in the index");
    assert_eq!(row[column("barred")], "no", "{path} comes from a closed server");
    assert_eq!(row[column("sha256")], sha256(&bytes), "{path} was changed");
    Some(bytes)
}
