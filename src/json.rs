//! JSON mínimo, só stdlib: escapar, ler campo string de um POST e montar
//! as respostas da API.

use crate::nucleo::{Espelho, Pagina};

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

/// Lê `"campo": "valor"` de um JSON simples, com escapes \" \\ \n \uXXXX.
pub fn campo_string(json: &str, campo: &str) -> Option<String> {
    let chave = format!("\"{}\"", campo);
    let pos = json.find(&chave)? + chave.len();
    let resto = json[pos..].trim_start().strip_prefix(':')?.trim_start();
    let mut chars = resto.chars();
    if chars.next()? != '"' {
        return None;
    }
    let mut out = String::new();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    let n = u32::from_str_radix(&hex, 16).ok()?;
                    out.push(char::from_u32(n).unwrap_or('?'));
                }
                outro => out.push(outro),
            },
            _ => out.push(c),
        }
    }
    None
}

pub fn pagina_json(p: &Pagina) -> String {
    let refs: Vec<String> = p
        .referencias
        .iter()
        .map(|r| {
            format!(
                "{{\"elemento\":\"{}\",\"destino\":\"{}\",\"classe\":\"{}\"}}",
                escapar(&r.elemento),
                escapar(&r.destino),
                escapar(&r.classe)
            )
        })
        .collect();
    format!(
        "{{\"nome\":\"{}\",\"titulo\":\"{}\",\"bytes\":{},\"palavras\":{},\"sha256\":\"{}\",\"imagens\":{},\"referencias\":[{}]}}",
        escapar(&p.nome),
        escapar(&p.titulo),
        p.bytes,
        p.palavras,
        p.sha256,
        p.imagens(),
        refs.join(",")
    )
}

pub fn espelho_json(e: &Espelho) -> String {
    let paginas: Vec<String> = e.paginas.iter().map(pagina_json).collect();
    let quebrados: Vec<String> = e
        .quebrados
        .iter()
        .map(|q| format!("\"{}\"", escapar(q)))
        .collect();
    let externos: Vec<String> = e
        .externos
        .iter()
        .map(|q| format!("\"{}\"", escapar(q)))
        .collect();
    let locais: Vec<String> = e
        .arquivos
        .iter()
        .map(|(n, _)| format!("\"{}\"", escapar(n)))
        .collect();
    format!(
        "{{\"paginas\":[{}],\"total_paginas\":{},\"bytes\":{},\"imagens\":{},\"links_internos_ok\":{},\"quebrados\":[{}],\"externos\":[{}],\"nomes_locais\":[{}]}}",
        paginas.join(","),
        e.paginas.len(),
        e.bytes,
        e.imagens,
        e.internos_ok,
        quebrados.join(","),
        externos.join(","),
        locais.join(",")
    )
}
