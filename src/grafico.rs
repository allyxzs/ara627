//! grafico.svg gerado pelo próprio agente, determinístico byte a byte:
//! referências por página da demo, separadas por classe.

use crate::exemplo::espelho_demo;

pub fn grafico_svg() -> String {
    let e = espelho_demo();
    let maior = e
        .paginas
        .iter()
        .map(|p| p.referencias.len())
        .max()
        .unwrap_or(1)
        .max(1);
    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"460\" viewBox=\"0 0 820 460\">\n");
    s.push_str("<rect width=\"820\" height=\"460\" fill=\"#f7efda\"/>\n");
    s.push_str("<text x=\"410\" y=\"46\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"24\" fill=\"#4a3418\">ARA 627 · Espelho de Sites</text>\n");
    s.push_str(&format!(
        "<text x=\"410\" y=\"74\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"15\" fill=\"#7a5c2e\">referências por página da demo · {} páginas · {} links internos ok · {} quebrado</text>\n",
        e.paginas.len(),
        e.internos_ok,
        e.quebrados.len()
    ));
    // moldura dourada em volta das barras
    s.push_str("<rect x=\"36\" y=\"96\" width=\"748\" height=\"286\" rx=\"18\" fill=\"none\" stroke=\"#b8860b\" stroke-width=\"6\"/>\n");
    s.push_str("<rect x=\"48\" y=\"108\" width=\"724\" height=\"262\" rx=\"12\" fill=\"#fdf8ea\" stroke=\"#d4af37\" stroke-width=\"2\"/>\n");
    for (i, p) in e.paginas.iter().enumerate() {
        let y = 150 + i * 72;
        let internos = p.contar("interno");
        let outros = p.referencias.len() - internos;
        let w_int = 380 * internos / maior;
        let w_out = 380 * outros / maior;
        s.push_str(&format!(
            "<text x=\"228\" y=\"{}\" text-anchor=\"end\" font-family=\"Georgia,serif\" font-size=\"15\" fill=\"#4a3418\">{}</text>\n",
            y + 22,
            p.nome
        ));
        s.push_str(&format!(
            "<rect x=\"242\" y=\"{}\" width=\"{}\" height=\"32\" rx=\"5\" fill=\"#2e7d4f\"/>\n",
            y, w_int
        ));
        if w_out > 0 {
            s.push_str(&format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"32\" rx=\"5\" fill=\"#b8860b\"/>\n",
                242 + w_int,
                y,
                w_out
            ));
        }
        s.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"14\" fill=\"#4a3418\">{} internas · {} outras</text>\n",
            252 + w_int + w_out,
            y + 22,
            internos,
            outros
        ));
    }
    s.push_str("<text x=\"410\" y=\"424\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"13\" fill=\"#7a5c2e\">verde: referências internas (reescritas no espelho) · dourado: externas, âncoras e e-mail</text>\n");
    s.push_str("</svg>\n");
    s
}
