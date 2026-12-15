//! Site de demonstração embutido: três páginas ligadas, uma imagem,
//! um link externo, uma âncora e um link interno quebrado de propósito.

use crate::nucleo::{espelhar, Espelho};

pub const INDEX: &str = "<!DOCTYPE html>\n<html lang=\"pt-BR\"><head><meta charset=\"utf-8\">\n<title>Padaria do Bairro — início</title></head><body>\n<h1>Padaria do Bairro</h1>\n<p>Pão quente toda manhã, desde 1987.</p>\n<img src=\"fachada.jpg\" alt=\"Fachada da padaria\">\n<nav><a href=\"cardapio.html\">Cardápio</a>\n<a href=\"guia/horarios.html\">Horários</a>\n<a href=\"https://exemplo.org/mapa\">Como chegar</a>\n<a href=\"#topo\">Voltar ao topo</a></nav>\n</body></html>\n";

pub const CARDAPIO: &str = "<!DOCTYPE html>\n<html lang=\"pt-BR\"><head><meta charset=\"utf-8\">\n<title>Padaria do Bairro — cardápio</title></head><body>\n<h1>Cardápio</h1>\n<p>Pão francês, bolo de fubá e café passado na hora.</p>\n<a href=\"index.html\">Início</a>\n<a href=\"encomendas.html\">Encomendas</a>\n<a href=\"mailto:contato@exemplo.org\">Pedir por e-mail</a>\n</body></html>\n";

pub const HORARIOS: &str = "<!DOCTYPE html>\n<html lang=\"pt-BR\"><head><meta charset=\"utf-8\">\n<title>Padaria do Bairro — horários</title></head><body>\n<h1>Horários</h1>\n<p>Segunda a sábado, das 6h às 20h. Domingo, das 6h às 12h.</p>\n<a href=\"../index.html\">Início</a>\n<a href=\"../cardapio.html\">Cardápio</a>\n</body></html>\n";

pub fn paginas_demo() -> Vec<(String, String)> {
    vec![
        ("index.html".to_string(), INDEX.to_string()),
        ("cardapio.html".to_string(), CARDAPIO.to_string()),
        ("guia/horarios.html".to_string(), HORARIOS.to_string()),
    ]
}

pub fn espelho_demo() -> Espelho {
    espelhar(&paginas_demo())
}

pub fn relatorio_demo(e: &Espelho) -> String {
    let mut s = String::from(
        "ARA 627 · Espelho de Sites — reflexo de demonstração (offline)\n",
    );
    for p in &e.paginas {
        s.push_str(&format!(
            "  {} — \"{}\" · {} bytes · {} palavras · {} referências · sha256 {}…\n",
            p.nome,
            p.titulo,
            p.bytes,
            p.palavras,
            p.referencias.len(),
            &p.sha256[..12]
        ));
    }
    s.push_str(&format!(
        "Espelho: {} páginas · {} bytes · {} imagens · {} links internos ok · {} quebrado(s) {:?}\n",
        e.paginas.len(),
        e.bytes,
        e.imagens,
        e.internos_ok,
        e.quebrados.len(),
        e.quebrados
    ));
    s.push_str(&format!("Externos (ficam como estão): {:?}\n", e.externos));
    s.push_str("Nomes locais: ");
    s.push_str(
        &e.arquivos
            .iter()
            .map(|(n, _)| n.as_str())
            .collect::<Vec<_>>()
            .join(", "),
    );
    s.push_str("\nSimulação local: nenhuma página foi buscada na rede.\n");
    s
}
