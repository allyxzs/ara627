//! Testes de integração do ARA 627 — todos offline.

use std::collections::BTreeMap;

use ara627::exemplo::{espelho_demo, paginas_demo};
use ara627::grafico::grafico_svg;
use ara627::json::{campo_string, espelho_json};
use ara627::nucleo::{
    analisar, classificar, espelhar, ler_manifesto, manifesto_json, nome_local, resolver,
    reescrever, sha256_hex,
};
use ara627::web::rotear;

#[test]
fn sha256_vetores_conhecidos() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
}

#[test]
fn classificar_destinos() {
    assert_eq!(classificar("outra.html"), "interno");
    assert_eq!(classificar("https://exemplo.org"), "externo");
    assert_eq!(classificar("//cdn.exemplo.org/x.js"), "externo");
    assert_eq!(classificar("#topo"), "ancora");
    assert_eq!(classificar("mailto:a@exemplo.org"), "email");
    assert_eq!(classificar("data:image/png;base64,xx"), "dados");
}

#[test]
fn resolver_relativos() {
    assert_eq!(resolver("guia/horarios.html", "../index.html"), "index.html");
    assert_eq!(resolver("index.html", "guia/horarios.html#manha"), "guia/horarios.html");
    assert_eq!(resolver("a/b/c.html", "../../x.html?y=1"), "x.html");
    assert_eq!(resolver("a/b.html", "/raiz.html"), "raiz.html");
    assert_eq!(nome_local("guia/horarios.html"), "guia__horarios.html");
}

#[test]
fn analisar_extrai_titulo_links_e_palavras() {
    let p = analisar("index.html", &paginas_demo()[0].1);
    assert_eq!(p.titulo, "Padaria do Bairro — início");
    assert_eq!(p.bytes, 435);
    assert_eq!(p.palavras, 21);
    assert_eq!(p.imagens(), 1);
    assert_eq!(p.referencias.len(), 5);
    assert_eq!(p.contar("externo"), 1);
    assert_eq!(p.contar("ancora"), 1);
}

#[test]
fn analisar_aspas_simples_e_entidades() {
    let html = "<title>Peixe &amp; Cia</title><a href='a.html?x=1&amp;y=2'>ir</a>\
                <script>var segredo = 'nao conta';</script><p>ola mundo</p>";
    let p = analisar("x.html", html);
    assert_eq!(p.titulo, "Peixe & Cia");
    assert_eq!(p.referencias[0].destino, "a.html?x=1&y=2");
    // título (3) + ir + ola mundo; script fora
    assert_eq!(p.palavras, 6);
}

#[test]
fn demo_valores_conferidos() {
    let e = espelho_demo();
    assert_eq!(e.paginas.len(), 3);
    assert_eq!(e.bytes, 1088);
    assert_eq!(e.imagens, 1);
    assert_eq!(e.internos_ok, 5);
    assert_eq!(e.quebrados, vec!["cardapio.html -> encomendas.html".to_string()]);
    assert_eq!(e.externos, vec!["https://exemplo.org/mapa".to_string()]);
    let locais: Vec<&str> = e.arquivos.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(locais, vec!["index.html", "cardapio.html", "guia__horarios.html"]);
}

#[test]
fn reescrever_links_internos_e_preservar_externos() {
    let e = espelho_demo();
    let index = &e.arquivos[0].1;
    assert!(index.contains("href=\"guia__horarios.html\""));
    assert!(index.contains("href=\"https://exemplo.org/mapa\""));
    assert!(index.contains("href=\"#topo\""));
    let horarios = &e.arquivos[2].1;
    assert!(horarios.contains("href=\"index.html\""));
    assert!(horarios.contains("href=\"cardapio.html\""));
    // link quebrado fica como estava (não fingimos que existe)
    assert!(e.arquivos[1].1.contains("href=\"encomendas.html\""));
}

