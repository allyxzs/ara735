//! grafico.svg gerado pelo próprio código: a esteira de bagagens da demo,
//! uma mala por passo passando pelo scanner. Determinístico byte a byte.

use crate::exemplo::relatorio_demo;
use crate::nucleo::Relatorio;

const CORES_MALA: [&str; 6] = ["#c0392b", "#2471a3", "#1e8449", "#b7950b", "#7d3c98", "#ca6f1e"];

pub fn grafico_svg() -> String {
    grafico_de(&relatorio_demo())
}

pub fn grafico_de(r: &Relatorio) -> String {
    let mut svg = String::new();
    svg.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"860\" height=\"460\" viewBox=\"0 0 860 460\">\n");
    svg.push_str("<rect width=\"860\" height=\"460\" fill=\"#17202a\"/>\n");
    // painel de voos
    svg.push_str("<rect x=\"36\" y=\"30\" width=\"560\" height=\"92\" rx=\"8\" fill=\"#0d1319\" stroke=\"#f5b041\" stroke-width=\"3\"/>\n");
    svg.push_str("<text x=\"58\" y=\"66\" font-family=\"monospace\" font-size=\"23\" fill=\"#f5b041\">ARA 735 · TESTES DE PONTA A PONTA</text>\n");
    svg.push_str(&format!(
        "<text x=\"58\" y=\"100\" font-family=\"monospace\" font-size=\"18\" fill=\"#f9e79f\">demo: {}/{} malas liberadas · score {}/100 · {}</text>\n",
        r.passou, r.total, r.score, r.veredito
    ));
    // relógio do terminal
    svg.push_str("<circle cx=\"740\" cy=\"76\" r=\"42\" fill=\"#fdfefe\" stroke=\"#2e4053\" stroke-width=\"5\"/>\n");
    svg.push_str("<line x1=\"740\" y1=\"76\" x2=\"740\" y2=\"48\" stroke=\"#17202a\" stroke-width=\"5\" stroke-linecap=\"round\"/>\n");
    svg.push_str("<line x1=\"740\" y1=\"76\" x2=\"762\" y2=\"88\" stroke=\"#17202a\" stroke-width=\"5\" stroke-linecap=\"round\"/>\n");
    // scanner (arco de raio-X)
    svg.push_str("<rect x=\"596\" y=\"168\" width=\"128\" height=\"196\" rx=\"14\" fill=\"#2e4053\" stroke=\"#85929e\" stroke-width=\"4\"/>\n");
    svg.push_str("<rect x=\"618\" y=\"206\" width=\"84\" height=\"158\" rx=\"8\" fill=\"#0d1319\"/>\n");
    svg.push_str("<text x=\"660\" y=\"196\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"15\" fill=\"#f5b041\">SCANNER</text>\n");
    svg.push_str("<circle cx=\"660\" cy=\"182\" r=\"6\" fill=\"#e74c3c\"/>\n");
    // esteira
    svg.push_str("<rect x=\"30\" y=\"330\" width=\"800\" height=\"34\" fill=\"#1b2631\" stroke=\"#5d6d7e\" stroke-width=\"3\"/>\n");
    for i in 0..16 {
        let x = 58 + i * 50;
        svg.push_str(&format!(
            "<circle cx=\"{x}\" cy=\"347\" r=\"11\" fill=\"#5d6d7e\" stroke=\"#2e4053\" stroke-width=\"3\"/>\n"
        ));
    }
    svg.push_str("<rect x=\"30\" y=\"364\" width=\"800\" height=\"14\" fill=\"#2e4053\"/>\n");
    // malas = passos, da esquerda para o scanner
    let n = r.passos.len().max(1);
    for (i, p) in r.passos.iter().enumerate() {
        let x = 52.0 + (i as f64) * (540.0 / n as f64);
        let cor = CORES_MALA[i % CORES_MALA.len()];
        let (etiqueta, cor_etiqueta) = match p.status {
            "passou" => ("✓", "#1e8449"),
            "falhou" => ("✗", "#c0392b"),
            _ => ("↷", "#7f8c8d"),
        };
        svg.push_str(&format!(
            "<rect x=\"{x:.0}\" y=\"262\" width=\"44\" height=\"68\" rx=\"7\" fill=\"{cor}\" stroke=\"#0d1319\" stroke-width=\"3\"/>\n"
        ));
        svg.push_str(&format!(
            "<rect x=\"{:.0}\" y=\"246\" width=\"22\" height=\"18\" rx=\"6\" fill=\"none\" stroke=\"#aeb6bf\" stroke-width=\"4\"/>\n",
            x + 11.0
        ));
        svg.push_str(&format!(
            "<line x1=\"{:.0}\" y1=\"262\" x2=\"{:.0}\" y2=\"330\" stroke=\"#0d1319\" stroke-width=\"3\" opacity=\"0.45\"/>\n",
            x + 22.0,
            x + 22.0
        ));
        svg.push_str(&format!(
            "<rect x=\"{:.0}\" y=\"284\" width=\"28\" height=\"22\" rx=\"3\" fill=\"#fdfefe\" transform=\"rotate(-8 {:.0} 295)\"/>\n",
            x + 8.0,
            x + 22.0
        ));
        svg.push_str(&format!(
            "<text x=\"{:.0}\" y=\"301\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"16\" font-weight=\"bold\" fill=\"{cor_etiqueta}\">{etiqueta}</text>\n",
            x + 22.0
        ));
        svg.push_str(&format!(
            "<text x=\"{:.0}\" y=\"402\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"12\" fill=\"#aeb6bf\">{}</text>\n",
            x + 22.0,
            p.indice
        ));
    }
    svg.push_str("<text x=\"430\" y=\"438\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"14\" fill=\"#aeb6bf\">cada mala é um passo da jornada · ✓ liberada · ✗ retida no scanner · ↷ não embarcou</text>\n");
    svg.push_str("</svg>\n");
    svg
}
