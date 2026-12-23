//! Checks the More detail and How it fits paragraphs of every function in `docs/pages/functions.md`.

use std::fs;

fn page() -> String {
    fs::read_to_string("docs/pages/functions.md").expect("page")
}

/// Returns the function sections: a heading name and its body.
fn functions(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for part in text.split("\n### ").skip(1) {
        let (name, body) = part.split_once('\n').expect("heading");
        if body.contains("**In plain words:**") {
            out.push((name.trim().to_string(), body.to_string()));
        }
    }
    out
}

fn sentences(p: &str) -> usize {
    p.matches(". ").count() + usize::from(p.trim_end().ends_with('.'))
}

fn paragraph<'a>(body: &'a str, label: &str) -> &'a str {
    let start = body.find(label).expect("label") + label.len();
    let rest = &body[start..];
    rest[..rest.find("\n\n").unwrap_or(rest.len())].trim()
}

#[test]
fn every_function_has_detail_and_fit_in_place() {
    let text = page();
    let fns = functions(&text);
    assert!(fns.len() >= 53);
    for (name, body) in &fns {
        let plain = body.find("**In plain words:**").unwrap();
        let detail = body
            .find("**More detail:**")
            .unwrap_or_else(|| panic!("{name}"));
        let fit = body
            .find("**How it fits:**")
            .unwrap_or_else(|| panic!("{name}"));
        let inputs = body.find("**Inputs:**").unwrap_or_else(|| panic!("{name}"));
        assert!(
            plain < detail && detail < fit && fit < inputs,
            "{name} order"
        );
        for label in ["**Result:**", "**It fails when:**", "**Method:**"] {
            assert!(body.contains(label), "{name} {label}");
        }
    }
}

#[test]
fn detail_has_two_to_six_sentences_and_a_reading_link() {
    let text = page();
    for (name, body) in functions(&text) {
        let d = paragraph(&body, "**More detail:**");
        assert!((2..=6).contains(&sentences(d)), "{name}: {}", sentences(d));
        assert!(
            d.contains("](https://en.wikipedia.org/wiki/"),
            "{name} link"
        );
    }
}

#[test]
fn fit_has_one_to_three_sentences_and_a_valid_function_link() {
    let text = page();
    let fns = functions(&text);
    let names: Vec<&str> = fns.iter().map(|(n, _)| n.as_str()).collect();
    for (name, body) in &fns {
        let f = paragraph(body, "**How it fits:**");
        assert!((1..=3).contains(&sentences(f)), "{name}: {}", sentences(f));
        let mut ok = false;
        for piece in f.split("](#").skip(1) {
            let target = &piece[..piece.find(')').unwrap()];
            assert!(names.contains(&target), "{name} -> {target}");
            ok |= target != name;
        }
        assert!(ok, "{name} has no link to another function");
    }
}

#[test]
fn reading_links_stay_out_of_citations() {
    let text = page();
    for (name, body) in functions(&text) {
        let d = paragraph(&body, "**More detail:**");
        assert!(!d.contains("Citation"), "{name}");
    }
}
