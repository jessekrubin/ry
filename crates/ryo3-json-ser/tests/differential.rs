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
    for len in 1..=80usize {
        for pos in 0..len {
            for c in ['"', '\\', '\n', '\u{0}', '\u{1f}', '\u{7f}', 'é', '❤'] {
                let mut s: String = (0..len)
                    .map(|i| char::from(b'a' + (i % 26) as u8))
                    .collect();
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

#[test]
fn strings_random() {
    let mut next = rng(3);
    let alphabet: Vec<char> = "abcXYZ 0189\"\\/\n\r\t\u{8}\u{c}\u{0}\u{1}\u{1f}\u{7f}é❤𝄞"
        .chars()
        .collect();
    for _ in 0..20_000 {
        let len = (next() % 100) as usize;
        let dense = next() % 4 == 0;
        let s: String = (0..len)
            .map(|_| {
                if dense || next() % 16 == 0 {
                    alphabet[(next() % alphabet.len() as u64) as usize]
                } else {
                    (b'a' + (next() % 26) as u8) as char
                }
            })
            .collect();
        check(&s);
        let m: BTreeMap<&str, &str> = [(s.as_str(), s.as_str())].into();
        check(&m);
    }
}

/// a struct whose field names are chosen at runtime
struct Fields(Vec<(&'static str, i64)>);

impl Serialize for Fields {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct as _;
        let mut st = s.serialize_struct("Fields", self.0.len())?;
        for (k, v) in &self.0 {
            st.serialize_field(k, v)?;
        }
        st.end()
    }
}

struct StructV(&'static str);
impl Serialize for StructV {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStructVariant as _;
        let mut t = s.serialize_struct_variant("E", 3, self.0, 2)?;
        t.serialize_field(self.0, &true)?;
        t.serialize_field("b", &())?;
        t.end()
    }
}

#[test]
fn struct_keys_and_variants() {
    const NAME: &str = "abcdefghijklmnopqrst";
    let mut keys: Vec<&'static str> = (0..=NAME.len()).map(|n| &NAME[..n]).collect();
    keys.extend([
        "a\"b",
        "tab\there",
        "\\",
        "\u{1}",
        "é",
        "❤❤❤❤",
        "twelve_bytes",
        "thirteen_byte",
    ]);
    for &k in &keys {
        check(&Fields(vec![(k, 1)]));
        check(&Fields(vec![(k, 1), (k, -2), ("z", 3)]));
        check(&StructV(k));
    }
    check(&Fields(vec![]));
    let nested: Vec<Fields> = keys.iter().map(|&k| Fields(vec![(k, 7)])).collect();
    check(&nested);
}

#[test]
fn mixed_blocks_and_buffer_growth() {
    let ascii: String = (0..=127u8).map(char::from).collect();
    // every ASCII byte in every lane, incl the partial last block
    for offset in 0..16 {
        check(&format!(
            "{}{}{}",
            "a".repeat(offset),
            ascii,
            "日".repeat(offset)
        ));
    }
    check(&["\0".repeat(8192), "é".repeat(4097), ascii]);
}

#[test]
fn escape_lengths_and_scan_boundaries() {
    // bytes that expand to 1, 2 and 6
    // every mix of escaped/plain positions
    for bits in 0..=u16::MAX {
        let mut s = String::with_capacity(16);
        for i in 0..16 {
            s.push(if bits & (1 << i) == 0 {
                'x'
            } else if i % 2 == 0 {
                '\n'
            } else {
                '\x1f'
            });
        }
        check(&s);
    }

    for i in 0..=80 {
        let s = format!("{}\\]{}\x01日本語", "é".repeat(i), "x".repeat(80 - i));
        check(&s);
    }
}

#[test]
fn dense_escapes_followed_by_clean_text() {
    // back to scanning at every alignment, incl inside UTF-8
    for prefix in 0..8 {
        for len in 55..=72 {
            let s = format!(
                "{}\n\x01{}🌱{}\\\"",
                "a".repeat(prefix),
                "x".repeat(len),
                "日".repeat(50)
            );
            check(&s);
        }
    }
}

#[test]
fn large_string_growth() {
    for len in [65_535, 65_536, 65_537, 100_000] {
        let plain = "x".repeat(len);
        let controls = "\0".repeat(len);
        let mixed = format!("{plain}🌱\n{controls}é\\\"");
        check(&[&plain, &mixed, &controls, &plain]);
        check(&BTreeMap::from([(mixed.as_str(), plain.as_str())]));
    }
}

#[test]
fn large_formatted_string() {
    // parts can split a multibyte char; `collect_str` writes its quotes separately
    struct Formatted(String);
    impl Serialize for Formatted {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            serializer.collect_str(&self.0)
        }
    }
    check(&Formatted("🌱日é\n\x1f".repeat(30_000)));
}

#[test]
fn large_clean_strings_use_existing_capacity() {
    let values = vec!["a".repeat(100_000); 8];
    let mut ser = ryo3_json_ser::Serializer::compact_with_capacity(801_024);
    values.serialize(&mut ser).expect("ry");
    let out = ser.into_inner();
    assert_eq!(out, serde_json::to_vec(&values).expect("serde_json"));
    assert_eq!(out.capacity(), 801_024);
}
