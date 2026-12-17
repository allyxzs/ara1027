//! Minimal JSON parser/escaper (stdlib only, no external crates).
//! Supports objects, arrays, strings, numbers, booleans and null —
//! enough for parcel files and API filter bodies.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(BTreeMap<String, Valor>),
}

impl Valor {
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(m) => m.get(chave),
            _ => None,
        }
    }
    pub fn texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn numero(&self) -> Option<f64> {
        match self {
            Valor::Numero(n) => Some(*n),
            _ => None,
        }
    }
}

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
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
    out
}

pub fn texto(s: &str) -> String {
    format!("\"{}\"", escapar(s))
}

/// Format a number deterministically: up to 2 decimals, no trailing zeros.
pub fn numero(n: f64) -> String {
    let s = format!("{n:.2}");
    let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    if s == "-0" { "0".to_string() } else { s }
}

struct Parser {
    chars: Vec<char>,
    i: usize,
}

impl Parser {
    fn pular(&mut self) {
        while self.i < self.chars.len() && self.chars[self.i].is_whitespace() {
            self.i += 1;
        }
    }
    fn espiar(&self) -> Option<char> {
        self.chars.get(self.i).copied()
    }
    fn esperar(&mut self, c: char) -> Result<(), String> {
        self.pular();
        if self.espiar() == Some(c) {
            self.i += 1;
            Ok(())
        } else {
            Err(format!("expected '{c}' at position {}", self.i))
        }
    }
    fn ler_texto(&mut self) -> Result<String, String> {
        self.esperar('"')?;
        let mut s = String::new();
        while let Some(c) = self.espiar() {
            self.i += 1;
            match c {
                '"' => return Ok(s),
                '\\' => {
                    let e = self.espiar().ok_or("unterminated escape")?;
                    self.i += 1;
                    match e {
                        'n' => s.push('\n'),
                        't' => s.push('\t'),
                        'r' => s.push('\r'),
                        'b' => s.push('\u{0008}'),
                        'f' => s.push('\u{000c}'),
                        'u' => {
                            let hex: String =
                                self.chars.iter().skip(self.i).take(4).collect();
                            let n = u32::from_str_radix(&hex, 16)
                                .map_err(|_| "invalid \\u escape".to_string())?;
                            s.push(char::from_u32(n).unwrap_or('�'));
                            self.i += 4;
                        }
                        outro => s.push(outro),
                    }
                }
                outro => s.push(outro),
            }
        }
        Err("unterminated string".to_string())
    }
    fn valor(&mut self) -> Result<Valor, String> {
        self.pular();
        match self.espiar() {
            Some('{') => {
                self.i += 1;
                let mut mapa = BTreeMap::new();
                self.pular();
                if self.espiar() == Some('}') {
                    self.i += 1;
                    return Ok(Valor::Objeto(mapa));
                }
                loop {
                    self.pular();
                    let chave = self.ler_texto()?;
                    self.esperar(':')?;
                    let v = self.valor()?;
                    mapa.insert(chave, v);
                    self.pular();
                    match self.espiar() {
                        Some(',') => self.i += 1,
                        Some('}') => {
                            self.i += 1;
                            return Ok(Valor::Objeto(mapa));
                        }
                        _ => return Err(format!("expected ',' or '}}' at {}", self.i)),
                    }
                }
            }
            Some('[') => {
                self.i += 1;
                let mut itens = Vec::new();
                self.pular();
                if self.espiar() == Some(']') {
                    self.i += 1;
                    return Ok(Valor::Lista(itens));
                }
                loop {
                    itens.push(self.valor()?);
                    self.pular();
                    match self.espiar() {
                        Some(',') => self.i += 1,
                        Some(']') => {
                            self.i += 1;
                            return Ok(Valor::Lista(itens));
                        }
                        _ => return Err(format!("expected ',' or ']' at {}", self.i)),
                    }
                }
            }
            Some('"') => Ok(Valor::Texto(self.ler_texto()?)),
            Some(_) => {
                let inicio = self.i;
                while let Some(c) = self.espiar() {
                    if c == ',' || c == '}' || c == ']' || c.is_whitespace() {
                        break;
                    }
                    self.i += 1;
                }
                let bruto: String = self.chars[inicio..self.i].iter().collect();
                match bruto.as_str() {
                    "true" => Ok(Valor::Bool(true)),
                    "false" => Ok(Valor::Bool(false)),
                    "null" => Ok(Valor::Nulo),
                    _ => bruto
                        .parse::<f64>()
                        .map(Valor::Numero)
                        .map_err(|_| format!("invalid value: {bruto}")),
                }
            }
            None => Err("unexpected end of JSON".to_string()),
        }
    }
}

/// Parse a complete JSON document.
pub fn parse(entrada: &str) -> Result<Valor, String> {
    let mut p = Parser {
        chars: entrada.chars().collect(),
        i: 0,
    };
    let v = p.valor()?;
    p.pular();
    if p.i != p.chars.len() {
        return Err(format!("trailing characters at position {}", p.i));
    }
    Ok(v)
}
