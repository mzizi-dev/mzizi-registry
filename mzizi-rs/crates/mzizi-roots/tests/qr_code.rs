//! The QR code is the one `qr-code.ts` draws: the same squares for the same text, at every size.

use std::fs;
use std::path::PathBuf;

use mzizi_roots::components::qr_code::{QrEcc, QrMatrix, matrix, path};
use serde_json::Value;

fn bits(m: &QrMatrix) -> String {
    m.dark.iter().map(|d| if *d { '1' } else { '0' }).collect()
}

fn fnv1a64(s: &str) -> String {
    let hash = s.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}

#[test]
fn it_draws_the_squares_the_typescript_one_does() {
    let file = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../__tests__/fixtures/device-code.cases.json");
    let cases: Value = serde_json::from_str(&fs::read_to_string(file).unwrap()).unwrap();
    let seed = cases["seed"].as_str().unwrap();
    let all = cases["qr"].as_array().unwrap();
    assert!(all.len() > 100);
    for case in all {
        let ecc = QrEcc::ALL
            .iter()
            .copied()
            .find(|e| e.slug() == case["ecc"])
            .unwrap();
        let length = case["length"].as_u64().unwrap() as usize;
        let text: String = seed.chars().cycle().take(length).collect();
        let drawn = matrix(&text, ecc);
        let Some(version) = case["version"].as_u64() else {
            assert_eq!(drawn, None, "{case}");
            continue;
        };
        let drawn = drawn.unwrap();
        assert_eq!(drawn.size as u64, version * 4 + 17, "{case}");
        assert_eq!(fnv1a64(&bits(&drawn)), case["fnv1a64"], "{case}");
    }
}

#[test]
fn a_run_of_dark_squares_is_one_piece() {
    let m = QrMatrix {
        size: 3,
        dark: vec![true, true, false, false, false, false, false, true, true],
    };
    assert_eq!(path(&m, 4), "M4 4h2v1h-2zM5 6h2v1h-2z");
}
