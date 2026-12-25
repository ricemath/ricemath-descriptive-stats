//! Checks guidance for public functions, including trait methods and batch calls.

use std::fs;
use std::path::Path;

mod tool_present;
use tool_present::tool_present;

fn inspect(path: &Path) -> usize {
    let source = fs::read_to_string(path).expect("source");
    let mut docs = String::new();
    let mut count = 0;
    let mut float_trait = false;
    for line in source.lines() {
        let line = line.trim();
        if line.starts_with("pub trait Float:") {
            float_trait = true;
        }
        if line == "}" {
            float_trait = false;
        }
        if let Some(doc) = line.strip_prefix("///") {
            docs.push_str(doc.trim_start());
            docs.push('\n');
            continue;
        }
        let function = line.starts_with("pub fn ")
            || line.starts_with("pub const fn ")
            || (float_trait && line.starts_with("fn "));
        if function {
            count += 1;
            let first = docs.split("\n\n").next().unwrap_or_default();
            assert!(first.contains("Use "), "{}: {line}: usage", path.display());
            let related = docs
                .split("# See also")
                .nth(1)
                .or_else(|| docs.split("# How it fits").nth(1))
                .unwrap_or_else(|| panic!("{}: {line}: related guidance", path.display()));
            assert!(
                related.contains("[`"),
                "{}: {line}: intra-doc link",
                path.display()
            );
            assert!(
                related.contains("https://en.wikipedia.org/wiki/"),
                "{}: {line}: reading link",
                path.display()
            );
        }
        if !line.starts_with("#[") {
            docs.clear();
        }
    }
    count
}

#[test]
fn public_function_guidance() {
    let mut count = 0;
    for entry in fs::read_dir("src").expect("source directory") {
        let path = entry.expect("source entry").path();
        if path.extension().is_some_and(|extension| extension == "rs") {
            count += inspect(&path);
        }
    }
    count += inspect(Path::new("src/batch/kernel.rs"));
    assert_eq!(count, 196, "complete public function inventory");
}

#[test]
#[ignore = "requires live Wikipedia access; run explicitly on a connected verifier"]
fn live_wikipedia_articles() {
    if !tool_present("node", "--version") {
        return;
    }
    let script = r"
import fs from 'node:fs';
const paths = ['docs/pages/functions.md', ...fs.readdirSync('src', {recursive:true})
    .filter(p => p.endsWith('.rs')).map(p => `src/${p}`)];
const pattern = /https:\/\/en\.wikipedia\.org\/wiki\/(?:[^\s<>()]|\([^()]*\))+/g;
const urls = [...new Set(paths.flatMap(p => fs.readFileSync(p, 'utf8').match(pattern) ?? []))];
const signal = AbortSignal.timeout(45000);
let next = 0;
await Promise.all(Array.from({length:8}, async () => {
    while (next < urls.length) {
        const url = urls[next++];
        const response = await fetch(url, {signal, redirect:'follow'});
        const title = (await response.text()).match(/<title>([^<]+)<\/title>/)?.[1];
        if (response.status !== 200 || new URL(response.url).hostname !== 'en.wikipedia.org'
            || !new URL(response.url).pathname.startsWith('/wiki/')
            || !title?.endsWith(' - Wikipedia') || /^(?:Page not found|Error) - Wikipedia$/i.test(title)) {
            throw new Error(`${url}: ${response.status}, ${title}`);
        }
        console.log(`${url} -> HTTP 200, ${title}`);
    }
}));
console.log(`${urls.length} distinct English Wikipedia articles verified`);
";
    let status = std::process::Command::new("node")
        .args(["--input-type=module", "-e", script])
        .status()
        .expect("Node is a project gate prerequisite");
    assert!(status.success(), "live article verification failed");
}
