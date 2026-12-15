//! Núcleo do ARA 627 · Espelho de Sites.
//!
//! Analisa HTML com a stdlib (sem parser externo), classifica links,
//! reescreve os internos para os nomes locais do espelho e prova a cópia
//! com SHA-256 (implementado aqui, conferido contra vetores conhecidos).

use std::collections::{BTreeMap, BTreeSet};

// ---------------------------------------------------------------- SHA-256

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1,
    0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3,
    0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786,
    0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147,
    0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
    0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
    0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a,
    0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
    0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

pub fn sha256_hex(dados: &[u8]) -> String {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c,
        0x1f83d9ab, 0x5be0cd19,
    ];
    let bits = (dados.len() as u64) * 8;
    let mut msg = dados.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_be_bytes());
    for bloco in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                bloco[i * 4], bloco[i * 4 + 1], bloco[i * 4 + 2], bloco[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    h.iter().map(|x| format!("{:08x}", x)).collect()
}

// ---------------------------------------------------------------- HTML

#[derive(Debug, Clone, PartialEq)]
pub struct Referencia {
    pub elemento: String, // a, img, link, script
    pub destino: String,
    pub classe: String, // interno, externo, ancora, email, dados
}

#[derive(Debug, Clone)]
pub struct Pagina {
    pub nome: String,
    pub titulo: String,
    pub bytes: usize,
    pub sha256: String,
    pub palavras: usize,
    pub referencias: Vec<Referencia>,
}

impl Pagina {
    pub fn contar(&self, classe: &str) -> usize {
        self.referencias.iter().filter(|r| r.classe == classe).count()
    }
    pub fn imagens(&self) -> usize {
        self.referencias.iter().filter(|r| r.elemento == "img").count()
    }
}

pub fn classificar(destino: &str) -> &'static str {
    let d = destino.trim();
    if d.starts_with('#') {
        "ancora"
    } else if d.starts_with("mailto:") || d.starts_with("tel:") {
        "email"
    } else if d.starts_with("data:") {
        "dados"
    } else if d.contains("://") || d.starts_with("//") {
        "externo"
    } else {
        "interno"
    }
}

fn decodificar_entidades(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
}

/// Extrai o valor de um atributo dentro de uma tag (aspas simples/duplas).
fn atributo(tag: &str, nome: &str) -> Option<String> {
    let baixo = tag.to_lowercase();
    let mut busca = 0;
    while let Some(pos) = baixo[busca..].find(nome) {
        let i = busca + pos;
        let antes_ok = i == 0 || !baixo.as_bytes()[i - 1].is_ascii_alphanumeric();
        let resto = &tag[i + nome.len()..];
        let resto_trim = resto.trim_start();
        if antes_ok && resto_trim.starts_with('=') {
            let valor = resto_trim[1..].trim_start();
            if let Some(q) = valor.chars().next() {
                if q == '"' || q == '\'' {
                    if let Some(fim) = valor[1..].find(q) {
                        return Some(decodificar_entidades(&valor[1..1 + fim]));
                    }
                }
            }
            let fim = valor.find(|c: char| c.is_whitespace() || c == '>')
                .unwrap_or(valor.len());
            return Some(decodificar_entidades(&valor[..fim]));
        }
        busca = i + nome.len();
    }
    None
}

pub fn titulo_html(html: &str) -> String {
    let baixo = html.to_lowercase();
    if let Some(i) = baixo.find("<title") {
        if let Some(gt) = html[i..].find('>') {
            let ini = i + gt + 1;
            if let Some(fim) = baixo[ini..].find("</title>") {
                return decodificar_entidades(html[ini..ini + fim].trim());
            }
        }
    }
    "(sem título)".to_string()
}

