//! Given/When/Then checks for the overview in `docs/pages/functions.md` and its drawings.
use ricemath_chem_props::antoine_pressure;
use std::fs;

fn page() -> String {
    fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/pages/functions.md"
    ))
    .unwrap()
}

fn section<'a>(text: &'a str, head: &str) -> &'a str {
    let start = text.find(head).unwrap();
    let rest = &text[start + head.len()..];
    let end = rest.find("\n## ").unwrap_or(rest.len());
    &rest[..end]
}

#[test]
fn approachable_library_introduction() {
    // Given the page, when the introduction is read, then the labelled lists have the counts.
    let page = page();
    let intro = section(&page, "## In plain words");
    let count = |label: &str| {
        let part = intro.split(label).nth(1).unwrap();
        let part = part.split("**").next().unwrap();
        part.lines().filter(|l| l.starts_with("- ")).count()
    };
    assert!((3..=8).contains(&count("**What you can do with it:**")));
    assert!((2..=5).contains(&count("**Who uses it:**")));
    assert!(intro.contains("**Main topics:**"));
    assert!(intro.contains("(#antoine_pressure)"));
    assert!(intro.contains("https://en.wikipedia.org/wiki/"));
}

#[test]
fn verified_worked_example() {
    // Given the example numbers, when the library runs, then it gives 10^-0.5.
    let p = antoine_pressure(4.5_f64, 1500.0, -60.0, 360.0).unwrap();
    assert!((p - 0.316_227_766_016_837_94).abs() < 1e-15);
    let page = page();
    assert!(page.contains("antoine_pressure(4.5, 1500.0, -60.0, 360.0)"));
    assert!(page.contains("0.316227766"));
}

#[test]
fn explained_terminology_and_function_group_map() {
    // Given the page, when the sections are read, then the map follows Words to know directly.
    let page = page();
    let words = page.find("## Words to know").unwrap();
    let fit = page.find("## How the parts fit together").unwrap();
    let next = page[words + 3..].find("\n## ").unwrap() + words + 3;
    assert_eq!(next + 1, fit);
    let words_text = section(&page, "## Words to know");
    assert!(words_text.contains("<abbr title="));
    assert!(words_text.contains("en.wikipedia.org/wiki/Vapor_pressure"));
    let map = section(&page, "## How the parts fit together");
    assert!(map.lines().filter(|l| l.starts_with("- ")).count() >= 5);
    assert!(map.contains("call order"));
}

#[test]
fn safe_referenced_and_readable_drawings() {
    // Given the drawings, when read, then they are small, safe and legible.
    let page = page();
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/images");
    let mut n = 0;
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("svg") {
            continue;
        }
        n += 1;
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.len() <= 40 * 1024);
        assert!(text.contains("<title>") && text.contains("<desc>"));
        for bad in [
            "<script",
            " on",
            "http://",
            "https://",
            "xlink:href",
            "<image",
            "@font-face",
            "<foreignObject",
        ] {
            let cleaned = text.replace("http://www.w3.org/2000/svg", "");
            let hit = if bad == " on" {
                cleaned.contains(" onload=")
                    || cleaned.contains(" onclick=")
                    || cleaned.contains(" onmouse")
            } else {
                cleaned.contains(bad)
            };
            assert!(!hit, "{path:?} has {bad}");
        }
        for part in text.split("font-size=\"").skip(1) {
            let size: f64 = part.split('"').next().unwrap().parse().unwrap();
            assert!(size >= 12.0);
        }
        assert!(text.contains("fill=\"#ffffff\""));
        let name = path.file_name().unwrap().to_str().unwrap();
        let link = format!("](../images/{name})");
        assert!(page.contains(&link), "{name} is not linked");
        let at = page.find(&link).unwrap();
        let alt_start = page[..at].rfind("![").unwrap();
        assert!(at - alt_start > 30, "alt text too short");
    }
    assert!((1..=4).contains(&n));
}

#[test]
fn overview_links_are_english_wikipedia_only() {
    // Given the page, when links are listed, then each Wikipedia link is the English site.
    let page = page();
    for part in page.split("wikipedia.org").skip(1) {
        assert!(part.starts_with("/wiki/"));
    }
    for part in page
        .split("//")
        .filter(|p| p.ends_with("wikipedia.org") || p.ends_with(".wikipedia.org"))
    {
        assert!(part.ends_with("en.wikipedia.org"));
    }
}

#[test]
fn first_terms_have_hover_definitions() {
    // Given the introduction, when terms first appear, then the reader can hover for their meaning.
    let page = page();
    let intro = section(&page, "## In plain words");
    for term in [
        "pure chemical",
        "mole",
        "ideal gas",
        "coefficient",
        "Antoine",
    ] {
        assert!(
            intro.contains(&format!(">{term}</abbr>")),
            "missing hover for {term}"
        );
    }
    assert!(intro.contains("t + c` must be above 0"));
    assert!(intro.contains("temperature unit"));
}

#[test]
fn group_drawing_follows_the_inputs() {
    // Given the group map, when the arrows are read, then sums feed estimates and coefficients feed heat calls.
    let drawing = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/images/function-groups.svg"
    ))
    .unwrap();
    for label in [
        "Counts + contributions",
        "group_sum",
        "Property estimates",
        "Your coefficients",
        "Ideal-gas heat",
    ] {
        assert!(drawing.contains(label), "missing input or step: {label}");
    }
    assert!(!drawing.contains("Group sum feeds constants"));
}
