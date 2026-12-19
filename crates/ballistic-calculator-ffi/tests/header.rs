//! `include/ballistic_calculator.h` is the cbindgen output of the current source.
//!
//! Regenerate it with `BC_UPDATE_HEADER=1 cargo test -p ballistic-calculator-ffi --test header`.

use std::path::Path;

fn generate() -> String {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let config = cbindgen::Config::from_file(dir.join("cbindgen.toml")).expect("cbindgen.toml");
    let mut header = Vec::new();
    cbindgen::Builder::new()
        .with_crate(dir)
        .with_config(config)
        .generate()
        .expect("cbindgen")
        .write(&mut header);
    String::from_utf8(header).expect("UTF-8")
}

#[test]
fn header_is_current() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("include/ballistic_calculator.h");
    let generated = generate();
    if std::env::var_os("BC_UPDATE_HEADER").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &generated).unwrap();
    }
    let committed = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        committed == generated,
        "{} is out of date: run BC_UPDATE_HEADER=1 cargo test -p ballistic-calculator-ffi --test header",
        path.display()
    );
}

#[test]
fn header_declares_every_exported_function() {
    let source = include_str!("../src/lib.rs");
    let exported: Vec<&str> = source
        .split("#[unsafe(no_mangle)]")
        .skip(1)
        .map(|item| {
            let name = item.split("fn ").nth(1).unwrap();
            &name[..name.find('(').unwrap()]
        })
        .collect();
    assert_eq!(exported.len(), 27);
    let header = generate();
    for name in &exported {
        assert!(
            header.contains(&format!("{name}(")),
            "{name} is not in the header"
        );
    }
    // and nothing else: every `bc_name(` of the header (the comments have no `(` right after a
    // name)
    let declared = header
        .split("bc_")
        .skip(1)
        .filter(|rest| {
            let end = rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .unwrap_or(rest.len());
            rest[end..].starts_with('(')
        })
        .count();
    assert_eq!(declared, exported.len());
}
