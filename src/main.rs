//! CLI do ARA 735 · Testes de Ponta a Ponta:
//! demo, validar, grafico, serve, --version, --help.

use std::process::ExitCode;

use ara735::exemplo::relatorio_demo;
use ara735::grafico::grafico_svg;
use ara735::json::relatorio_json;
use ara735::nucleo::{executar, parse_jornada, relatorio_texto};
use ara735::web::{servir, PORTA_PADRAO};

const VERSAO: &str = env!("CARGO_PKG_VERSION");

const AJUDA: &str = "\
ARA 735 · Testes de Ponta a Ponta — cada passo é uma mala na esteira
Jornadas completas do usuário validadas passo a passo sobre páginas HTML
locais: navegar, clicar, preencher, esperar e afirmar, com relatório de
falhas. 100% local, sem navegador e sem rede.

Uso:
  ara735 demo                          executa a jornada de demonstração embutida
  ara735 validar <jornada.json>        valida uma jornada (páginas + passos em JSON)
  ara735 validar <jornada.json> --json relatório em JSON
  ara735 grafico [caminho]             gera o SVG da esteira (padrão: assets/grafico.svg)
  ara735 serve [porta]                 esteira interativa em http://127.0.0.1:7350/
  ara735 --version                     versão
  ara735 --help                        esta ajuda

Exemplos:
  ara735 validar exemplo/jornada.json
  ara735 validar exemplo/jornada.json --json

`validar` sai com código 1 se algum passo falhar (útil em CI local).
Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e não há rede,
contas nem telemetria. Sem crates externas — só a stdlib do Rust.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    match comando {
        "demo" => {
            println!("ARA 735 · Testes de Ponta a Ponta — jornada de demonstração");
            print!("{}", relatorio_texto(&relatorio_demo()));
            ExitCode::SUCCESS
        }
        "validar" => validar_cli(&args[1..]),
        "grafico" => {
            let caminho = args
                .get(1)
                .cloned()
                .unwrap_or_else(|| "assets/grafico.svg".to_string());
            match std::fs::write(&caminho, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico da esteira escrito em {caminho}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("não consegui escrever {caminho}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "serve" => {
            let porta = args
                .get(1)
                .and_then(|s| s.parse::<u16>().ok())
                .unwrap_or(PORTA_PADRAO);
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("não consegui subir o servidor na porta {porta}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "--version" | "-V" | "version" => {
            println!("ara735 {VERSAO}");
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "help" => {
            println!("{AJUDA}");
            ExitCode::SUCCESS
        }
        outro => {
            eprintln!("comando desconhecido: {outro}\n\n{AJUDA}");
            ExitCode::FAILURE
        }
    }
}

fn validar_cli(args: &[String]) -> ExitCode {
    let Some(caminho) = args.first() else {
        eprintln!("uso: ara735 validar <jornada.json> [--json]");
        return ExitCode::FAILURE;
    };
    let json = args.iter().any(|a| a == "--json");
    let texto = match std::fs::read_to_string(caminho) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("não consegui ler {caminho}: {e}");
            return ExitCode::FAILURE;
        }
    };
    match parse_jornada(&texto) {
        Ok(jornada) => {
            let r = executar(&jornada);
            if json {
                println!("{}", relatorio_json(&r));
            } else {
                println!("ARA 735 · Testes de Ponta a Ponta");
                print!("{}", relatorio_texto(&r));
            }
            if r.falhou > 0 {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            }
        }
        Err(e) => {
            eprintln!("jornada inválida em {caminho}: {e}");
            ExitCode::FAILURE
        }
    }
}