#[test]
fn reescrever_fragmento_e_colisao_de_nomes() {
    let mut mapa = BTreeMap::new();
    mapa.insert("guia/x.html".to_string(), "guia__x.html".to_string());
    let html = "<a href=\"guia/x.html#secao\">ir</a>";
    assert_eq!(
        reescrever(html, "index.html", &mapa),
        "<a href=\"guia__x.html#secao\">ir</a>"
    );
    // dois caminhos que achatam igual ganham prefixo de hash
    let e = espelhar(&[
        ("a/b.html".to_string(), "<title>1</title>".to_string()),
        ("a__b.html".to_string(), "<title>2</title>".to_string()),
    ]);
    assert_ne!(e.arquivos[0].0, e.arquivos[1].0);
}

#[test]
fn manifesto_e_verificacao() {
    let e = espelho_demo();
    let m = manifesto_json(&e, "demo");
    let pares = ler_manifesto(&m);
    assert_eq!(pares.len(), 3);
    for ((local, conteudo), (arquivo, hash)) in e.arquivos.iter().zip(pares.iter()) {
        assert_eq!(local, arquivo);
        assert_eq!(&sha256_hex(conteudo.as_bytes()), hash);
    }
    assert!(m.contains("\"links_quebrados\": 1"));
}

#[test]
fn grafico_deterministico_e_igual_ao_asset() {
    assert_eq!(grafico_svg(), grafico_svg());
    let caminho = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/grafico.svg");
    let asset = std::fs::read_to_string(caminho).expect("assets/grafico.svg existe");
    assert_eq!(asset, grafico_svg());
}

#[test]
fn json_campo_string_com_escapes() {
    let j = r#"{"html":"<p>ola \"mundo\"</p>\n","nome":"x.html"}"#;
    assert_eq!(campo_string(j, "html").unwrap(), "<p>ola \"mundo\"</p>\n");
    assert_eq!(campo_string(j, "nome").unwrap(), "x.html");
    assert!(campo_string(j, "nada").is_none());
    let demo = espelho_json(&espelho_demo());
    assert!(demo.contains("\"total_paginas\":3"));
    assert!(demo.contains("\"links_internos_ok\":5"));
}

#[test]
fn rotas_health_demo_pagina() {
    let (status, _, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"porta\":6270"));
    let (status, _, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("guia__horarios.html"));
    let (status, _, corpo) = rotear("GET", "/api/pagina?nome=guia%2Fhorarios.html", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("horários"));
    let (status, _, _) = rotear("GET", "/", "");
    assert_eq!(status, "200 OK");
}

#[test]
fn rotas_erros() {
    assert_eq!(rotear("GET", "/api/pagina", "").0, "400 Bad Request");
    assert_eq!(
        rotear("GET", "/api/pagina?nome=nada.html", "").0,
        "404 Not Found"
    );
    assert_eq!(rotear("GET", "/nada", "").0, "404 Not Found");
    assert_eq!(rotear("POST", "/api/demo", "").0, "405 Method Not Allowed");
    assert_eq!(rotear("POST", "/api/analisar", "{}").0, "400 Bad Request");
}

#[test]
fn rota_analisar_post() {
    let corpo = r#"{"html":"<title>Oi</title><a href=\"b.html\">b</a>"}"#;
    let (status, _, resposta) = rotear("POST", "/api/analisar", corpo);
    assert_eq!(status, "200 OK");
    assert!(resposta.contains("\"titulo\":\"Oi\""));
    assert!(resposta.contains("\"classe\":\"interno\""));
}

#[test]
fn exemplos_em_disco_batem_com_a_demo() {
    let raiz = env!("CARGO_MANIFEST_DIR");
    for (rel, esperado) in [
        ("exemplo/index.html", 435usize),
        ("exemplo/cardapio.html", 351),
        ("exemplo/guia/horarios.html", 302),
    ] {
        let html = std::fs::read_to_string(format!("{}/{}", raiz, rel)).unwrap();
        assert_eq!(html.len(), esperado, "{}", rel);
    }
}
