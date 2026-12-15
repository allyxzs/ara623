use ara623::grafico::grafico_svg;
use ara623::json::{analisar, Valor};
use ara623::nucleo::*;

fn fatos(pares: &[(&str, Valor)]) -> Fatos {
    pares.iter().map(|(k, v)| (k.to_string(), v.clone())).collect()
}

#[test]
fn demo_valores_fixos() {
    let (regras, eventos, registros) = demo();
    assert_eq!(regras.len(), 5);
    assert_eq!(eventos.len(), 6);
    assert_eq!(registros.len(), 6);
    assert_eq!(disparos_por_regra(&regras, &registros), vec![2, 1, 1, 1, 1]);
    let tempos: Vec<(i64, usize)> = registros.iter().map(|r| (r.t, r.regra)).collect();
    assert_eq!(tempos, vec![(10, 1), (20, 2), (30, 3), (30, 4), (30, 5), (50, 1)]);
}

#[test]
fn precedencia_e_nao_parenteses() {
    // OU é o mais fraco: (a E b) OU c
    let regras = analisar_regras("SE a > 1 E b > 1 OU c > 1 ENTÃO agir").unwrap();
    let f = fatos(&[("a", Valor::Num(0.0)), ("b", Valor::Num(9.0)), ("c", Valor::Num(9.0))]);
    assert_eq!(avaliar_todas(&regras, &f).unwrap().len(), 1);
    let regras = analisar_regras("SE NÃO (hora >= 22 OU hora < 6) ENTÃO campainha").unwrap();
    assert_eq!(avaliar_todas(&regras, &fatos(&[("hora", Valor::Num(12.0))])).unwrap().len(), 1);
    assert_eq!(avaliar_todas(&regras, &fatos(&[("hora", Valor::Num(23.0))])).unwrap().len(), 0);
}

#[test]
fn tipos_texto_bool_e_fato_solto() {
    let regras = analisar_regras(
        "SE modo == \"festa\" ENTÃO luzes\nSE chuva ENTÃO fechar_janela\nSE umidade != 50 ENTÃO avisar(\"mudou\")",
    )
    .unwrap();
    let f = fatos(&[
        ("modo", Valor::Texto("festa".into())),
        ("chuva", Valor::Bool(true)),
        ("umidade", Valor::Num(40.0)),
    ]);
    assert_eq!(avaliar_todas(&regras, &f).unwrap().len(), 3);
}

#[test]
fn erros_claros() {
    assert!(analisar_regras("temperatura > 28 ENTÃO agir").is_err());
    assert!(analisar_regras("SE temperatura > ENTÃO agir").is_err());
    assert!(analisar_regras("").is_err());
    let regras = analisar_regras("SE pressao > 1 ENTÃO agir").unwrap();
    let erro = avaliar_todas(&regras, &Fatos::new()).unwrap_err();
    assert!(erro.contains("fato desconhecido: pressao"), "{erro}");
    let regras = analisar_regras("SE nome > 3 ENTÃO agir").unwrap();
    assert!(avaliar_todas(&regras, &fatos(&[("nome", Valor::Texto("x".into()))])).is_err());
}

#[test]
fn avisos_duplicada_e_conflito() {
    let regras = analisar_regras(
        "SE temperatura > 28 ENTÃO ajustar(24)\nSE temperatura > 28 ENTÃO ajustar(20)\nSE chuva == true ENTÃO fechar\nSE chuva == true ENTÃO fechar",
    )
    .unwrap();
    let avisos = avisos(&regras);
    assert_eq!(avisos.len(), 2, "{avisos:?}");
    assert!(avisos[0].contains("conflito"));
    assert!(avisos[1].contains("duplicadas"));
}

#[test]
fn borda_e_cooldown() {
    let regras = analisar_regras("SE temperatura > 28 ENTÃO ventilar").unwrap();
    let eventos = vec![
        Evento { t: 0, fatos: fatos(&[("temperatura", Valor::Num(30.0))]) },
        Evento { t: 5, fatos: fatos(&[("temperatura", Valor::Num(31.0))]) }, // segue true: sem disparo
        Evento { t: 10, fatos: fatos(&[("temperatura", Valor::Num(20.0))]) },
        Evento { t: 12, fatos: fatos(&[("temperatura", Valor::Num(30.0))]) }, // borda, mas no cooldown
        Evento { t: 20, fatos: fatos(&[("temperatura", Valor::Num(20.0))]) },
        Evento { t: 40, fatos: fatos(&[("temperatura", Valor::Num(30.0))]) },
    ];
    let sem = simular(&regras, &eventos, 0).unwrap();
    assert_eq!(sem.iter().map(|r| r.t).collect::<Vec<_>>(), vec![0, 12, 40]);
    let com = simular(&regras, &eventos, 15).unwrap();
    assert_eq!(com.iter().map(|r| r.t).collect::<Vec<_>>(), vec![0, 40]);
}

#[test]
fn json_ida_e_volta() {
    let v = analisar(r#"{"a": [1, 2.5, "três", true, null], "b": {"c": "x\"y"}}"#).unwrap();
    assert_eq!(analisar(&v.para_json()).unwrap(), v);
    assert!(analisar("{quebrado").is_err());
    assert!(analisar("{} lixo").is_err());
}

#[test]
fn grafico_deterministico() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("regra 1"));
}

#[test]
fn servidor_health_e_demo() {
    // sobe o binário numa porta efêmera escolhida e confere /api/health
    let porta = 16230;
    let mut filho = std::process::Command::new(env!("CARGO_BIN_EXE_ara623"))
        .args(["serve", "--porta", &porta.to_string()])
        .spawn()
        .expect("subir servidor");
    let mut ok = false;
    for _ in 0..50 {
        std::thread::sleep(std::time::Duration::from_millis(100));
        if let Ok(mut s) = std::net::TcpStream::connect(("127.0.0.1", porta)) {
            use std::io::{Read, Write};
            let _ = s.write_all(b"GET /api/health HTTP/1.1\r\nHost: localhost\r\n\r\n");
            let mut resposta = String::new();
            if s.read_to_string(&mut resposta).is_ok() && resposta.contains("\"ok\":true") {
                ok = true;
                break;
            }
        }
    }
    let _ = filho.kill();
    let _ = filho.wait();
    assert!(ok, "servidor não respondeu /api/health");
}