fn palavras_texto(html: &str) -> usize {
    let mut texto = String::new();
    let mut dentro_tag = false;
    let mut pular: Option<&str> = None;
    let baixo = html.to_lowercase();
    let mut i = 0;
    let bytes = html.as_bytes();
    while i < html.len() {
        if pular.is_some() {
            let fecha = format!("</{}>", pular.unwrap());
            if baixo[i..].starts_with(&fecha) {
                pular = None;
                dentro_tag = true;
            }
            i += 1;
            continue;
        }
        match bytes[i] as char {
            '<' => {
                dentro_tag = true;
                for tag in ["script", "style"] {
                    if baixo[i..].starts_with(&format!("<{}", tag)) {
                        pular = Some(if tag == "script" { "script" } else { "style" });
                    }
                }
                texto.push(' ');
            }
            '>' => dentro_tag = false,
            _ if !dentro_tag => {
                // copia o caractere UTF-8 inteiro
                let ch = html[i..].chars().next().unwrap();
                texto.push(ch);
                i += ch.len_utf8() - 1;
            }
            _ => {}
        }
        i += 1;
    }
    decodificar_entidades(&texto).split_whitespace().count()
}

pub fn analisar(nome: &str, html: &str) -> Pagina {
    let mut referencias = Vec::new();
    let baixo = html.to_lowercase();
    let mut i = 0;
    while let Some(pos) = baixo[i..].find('<') {
        let ini = i + pos;
        let fim = match html[ini..].find('>') {
            Some(f) => ini + f,
            None => break,
        };
        let tag = &html[ini + 1..fim];
        let nome_tag: String = tag
            .trim_start_matches('/')
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect::<String>()
            .to_lowercase();
        let attr = match nome_tag.as_str() {
            "a" | "link" => Some("href"),
            "img" | "script" => Some("src"),
            _ => None,
        };
        if let Some(attr) = attr {
            if !tag.starts_with('/') {
                if let Some(destino) = atributo(tag, attr) {
                    if !destino.is_empty() {
                        referencias.push(Referencia {
                            elemento: nome_tag.clone(),
                            classe: classificar(&destino).to_string(),
                            destino,
                        });
                    }
                }
            }
        }
        i = fim + 1;
    }
    Pagina {
        nome: nome.to_string(),
        titulo: titulo_html(html),
        bytes: html.len(),
        sha256: sha256_hex(html.as_bytes()),
        palavras: palavras_texto(html),
        referencias,
    }
}

/// Resolve um destino interno relativo à página ("../guia/x.html#topo"
/// a partir de "blog/post.html" -> "guia/x.html").
pub fn resolver(pagina: &str, destino: &str) -> String {
    let limpo = destino.split('#').next().unwrap_or("").split('?').next().unwrap_or("");
    if limpo.is_empty() {
        return pagina.to_string();
    }
    let mut partes: Vec<&str> = Vec::new();
    if !limpo.starts_with('/') {
        if let Some(pos) = pagina.rfind('/') {
            partes.extend(pagina[..pos].split('/').filter(|p| !p.is_empty()));
        }
    }
    for p in limpo.split('/') {
        match p {
            "" | "." => {}
            ".." => {
                partes.pop();
            }
            _ => partes.push(p),
        }
    }
    partes.join("/")
}

/// Nome local do espelho: achata pastas ("guia/inicio.html" -> "guia__inicio.html").
pub fn nome_local(caminho: &str) -> String {
    caminho.replace('/', "__")
}

pub fn reescrever(html: &str, pagina: &str, mapa: &BTreeMap<String, String>) -> String {
    let mut saida = String::with_capacity(html.len());
    let baixo = html.to_lowercase();
    let mut i = 0;
    while i < html.len() {
        // procura href= ou src= (com aspas) a partir de i
        let prox = ["href=\"", "href='", "src=\"", "src='"]
            .iter()
            .filter_map(|p| baixo[i..].find(p).map(|pos| (i + pos, p.len())))
            .min_by_key(|(pos, _)| *pos);
        let (pos, tam) = match prox {
            Some(v) => v,
            None => break,
        };
        let aspas = html.as_bytes()[pos + tam - 1] as char;
        let ini_valor = pos + tam;
        let fim_valor = match html[ini_valor..].find(aspas) {
            Some(f) => ini_valor + f,
            None => break,
        };
        let destino = &html[ini_valor..fim_valor];
        saida.push_str(&html[i..ini_valor]);
        if classificar(destino) == "interno" {
            let resolvido = resolver(pagina, destino);
            if let Some(local) = mapa.get(&resolvido) {
                let fragmento = destino.find('#').map(|f| &destino[f..]).unwrap_or("");
                saida.push_str(local);
                saida.push_str(fragmento);
            } else {
                saida.push_str(destino);
            }
        } else {
            saida.push_str(destino);
        }
        i = fim_valor;
    }
    saida.push_str(&html[i..]);
    saida
}

