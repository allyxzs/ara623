//! Gráfico SVG determinístico: disparos por regra na simulação da demo.

use crate::nucleo::{demo, disparos_por_regra};

pub fn grafico_svg() -> String {
    let (regras, _eventos, registros) = demo();
    let contagens = disparos_por_regra(&regras, &registros);
    let maximo = contagens.iter().copied().max().unwrap_or(1).max(1);
    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"420\" viewBox=\"0 0 820 420\">\n");
    s.push_str("<rect width=\"820\" height=\"420\" fill=\"#201a2e\"/>\n");
    s.push_str("<text x=\"36\" y=\"44\" font-family=\"monospace\" font-size=\"24\" fill=\"#f2ead8\">ARA 623 — disparos por regra</text>\n");
    s.push_str("<text x=\"36\" y=\"70\" font-family=\"monospace\" font-size=\"14\" fill=\"#b9aed6\">dominós da demo · disparo na borda falso→verdadeiro</text>\n");
    let (x0, base, area_h) = (80i64, 350i64, 220i64);
    let passo = 680 / regras.len().max(1) as i64;
    for (i, (regra, &n)) in regras.iter().zip(&contagens).enumerate() {
        let h = area_h * n as i64 / maximo as i64;
        let x = x0 + i as i64 * passo;
        let w = passo - 40;
        // peça de dominó: retângulo arredondado com linha do meio e pontos
        s.push_str(&format!(
            "<rect x=\"{x}\" y=\"{}\" width=\"{w}\" height=\"{}\" rx=\"10\" fill=\"#f2ead8\"/>\n",
            base - h.max(46),
            h.max(46)
        ));
        s.push_str(&format!(
            "<line x1=\"{x}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"#201a2e\" stroke-width=\"3\"/>\n",
            base - h.max(46) / 2,
            x + w,
            base - h.max(46) / 2
        ));
        s.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"22\" fill=\"#201a2e\">{n}</text>\n",
            x + w / 2,
            base - h.max(46) - 12
        ));
        let rotulo = regra.acoes.first().map(|a| a.nome.clone()).unwrap_or_default();
        s.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"11\" fill=\"#f2ead8\">regra {}</text>\n",
            x + w / 2,
            base + 24,
            regra.numero
        ));
        s.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"10\" fill=\"#b9aed6\">{rotulo}</text>\n",
            x + w / 2,
            base + 42
        ));
    }
    s.push_str(&format!(
        "<line x1=\"50\" y1=\"{base}\" x2=\"790\" y2=\"{base}\" stroke=\"#f2ead8\" stroke-width=\"3\"/>\n</svg>\n"
    ));
    s
}
