
// Local server (std TcpListener) + trilingual page. Binds 127.0.0.1 only.
use std::io::{Read, Write};
use std::net::TcpListener;
use crate::{json, nucleo};
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1519 — Digital Evidence Log</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,sans-serif;background:radial-gradient(900px 520px at 8% -10%,#94a3b833,transparent),radial-gradient(800px 500px at 112% 112%,#94a3b822,transparent),#0a0f14;color:#eef6f2}
.wrap{max-width:1160px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:12px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.15);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#dbe7e1;font-weight:700;cursor:pointer}
.pill button.on{background:#94a3b8;color:#0a1408}
h1{font-size:clamp(30px,5vw,54px);margin:20px 0 6px;line-height:1.05}.sub{color:#b9cdc4;max-width:760px;line-height:1.55;font-size:18px}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(320px,100%),1fr));gap:16px;margin-top:18px}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.13);border-radius:26px;padding:22px;backdrop-filter:blur(14px);min-width:0}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(150px,100%),1fr));gap:12px}
.stat{background:rgba(255,255,255,.06);border:1px solid #94a3b855;border-radius:20px;padding:16px;min-width:0}
.stat span{display:block;color:#a9bfb4;font-size:13px;overflow-wrap:anywhere}.stat b{font-size:clamp(24px,4vw,38px);display:block;margin-top:6px;color:#94a3b8;overflow-wrap:anywhere}
.hero strong{font-size:clamp(34px,6vw,58px);color:#94a3b8}
.chain{text-align:center}.links{display:flex;justify-content:center;padding:34px 0 10px}.links i{width:86px;height:52px;border:9px solid #94a3b8;border-radius:999px;margin-left:-24px;opacity:.92}.links i:first-child{margin-left:0}.chain strong{display:block}
.row{display:flex;flex-wrap:wrap;gap:8px 14px;justify-content:space-between;padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.055);margin-top:10px;border:1px solid rgba(255,255,255,.08)}
.row small{color:#a9bfb4;flex:1 1 220px;overflow-wrap:anywhere}.row b{color:#94a3b8;overflow-wrap:anywhere}
textarea{width:100%;min-height:150px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#0c141a;color:#eef6f2;padding:14px;font-family:ui-monospace,monospace;font-size:13px}
.btn{border:0;border-radius:999px;padding:13px 26px;font-weight:800;background:linear-gradient(90deg,#94a3b8,#94a3b8bb);color:#0a1408;cursor:pointer;margin-top:12px;font-size:16px}
pre{white-space:pre-wrap;overflow-wrap:anywhere;background:#0c141a;border-radius:16px;padding:16px;font-size:12.5px;max-height:420px;overflow:auto}
.note{color:#a9bfb4;font-size:14px;line-height:1.6;margin-top:16px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 12px">ARA 1519</strong><span style="padding:8px 6px" data-i18n="localOnly"></span></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="grid"><section class="card"><h2 data-i18n="hero"></h2><div class="hero chain"><div class="links"><i></i><i></i><i></i><i></i><i></i></div><strong id="headline">–</strong></div></section>
<section class="card"><div class="stats">
<div class="stat"><span data-i18n="stat1"></span><b id="s1">–</b></div>
<div class="stat"><span data-i18n="stat2"></span><b id="s2">–</b></div>
<div class="stat"><span data-i18n="stat3"></span><b id="s3">–</b></div>
<div class="stat"><span data-i18n="stat4"></span><b id="s4">–</b></div>
</div></section></div>
<section class="card" style="margin-top:16px"><h2 data-i18n="rowsTitle"></h2><div id="rows"></div></section>
<section class="card" style="margin-top:16px"><h2 data-i18n="tryTitle"></h2><p class="note" data-i18n="tryHint"></p>
<textarea id="input" aria-label="JSON"></textarea><br><button class="btn" id="run" data-i18n="run"></button><p id="msg" class="note"></p>
<h3 data-i18n="resultTitle"></h3><pre id="out"></pre></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{"title": "Digital Evidence Log", "subtitle": "Chain every screenshot and file with SHA-256 so tampering shows.", "hero": "Evidence chain", "stat1": "Entries", "stat2": "Chain valid", "stat3": "Broken links", "stat4": "Head hash", "rowsTitle": "Chain links", "tryTitle": "Try it with your data", "tryHint": "Paste JSON with entries (label, content, captured_at, source; optional expected_chain_hash to verify against).", "run": "Build & verify chain", "ok": "Updated locally.", "err": "Invalid JSON or values — check the example shape.", "resultTitle": "Full result (JSON)", "limits": "Educational integrity log only — not legal advice, not a notary and not proof of authenticity, authorship or time in court. A hash chain only shows whether this log changed after hashing; preserve originals, use trusted timestamping/notarization and seek a qualified professional for legal use.", "localOnly": "Local only · 127.0.0.1 · no cloud, no telemetry"},
pt:{"title": "Registro de Evidências Digitais", "subtitle": "Encadeie cada print e arquivo com SHA-256 para a adulteração aparecer.", "hero": "Cadeia de evidências", "stat1": "Itens", "stat2": "Cadeia válida", "stat3": "Elos quebrados", "stat4": "Hash da cabeça", "rowsTitle": "Elos da cadeia", "tryTitle": "Teste com seus dados", "tryHint": "Cole JSON com entries (label, content, captured_at, source; expected_chain_hash opcional para verificar).", "run": "Montar e verificar cadeia", "ok": "Atualizado localmente.", "err": "JSON ou valores inválidos — confira o formato do exemplo.", "resultTitle": "Resultado completo (JSON)", "limits": "Apenas registro educacional de integridade — não é aconselhamento jurídico, não é cartório e não prova autenticidade, autoria ou horário em juízo. A cadeia de hash só mostra se este registro mudou depois do resumo; preserve os originais, use carimbo de tempo confiável/cartório e procure um profissional qualificado para uso jurídico.", "localOnly": "Só local · 127.0.0.1 · sem nuvem, sem telemetria"},
es:{"title": "Registro de Evidencias Digitales", "subtitle": "Encadena cada captura y archivo con SHA-256 para que la alteración se note.", "hero": "Cadena de evidencias", "stat1": "Ítems", "stat2": "Cadena válida", "stat3": "Eslabones rotos", "stat4": "Hash de cabecera", "rowsTitle": "Eslabones de la cadena", "tryTitle": "Pruébalo con tus datos", "tryHint": "Pega JSON con entries (label, content, captured_at, source; expected_chain_hash opcional para verificar).", "run": "Armar y verificar cadena", "ok": "Actualizado localmente.", "err": "JSON o valores no válidos: revisa el formato del ejemplo.", "resultTitle": "Resultado completo (JSON)", "limits": "Solo un registro educativo de integridad: no es asesoramiento legal, no es notaría ni prueba autenticidad, autoría u hora ante un tribunal. La cadena de hash solo muestra si este registro cambió tras el resumen; conserva los originales, usa sello de tiempo confiable/notaría y busca un profesional calificado para uso legal.", "localOnly": "Solo local · 127.0.0.1 · sin nube ni telemetría"},
};
const EXAMPLE={"entries": [{"label": "Screenshot checkout", "content": "checkout-page-bytes-example-001", "captured_at": "2026-12-18T10:00:00", "source": "phone"}, {"label": "Receipt email", "content": "receipt-email-text-example-002", "captured_at": "2026-12-18T10:05:00", "source": "mailbox"}, {"label": "Chat export", "content": "chat-export-example-003", "captured_at": "2026-12-18T10:10:00", "source": "chat app"}]};
let lang=localStorage.getItem("ara1519-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function esc(s){return String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;");}
function render(){ if(!data)return;
 document.getElementById("headline").textContent=data.headline;
 data.stats.forEach(function(s,i){document.getElementById("s"+(i+1)).textContent=s.value;});
 document.getElementById("rows").innerHTML=data.rows.map(function(r){
   return '<div class="row"><strong>'+esc(r.title)+'</strong><small>'+esc(r.detail)+'</small><b>'+esc(r.value)+'</b></div>';}).join("");
 document.getElementById("out").textContent=JSON.stringify(data,null,2);
 var arc=document.getElementById("arc"); if(arc&&data.score){arc.style.strokeDashoffset=String(408*(1-(data.score-300)/700));}
}
function apply(){document.documentElement.lang=(lang==="pt"?"pt-BR":lang);
 document.querySelectorAll("[data-i18n]").forEach(function(e){e.textContent=I18N[lang][e.dataset.i18n];});
 document.querySelectorAll("[data-lang]").forEach(function(b){b.classList.toggle("on",b.dataset.lang===lang);});
 render();}
document.querySelectorAll("[data-lang]").forEach(function(b){b.onclick=function(){lang=b.dataset.lang;localStorage.setItem("ara1519-lang",lang);apply();};});
document.getElementById("run").onclick=async function(){try{
 var r=await fetch("/api/verify",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw new Error("bad"); data=await r.json(); render();
 document.getElementById("msg").textContent=I18N[lang].ok;
}catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
document.getElementById("input").value=JSON.stringify(EXAMPLE,null,2);
fetch("/api/demo").then(function(r){return r.json();}).then(function(d){data=d;apply();});
apply();
</script></body></html>
"#;
pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", 15190))?;
    println!("ARA 1519 at http://127.0.0.1:15190");
    for stream in listener.incoming() {
        if let Ok(mut st) = stream { let _ = handle(&mut st); }
    }
    Ok(())
}
fn handle(st: &mut std::net::TcpStream) -> std::io::Result<()> {
    let mut buf = Vec::new(); let mut chunk = [0u8; 4096];
    let mut header_end = None; let mut content_length = 0usize;
    loop {
        let n = st.read(&mut chunk)?; if n == 0 { break; }
        buf.extend_from_slice(&chunk[..n]);
        if header_end.is_none() {
            if let Some(pos) = find(&buf, b"\r\n\r\n") {
                header_end = Some(pos + 4);
                let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                for line in head.lines() { if let Some(v) = line.strip_prefix("content-length:") { content_length = v.trim().parse().unwrap_or(0); } }
            }
        }
        if let Some(he) = header_end { if buf.len() >= he + content_length { break; } }
        if buf.len() > 1_000_000 { break; }
    }
    let text = String::from_utf8_lossy(&buf).to_string();
    let mut parts = text.splitn(2, "\r\n\r\n");
    let head = parts.next().unwrap_or(""); let body = parts.next().unwrap_or("");
    let mut it = head.split_whitespace();
    let method = it.next().unwrap_or(""); let path = it.next().unwrap_or("/");
    let (status, ctype, payload): (&str, &str, String) = match (method, path) {
        ("GET", "/") => ("200 OK", "text/html; charset=utf-8", PAGE.to_string()),
        ("GET", "/api/health") => ("200 OK", "application/json", "{\"ok\":true,\"agente\":\"ara1519\",\"porta\":15190}".into()),
        ("GET", "/api/demo") => ("200 OK", "application/json", nucleo::demo().to_json()),
        ("POST", "/api/verify") => match json::parse(body).and_then(|v| nucleo::analyze(&v)) {
            Ok(v) => ("200 OK", "application/json", v.to_json()),
            Err(e) => ("400 Bad Request", "application/json", json::obj(vec![("error", json::s(&e))]).to_json()),
        },
        _ => ("404 Not Found", "application/json", "{\"error\":\"not found\"}".into()),
    };
    write!(st, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", status, ctype, payload.len(), payload)
}
fn find(hay: &[u8], needle: &[u8]) -> Option<usize> { hay.windows(needle.len()).position(|w| w == needle) }
