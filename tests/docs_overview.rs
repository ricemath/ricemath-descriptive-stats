//! Checks the overview, glossary, function map and drawings of `docs/pages/functions.md`.

use ricemath_descriptive_stats::moments::mean;
use ricemath_descriptive_stats::order::median;
use std::fs;

fn page() -> String {
    fs::read_to_string("docs/pages/functions.md").expect("page")
}

fn section<'a>(text: &'a str, head: &str) -> &'a str {
    let start = text.find(head).expect("heading");
    let rest = &text[start + head.len()..];
    &rest[..rest.find("\n## ").unwrap_or(rest.len())]
}

fn bullets(open: &str, head: &str) -> usize {
    let s = &open[open.find(head).unwrap() + head.len()..];
    s[..s.find("\n### ").unwrap_or(s.len())]
        .lines()
        .filter(|l| l.starts_with("- "))
        .count()
}

#[test]
fn approachable_library_overview() {
    let text = page();
    let open = section(&text, "\n## In plain words");
    assert!((3..=8).contains(&bullets(open, "### What you can do with it")));
    assert!((2..=5).contains(&bullets(open, "### Who uses it")));
    let topics = &open[open.find("### Main topics").unwrap()..];
    assert!(
        topics
            .lines()
            .filter(|l| l.contains("en.wikipedia.org/wiki/"))
            .count()
            >= 6
    );
    let first = open.trim().split("\n\n").next().unwrap();
    assert!((1..=2).contains(&first.matches('.').count()));
    for link in open.split("](#").skip(1) {
        let anchor = link.split(')').next().unwrap();
        assert!(text.contains(&format!("\n### {anchor}\n")), "{anchor}");
    }
}

#[test]
fn verified_worked_example() {
    let mut d = [3.0_f64, 5.0, 4.0, 9.0, 4.0];
    assert_eq!(mean(&d).unwrap(), 5.0);
    assert_eq!(median(&mut d).unwrap(), 4.0);
    let text = page();
    assert!(text.contains("3, 5, 4, 9 and 4"));
    assert!(text.contains("The `mean` is 5 days. The `median` is 4 days."));
    let picture = fs::read_to_string("docs/images/mean-median.svg").unwrap();
    for label in [
        ">3</text>",
        ">4</text>",
        ">5</text>",
        ">9</text>",
        ">median 4</text>",
        ">mean 5</text>",
    ] {
        assert!(picture.contains(label), "{label}");
    }
    assert_eq!(picture.matches("<circle ").count(), d.len());
}

#[test]
fn explained_terminology() {
    let text = page();
    let open = section(&text, "\n## In plain words");
    assert!(open.contains("<abbr title=\"the middle value of a sorted list\">median</abbr>"));
    for term in [
        "mean",
        "rank",
        "quantile",
        "variance",
        "Robust",
        "moments",
        "correlation",
    ] {
        let end = format!("\">{term}</abbr>");
        assert!(open.contains(&end), "first-use hover: {term}");
    }
    let gl = section(&text, "\n## Words to know");
    for t in [
        "Mean",
        "Median",
        "Variance",
        "Correlation",
        "P-value",
        "Odds ratio",
    ] {
        assert!(
            gl.contains(&format!("**[{t}](https://en.wikipedia.org/wiki/")),
            "{t}"
        );
    }
}

#[test]
fn function_group_map() {
    let text = page();
    let w = text.find("\n## Words to know").unwrap();
    let f = text.find("\n## How the parts fit together").unwrap();
    let c = text.find("\n## Common input rules").unwrap();
    assert!(w < f && f < c);
    assert_eq!(text[w + 1..].find("\n## ").unwrap() + w + 1, f);
    let fit = &text[f..c];
    for flow in [
        "pass the sorted slice to `quantile_sorted`",
        "take the original paired measurements",
        "do not take a precomputed coefficient",
        "do not need summary results",
    ] {
        assert!(fit.contains(flow), "{flow}");
    }
    for name in [
        "rank",
        "quantile_sorted",
        "trimmed_mean",
        "mann_whitney",
        "fisher_exact",
        "pearson_test",
    ] {
        assert!(fit.contains(&format!("`{name}`")), "{name}");
        assert!(text.contains(&format!("\n### {name}\n")), "{name}");
    }
}

fn drawings() -> Vec<(String, String)> {
    let mut v = Vec::new();
    for e in fs::read_dir("docs/images").expect("dir") {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "svg") {
            v.push((p.display().to_string(), fs::read_to_string(&p).unwrap()));
        }
    }
    v
}

#[test]
fn safe_embedded_drawings() {
    let text = page();
    let svgs = drawings();
    assert!((1..=4).contains(&svgs.len()));
    for (path, s) in &svgs {
        assert!(s.len() <= 40_960, "{path}");
        assert!(s.contains("<title") && s.contains("<desc"), "{path}");
        for bad in [
            "<script",
            " onload=",
            " onclick=",
            "href",
            "xlink",
            "@font-face",
            "<image",
            "url(",
        ] {
            assert!(!s.contains(bad), "{path}: {bad}");
        }
        for tag in s.split('<').skip(1) {
            for attribute in tag.split('>').next().unwrap().split_whitespace() {
                assert!(
                    !(attribute.to_ascii_lowercase().starts_with("on") && attribute.contains('=')),
                    "{path}: event attribute {attribute}"
                );
            }
        }
        let name = path.rsplit('/').next().unwrap();
        let at = text.find(&format!("](../images/{name})")).expect("link");
        let alt = &text[text[..at].rfind("![").unwrap() + 2..at];
        assert!(alt.len() > 10, "alt text {name}");
    }
}

#[test]
fn readable_accurate_drawings() {
    for (path, s) in drawings() {
        for part in s.split("font-size=\"").skip(1) {
            let size: u32 = part[..part.find('"').unwrap()].parse().unwrap();
            assert!(size >= 12, "{path}");
        }
        assert!(
            s.contains("<rect width=") && s.contains("fill=\"#ffffff\""),
            "{path}: background"
        );
        assert!(s.contains("not to scale"), "{path}: caption");
    }
}

#[test]
fn overview_guardrails() {
    let text = page();
    assert!(text.contains("\n## Common input rules") && text.contains("\n### sort_values"));
    assert!(text.trim_end().ends_with("<!-- user-page -->"));
}
