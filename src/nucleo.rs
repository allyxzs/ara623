//! Núcleo do ARA 623 — Regras Se-Então em linguagem natural (pt-BR).
//!
//! Sintaxe (uma regra por linha, `#` comenta):
//!   SE temperatura > 28 E umidade < 40 ENTÃO ligar_ventilador; avisar("ar seco")
//!   SE chuva == true ENTÃO fechar_janela
//!   SE NÃO (hora >= 22 OU hora < 6) ENTÃO tocar_campainha
//!
//! Operadores: `> >= < <= == !=`, conectivos `E`, `OU`, `NÃO`, parênteses.
//! Avaliação é local e determinística; ações são apenas *registradas*
//! (simulação rotulada) — nada é enviado para serviço externo algum.

use crate::json::Valor;
use std::collections::BTreeMap;

pub const VERSAO: &str = "1.0.0";
pub const PORTA: u16 = 6230;

pub type Fatos = BTreeMap<String, Valor>;

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Comparacao { fato: String, op: String, valor: Valor },
    Verdadeiro(String), // fato booleano solto: SE chuva ENTÃO ...
    E(Box<Expr>, Box<Expr>),
    Ou(Box<Expr>, Box<Expr>),
    Nao(Box<Expr>),
}

impl Expr {
    pub fn descrever(&self) -> String {
        match self {
            Expr::Comparacao { fato, op, valor } => format!("{fato} {op} {}", valor.descrever()),
            Expr::Verdadeiro(f) => f.clone(),
            Expr::E(a, b) => format!("({} E {})", a.descrever(), b.descrever()),
            Expr::Ou(a, b) => format!("({} OU {})", a.descrever(), b.descrever()),
            Expr::Nao(a) => format!("NÃO {}", a.descrever()),
        }
    }
    pub fn fatos_usados(&self, saida: &mut Vec<String>) {
        match self {
            Expr::Comparacao { fato, .. } | Expr::Verdadeiro(fato) => {
                if !saida.contains(fato) {
                    saida.push(fato.clone());
                }
            }
            Expr::E(a, b) | Expr::Ou(a, b) => {
                a.fatos_usados(saida);
                b.fatos_usados(saida);
            }
            Expr::Nao(a) => a.fatos_usados(saida),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Acao {
    pub nome: String,
    pub args: Vec<Valor>,
}

impl Acao {
    pub fn descrever(&self) -> String {
        if self.args.is_empty() {
            self.nome.clone()
        } else {
            format!(
                "{}({})",
                self.nome,
                self.args.iter().map(|a| a.descrever()).collect::<Vec<_>>().join(", ")
            )
        }
    }
}

#[derive(Debug, Clone)]
pub struct Regra {
    pub numero: usize,
    pub texto: String,
    pub condicao: Expr,
    pub acoes: Vec<Acao>,
}

// ---------------- tokenizer ----------------
#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Ident(String),
    Num(f64),
    Texto(String),
    Op(String),
    AbreParen,
    FechaParen,
    PontoVirgula,
    Virgula,
}

fn tokenizar(linha: &str) -> Result<Vec<Tok>, String> {
    let chars: Vec<char> = linha.chars().collect();
    let mut i = 0;
    let mut toks = Vec::new();
    while i < chars.len() {
        let c = chars[i];
        match c {
            c if c.is_whitespace() => i += 1,
            '(' => {
                toks.push(Tok::AbreParen);
                i += 1;
            }
            ')' => {
                toks.push(Tok::FechaParen);
                i += 1;
            }
            ';' => {
                toks.push(Tok::PontoVirgula);
                i += 1;
            }
            ',' => {
                toks.push(Tok::Virgula);
                i += 1;
            }
            '"' | '\'' => {
                let fecha = c;
                i += 1;
                let mut s = String::new();
                while i < chars.len() && chars[i] != fecha {
                    s.push(chars[i]);
                    i += 1;
                }
                if i >= chars.len() {
                    return Err("texto sem aspas de fechamento".into());
                }
                i += 1;
                toks.push(Tok::Texto(s));
            }
            '>' | '<' | '=' | '!' => {
                let mut op = c.to_string();
                if i + 1 < chars.len() && chars[i + 1] == '=' {
                    op.push('=');
                    i += 1;
                }
                if op == "=" {
                    op = "==".into(); // aceita = como ==
                }
                if op == "!" {
                    return Err("use != ou NÃO".into());
                }
                toks.push(Tok::Op(op));
                i += 1;
            }
            c if c.is_ascii_digit() || (c == '-' && i + 1 < chars.len() && chars[i + 1].is_ascii_digit()) => {
                let mut s = String::new();
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.' || chars[i] == '-') {
                    s.push(chars[i]);
                    i += 1;
                }
                toks.push(Tok::Num(s.parse().map_err(|_| format!("número inválido: {s}"))?));
            }
            c if c.is_alphabetic() || c == '_' => {
                let mut s = String::new();
                while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                    s.push(chars[i]);
                    i += 1;
                }
                toks.push(Tok::Ident(s));
            }
            outro => return Err(format!("caractere inesperado: {outro:?}")),
        }
    }
    Ok(toks)
}

