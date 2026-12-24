// SPDX-License-Identifier: MPL-2.0

//! Turns the comments of the tokens into a table, for the Tokens page: a line
//! `("size.button", "Height of a button")` for each item of the lists in
//! `uui-theme`. Only this crate has the text, so an app does not carry it.

use std::fmt::Write;

fn main() {
    let mut table = String::from("&[\n");
    for file in ["../uui-theme/src/token.rs", "../uui-theme/src/style.rs"] {
        println!("cargo::rerun-if-changed={file}");
        let source = std::fs::read_to_string(file).expect(file);
        for list in source.split("\nlisted! {").skip(1) {
            let mut lines = list.split("\n}").next().unwrap_or("").lines().map(str::trim);
            let list = lines.find_map(|l| l.strip_suffix(" {")).expect("the name of a list");
            let group = match list {
                "Size" => "size",
                "Corner" => "corner",
                "ColorRole" => "color",
                "TextRole" => "text",
                "Effect" => "effect",
                "Animation" => "motion",
                _ => panic!("{list} is not a list of tokens"),
            };
            let mut about = String::new();
            for line in lines {
                if let Some(text) = line.strip_prefix("///") {
                    about.push_str(text);
                } else if let Some((_, name)) = line.split_once(" = ") {
                    let name = name.trim_matches([',', '"']);
                    writeln!(table, "({:?}, {:?}),", format!("{group}.{name}"), about.trim().trim_end_matches('.').replace('`', "")).unwrap();
                    about.clear();
                }
            }
        }
    }
    table.push(']');
    std::fs::write(std::path::Path::new(&std::env::var_os("OUT_DIR").unwrap()).join("meanings.rs"), table).unwrap();
}
