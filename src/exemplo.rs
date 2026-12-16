//! Jornada de demonstração embutida: o mesmo arquivo de exemplo/jornada.json,
//! executado de forma determinística e offline (sem datas, sem rede).

use crate::nucleo::{executar, parse_jornada, Jornada, Relatorio};

pub const JORNADA_DEMO: &str = include_str!("../exemplo/jornada.json");

pub fn jornada_demo() -> Jornada {
    parse_jornada(JORNADA_DEMO).expect("jornada de demonstração válida")
}

pub fn relatorio_demo() -> Relatorio {
    executar(&jornada_demo())
}
