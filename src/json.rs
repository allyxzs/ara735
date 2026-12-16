//! JSON manual (só stdlib): parser de valor genérico para a jornada e
//! serialização do relatório passo a passo.

use crate::nucleo::Relatorio;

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
    pub fn as_texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_lista(&self) -> Option<&[Valor]> {
        match self {
            Valor::Lista(l) => Some(l),
            _ => None,
        }
    }
    pub fn as_objeto(&self) -> Option<&[(String, Valor)]> {
        match self {
            Valor::Objeto(o) => Some(o),
            _ => None,
        }
    }
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
}

impl Parser {
    fn espiar(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }
    fn pular_espacos(&mut self) {
        while matches!(self.espiar(), Some(c) if c.is_whitespace()) {
            self.pos += 1;
        }
    }
    fn esperar(&mut self, c: char) -> Result<(), String> {
        self.pular_espacos();
        if self.espiar() == Some(c) {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!("esperava '{c}' na posição {}", self.pos))
        }
    }
    fn valor(&mut self) -> Result<Valor, String> {
        self.pular_espacos();
        match self.espiar() {
            Some('{') => {
                self.pos += 1;
                let mut pares = Vec::new();
                self.pular_espacos();
                if self.espiar() == Some('}') {
                    self.pos += 1;
                    return Ok(Valor::Objeto(pares));
                }
                loop {
                    let chave = match self.valor()? {
                        Valor::Texto(s) => s,
                        _ => return Err("chave de objeto precisa ser texto".into()),
                    };
                    self.esperar(':')?;
                    let v = self.valor()?;
                    pares.push((chave, v));
                    self.pular_espacos();
                    match self.espiar() {
                        Some(',') => self.pos += 1,
                        Some('}') => {
                            self.pos += 1;
                            return Ok(Valor::Objeto(pares));
                        }
                        outro => return Err(format!("esperava ',' ou '}}', achei {outro:?}")),
                    }
                }
            }
            Some('[') => {
                self.pos += 1;
                let mut itens = Vec::new();
                self.pular_espacos();
                if self.espiar() == Some(']') {
                    self.pos += 1;
                    return Ok(Valor::Lista(itens));
                }
                loop {
                    itens.push(self.valor()?);
                    self.pular_espacos();
                    match self.espiar() {
                        Some(',') => self.pos += 1,
                        Some(']') => {
                            self.pos += 1;
                            return Ok(Valor::Lista(itens));
                        }
                        outro => return Err(format!("esperava ',' ou ']', achei {outro:?}")),
                    }
                }
            }
            Some('"') => Ok(Valor::Texto(self.texto()?)),
            Some(c) if c == '-' || c.is_ascii_digit() => self.numero(),
            Some(_) => {
                let resto: String = self.chars[self.pos..].iter().take(5).collect();
                if resto.starts_with("true") {
                    self.pos += 4;
                    Ok(Valor::Bool(true))
                } else if resto.starts_with("false") {
                    self.pos += 5;
                    Ok(Valor::Bool(false))
                } else if resto.starts_with("null") {
                    self.pos += 4;
                    Ok(Valor::Nulo)
                } else {
                    Err(format!("valor JSON não reconhecido na posição {}", self.pos))
                }
            }
            None => Err("fim inesperado do JSON".into()),
        }
    }
    fn texto(&mut self) -> Result<String, String> {
        self.esperar('"')?;
        let mut out = String::new();
        loop {
            let c = self.espiar().ok_or("texto JSON sem fechar")?;
            self.pos += 1;
            match c {
                '"' => return Ok(out),
                '\\' => {
                    let e = self.espiar().ok_or("escape incompleto")?;
                    self.pos += 1;
                    match e {
                        '"' => out.push('"'),
                        '\\' => out.push('\\'),
                        '/' => out.push('/'),
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        'b' => out.push('\u{0008}'),
                        'f' => out.push('\u{000c}'),
                        'u' => {
                            let hex: String = self.chars[self.pos..].iter().take(4).collect();
                            if hex.len() < 4 {
                                return Err("\\u incompleto".into());
                            }
                            self.pos += 4;
                            let mut code =
                                u32::from_str_radix(&hex, 16).map_err(|_| "\\u inválido")?;
                            if (0xD800..0xDC00).contains(&code)
                                && self.chars.get(self.pos) == Some(&'\\')
                                && self.chars.get(self.pos + 1) == Some(&'u')
                            {
                                let hex2: String =
                                    self.chars[self.pos + 2..].iter().take(4).collect();
                                if let Ok(baixo) = u32::from_str_radix(&hex2, 16) {
                                    if (0xDC00..0xE000).contains(&baixo) {
                                        code = 0x10000 + ((code - 0xD800) << 10) + (baixo - 0xDC00);
                                        self.pos += 6;
                                    }
                                }
                            }
                            out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                        }
                        outro => return Err(format!("escape \\{outro} inválido")),
                    }
                }
                c => out.push(c),
            }
        }
    }
    fn numero(&mut self) -> Result<Valor, String> {
        let inicio = self.pos;
        while matches!(self.espiar(), Some(c) if c.is_ascii_digit() || "-+.eE".contains(c)) {
            self.pos += 1;
        }
        let s: String = self.chars[inicio..self.pos].iter().collect();
        s.parse::<f64>()
            .map(Valor::Num)
            .map_err(|_| format!("número inválido: {s}"))
    }
}

pub fn parse(texto: &str) -> Result<Valor, String> {
    let mut p = Parser {
        chars: texto.chars().collect(),
        pos: 0,
    };
    let v = p.valor()?;
    p.pular_espacos();
    if p.pos != p.chars.len() {
        return Err(format!("sobrou conteúdo após o JSON na posição {}", p.pos));
    }
    Ok(v)
}

pub fn texto_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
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

pub fn relatorio_json(r: &Relatorio) -> String {
    let passos: Vec<String> = r
        .passos
        .iter()
        .map(|p| {
            format!(
                "{{\"indice\":{},\"tipo\":{},\"alvo\":{},\"status\":{},\"detalhe\":{},\"pagina_apos\":{},\"ms\":{}}}",
                p.indice,
                texto_json(&p.tipo),
                texto_json(&p.alvo),
                texto_json(p.status),
                texto_json(&p.detalhe),
                p.pagina_apos
                    .as_deref()
                    .map(texto_json)
                    .unwrap_or_else(|| "null".into()),
                p.ms
            )
        })
        .collect();
    format!(
        "{{\"nome\":{},\"total\":{},\"passou\":{},\"falhou\":{},\"pulou\":{},\"score\":{},\"veredito\":{},\"pagina_final\":{},\"ms_total\":{},\"passos\":[{}]}}",
        texto_json(&r.nome),
        r.total,
        r.passou,
        r.falhou,
        r.pulou,
        r.score,
        texto_json(r.veredito),
        r.pagina_final
            .as_deref()
            .map(texto_json)
            .unwrap_or_else(|| "null".into()),
        r.ms_total,
        passos.join(",")
    )
}
