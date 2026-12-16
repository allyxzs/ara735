//! Testes de integração do ARA 735: âncoras da demo, máquina de estados
//! (navegar/clicar/preencher/esperar/afirmar), falhas e pulados, JSON,
//! gráfico determinístico, rotas do servidor e CLI.

use std::process::Command;

use ara735::exemplo::{jornada_demo, relatorio_demo, JORNADA_DEMO};
use ara735::grafico::{grafico_de, grafico_svg};
use ara735::json::{parse, relatorio_json, Valor};
use ara735::nucleo::{
    elementos, executar, parse_jornada, relatorio_texto, texto_visivel, titulo_pagina,
};
use ara735::web::{pagina, rotear};

fn jornada(texto: &str) -> ara735::nucleo::Relatorio {
    executar(&parse_jornada(texto).expect("jornada válida"))
}

#[test]
fn demo_ancoras() {
    let r = relatorio_demo();
    assert_eq!(r.total, 11);
    assert_eq!((r.passou, r.falhou, r.pulou), (10, 1, 0));
    assert_eq!(r.score, 91);
    assert_eq!(r.veredito, "jornada interrompida");
    assert_eq!(r.pagina_final.as_deref(), Some("confirmacao"));
    assert_eq!(r.ms_total, 959);
    assert_eq!(r.passos[10].status, "falhou");
    assert!(r.passos[10].detalhe.contains("frete grátis"));
    // a jornada embutida é o arquivo de exemplo, byte a byte
    assert_eq!(jornada_demo().paginas.len(), 4);
    assert!(JORNADA_DEMO.contains("Loja Exemplo"));
}

#[test]
fn demo_relatorio_texto() {
    let t = relatorio_texto(&relatorio_demo());
    assert!(t.contains("10/11 passos passaram"));
    assert!(t.contains("score 91/100"));
    assert!(t.contains("✗ 11. afirmar"));
    assert!(t.contains("Página final: confirmacao"));
}

#[test]
fn jornada_feliz_completa() {
    let r = jornada(
        r##"{"nome":"login","paginas":{
          "login":"<title>Entrar</title><input id='email' type='email'><button data-ir='painel'>Entrar</button>",
          "painel":"<title>Painel</title><h1>Bem-vinda, Maria</h1>"},
        "passos":[
          {"tipo":"navegar","alvo":"login"},
          {"tipo":"preencher","alvo":"#email","valor":"maria@exemplo.com"},
          {"tipo":"afirmar","alvo":"campo:email=maria@exemplo.com"},
          {"tipo":"clicar","alvo":"Entrar"},
          {"tipo":"afirmar","alvo":"Bem-vinda"}]}"##,
    );
    assert_eq!((r.passou, r.falhou, r.score), (5, 0, 100));
    assert_eq!(r.veredito, "jornada completa");
}

#[test]
fn falha_no_meio_pula_o_resto() {
    let r = jornada(
        r#"{"nome":"x","paginas":{"a":"<title>A</title><p>oi</p>"},
        "passos":[{"tipo":"navegar","alvo":"a"},
                  {"tipo":"clicar","alvo":"Botão fantasma"},
                  {"tipo":"afirmar","alvo":"oi"}]}"#,
    );
    assert_eq!((r.passou, r.falhou, r.pulou), (1, 1, 1));
    assert_eq!(r.passos[2].status, "pulado");
    assert!(r.passos[1].detalhe.contains("nenhum link/botão"));
}

#[test]
fn navegar_para_pagina_inexistente_lista_as_paginas() {
    let r = jornada(
        r#"{"nome":"x","paginas":{"inicio":"<title>I</title>"},
        "passos":[{"tipo":"navegar","alvo":"carrinho"}]}"#,
    );
    assert_eq!(r.falhou, 1);
    assert!(r.passos[0].detalhe.contains("páginas: inicio"));
}

#[test]
fn clicar_desabilitado_e_link_externo_falham() {
    let r = jornada(
        r#"{"nome":"x","paginas":{"a":"<button disabled>Pagar</button>"},
        "passos":[{"tipo":"navegar","alvo":"a"},{"tipo":"clicar","alvo":"Pagar"}]}"#,
    );
    assert!(r.passos[1].detalhe.contains("desabilitado"));
    let r = jornada(
        r#"{"nome":"x","paginas":{"a":"<a href='https://exemplo.com'>Sair</a>"},
        "passos":[{"tipo":"navegar","alvo":"a"},{"tipo":"clicar","alvo":"Sair"}]}"#,
    );
    assert!(r.passos[1].detalhe.contains("não sai da máquina"));
}

