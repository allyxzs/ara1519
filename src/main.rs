
use std::process::ExitCode;
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang").map(|w| w[1].clone()).unwrap_or_else(|| "en".into());
    let cmd = args.first().map(|x| x.as_str()).unwrap_or("demo");
    let disclaimer = match lang.as_str() { "pt" => DISCLAIMER_PT, "es" => DISCLAIMER_ES, _ => DISCLAIMER_EN };
    match cmd {
        "--version" | "-V" | "version" => { println!("ara1519 1.0.0"); ExitCode::SUCCESS }
        "demo" => { println!("{}", ara1519::nucleo::demo().pretty()); println!("\n{}", disclaimer); ExitCode::SUCCESS }
        "verify" => {
            let path = match args.get(1) { Some(p) => p, None => { eprintln!("usage: ara1519 verify <file.json>"); return ExitCode::FAILURE; } };
            let text = match std::fs::read_to_string(path) { Ok(t) => t, Err(e) => { eprintln!("cannot read {}: {}", path, e); return ExitCode::FAILURE; } };
            match ara1519::json::parse(&text).and_then(|v| ara1519::nucleo::analyze(&v)) {
                Ok(v) => { println!("{}", v.pretty()); println!("\n{}", disclaimer); ExitCode::SUCCESS }
                Err(e) => { eprintln!("error: {}", e); ExitCode::FAILURE }
            }
        }
        "grafico" => {
            let svg = ara1519::nucleo::grafico_svg();
            match args.get(1) { Some(p) => match std::fs::write(p, &svg) { Ok(()) => { println!("wrote {}", p); ExitCode::SUCCESS } Err(e) => { eprintln!("{}", e); ExitCode::FAILURE } },
                None => { print!("{}", svg); ExitCode::SUCCESS } }
        }
        "serve" => match ara1519::web::serve() { Ok(()) => ExitCode::SUCCESS, Err(e) => { eprintln!("{}", e); ExitCode::FAILURE } },
        _ => { eprintln!("usage: ara1519 [demo|verify <file.json>|grafico [path]|serve|--version] [--lang en|pt|es]"); ExitCode::FAILURE }
    }
}
const DISCLAIMER_EN: &str = "Educational integrity log only — not legal advice, not a notary and not proof of authenticity, authorship or time in court. A hash chain only shows whether this log changed after hashing; preserve originals, use trusted timestamping/notarization and seek a qualified professional for legal use.";
const DISCLAIMER_PT: &str = "Apenas registro educacional de integridade — não é aconselhamento jurídico, não é cartório e não prova autenticidade, autoria ou horário em juízo. A cadeia de hash só mostra se este registro mudou depois do resumo; preserve os originais, use carimbo de tempo confiável/cartório e procure um profissional qualificado para uso jurídico.";
const DISCLAIMER_ES: &str = "Solo un registro educativo de integridad: no es asesoramiento legal, no es notaría ni prueba autenticidad, autoría u hora ante un tribunal. La cadena de hash solo muestra si este registro cambió tras el resumen; conserva los originales, usa sello de tiempo confiable/notaría y busca un profesional calificado para uso legal.";
