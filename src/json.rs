
// Minimal JSON parser/serializer (std only, no crates).
use std::collections::BTreeMap;
#[derive(Clone, Debug, PartialEq)]
pub enum Value { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Value>), Obj(BTreeMap<String, Value>) }
pub fn obj(pairs: Vec<(&str, Value)>) -> Value { Value::Obj(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect()) }
pub fn s(v: &str) -> Value { Value::Str(v.to_string()) }
pub fn num(v: f64) -> Value { Value::Num((v * 100.0).round() / 100.0) }
pub fn arr(v: Vec<Value>) -> Value { Value::Arr(v) }
impl Value {
    pub fn get(&self, k: &str) -> Option<&Value> { if let Value::Obj(m) = self { m.get(k) } else { None } }
    pub fn as_f64(&self) -> Option<f64> { if let Value::Num(n) = self { Some(*n) } else { None } }
    pub fn as_str(&self) -> Option<&str> { if let Value::Str(x) = self { Some(x) } else { None } }
    pub fn as_arr(&self) -> Option<&Vec<Value>> { if let Value::Arr(a) = self { Some(a) } else { None } }
    pub fn to_json(&self) -> String {
        match self {
            Value::Null => "null".into(),
            Value::Bool(b) => b.to_string(),
            Value::Num(n) => fmt_num(*n),
            Value::Str(x) => format!("\"{}\"", escape(x)),
            Value::Arr(a) => format!("[{}]", a.iter().map(|v| v.to_json()).collect::<Vec<_>>().join(",")),
            Value::Obj(m) => format!("{{{}}}", m.iter().map(|(k, v)| format!("\"{}\":{}", escape(k), v.to_json())).collect::<Vec<_>>().join(",")),
        }
    }
    pub fn pretty(&self) -> String { self.pretty_at(0) }
    fn pretty_at(&self, ind: usize) -> String {
        let pad = "  ".repeat(ind); let pad2 = "  ".repeat(ind + 1);
        match self {
            Value::Arr(a) if !a.is_empty() => format!("[\n{}\n{}]", a.iter().map(|v| format!("{}{}", pad2, v.pretty_at(ind + 1))).collect::<Vec<_>>().join(",\n"), pad),
            Value::Obj(m) if !m.is_empty() => format!("{{\n{}\n{}}}", m.iter().map(|(k, v)| format!("{}\"{}\": {}", pad2, escape(k), v.pretty_at(ind + 1))).collect::<Vec<_>>().join(",\n"), pad),
            _ => self.to_json(),
        }
    }
}
pub fn fmt_num(n: f64) -> String {
    if n == n.trunc() && n.abs() < 1e15 { format!("{}", n as i64) } else { let t = format!("{:.2}", n); t.trim_end_matches('0').trim_end_matches('.').to_string() }
}
pub fn escape(x: &str) -> String {
    let mut o = String::new();
    for c in x.chars() { match c { '"' => o.push_str("\\\""), '\\' => o.push_str("\\\\"), '\n' => o.push_str("\\n"), '\r' => o.push_str("\\r"), '\t' => o.push_str("\\t"), c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)), c => o.push(c) } }
    o
}
pub fn parse(text: &str) -> Result<Value, String> {
    let b: Vec<char> = text.chars().collect(); let mut i = 0usize;
    let v = parse_value(&b, &mut i)?; skip(&b, &mut i);
    if i != b.len() { return Err("trailing characters in JSON".into()); }
    Ok(v)
}
fn skip(b: &[char], i: &mut usize) { while *i < b.len() && b[*i].is_whitespace() { *i += 1; } }
fn parse_value(b: &[char], i: &mut usize) -> Result<Value, String> {
    skip(b, i); if *i >= b.len() { return Err("unexpected end of JSON".into()); }
    match b[*i] {
        '{' => { *i += 1; let mut m = BTreeMap::new(); skip(b, i);
            if *i < b.len() && b[*i] == '}' { *i += 1; return Ok(Value::Obj(m)); }
            loop { skip(b, i); let k = match parse_value(b, i)? { Value::Str(x) => x, _ => return Err("object key must be string".into()) };
                skip(b, i); if *i >= b.len() || b[*i] != ':' { return Err("expected : in object".into()); } *i += 1;
                let v = parse_value(b, i)?; m.insert(k, v); skip(b, i);
                if *i < b.len() && b[*i] == ',' { *i += 1; continue; }
                if *i < b.len() && b[*i] == '}' { *i += 1; break; }
                return Err("expected , or } in object".into()); }
            Ok(Value::Obj(m)) }
        '[' => { *i += 1; let mut a = Vec::new(); skip(b, i);
            if *i < b.len() && b[*i] == ']' { *i += 1; return Ok(Value::Arr(a)); }
            loop { a.push(parse_value(b, i)?); skip(b, i);
                if *i < b.len() && b[*i] == ',' { *i += 1; continue; }
                if *i < b.len() && b[*i] == ']' { *i += 1; break; }
                return Err("expected , or ] in array".into()); }
            Ok(Value::Arr(a)) }
        '"' => { *i += 1; let mut out = String::new();
            while *i < b.len() { let c = b[*i]; *i += 1;
                match c { '"' => return Ok(Value::Str(out)),
                    '\\' => { if *i >= b.len() { break; } let e = b[*i]; *i += 1;
                        match e { '"' => out.push('"'), '\\' => out.push('\\'), '/' => out.push('/'), 'n' => out.push('\n'), 'r' => out.push('\r'), 't' => out.push('\t'), 'b' => out.push('\u{8}'), 'f' => out.push('\u{c}'),
                            'u' => { if *i + 4 > b.len() { return Err("bad \\u escape".into()); }
                                let hex: String = b[*i..*i + 4].iter().collect(); *i += 4;
                                let code = u32::from_str_radix(&hex, 16).map_err(|_| "bad \\u escape")?;
                                out.push(char::from_u32(code).unwrap_or('\u{fffd}')); }
                            _ => return Err("bad escape in string".into()) } }
                    c => out.push(c) } }
            Err("unterminated string".into()) }
        't' => { expect(b, i, "true")?; Ok(Value::Bool(true)) }
        'f' => { expect(b, i, "false")?; Ok(Value::Bool(false)) }
        'n' => { expect(b, i, "null")?; Ok(Value::Null) }
        _ => { let start = *i;
            while *i < b.len() && (b[*i].is_ascii_digit() || "-+.eE".contains(b[*i])) { *i += 1; }
            if start == *i { return Err("invalid JSON value".into()); }
            let t: String = b[start..*i].iter().collect();
            t.parse::<f64>().map(Value::Num).map_err(|_| "invalid number".to_string()) }
    }
}
fn expect(b: &[char], i: &mut usize, word: &str) -> Result<(), String> {
    for c in word.chars() { if *i >= b.len() || b[*i] != c { return Err(format!("expected {}", word)); } *i += 1; }
    Ok(())
}
