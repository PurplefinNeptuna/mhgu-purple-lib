mod common;
use common::Bytes;
use purple_lib_core::api;

/// One list of names in every copy: `api::EXPORTS` is the linker's list; `API.md` names those and
/// `purplelib_on_register`; the C++ header and both examples define `purplelib_on_register` and
/// name nothing else.
#[test]
fn every_copy_of_the_export_list_names_the_same_functions() {
    let file = |path: &str| std::fs::read_to_string(format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let names = |text: &str| {
        let mut found = std::collections::BTreeSet::new();
        for (at, _) in text.match_indices("purplelib_") {
            let name: String = text[at..]
                .chars()
                .take_while(|c| c.is_ascii_lowercase() || *c == '_')
                .collect();
            // The prefix alone, as the rule about the table's entry names writes it.
            if name != "purplelib_" {
                found.insert(name);
            }
        }
        found
    };
    let exports: std::collections::BTreeSet<String> = api::EXPORTS
        .iter()
        .map(|name| String::from_utf8(name.to_vec()).unwrap())
        .collect();
    assert_eq!(exports.len(), api::EXPORTS.len(), "no name twice");
    assert_eq!(names(&file("link/exported.txt")), exports, "link/exported.txt");
    let client = String::from_utf8(api::CLIENT_EXPORT.to_vec()).unwrap();
    let mut all = exports.clone();
    all.insert(client.clone());
    let doc = file("API.md");
    assert_eq!(names(&doc), all, "API.md");
    let header = &doc[doc.find("```c").unwrap()..];
    let header = &header[..header.find("```\n").unwrap()];
    assert!(
        header.contains(&format!("void {client}(const PurpleLibApi *api);")),
        "API.md header"
    );
    assert!(doc.contains(&format!("API version {}", api::API_VERSION)));
    for path in [
        "examples/cpp/purplelib.h",
        "examples/cpp/example.cpp",
        "examples/rust/purplelib.rs",
        "examples/rust/example.rs",
    ] {
        let found = names(&file(path));
        assert!(found.contains(&client) && found.is_subset(&all), "{path}: {found:?}");
    }
    // The table's entries, in `api::Api`'s order, in the header and in `API.md`'s copy of it.
    let entries = [
        "version;",
        "(*add_options)(",
        "(*add_help)(",
        "(*hold_input)(",
        "(*options_shown)(",
        "(*options_row)(",
        "(*add_set_help)(",
        "(*help_shown)(",
    ];
    for (path, text) in [
        ("examples/cpp/purplelib.h", file("examples/cpp/purplelib.h")),
        ("API.md", header.to_string()),
    ] {
        let table = &text[..text.find("} PurpleLibApi;").unwrap()];
        let table = &table[table.rfind("typedef struct {").unwrap()..];
        let places: Vec<usize> = entries
            .iter()
            .map(|e| table.find(e).unwrap_or_else(|| panic!("{path}: {e}")))
            .collect();
        assert!(places.is_sorted(), "{path}: table order");
        assert_eq!(table.matches("(*").count(), entries.len() - 1, "{path}: table entries");
    }
    let header = file("examples/cpp/purplelib.h");
    assert!(header.contains(&format!("#define PURPLELIB_API_VERSION {}u", api::API_VERSION)));
}

/// The symbol reader on this build's own NRO, loaded at base 0 (Forge maps segments at their file
/// offsets): it must find each export where nm puts it, as it must find a mod's
/// `purplelib_on_register`.
#[test]
fn the_symbol_reader_finds_exports_in_the_real_nro() {
    use purple_lib_core::nro::nro_symbol;
    let (Ok(nro), Ok(symbols)) = (std::env::var("PURPLE_NRO"), std::env::var("PURPLE_SYMBOLS")) else {
        panic!("PURPLE_NRO not set: run ./build.sh test after a build");
    };
    let mut memory = Bytes(std::fs::read(nro).unwrap());
    let listing = std::fs::read_to_string(symbols).unwrap();
    for name in api::EXPORTS
        .iter()
        .map(|name| std::str::from_utf8(name).unwrap())
        .chain(["forge_onInit"])
    {
        let nm = listing
            .lines()
            .find_map(|l| {
                l.strip_suffix(&format!(" T {name}"))
                    .map(|a| u32::from_str_radix(a, 16).unwrap())
            })
            .unwrap_or_else(|| panic!("{name} not in nm"));
        assert_eq!(nro_symbol(&mut memory, 0, name.as_bytes()), Some(nm), "{name}");
    }
    // Purple-lib does not export the mods' function, so it never calls itself.
    assert_eq!(nro_symbol(&mut memory, 0, api::CLIENT_EXPORT), None);
    // Memory that is no NRO: a wrong base, a short image, wild offsets.
    assert_eq!(nro_symbol(&mut memory, 0x1000, b"forge_onInit"), None);
    assert_eq!(nro_symbol(&mut Bytes(vec![0xff; 0x40]), 0, b"forge_onInit"), None);
    let mut wild = Bytes(vec![0; 0x100]);
    wild.0[0x10..0x14].copy_from_slice(b"NRO0");
    wild.0[4..8].copy_from_slice(&0xffff_fff0u32.to_le_bytes());
    assert_eq!(nro_symbol(&mut wild, 0x80, b"forge_onInit"), None);
}