// ---------------------------------------------------------------- espelho

#[derive(Debug, Clone)]
pub struct Espelho {
    pub paginas: Vec<Pagina>,
    pub arquivos: Vec<(String, String)>, // (nome local, html reescrito)
    pub internos_ok: usize,
    pub quebrados: Vec<String>, // "pagina -> destino"
    pub externos: Vec<String>,
    pub imagens: usize,
    pub bytes: usize,
}

pub fn espelhar(entrada: &[(String, String)]) -> Espelho {
    let mut mapa: BTreeMap<String, String> = BTreeMap::new();
    let mut usados: BTreeSet<String> = BTreeSet::new();
    for (nome, _) in entrada {
        let mut local = nome_local(nome);
        if usados.contains(&local) {
            local = format!("{}-{}", &sha256_hex(nome.as_bytes())[..6], local);
        }
        usados.insert(local.clone());
        mapa.insert(nome.clone(), local);
    }
    let mut paginas = Vec::new();
    let mut arquivos = Vec::new();
    let mut internos_ok = 0;
    let mut quebrados = Vec::new();
    let mut externos: BTreeSet<String> = BTreeSet::new();
    let mut imagens = 0;
    let mut bytes = 0;
    for (nome, html) in entrada {
        let pagina = analisar(nome, html);
        imagens += pagina.imagens();
        bytes += pagina.bytes;
        for r in &pagina.referencias {
            match r.classe.as_str() {
                "interno" => {
                    let resolvido = resolver(nome, &r.destino);
                    if mapa.contains_key(&resolvido) {
                        internos_ok += 1;
                    } else if r.elemento == "a" {
                        quebrados.push(format!("{} -> {}", nome, r.destino));
                    }
                }
                "externo" => {
                    externos.insert(r.destino.clone());
                }
                _ => {}
            }
        }
        arquivos.push((mapa[nome].clone(), reescrever(html, nome, &mapa)));
        paginas.push(pagina);
    }
    quebrados.sort();
    quebrados.dedup();
    Espelho {
        paginas,
        arquivos,
        internos_ok,
        quebrados,
        externos: externos.into_iter().collect(),
        imagens,
        bytes,
    }
}

pub fn manifesto_json(e: &Espelho, origem: &str) -> String {
    let mut itens = Vec::new();
    for (pagina, (local, conteudo)) in e.paginas.iter().zip(e.arquivos.iter()) {
        itens.push(format!(
            "    {{\"arquivo\": \"{}\", \"origem\": \"{}\", \"titulo\": \"{}\", \"bytes\": {}, \"sha256\": \"{}\"}}",
            crate::json::escapar(local),
            crate::json::escapar(&pagina.nome),
            crate::json::escapar(&pagina.titulo),
            conteudo.len(),
            sha256_hex(conteudo.as_bytes())
        ));
    }
    format!(
        "{{\n  \"agente\": \"ara627\",\n  \"origem\": \"{}\",\n  \"paginas\": {},\n  \"links_internos_ok\": {},\n  \"links_quebrados\": {},\n  \"arquivos\": [\n{}\n  ]\n}}\n",
        crate::json::escapar(origem),
        e.paginas.len(),
        e.internos_ok,
        e.quebrados.len(),
        itens.join(",\n")
    )
}

/// Lê pares (arquivo, sha256) de um manifesto gerado por `manifesto_json`.
pub fn ler_manifesto(texto: &str) -> Vec<(String, String)> {
    let mut pares = Vec::new();
    let mut resto = texto;
    while let Some(pos) = resto.find("\"arquivo\": \"") {
        resto = &resto[pos + 12..];
        let fim = match resto.find('"') {
            Some(f) => f,
            None => break,
        };
        let arquivo = resto[..fim].to_string();
        if let Some(p2) = resto.find("\"sha256\": \"") {
            let depois = &resto[p2 + 11..];
            if depois.len() >= 64 {
                pares.push((arquivo, depois[..64].to_string()));
            }
            resto = depois;
        } else {
            break;
        }
    }
    pares
}