fn eh_palavra(tok: Option<&Tok>, palavras: &[&str]) -> bool {
    match tok {
        Some(Tok::Ident(s)) => palavras.iter().any(|p| s.eq_ignore_ascii_case(p)),
        _ => false,
    }
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
}

impl Parser {
    fn atual(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }
    fn avancar(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.pos).cloned();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }
    fn esperar_palavra(&mut self, palavras: &[&str], rotulo: &str) -> Result<(), String> {
        if eh_palavra(self.atual(), palavras) {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!("esperado {rotulo}, veio {:?}", self.atual()))
        }
    }
    fn expr_ou(&mut self) -> Result<Expr, String> {
        let mut esq = self.expr_e()?;
        while eh_palavra(self.atual(), &["OU"]) {
            self.pos += 1;
            let dir = self.expr_e()?;
            esq = Expr::Ou(Box::new(esq), Box::new(dir));
        }
        Ok(esq)
    }
    fn expr_e(&mut self) -> Result<Expr, String> {
        let mut esq = self.expr_unaria()?;
        while eh_palavra(self.atual(), &["E"]) {
            self.pos += 1;
            let dir = self.expr_unaria()?;
            esq = Expr::E(Box::new(esq), Box::new(dir));
        }
        Ok(esq)
    }
    fn expr_unaria(&mut self) -> Result<Expr, String> {
        if eh_palavra(self.atual(), &["NÃO", "NAO"]) {
            self.pos += 1;
            return Ok(Expr::Nao(Box::new(self.expr_unaria()?)));
        }
        if self.atual() == Some(&Tok::AbreParen) {
            self.pos += 1;
            let e = self.expr_ou()?;
            if self.avancar() != Some(Tok::FechaParen) {
                return Err("esperado ')' na condição".into());
            }
            return Ok(e);
        }
        match self.avancar() {
            Some(Tok::Ident(fato)) => {
                if let Some(Tok::Op(op)) = self.atual().cloned() {
                    self.pos += 1;
                    let valor = self.literal()?;
                    Ok(Expr::Comparacao { fato, op, valor })
                } else {
                    Ok(Expr::Verdadeiro(fato))
                }
            }
            outro => Err(format!("esperado fato na condição, veio {outro:?}")),
        }
    }
    fn literal(&mut self) -> Result<Valor, String> {
        match self.avancar() {
            Some(Tok::Num(n)) => Ok(Valor::Num(n)),
            Some(Tok::Texto(s)) => Ok(Valor::Texto(s)),
            Some(Tok::Ident(s)) if s.eq_ignore_ascii_case("true") || s.eq_ignore_ascii_case("verdadeiro") => {
                Ok(Valor::Bool(true))
            }
            Some(Tok::Ident(s)) if s.eq_ignore_ascii_case("false") || s.eq_ignore_ascii_case("falso") => {
                Ok(Valor::Bool(false))
            }
            outro => Err(format!("esperado valor (número, texto ou true/false), veio {outro:?}")),
        }
    }
    fn acoes(&mut self) -> Result<Vec<Acao>, String> {
        let mut lista = Vec::new();
        loop {
            let nome = match self.avancar() {
                Some(Tok::Ident(n)) => n,
                outro => return Err(format!("esperado nome da ação, veio {outro:?}")),
            };
            let mut args = Vec::new();
            if self.atual() == Some(&Tok::AbreParen) {
                self.pos += 1;
                if self.atual() != Some(&Tok::FechaParen) {
                    loop {
                        args.push(self.literal()?);
                        if self.atual() == Some(&Tok::Virgula) {
                            self.pos += 1;
                        } else {
                            break;
                        }
                    }
                }
                if self.avancar() != Some(Tok::FechaParen) {
                    return Err("esperado ')' nos argumentos da ação".into());
                }
            }
            lista.push(Acao { nome, args });
            if self.atual() == Some(&Tok::PontoVirgula) {
                self.pos += 1;
            } else {
                break;
            }
        }
        Ok(lista)
    }
}

