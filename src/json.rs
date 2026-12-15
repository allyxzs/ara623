//! JSON mínimo (só stdlib): parser e serializador suficientes para a API local.

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Num(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(Vec<(String, Valor)>),
}

impl Valor {
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(pares) => pares.iter().find(|(k, _)| k == chave).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn como_texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn descrever(&self) -> String {
        match self {
            Valor::Nulo => "nulo".into(),
            Valor::Bool(b) => b.to_string(),
            Valor::Num(n) => fmt_num(*n),
            Valor::Texto(s) => format!("\"{s}\""),
            Valor::Lista(_) => "[...]".into(),
            Valor::Objeto(_) => "{...}".into(),
        }
    }
    pub fn para_json(&self) -> String {
        match self {
            Valor::Nulo => "null".into(),
            Valor::Bool(b) => b.to_string(),
            Valor::Num(n) => fmt_num(*n),
            Valor::Texto(s) => escapar(s),
            Valor::Lista(itens) => {
                format!("[{}]", itens.iter().map(|v| v.para_json()).collect::<Vec<_>>().join(","))
            }
            Valor::Objeto(pares) => format!(
                "{{{}}}",
                pares
                    .iter()
                    .map(|(k, v)| format!("{}:{}", escapar(k), v.para_json()))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
        }
    }
}

pub fn fmt_num(n: f64) -> String {
    if n == n.trunc() && n.abs() < 1e15 {
        format!("{}", n as i64)
    } else {
        format!("{n}")
    }
}

pub fn escapar(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn pular_espacos(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }
    fn espiar(&mut self) -> Result<u8, String> {
        self.pular_espacos();
        self.bytes.get(self.pos).copied().ok_or_else(|| "fim inesperado do JSON".to_string())
    }
    fn esperar(&mut self, b: u8) -> Result<(), String> {
        if self.espiar()? == b {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!("esperado '{}' na posição {}", b as char, self.pos))
        }
    }
    fn valor(&mut self) -> Result<Valor, String> {
        match self.espiar()? {
            b'{' => {
                self.pos += 1;
                let mut pares = Vec::new();
                if self.espiar()? == b'}' {
                    self.pos += 1;
                    return Ok(Valor::Objeto(pares));
                }
                loop {
                    let chave = match self.valor()? {
                        Valor::Texto(s) => s,
                        _ => return Err("chave de objeto deve ser texto".into()),
                    };
                    self.esperar(b':')?;
                    let v = self.valor()?;
                    pares.push((chave, v));
                    match self.espiar()? {
                        b',' => self.pos += 1,
                        b'}' => {
                            self.pos += 1;
                            return Ok(Valor::Objeto(pares));
                        }
                        c => return Err(format!("esperado ',' ou '}}', veio '{}'", c as char)),
                    }
                }
            }
            b'[' => {
                self.pos += 1;
                let mut itens = Vec::new();
                if self.espiar()? == b']' {
                    self.pos += 1;
                    return Ok(Valor::Lista(itens));
                }
                loop {
                    itens.push(self.valor()?);
                    match self.espiar()? {
                        b',' => self.pos += 1,
                        b']' => {
                            self.pos += 1;
                            return Ok(Valor::Lista(itens));
                        }
                        c => return Err(format!("esperado ',' ou ']', veio '{}'", c as char)),
                    }
                }
            }
            b'"' => Ok(Valor::Texto(self.texto()?)),
            b't' => self.literal("true", Valor::Bool(true)),
            b'f' => self.literal("false", Valor::Bool(false)),
            b'n' => self.literal("null", Valor::Nulo),
            _ => self.numero(),
        }
    }
    fn literal(&mut self, texto: &str, valor: Valor) -> Result<Valor, String> {
        if self.bytes[self.pos..].starts_with(texto.as_bytes()) {
            self.pos += texto.len();
            Ok(valor)
        } else {
            Err(format!("literal inválido na posição {}", self.pos))
        }
    }
    fn texto(&mut self) -> Result<String, String> {
        self.esperar(b'"')?;
        let mut out = String::new();
        loop {
            let b = *self.bytes.get(self.pos).ok_or("texto sem fechamento")?;
            self.pos += 1;
            match b {
                b'"' => return Ok(out),
                b'\\' => {
                    let e = *self.bytes.get(self.pos).ok_or("escape incompleto")?;
                    self.pos += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000c}'),
                        b'u' => {
                            let hex = std::str::from_utf8(
                                self.bytes.get(self.pos..self.pos + 4).ok_or("\\u incompleto")?,
                            )
                            .map_err(|_| "\\u inválido")?;
                            let codigo = u32::from_str_radix(hex, 16).map_err(|_| "\\u inválido")?;
                            self.pos += 4;
                            out.push(char::from_u32(codigo).unwrap_or('\u{fffd}'));
                        }
                        _ => return Err("escape inválido".into()),
                    }
                }
                _ => {
                    // reconstrói o caractere UTF-8 a partir do byte inicial
                    let inicio = self.pos - 1;
                    let resto = &self.bytes[inicio..];
                    let s = std::str::from_utf8(resto).unwrap_or("");
                    let c = s.chars().next().ok_or("UTF-8 inválido")?;
                    out.push(c);
                    self.pos = inicio + c.len_utf8();
                }
            }
        }
    }
    fn numero(&mut self) -> Result<Valor, String> {
        let inicio = self.pos;
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
        {
            self.pos += 1;
        }
        let trecho = std::str::from_utf8(&self.bytes[inicio..self.pos]).unwrap_or("");
        trecho
            .parse::<f64>()
            .map(Valor::Num)
            .map_err(|_| format!("número inválido: {trecho:?}"))
    }
}

pub fn analisar(texto: &str) -> Result<Valor, String> {
    let mut p = Parser { bytes: texto.as_bytes(), pos: 0 };
    let v = p.valor()?;
    p.pular_espacos();
    if p.pos != texto.len() {
        return Err(format!("lixo após o JSON na posição {}", p.pos));
    }
    Ok(v)
}