#[test]
fn preencher_valida_email_numero_e_obrigatorio() {
    let base = |valor: &str| {
        jornada(&format!(
            r##"{{"nome":"x","paginas":{{"a":"<input id='email' type='email' required>"}},
            "passos":[{{"tipo":"navegar","alvo":"a"}},
                      {{"tipo":"preencher","alvo":"#email","valor":"{valor}"}}]}}"##
        ))
    };
    assert_eq!(base("maria@exemplo.com").passou, 2);
    assert!(base("maria-sem-arroba").passos[1]
        .detalhe
        .contains("não é um e-mail válido"));
    assert!(base("").passos[1].detalhe.contains("obrigatório"));
    let r = jornada(
        r#"{"nome":"x","paginas":{"a":"<input name='idade' type='number'>"},
        "passos":[{"tipo":"navegar","alvo":"a"},
                  {"tipo":"preencher","alvo":"idade","valor":"trinta"}]}"#,
    );
    assert!(r.passos[1].detalhe.contains("não é número"));
    let r = jornada(
        r##"{"nome":"x","paginas":{"a":"<input id='nome'>"},
        "passos":[{"tipo":"navegar","alvo":"a"},
                  {"tipo":"preencher","alvo":"#telefone","valor":"123"}]}"##,
    );
    assert!(r.passos[1].detalhe.contains("campos: nome"));
}

#[test]
fn esperar_texto_e_tempo() {
    let r = jornada(
        r#"{"nome":"x","paginas":{"a":"<p>Carregando… pronto!</p>"},
        "passos":[{"tipo":"navegar","alvo":"a"},
                  {"tipo":"esperar","alvo":"500"},
                  {"tipo":"esperar","alvo":"pronto"}]}"#,
    );
    assert_eq!(r.passou, 3);
    assert_eq!(r.passos[1].ms, 500);
    let r = jornada(
        r#"{"nome":"x","paginas":{"a":"<p>nada</p>"},
        "passos":[{"tipo":"navegar","alvo":"a"},
                  {"tipo":"esperar","alvo":"sumiu"}]}"#,
    );
    assert_eq!(r.passos[1].ms, 3000);
    assert!(r.passos[1].detalhe.contains("timeout"));
}

#[test]
fn afirmar_titulo_ausente_e_campo() {
    let r = jornada(
        r#"{"nome":"x","paginas":{"a":"<title>Certo</title><p>sem erro aqui</p>"},
        "passos":[{"tipo":"navegar","alvo":"a"},
                  {"tipo":"afirmar","alvo":"titulo:Errado"}]}"#,
    );
    assert!(r.passos[1].detalhe.contains("título esperado"));
    let r = jornada(
        r#"{"nome":"x","paginas":{"a":"<p>erro fatal</p>"},
        "passos":[{"tipo":"navegar","alvo":"a"},
                  {"tipo":"afirmar","alvo":"ausente:erro fatal"}]}"#,
    );
    assert_eq!(r.falhou, 1);
    let r = jornada(
        r#"{"nome":"x","paginas":{"a":"<p>oi</p>"},
        "passos":[{"tipo":"navegar","alvo":"a"},
                  {"tipo":"afirmar","alvo":"campo:email=x@y.com"}]}"#,
    );
    assert!(r.passos[1].detalhe.contains("nunca foi preenchido"));
}

#[test]
fn passo_sem_pagina_aberta_falha_com_dica() {
    let r = jornada(
        r#"{"nome":"x","paginas":{"a":"<p>oi</p>"},
        "passos":[{"tipo":"afirmar","alvo":"oi"}]}"#,
    );
    assert!(r.passos[0].detalhe.contains("comece a jornada"));
}

