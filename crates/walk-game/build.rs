use std::fmt::Write as _;
use std::path::PathBuf;

fn main() {
    println!("cargo::rerun-if-changed=../walk-world/data/building.json");
    let graph: serde_json::Value =
        serde_json::from_str(walk_stairs::BUILDING_JSON).expect("the canonical building parses");
    let mut source = String::from("&[\n");
    for link in graph["links"].as_array().expect("the building has links") {
        if link["kind"] != "stair" {
            continue;
        }
        let [first, second] = link["floors"]
            .as_array()
            .expect("a stair names floors")
            .as_slice()
        else {
            panic!("a stair must connect exactly two floors");
        };
        let first = first.as_str().expect("the first floor code is a string");
        let second = second.as_str().expect("the second floor code is a string");
        writeln!(source, "    ({first:?}, {second:?}),").expect("writing to a String succeeds");
    }
    source.push_str("]\n");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo provides OUT_DIR"));
    std::fs::write(out.join("stair_links.rs"), source).expect("write the stair connection table");
}
