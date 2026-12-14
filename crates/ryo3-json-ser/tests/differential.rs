//! testing against serde-json byte-4-byte
#![expect(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss
)]
use std::collections::BTreeMap;

use serde::Serialize;

fn check<T: Serialize + ?Sized>(v: &T) {
    assert_eq!(
        String::from_utf8(ryo3_json_ser::to_vec(v).expect("ry")).expect("utf8"),
        String::from_utf8(serde_json::to_vec(v).expect("serde_json")).expect("utf8"),
    );
    assert_eq!(
        String::from_utf8(ryo3_json_ser::to_vec_pretty(v).expect("ry")).expect("utf8"),
        String::from_utf8(serde_json::to_vec_pretty(v).expect("serde_json")).expect("utf8"),
    );
}

fn rng(seed: u64) -> impl FnMut() -> u64 {
    let mut x = seed;
    move || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    }
}

#[test]
fn floats() {
    let mut r = rng(1);
    let mut vs = vec![
        0.0,
        -0.0,
        0.1,
        1e-7,
        1e16,
        1e22,
        5e-324,
        9_007_199_254_740_993.0,
        f64::MAX,
        f64::MIN_POSITIVE,
        f64::NAN,
        f64::INFINITY,
    ];
    for _ in 0..100_000 {
        vs.push(f64::from_bits(r()));
        vs.push((r() % 1_000_000) as f64 / 1000.0);
        vs.push((r() >> (r() % 64)) as i64 as f64);
    }
    check(&vs);

    let fs: Vec<f32> = (0..100_000).map(|_| f32::from_bits(r() as u32)).collect();
    check(&fs);
}

#[test]
fn ints() {
    let mut r = rng(2);
    let mut vs: Vec<i64> = vec![i64::MIN, i64::MAX];
    for p in 0..19 {
        let t = 10i64.pow(p);
        vs.extend([t - 1, t, -t, -t + 1]);
    }
    vs.extend((0..100_000).map(|_| (r() >> (r() % 64)) as i64));
    check(&vs);

    check(&[u64::MAX]);
    check(&[u128::MAX]);
    check(&[i128::MIN, i128::MAX]);
}

#[test]
fn int_keys() {
    check(&BTreeMap::from([
        (i64::MIN, 1),
        (-1, 2),
        (0, 3),
        (i64::MAX, 4),
    ]));
    check(&BTreeMap::from([(u128::MAX, 1)]));
    check(&BTreeMap::from([(i128::MIN, 1)]));
    check(&BTreeMap::from([(u8::MAX, 1)]));
}

#[test]
fn bools_and_null() {
    check(&[Some(true), Some(false), None]);
    check(&BTreeMap::from([(true, 1), (false, 2)]));
}

struct FloatKeys(Vec<f64>);

impl Serialize for FloatKeys {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap as _;
        let mut m = s.serialize_map(Some(self.0.len()))?;
        for k in &self.0 {
            m.serialize_entry(k, &1)?;
            m.serialize_entry(&(*k as f32), &2)?;
        }
        m.end()
    }
}

#[test]
fn float_keys() {
    check(&FloatKeys(vec![
        0.0,
        -0.0,
        1.5,
        -1e-7,
        1e22,
        f64::from(f32::MAX),
        5e-324,
    ]));
}

#[test]
fn strings() {
    // escapable char at every position
    for len in 1..=40 {
        for pos in 0..len {
            for c in ['"', '\\', '\n', '\u{0}', '\u{1f}', '\u{7f}', 'é', '❤'] {
                let mut s = "a".repeat(len);
                s.replace_range(pos..=pos, c.encode_utf8(&mut [0; 4]));
                check(&s);
                check(&BTreeMap::from([(s.as_str(), 1)]));
            }
        }
    }
    check("");

    let mut r = rng(3);
    let chars: Vec<char> = "ab \"\\/\n\t\u{0}\u{1f}é❤𝄞".chars().collect();
    for _ in 0..10_000 {
        let s: String = (0..r() % 100)
            .map(|_| chars[(r() % chars.len() as u64) as usize])
            .collect();
        check(&s);
    }
}

#[derive(Serialize)]
struct Empty {}

#[derive(Serialize)]
struct Thing {
    a: i64,
    bool_field: bool,
    none: Option<f64>,
    s: String,
    v: Vec<u8>,
    e: Vec<Enum>,
}

#[derive(Serialize)]
enum Enum {
    Unit,
    Newtype(i32),
    Tuple(i32, String),
    Struct { x: u8, y: () },
}

#[test]
fn structs_and_enums() {
    check(&Empty {});
    check(&Thing {
        a: -1,
        bool_field: true,
        none: None,
        s: "x\"y".into(),
        v: vec![],
        e: vec![
            Enum::Unit,
            Enum::Newtype(1),
            Enum::Tuple(2, "z".into()),
            Enum::Struct { x: 3, y: () },
        ],
    });
}

#[test]
fn nesting() {
    let mut v = serde_json::json!([1, "x", {}]);
    for d in 0..40 {
        v = if d % 2 == 0 {
            serde_json::json!([v, d, []])
        } else {
            serde_json::json!({"k": v, "n": d, "e": {}})
        };
        check(&v);
    }
}
