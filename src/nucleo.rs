
// ARA 1519 Digital Evidence Log — SHA-256 hash chain (std only, no crates).
use crate::grafico::chart_svg;
use crate::json::{arr, num, obj, parse, s, Value};

const K: [u32; 64] = [
    0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,
    0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,
    0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,
    0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,
    0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,
    0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,
    0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,
    0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2];

/// SHA-256 implemented from scratch (FIPS 180-4), no external crates.
pub fn sha256_hex(data: &[u8]) -> String {
    let mut h: [u32; 8] = [0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19];
    let bitlen = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 { msg.push(0); }
    msg.extend_from_slice(&bitlen.to_be_bytes());
    for block in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 { w[i] = u32::from_be_bytes([block[4*i], block[4*i+1], block[4*i+2], block[4*i+3]]); }
        for i in 16..64 {
            let s0 = w[i-15].rotate_right(7) ^ w[i-15].rotate_right(18) ^ (w[i-15] >> 3);
            let s1 = w[i-2].rotate_right(17) ^ w[i-2].rotate_right(19) ^ (w[i-2] >> 10);
            w[i] = w[i-16].wrapping_add(s0).wrapping_add(w[i-7]).wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) = (h[0],h[1],h[2],h[3],h[4],h[5],h[6],h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g; g = f; f = e; e = d.wrapping_add(t1); d = c; c = b; b = a; a = t1.wrapping_add(t2);
        }
        h = [h[0].wrapping_add(a),h[1].wrapping_add(b),h[2].wrapping_add(c),h[3].wrapping_add(d),
             h[4].wrapping_add(e),h[5].wrapping_add(f),h[6].wrapping_add(g),h[7].wrapping_add(hh)];
    }
    h.iter().map(|x| format!("{:08x}", x)).collect()
}

pub fn analyze(input: &Value) -> Result<Value, String> {
    let raw = input.get("entries").and_then(|v| v.as_arr()).ok_or("entries (array) is required")?;
    if raw.is_empty() { return Err("entries must not be empty".into()); }
    let mut prev = "0".repeat(64);
    let mut entries = Vec::new();
    let mut broken_at: Option<usize> = None;
    for (i, e) in raw.iter().enumerate() {
        let label = e.get("label").and_then(|v| v.as_str()).ok_or("each entry needs label")?;
        let content = e.get("content").and_then(|v| v.as_str()).ok_or("each entry needs content")?;
        let captured = e.get("captured_at").and_then(|v| v.as_str()).unwrap_or("");
        let source = e.get("source").and_then(|v| v.as_str()).unwrap_or("");
        if label.trim().is_empty() { return Err("entry label must not be empty".into()); }
        let content_hash = sha256_hex(content.as_bytes());
        let chain_hash = sha256_hex(format!("{}|{}|{}|{}|{}", prev, label, captured, source, content_hash).as_bytes());
        let expected = e.get("expected_chain_hash").and_then(|v| v.as_str());
        let ok = expected.map(|x| x == chain_hash).unwrap_or(true);
        if !ok && broken_at.is_none() { broken_at = Some(i); }
        entries.push(obj(vec![
            ("index", num(i as f64)), ("label", s(label)), ("captured_at", s(captured)),
            ("source", s(source)), ("content_bytes", num(content.len() as f64)),
            ("content_hash", s(&content_hash)), ("prev_hash", s(&prev)),
            ("chain_hash", s(&chain_hash)), ("verified", Value::Bool(ok)),
        ]));
        prev = chain_hash;
    }
    let valid = broken_at.is_none();
    let rows: Vec<Value> = entries.iter().map(|e| obj(vec![
        ("title", s(e.get("label").unwrap().as_str().unwrap())),
        ("detail", s(&format!("{} · {} · content {}…",
            e.get("captured_at").unwrap().as_str().unwrap(),
            e.get("source").unwrap().as_str().unwrap(),
            &e.get("content_hash").unwrap().as_str().unwrap()[..12]))),
        ("value", s(&format!("{}…", &e.get("chain_hash").unwrap().as_str().unwrap()[..12]))),
    ])).collect();
    Ok(obj(vec![
        ("agent", s("ara1519")), ("reference_date", s("2026-12-18")),
        ("headline", s(&format!("{}…", &prev[..12]))),
        ("entries_count", num(entries.len() as f64)),
        ("chain_valid", Value::Bool(valid)),
        ("broken_at", broken_at.map(|i| num(i as f64)).unwrap_or(Value::Null)),
        ("head_hash", s(&prev)),
        ("stats", arr(vec![
            obj(vec![("key", s("stat1")), ("value", s(&entries.len().to_string()))]),
            obj(vec![("key", s("stat2")), ("value", s(if valid { "yes" } else { "NO" }))]),
            obj(vec![("key", s("stat3")), ("value", s(if valid { "0" } else { "1+" }))]),
            obj(vec![("key", s("stat4")), ("value", s(&format!("{}…", &prev[..12])))]),
        ])),
        ("rows", arr(rows)),
        ("entries", arr(entries.clone())),
        ("chart", arr(entries.iter().map(|e| obj(vec![
            ("label", s(e.get("label").unwrap().as_str().unwrap())),
            ("value", e.get("content_bytes").unwrap().clone()),
        ])).collect())),
        ("disclaimer", s("Educational integrity log only — not legal advice, not a notary, not proof of authenticity or time in court.")),
    ]))
}

pub fn demo_input() -> Value {
    parse(r#"{"entries":[{"label":"Screenshot checkout","content":"checkout-page-bytes-example-001","captured_at":"2026-12-18T10:00:00","source":"phone"},{"label":"Receipt email","content":"receipt-email-text-example-002","captured_at":"2026-12-18T10:05:00","source":"mailbox"},{"label":"Chat export","content":"chat-export-example-003","captured_at":"2026-12-18T10:10:00","source":"chat app"}]}"#).unwrap()
}
pub fn demo() -> Value { analyze(&demo_input()).unwrap() }
pub fn grafico_svg() -> String {
    let d = demo();
    let items: Vec<(String, f64)> = d.get("chart").and_then(|v| v.as_arr()).unwrap().iter()
        .map(|c| (c.get("label").unwrap().as_str().unwrap().to_string(), c.get("value").unwrap().as_f64().unwrap())).collect();
    chart_svg("ARA 1519 — evidence content bytes (demo)", "#94a3b8", &items)
}