pub fn analisar_regras(texto: &str) -> Result<Vec<Regra>, String> {
    let mut regras = Vec::new();
    for (i, linha_bruta) in texto.lines().enumerate() {
        let linha = linha_bruta.split('#').next().unwrap_or("").trim();
        if linha.is_empty() {
            continue;
        }
        let mut p = Parser { toks: tokenizar(linha).map_err(|e| format!("linha {}: {e}", i + 1))?, pos: 0 };
        let resultado = (|| -> Result<Regra, String> {
            p.esperar_palavra(&["SE"], "SE no início da regra")?;
            let condicao = p.expr_ou()?;
            p.esperar_palavra(&["ENTÃO", "ENTAO"], "ENTÃO depois da condição")?;
            let acoes = p.acoes()?;
            if p.pos != p.toks.len() {
                return Err(format!("sobrou texto no fim da regra: {:?}", p.atual()));
            }
            Ok(Regra { numero: regras.len() + 1, texto: linha.to_string(), condicao, acoes })
        })();
        regras.push(resultado.map_err(|e| format!("linha {}: {e}", i + 1))?);
    }
    if regras.is_empty() {
        return Err("nenhuma regra encontrada".into());
    }
    Ok(regras)
}

// ---------------- avaliação ----------------
pub fn avaliar(expr: &Expr, fatos: &Fatos) -> Result<bool, String> {
    match expr {
        Expr::E(a, b) => Ok(avaliar(a, fatos)? && avaliar(b, fatos)?),
        Expr::Ou(a, b) => Ok(avaliar(a, fatos)? || avaliar(b, fatos)?),
        Expr::Nao(a) => Ok(!avaliar(a, fatos)?),
        Expr::Verdadeiro(fato) => match fatos.get(fato) {
            Some(Valor::Bool(b)) => Ok(*b),
            Some(outro) => Err(format!("fato {fato} deveria ser true/false, é {}", outro.descrever())),
            None => Err(format!("fato desconhecido: {fato}")),
        },
        Expr::Comparacao { fato, op, valor } => {
            let atual = fatos.get(fato).ok_or_else(|| format!("fato desconhecido: {fato}"))?;
            match (atual, valor) {
                (Valor::Num(a), Valor::Num(b)) => Ok(match op.as_str() {
                    ">" => a > b,
                    ">=" => a >= b,
                    "<" => a < b,
                    "<=" => a <= b,
                    "==" => a == b,
                    "!=" => a != b,
                    _ => unreachable!(),
                }),
                (Valor::Texto(a), Valor::Texto(b)) => match op.as_str() {
                    "==" => Ok(a == b),
                    "!=" => Ok(a != b),
                    _ => Err(format!("operador {op} não vale para texto ({fato})")),
                },
                (Valor::Bool(a), Valor::Bool(b)) => match op.as_str() {
                    "==" => Ok(a == b),
                    "!=" => Ok(a != b),
                    _ => Err(format!("operador {op} não vale para true/false ({fato})")),
                },
                _ => Err(format!(
                    "tipos incompatíveis em {fato}: fato é {}, regra compara com {}",
                    atual.descrever(),
                    valor.descrever()
                )),
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct Disparo {
    pub regra: usize,
    pub acoes: Vec<Acao>,
}

pub fn avaliar_todas(regras: &[Regra], fatos: &Fatos) -> Result<Vec<Disparo>, String> {
    let mut disparos = Vec::new();
    for regra in regras {
        if avaliar(&regra.condicao, fatos)? {
            disparos.push(Disparo { regra: regra.numero, acoes: regra.acoes.clone() });
        }
    }
    Ok(disparos)
}

/// Avisos de qualidade: duplicadas e conflitos (mesma condição, mesma ação,
/// argumentos diferentes).
pub fn avisos(regras: &[Regra]) -> Vec<String> {
    let mut saida = Vec::new();
    for i in 0..regras.len() {
        for j in (i + 1)..regras.len() {
            let (a, b) = (&regras[i], &regras[j]);
            if a.condicao.descrever() == b.condicao.descrever() {
                let acoes_a: Vec<String> = a.acoes.iter().map(|x| x.descrever()).collect();
                let acoes_b: Vec<String> = b.acoes.iter().map(|x| x.descrever()).collect();
                if acoes_a == acoes_b {
                    saida.push(format!("regras {} e {} são duplicadas", a.numero, b.numero));
                } else {
                    for x in &a.acoes {
                        for y in &b.acoes {
                            if x.nome == y.nome && x.args != y.args {
                                saida.push(format!(
                                    "conflito: regras {} e {} têm a mesma condição mas chamam {} com argumentos diferentes ({} × {})",
                                    a.numero, b.numero, x.nome, x.descrever(), y.descrever()
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    saida
}

// ---------------- simulação em linha do tempo ----------------
#[derive(Debug, Clone)]
pub struct Evento {
    pub t: i64, // minutos simulados
    pub fatos: Fatos, // atualização parcial (mescla no estado)
}

#[derive(Debug, Clone)]
pub struct RegistroSimulacao {
    pub t: i64,
    pub regra: usize,
    pub acoes: Vec<Acao>,
}

/// Disparo na borda (falso→verdadeiro) com cooldown por regra, em minutos.
/// Ações são só registradas — simulação local, nenhum serviço é acionado.
pub fn simular(regras: &[Regra], eventos: &[Evento], cooldown_min: i64) -> Result<Vec<RegistroSimulacao>, String> {
    let mut estado = Fatos::new();
    let mut anterior = vec![false; regras.len()];
    let mut ultimo_disparo: Vec<Option<i64>> = vec![None; regras.len()];
    let mut registros = Vec::new();
    for evento in eventos {
        for (k, v) in &evento.fatos {
            estado.insert(k.clone(), v.clone());
        }
        for (i, regra) in regras.iter().enumerate() {
            let agora = avaliar(&regra.condicao, &estado)?;
            let borda = agora && !anterior[i];
            let fora_cooldown = ultimo_disparo[i].map(|t| evento.t - t >= cooldown_min).unwrap_or(true);
            if borda && fora_cooldown {
                registros.push(RegistroSimulacao { t: evento.t, regra: regra.numero, acoes: regra.acoes.clone() });
                ultimo_disparo[i] = Some(evento.t);
            }
            anterior[i] = agora;
        }
    }
    Ok(registros)
}

pub fn fatos_de_json(v: &Valor) -> Result<Fatos, String> {
    match v {
        Valor::Objeto(pares) => Ok(pares.iter().cloned().collect()),
        _ => Err("fatos devem ser um objeto JSON {\"nome\": valor}".into()),
    }
}

pub fn eventos_de_json(v: &Valor) -> Result<Vec<Evento>, String> {
    match v {
        Valor::Lista(itens) => itens
            .iter()
            .map(|item| {
                let t = match item.get("t") {
                    Some(Valor::Num(n)) => *n as i64,
                    _ => return Err("cada evento precisa de \"t\" numérico".into()),
                };
                let fatos = fatos_de_json(item.get("fatos").ok_or("evento sem \"fatos\"")?)?;
                Ok(Evento { t, fatos })
            })
            .collect(),
        _ => Err("eventos devem ser uma lista JSON".into()),
    }
}

// ---------------- demo ----------------
pub const REGRAS_DEMO: &str = "\
# Casa local — regras da demo (simulação, nada é acionado de verdade)
SE temperatura > 28 E umidade < 40 ENTÃO ligar_ventilador; avisar(\"ar seco e quente\")
SE temperatura > 32 ENTÃO ligar_ar_condicionado
SE chuva == true ENTÃO fechar_janela; recolher_roupa
SE hora >= 22 OU hora < 6 ENTÃO modo_silencioso
SE movimento == true E hora >= 22 ENTÃO acender_luz_corredor
";

pub const EVENTOS_DEMO_JSON: &str = r#"[
  {"t": 0,  "fatos": {"temperatura": 26, "umidade": 55, "chuva": false, "hora": 21, "movimento": false}},
  {"t": 10, "fatos": {"temperatura": 29, "umidade": 38}},
  {"t": 20, "fatos": {"temperatura": 33, "umidade": 35}},
  {"t": 30, "fatos": {"temperatura": 30, "umidade": 50, "chuva": true, "hora": 22, "movimento": true}},
  {"t": 40, "fatos": {"temperatura": 27, "chuva": false, "hora": 23, "movimento": false}},
  {"t": 50, "fatos": {"temperatura": 29, "umidade": 30}}
]"#;

pub fn demo() -> (Vec<Regra>, Vec<Evento>, Vec<RegistroSimulacao>) {
    let regras = analisar_regras(REGRAS_DEMO).expect("regras da demo são válidas");
    let eventos = eventos_de_json(&crate::json::analisar(EVENTOS_DEMO_JSON).expect("JSON da demo"))
        .expect("eventos da demo são válidos");
    let registros = simular(&regras, &eventos, 0).expect("simulação da demo");
    (regras, eventos, registros)
}

pub fn disparos_por_regra(regras: &[Regra], registros: &[RegistroSimulacao]) -> Vec<usize> {
    regras
        .iter()
        .map(|r| registros.iter().filter(|x| x.regra == r.numero).count())
        .collect()
}
