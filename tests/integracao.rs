
use ara1519::json::{parse, Value};
use ara1519::nucleo::{analyze, demo, grafico_svg, sha256_hex};
fn get<'a>(v: &'a Value, k: &str) -> &'a Value { v.get(k).unwrap_or_else(|| panic!("missing {}", k)) }

#[test]
fn sha256_known_vectors() {
    assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    assert_eq!(sha256_hex(b"The quick brown fox jumps over the lazy dog"),
               "d7a8fbb307d7809469ca9abcb0082e4f8d5651e46d3cdb762d02d0bf37c9e592");
}
#[test]
fn demo_chain_is_valid_and_linked() {
    let d = demo();
    assert_eq!(get(&d, "chain_valid"), &Value::Bool(true));
    assert_eq!(get(&d, "broken_at"), &Value::Null);
    let entries = get(&d, "entries").as_arr().unwrap();
    assert_eq!(entries.len(), 3);
    assert_eq!(get(&entries[0], "prev_hash").as_str().unwrap(), "0".repeat(64));
    for w in entries.windows(2) {
        assert_eq!(get(&w[1], "prev_hash").as_str(), get(&w[0], "chain_hash").as_str());
    }
    assert_eq!(get(&d, "head_hash").as_str(), get(&entries[2], "chain_hash").as_str());
}
#[test]
fn tampering_breaks_verification_at_first_changed_link() {
    let d = demo();
    let entries = get(&d, "entries").as_arr().unwrap();
    let hashes: Vec<String> = entries.iter().map(|e| get(e, "chain_hash").as_str().unwrap().to_string()).collect();
    // Same log, but entry 1 content edited, expected hashes from the original.
    let tampered = format!(r#"{{"entries":[
        {{"label":"Screenshot checkout","content":"checkout-page-bytes-example-001","captured_at":"2026-12-18T10:00:00","source":"phone","expected_chain_hash":"{}"}},
        {{"label":"Receipt email","content":"EDITED","captured_at":"2026-12-18T10:05:00","source":"mailbox","expected_chain_hash":"{}"}},
        {{"label":"Chat export","content":"chat-export-example-003","captured_at":"2026-12-18T10:10:00","source":"chat app","expected_chain_hash":"{}"}}]}}"#,
        hashes[0], hashes[1], hashes[2]);
    let v = analyze(&parse(&tampered).unwrap()).unwrap();
    assert_eq!(get(&v, "chain_valid"), &Value::Bool(false));
    assert_eq!(get(&v, "broken_at").as_f64(), Some(1.0));
}
#[test]
fn reordering_changes_head_hash() {
    let a = analyze(&parse(r#"{"entries":[{"label":"A","content":"1"},{"label":"B","content":"2"}]}"#).unwrap()).unwrap();
    let b = analyze(&parse(r#"{"entries":[{"label":"B","content":"2"},{"label":"A","content":"1"}]}"#).unwrap()).unwrap();
    assert_ne!(get(&a, "head_hash").as_str(), get(&b, "head_hash").as_str());
}
#[test]
fn validation_errors() {
    assert!(analyze(&parse(r#"{"entries":[]}"#).unwrap()).is_err());
    assert!(analyze(&parse(r#"{"entries":[{"label":"A"}]}"#).unwrap()).is_err());
    assert!(analyze(&parse(r#"{"entries":[{"label":" ","content":"x"}]}"#).unwrap()).is_err());
    assert!(parse("[1,").is_err());
}
#[test]
fn demo_is_deterministic_and_chart_matches() {
    assert_eq!(demo().to_json(), demo().to_json());
    let svg = grafico_svg();
    assert!(svg.contains("Screenshot checkout") && svg.contains("#94a3b8"));
    assert_eq!(svg, grafico_svg());
}

fn i18n_keys(page: &str, lang: &str) -> Vec<String> {
    let start = page.find(&format!("{}:{{", lang)).unwrap_or_else(|| panic!("{} dictionary missing", lang));
    let rest = &page[start + lang.len() + 1..];
    let end = rest.find("},\n").unwrap();
    let parsed = ara1519::json::parse(&rest[..=end]).expect("i18n dictionary is valid JSON");
    match parsed { ara1519::json::Value::Obj(m) => m.keys().cloned().collect(), _ => panic!("dictionary not object") }
}
#[test]
fn trilingual_page_and_readmes() {
    let page = ara1519::web::PAGE;
    let en = i18n_keys(page, "en");
    assert!(en.len() >= 15, "en keys: {:?}", en);
    assert_eq!(i18n_keys(page, "pt"), en);
    assert_eq!(i18n_keys(page, "es"), en);
    for l in ["en", "pt", "es"] { assert!(page.contains(&format!("data-lang=\"{}\"", l))); }
    assert!(page.contains("localStorage.getItem(\"ara1519-lang\")||\"en\""));
    assert!(page.contains("<html lang=\"en\">"));
    assert!(!page.contains("https://"), "no external resources/CDN");
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(f).unwrap_or_else(|_| panic!("{} missing", f));
        let head = &text[..text.len().min(1400)];
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            if other != f { assert!(head.contains(other), "{} must link {}", f, other); }
        }
        assert!(text.contains("assets/demo.gif"));
        assert!(text.contains("127.0.0.1:15190"));
    }
}