#[test]
fn jornada_invalida_e_recusada() {
    assert!(parse_jornada("não é json").is_err());
    assert!(parse_jornada(r#"{"passos":[]}"#).is_err());
    assert!(parse_jornada(r#"{"paginas":{"a":"<p>x</p>"},"passos":[]}"#).is_err());
    let e = parse_jornada(
        r#"{"paginas":{"a":"<p>x</p>"},"passos":[{"tipo":"voar","alvo":"a"}]}"#,
    )
    .unwrap_err();
    assert!(e.contains("desconhecido"));
}

#[test]
fn html_titulo_texto_e_elementos() {
    let html = "<html><head><title>Minha  Página</title><style>.x{}</style></head>\
                <body><h1>Olá</h1><script>var segredo=1;</script>\
                <a href='produto.html' id='link1'>Ver <b>produto</b></a>\
                <input id='nome' name='nome' required></body></html>";
    assert_eq!(titulo_pagina(html).as_deref(), Some("Minha Página"));
    let texto = texto_visivel(html);
    assert!(texto.contains("Olá") && !texto.contains("segredo"));
    let els = elementos(html);
    assert_eq!(els.len(), 2);
    assert_eq!(els[0].texto, "Ver produto");
    assert_eq!(els[0].attr("href"), Some("produto.html"));
    assert!(els[1].tem_attr("required"));
}

#[test]
fn json_parser_e_relatorio() {
    let v = parse(r#"{"a":[1,true,"x\nç"],"b":null}"#).unwrap();
    assert_eq!(v.get("b"), Some(&Valor::Nulo));
    assert_eq!(v.get("a").unwrap().as_lista().unwrap().len(), 3);
    assert!(parse("{quebrado").is_err());
    let j = relatorio_json(&relatorio_demo());
    let v = parse(&j).unwrap();
    assert_eq!(v.get("score"), Some(&Valor::Num(91.0)));
    assert_eq!(v.get("passos").unwrap().as_lista().unwrap().len(), 11);
}

#[test]
fn grafico_deterministico_e_da_esteira() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert_eq!(grafico_svg(), grafico_de(&relatorio_demo()));
    let svg = grafico_svg();
    assert!(svg.contains("SCANNER"));
    assert!(svg.contains("10/11 malas liberadas"));
    assert!(svg.contains("score 91/100"));
}

#[test]
fn rotas_do_servidor() {
    let (status, _, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"ok\":true"));
    assert!(corpo.contains("\"agente\":\"ara735\""));
    assert!(corpo.contains("\"porta\":7350"));
    let (status, _, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"score\":91"));
    let (status, tipo, corpo) = rotear("GET", "/", "");
    assert_eq!(status, 200);
    assert!(tipo.contains("text/html"));
    assert!(corpo.contains("esteira"));
    assert!(corpo.contains("SCANNER"));
    // POST válido e inválido
    let (status, _, corpo) = rotear("POST", "/api/validar", JORNADA_DEMO);
    assert_eq!(status, 200);
    assert!(corpo.contains("\"passou\":10"));
    let (status, _, corpo) = rotear("POST", "/api/validar", "{quebrado");
    assert_eq!(status, 400);
    assert!(corpo.contains("erro"));
    let (status, _, _) = rotear("POST", "/api/validar", "");
    assert_eq!(status, 400);
    let (status, _, _) = rotear("DELETE", "/api/demo", "");
    assert_eq!(status, 405);
    let (status, _, _) = rotear("GET", "/nada", "");
    assert_eq!(status, 404);
    assert!(pagina().contains("Balcão de check-in"));
}

#[test]
fn cli_demo_validar_e_versao() {
    let bin = env!("CARGO_BIN_EXE_ara735");
    let saida = Command::new(bin).arg("demo").output().unwrap();
    assert!(saida.status.success());
    assert!(String::from_utf8_lossy(&saida.stdout).contains("score 91/100"));
    let saida = Command::new(bin).arg("--version").output().unwrap();
    assert_eq!(String::from_utf8_lossy(&saida.stdout).trim(), "ara735 1.0.0");
    // validar o exemplo: 1 passo falha -> código 1
    let exemplo = concat!(env!("CARGO_MANIFEST_DIR"), "/exemplo/jornada.json");
    let saida = Command::new(bin)
        .args(["validar", exemplo])
        .output()
        .unwrap();
    assert_eq!(saida.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&saida.stdout).contains("10/11"));
    let saida = Command::new(bin)
        .args(["validar", exemplo, "--json"])
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&saida.stdout).contains("\"score\":91"));
    let saida = Command::new(bin).arg("comando-que-nao-existe").output().unwrap();
    assert!(!saida.status.success());
}
