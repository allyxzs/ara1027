//! ARA 1027 — Soil Atlas (CLI + local server on 127.0.0.1:10270).

use ara1027::{grafico, json, nucleo, web};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::ExitCode;

fn ajuda(lang: &str) -> &'static str {
    match lang {
        "pt" => {
            "\
ARA 1027 Atlas de Solo — mapa pedológico de parcelas, local e privado.

Uso: ara1027 <comando> [--lang en|pt|es]

Comandos:
  demo                          demonstração offline determinística (2026-12-17)
  atlas ARQUIVO.json            atlas das parcelas do arquivo (JSON)
        [--tipo T] [--uso U] [--textura X]   filtros opcionais
  grafico [ARQUIVO]             gera assets/grafico.svg (ou o caminho dado)
  serve [--porta N]             interface web em 127.0.0.1:10270
  --version / --help

Dados ilustrativos/locais; não substitui levantamento pedológico oficial.
Sem nuvem, sem CDN, sem telemetria. Zero crates externas.
"
        }
        "es" => {
            "\
ARA 1027 Atlas de Suelo — mapa edafológico de parcelas, local y privado.

Uso: ara1027 <comando> [--lang en|pt|es]

Comandos:
  demo                          demostración offline determinística (2026-12-17)
  atlas ARCHIVO.json            atlas de las parcelas del archivo (JSON)
        [--tipo T] [--uso U] [--textura X]   filtros opcionales
  grafico [ARCHIVO]             genera assets/grafico.svg (o la ruta dada)
  serve [--porta N]             interfaz web en 127.0.0.1:10270
  --version / --help

Datos ilustrativos/locales; no sustituye un estudio edafológico oficial.
Sin nube, sin CDN, sin telemetría. Cero crates externas.
"
        }
        _ => {
            "\
ARA 1027 Soil Atlas — pedological parcel map, local and private.

Usage: ara1027 <command> [--lang en|pt|es]

Commands:
  demo                          deterministic offline demo (2026-12-17)
  atlas FILE.json               atlas of the parcels in FILE (JSON)
        [--type T] [--use U] [--texture X]   optional filters
  grafico [FILE]                writes assets/grafico.svg (or the given path)
  serve [--porta N]             web UI on 127.0.0.1:10270
  --version / --help

Illustrative local data; it does not replace an official pedological survey.
No cloud, no CDN, no telemetry. Zero external crates.
"
        }
    }
}

fn opcao(args: &[String], nomes: &[&str]) -> Option<String> {
    args.windows(2)
        .find(|j| nomes.contains(&j[0].as_str()))
        .map(|j| j[1].clone())
}

fn idioma(args: &[String]) -> Result<String, String> {
    match opcao(args, &["--lang"]).as_deref() {
        None => Ok("en".to_string()),
        Some(l @ ("en" | "pt" | "es")) => Ok(l.to_string()),
        Some(outro) => Err(format!("unsupported --lang {outro:?} (use en, pt or es)")),
    }
}

fn responder(fluxo: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = fluxo.write_all(resposta.as_bytes());
}

fn atender(mut fluxo: TcpStream) {
    let mut buf = [0u8; 65536];
    let lidos = fluxo.read(&mut buf).unwrap_or(0);
    let pedido = String::from_utf8_lossy(&buf[..lidos]).to_string();
    let mut partes = pedido.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("").to_string();
    let mut linha = cabecalho.split_whitespace();
    let (metodo, caminho) = (linha.next().unwrap_or(""), linha.next().unwrap_or(""));
    let caminho = caminho.split('?').next().unwrap_or(caminho);
    match (metodo, caminho) {
        ("GET", "/") => responder(&mut fluxo, "200 OK", "text/html; charset=utf-8", web::PAGINA),
        ("GET", "/api/health") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            &nucleo::health_json(),
        ),
        ("GET", "/api/demo") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            &nucleo::demo_json("en"),
        ),
        ("POST", "/api/atlas") => match nucleo::atlas_de_texto(&corpo, "en") {
            Ok(json) => responder(&mut fluxo, "200 OK", "application/json; charset=utf-8", &json),
            Err(e) => responder(
                &mut fluxo,
                "400 Bad Request",
                "application/json; charset=utf-8",
                &format!("{{\"erro\":{}}}", json::texto(&e)),
            ),
        },
        _ => responder(
            &mut fluxo,
            "404 Not Found",
            "application/json; charset=utf-8",
            "{\"erro\":\"route not found\"}",
        ),
    }
}

fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("could not open 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 1027 Soil Atlas at http://127.0.0.1:{porta} (Ctrl+C to stop)");
    for fluxo in ouvinte.incoming() {
        if let Ok(fluxo) = fluxo {
            std::thread::spawn(move || atender(fluxo));
        }
    }
    Ok(())
}

fn executar(args: &[String]) -> Result<(), String> {
    let lang = idioma(args)?;
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto = &args[1.min(args.len())..];
    match comando {
        "--help" | "-h" | "help" => {
            print!("{}", ajuda(&lang));
            Ok(())
        }
        "--version" | "version" => {
            println!("ara1027 {}", nucleo::VERSAO);
            Ok(())
        }
        "demo" => {
            println!("{}", nucleo::demo_json(&lang));
            Ok(())
        }
        "atlas" => {
            let caminho = resto
                .iter()
                .find(|a| !a.starts_with("--"))
                .ok_or("inform the parcels .json file")?;
            let texto = std::fs::read_to_string(caminho)
                .map_err(|e| format!("could not read {caminho}: {e}"))?;
            let parcelas = nucleo::parse_parcelas(&texto)?;
            let filtros = nucleo::Filtros::novos(
                opcao(resto, &["--type", "--tipo"]).as_deref(),
                opcao(resto, &["--use", "--uso"]).as_deref(),
                opcao(resto, &["--texture", "--textura"]).as_deref(),
            );
            println!("{}", nucleo::atlas_json(&parcelas, &filtros, &lang));
            Ok(())
        }
        "grafico" => {
            let destino = resto
                .iter()
                .find(|a| !a.starts_with("--"))
                .map(|s| s.as_str())
                .unwrap_or("assets/grafico.svg");
            if let Some(pai) = std::path::Path::new(destino).parent() {
                if !pai.as_os_str().is_empty() {
                    std::fs::create_dir_all(pai).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(destino, grafico::grafico_svg()).map_err(|e| e.to_string())?;
            println!("chart written to {destino}");
            Ok(())
        }
        "serve" => {
            let porta: u16 = opcao(resto, &["--porta", "--port"])
                .and_then(|p| p.parse().ok())
                .unwrap_or(nucleo::PORTA);
            servir(porta)
        }
        outro => Err(format!("unknown command: {outro}\n\n{}", ajuda(&lang))),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    }
}
