//! Each form of docs/number-forms.tsv is in the C header, or the function has no scalar binding.
use std::fs;
use std::path::Path;

fn read(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(name);
    fs::read_to_string(path).unwrap_or_default()
}

/// The declaration line of a function of the headers.
fn declaration<'a>(header: &'a str, name: &str) -> Option<&'a str> {
    let start = format!(" rm_chemprops_{name}(");
    header.lines().find(|line| line.contains(&start))
}

/// A list, a structure or a measured input needs a buffer that the library would allocate.
fn has_buffer_input(line: &str) -> bool {
    let params = line.split_once('(').map_or("", |(_, rest)| rest);
    let params = params.split_once(')').map_or("", |(inside, _)| inside);
    params.contains("const ") || params.contains("size_t") || params.contains("rm_measured")
}

#[test]
fn each_form_of_the_list_is_in_the_header_or_the_function_has_a_buffer_input() {
    let header = read("capi/include/ricemath_chemprops.h")
        + &read("capi/include/ricemath_chemprops_uncertain.h");
    let table = read("docs/number-forms.tsv");
    assert!(
        table.lines().count() > 2,
        "docs/number-forms.tsv is missing or empty"
    );
    let mut checked = 0;
    for line in table.lines().skip(1) {
        let cells: Vec<&str> = line.split('\t').collect();
        let (function, f32_form, ratio, integer) = (cells[1], cells[3], cells[5], cells[6]);
        let Some(plain) = declaration(&header, function) else {
            continue;
        };
        if f32_form != "-" {
            assert!(
                declaration(&header, &format!("{function}_f32")).is_some(),
                "no _f32 of {function}"
            );
        }
        for (form, column) in [("ratio", ratio), ("i64", integer)] {
            if column == "-" {
                assert!(declaration(&header, &format!("{function}_{form}")).is_none());
                continue;
            }
            let found = declaration(&header, &format!("{function}_{form}"));
            assert!(
                found.is_some() || has_buffer_input(plain),
                "no _{form} of {function}, and its inputs are scalar"
            );
            assert!(
                found.is_none() || !has_buffer_input(plain),
                "{function}: form with a buffer"
            );
            checked += 1;
        }
    }
    assert!(checked > 20, "only {checked} forms were checked");
}
