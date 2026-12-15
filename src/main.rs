//! CLI + servidor local do ARA 623 — Regras Se-Então.

use ara623::grafico::grafico_svg;
use ara623::json::{analisar, Valor};
use ara623::nucleo::*;
use ara623::web::HTML;
use std::io::{Read, Write};
use std::net::TcpListener;

fn demo_json() -> Valor {
    let (regras, eventos, registros) = demo();
    let contagens = disparos_por_regra(&regras, &registros);
    Valor::Objeto(vec![
        ("agente".into(), Valor::Texto("ara623".into())),
        ("versao".into(), Valor::Texto(VERSAO.into())),
        ("simulacao_local".into(), Valor::Bool(true)),
        (
            "regras".into(),
            Valor::Lista(
                regras
                    .iter()
                    .zip(&contagens)
                    .map(|(r, &n)| {
                        Valor::Objeto(vec![
                            ("numero".into(), Valor::Num(r.numero as f64)),
                            ("texto".into(), Valor::Texto(r.texto.clone())),
                            ("condicao".into(), Valor::Texto(r.condicao.descrever())),
                            (
                                "acoes".into(),
                                Valor::Lista(r.acoes.iter().map(|a| Valor::Texto(a.descrever())).collect()),
                            ),
                            ("disparos".into(), Valor::Num(n as f64)),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "registros".into(),
            Valor::Lista(
                registros
                    .iter()
                    .map(|x| {
                        Valor::Objeto(vec![
                            ("t".into(), Valor::Num(x.t as f64)),
                            ("regra".into(), Valor::Num(x.regra as f64)),
                            (
                                "acoes".into(),
                                Valor::Lista(x.acoes.iter().map(|a| Valor::Texto(a.descrever())).collect()),
                            ),
                        ])
                    })
                    .collect(),
            ),
        ),
        ("eventos".into(), Valor::Num(eventos.len() as f64)),
        ("total_disparos".into(), Valor::Num(registros.len() as f64)),
    ])
}

fn imprimir_demo() {
    let (regras, eventos, registros) = demo();
    println!("ARA 623 — Regras Se-Então (demo offline, simulação local rotulada)");
    println!("Nenhuma ação é executada de verdade: os dominós só caem no registro.");
    for regra in &regras {
        println!("  regra {}: {}", regra.numero, regra.texto);
    }
    for x in &registros {
        println!(
            "  t={:>2}min regra {} caiu → {}",
            x.t,
            x.regra,
            x.acoes.iter().map(|a| a.descrever()).collect::<Vec<_>>().join("; ")
        );
    }
    println!(
        "Total: {} regras · {} eventos · {} disparos (borda falso→verdadeiro)",
        regras.len(),
        eventos.len(),
        registros.len()
    );
}

fn ler_arquivo(caminho: &str) -> Result<String, String> {
    std::fs::read_to_string(caminho).map_err(|e| format!("não consegui ler {caminho}: {e}"))
}

fn opcao(args: &[String], nome: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == nome).map(|w| w[1].clone())
}

fn responder(stream: &mut std::net::TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

fn serve(porta: u16) -> Result<(), String> {
    let listener = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não consegui abrir 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 623 — Regras Se-Então em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut buffer = Vec::new();
        let mut pedaco = [0u8; 4096];
        // lê cabeçalho + corpo conforme Content-Length
        let mut corpo_esperado: Option<usize> = None;
        loop {
            match stream.read(&mut pedaco) {
                Ok(0) => break,
                Ok(n) => {
                    buffer.extend_from_slice(&pedaco[..n]);
                    let texto = String::from_utf8_lossy(&buffer);
                    if let Some(fim) = texto.find("\r\n\r\n") {
                        if corpo_esperado.is_none() {
                            corpo_esperado = texto[..fim]
                                .lines()
                                .find_map(|l| {
                                    l.to_lowercase()
                                        .strip_prefix("content-length:")
                                        .and_then(|v| v.trim().parse::<usize>().ok())
                                })
                                .or(Some(0));
                        }
                        if buffer.len() >= fim + 4 + corpo_esperado.unwrap_or(0) {
                            break;
                        }
                    }
                }
                Err(_) => break,
            }
        }
        let texto = String::from_utf8_lossy(&buffer).to_string();
        let mut partes = texto.splitn(2, "\r\n\r\n");
        let cabecalho = partes.next().unwrap_or("");
        let corpo = partes.next().unwrap_or("");
        let mut linha = cabecalho.lines().next().unwrap_or("").split_whitespace();
        let metodo = linha.next().unwrap_or("");
        let rota = linha.next().unwrap_or("");
        match (metodo, rota) {
            ("GET", "/") => responder(&mut stream, "200 OK", "text/html; charset=utf-8", HTML),
            ("GET", "/api/health") => responder(
                &mut stream,
                "200 OK",
                "application/json; charset=utf-8",
                &Valor::Objeto(vec![
                    ("ok".into(), Valor::Bool(true)),
                    ("agente".into(), Valor::Texto("ara623".into())),
                    ("versao".into(), Valor::Texto(VERSAO.into())),
                    ("porta".into(), Valor::Num(PORTA as f64)),
                ])
                .para_json(),
            ),
            ("GET", "/api/demo") => responder(
                &mut stream,
                "200 OK",
                "application/json; charset=utf-8",
                &demo_json().para_json(),
            ),
            ("POST", "/api/avaliar") => {
                let resultado = (|| -> Result<Valor, String> {
                    let dados = analisar(corpo)?;
                    let regras = analisar_regras(
                        dados.get("regras").and_then(|v| v.como_texto()).ok_or("campo \"regras\" (texto) é obrigatório")?,
                    )?;
                    let fatos = fatos_de_json(dados.get("fatos").ok_or("campo \"fatos\" é obrigatório")?)?;
                    let disparos = avaliar_todas(&regras, &fatos)?;
                    Ok(Valor::Objeto(vec![
                        ("simulacao_local".into(), Valor::Bool(true)),
                        (
                            "disparos".into(),
                            Valor::Lista(
                                disparos
                                    .iter()
                                    .map(|d| {
                                        Valor::Objeto(vec![
                                            ("regra".into(), Valor::Num(d.regra as f64)),
                                            (
                                                "acoes".into(),
                                                Valor::Lista(
                                                    d.acoes.iter().map(|a| Valor::Texto(a.descrever())).collect(),
                                                ),
                                            ),
                                        ])
                                    })
                                    .collect(),
                            ),
                        ),
                        (
                            "avisos".into(),
                            Valor::Lista(avisos(&regras).into_iter().map(Valor::Texto).collect()),
                        ),
                    ]))
                })();
                match resultado {
                    Ok(v) => responder(&mut stream, "200 OK", "application/json; charset=utf-8", &v.para_json()),
                    Err(e) => responder(
                        &mut stream,
                        "400 Bad Request",
                        "application/json; charset=utf-8",
                        &Valor::Objeto(vec![("erro".into(), Valor::Texto(e))]).para_json(),
                    ),
                }
            }
            _ => responder(
                &mut stream,
                "404 Not Found",
                "application/json; charset=utf-8",
                "{\"erro\":\"rota não encontrada\"}",
            ),
        }
    }
    Ok(())
}

const AJUDA: &str = "\
ARA 623 — Regras Se-Então (automações em linguagem natural, 100% local)

Uso:
  ara623 demo                                   demonstração offline determinística
  ara623 grafico [arquivo]                      gera o gráfico SVG (padrão assets/grafico.svg)
  ara623 serve [--porta 6230]                   mesa de dominós em http://127.0.0.1:6230
  ara623 validar --regras exemplo/regras.txt    confere sintaxe, duplicadas e conflitos
  ara623 avaliar --regras R.txt --fatos F.json  quais regras disparam com estes fatos?
  ara623 simular --regras R.txt --eventos E.json [--cooldown 15]
  ara623 --version | --help

As ações são apenas registradas (simulação local): nenhum serviço externo
é acionado, com ou sem credencial, nesta versão.";

fn executar(args: &[String]) -> Result<(), String> {
    match args.first().map(|s| s.as_str()) {
        None | Some("demo") => {
            imprimir_demo();
            Ok(())
        }
        Some("--version") | Some("-V") => {
            println!("ara623 {VERSAO}");
            Ok(())
        }
        Some("--help") | Some("-h") | Some("ajuda") => {
            println!("{AJUDA}");
            Ok(())
        }
        Some("grafico") => {
            let caminho = args.get(1).cloned().unwrap_or_else(|| "assets/grafico.svg".into());
            std::fs::write(&caminho, grafico_svg()).map_err(|e| format!("não consegui escrever {caminho}: {e}"))?;
            println!("gráfico escrito em {caminho}");
            Ok(())
        }
        Some("serve") => {
            let porta = opcao(args, "--porta")
                .map(|v| v.parse::<u16>().map_err(|_| format!("porta inválida: {v}")))
                .transpose()?
                .unwrap_or(PORTA);
            serve(porta)
        }
        Some("validar") => {
            let regras = analisar_regras(&ler_arquivo(
                &opcao(args, "--regras").ok_or("uso: validar --regras ARQUIVO")?,
            )?)?;
            for regra in &regras {
                let mut fatos = Vec::new();
                regra.condicao.fatos_usados(&mut fatos);
                println!(
                    "regra {} ok: SE {} ENTÃO {} (fatos: {})",
                    regra.numero,
                    regra.condicao.descrever(),
                    regra.acoes.iter().map(|a| a.descrever()).collect::<Vec<_>>().join("; "),
                    fatos.join(", ")
                );
            }
            let avisos = avisos(&regras);
            if avisos.is_empty() {
                println!("{} regra(s), nenhum aviso.", regras.len());
            } else {
                for aviso in &avisos {
                    println!("aviso: {aviso}");
                }
            }
            Ok(())
        }
        Some("avaliar") => {
            let regras = analisar_regras(&ler_arquivo(
                &opcao(args, "--regras").ok_or("uso: avaliar --regras R.txt --fatos F.json")?,
            )?)?;
            let fatos = fatos_de_json(&analisar(&ler_arquivo(
                &opcao(args, "--fatos").ok_or("uso: avaliar --regras R.txt --fatos F.json")?,
            )?)?)?;
            let disparos = avaliar_todas(&regras, &fatos)?;
            if disparos.is_empty() {
                println!("nenhuma regra disparou (simulação local).");
            }
            for d in &disparos {
                println!(
                    "regra {} disparou → {} (simulação local, nada foi acionado)",
                    d.regra,
                    d.acoes.iter().map(|a| a.descrever()).collect::<Vec<_>>().join("; ")
                );
            }
            Ok(())
        }
        Some("simular") => {
            let regras = analisar_regras(&ler_arquivo(
                &opcao(args, "--regras").ok_or("uso: simular --regras R.txt --eventos E.json")?,
            )?)?;
            let eventos = eventos_de_json(&analisar(&ler_arquivo(
                &opcao(args, "--eventos").ok_or("uso: simular --regras R.txt --eventos E.json")?,
            )?)?)?;
            let cooldown = opcao(args, "--cooldown")
                .map(|v| v.parse::<i64>().map_err(|_| format!("cooldown inválido: {v}")))
                .transpose()?
                .unwrap_or(0);
            let registros = simular(&regras, &eventos, cooldown)?;
            for x in &registros {
                println!(
                    "t={}min regra {} caiu → {}",
                    x.t,
                    x.regra,
                    x.acoes.iter().map(|a| a.descrever()).collect::<Vec<_>>().join("; ")
                );
            }
            println!("{} disparo(s) em {} evento(s), cooldown {}min.", registros.len(), eventos.len(), cooldown);
            Ok(())
        }
        Some(outro) => Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(e) = executar(&args) {
        eprintln!("erro: {e}");
        std::process::exit(2);
    }
}
