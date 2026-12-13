//! `timespan_seconds` against `TimeSpan.FromSeconds(x).TotalSeconds` dumped from .NET 8 by
//! `tools/golden` (`timespan` mode).

use ballistic_calculator::time::timespan_seconds;

#[test]
fn matches_dotnet_bit_for_bit() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/data/golden/timespan.tsv"
    );
    let text = std::fs::read_to_string(path).expect("golden file");
    let bits = |hex: &str| f64::from_bits(u64::from_str_radix(hex, 16).expect("hex"));
    let mut count = 0;
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let fields: Vec<&str> = line.split('\t').collect();
        let (x, expected) = (bits(fields[0]), bits(fields[2]));
        let actual = timespan_seconds(x).expect("in range");
        assert_eq!(
            actual.to_bits(),
            expected.to_bits(),
            "x = {x:e}: .NET {expected:e}, Rust {actual:e}"
        );
        count += 1;
    }
    assert!(count > 4000, "{count} values");
}
