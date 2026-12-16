//! Servidor web local (só 127.0.0.1) e a página-objeto: a esteira de
//! bagagens de um aeroporto — cada mala é um passo da jornada passando
//! pelo scanner. Sem CDN, sem fonte externa — HTML/CSS/JS inline.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::exemplo::{relatorio_demo, JORNADA_DEMO};
use crate::json::relatorio_json;
use crate::nucleo::{executar, parse_jornada};

pub const PORTA_PADRAO: u16 = 7350;
const JSON: &str = "application/json; charset=utf-8";
const HTML: &str = "text/html; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!(
        "ARA 735 · Testes de Ponta a Ponta — esteira em http://127.0.0.1:{}/ (Ctrl+C para fechar)",
        porta
    );
    for fluxo in listener.incoming() {
        match fluxo {
            Ok(mut s) => {
                let _ = atender(&mut s);
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cabecalho: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 {
            break;
        }
        dados.extend_from_slice(&buf[..lidos]);
        if dados.len() > 1_048_576 {
            break;
        }
        if fim_cabecalho.is_none() {
            if let Some(pos) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                fim_cabecalho = Some(pos + 4);
                let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cab.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tamanho_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = fim_cabecalho {
            if dados.len() >= fim + tamanho_corpo {
                break;
            }
        }
    }
    let texto = String::from_utf8_lossy(&dados);
    let mut linhas = texto.lines();
    let primeira = linhas.next().unwrap_or("");
    let mut partes = primeira.split_whitespace();
    let metodo = partes.next().unwrap_or("GET");
    let caminho = partes.next().unwrap_or("/");
    let corpo = match texto.find("\r\n\r\n") {
        Some(pos) => &texto[pos + 4..],
        None => "",
    };
    let (status, tipo, resposta) = rotear(metodo, caminho, corpo);
    let razao = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "OK",
    };
    let cabecalho = format!(
        "HTTP/1.1 {status} {razao}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        resposta.len()
    );
    s.write_all(cabecalho.as_bytes())?;
    s.write_all(resposta.as_bytes())?;
    s.flush()
}

/// Roteador puro (testável sem socket).
pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (u16, &'static str, String) {
    let caminho = caminho.split('?').next().unwrap_or("/");
    match (metodo, caminho) {
        ("GET", "/") => (200, HTML, pagina()),
        ("GET", "/api/health") => (
            200,
            JSON,
            format!(
                "{{\"ok\":true,\"agente\":\"ara735\",\"nome\":\"Testes de Ponta a Ponta\",\"porta\":{PORTA_PADRAO}}}"
            ),
        ),
        ("GET", "/api/demo") => (200, JSON, relatorio_json(&relatorio_demo())),
        ("POST", "/api/validar") => {
            if corpo.trim().is_empty() {
                return (
                    400,
                    JSON,
                    "{\"erro\":\"envie a jornada em JSON no corpo: {nome, paginas, passos}\"}"
                        .to_string(),
                );
            }
            match parse_jornada(corpo) {
                Ok(jornada) => (200, JSON, relatorio_json(&executar(&jornada))),
                Err(e) => (
                    400,
                    JSON,
                    format!("{{\"erro\":{}}}", crate::json::texto_json(&e)),
                ),
            }
        }
        (_, "/") | (_, "/api/health") | (_, "/api/demo") | (_, "/api/validar") => (
            405,
            JSON,
            "{\"erro\":\"método não permitido nesta rota\"}".to_string(),
        ),
        _ => (404, JSON, "{\"erro\":\"rota não encontrada\"}".to_string()),
    }
}

pub fn pagina() -> String {
    PAGINA.replace("__JORNADA_DEMO__", &escapar_textarea(JORNADA_DEMO))
}

fn escapar_textarea(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 735 · Testes de Ponta a Ponta — a esteira de bagagens</title>
<style>
  * { box-sizing: border-box; }
  body { margin:0; font-family: "Trebuchet MS", Verdana, sans-serif; color:#eaf2f8;
         background: linear-gradient(#2e4053 0 150px, #5d6d7e 150px 152px, #85929e 152px 100%); }
  /* ---------- saguão: painel de voos + relógio ---------- */
  .saguao { position:relative; max-width:1040px; margin:0 auto; padding:26px 22px 0; }
  .painel { background:#0d1319; border:4px solid #f5b041; border-radius:10px;
            padding:18px 24px; box-shadow:0 10px 26px rgba(0,0,0,.45);
            font-family:ui-monospace,Menlo,Consolas,monospace; }
  .painel h1 { margin:0; font-size:29px; letter-spacing:.06em; color:#f5b041; }
  .painel h1 small { display:block; font-size:13px; letter-spacing:.3em; color:#f9e79f; }
  .painel p { margin:8px 0 0; color:#f9e79f; font-size:15px; }
  .relogio { position:absolute; right:44px; top:38px; width:86px; height:86px;
             background:#fdfefe; border:6px solid #17202a; border-radius:50%;
             box-shadow:0 6px 16px rgba(0,0,0,.4); }
  .relogio::before, .relogio::after { content:""; position:absolute; left:50%;
             background:#17202a; border-radius:3px; transform-origin:bottom center; }
  .relogio::before { width:5px; height:26px; top:12px; transform:translateX(-50%) rotate(305deg); }
  .relogio::after { width:4px; height:34px; top:6px; transform:translateX(-50%) rotate(55deg); }
  /* ---------- a esteira ---------- */
  .terminal { max-width:1040px; margin:34px auto 0; padding:0 22px; }
  .placar { display:flex; gap:14px; align-items:stretch; flex-wrap:wrap; margin-bottom:16px; }
  .cartao-voo { background:#fdfefe; color:#17202a; border-radius:8px; padding:12px 18px;
                border-top:10px solid #2471a3; box-shadow:0 6px 16px rgba(0,0,0,.35);
                font-family:ui-monospace,Menlo,Consolas,monospace; }
  .cartao-voo b { font-size:34px; display:block; line-height:1; }
  .cartao-voo span { font-size:11px; letter-spacing:.18em; text-transform:uppercase; color:#5d6d7e; }
  .cartao-voo.retida { border-top-color:#c0392b; }
  .cartao-voo.veredito { flex:1; min-width:240px; border-top-color:#f5b041;
                         font-family:inherit; font-size:17px; display:flex; align-items:center; }
  .esteira-wrap { position:relative; background:#1b2631; border:4px solid #2e4053;
                  border-radius:14px; padding:86px 18px 0; overflow:hidden;
                  box-shadow:inset 0 0 40px rgba(0,0,0,.6), 0 10px 26px rgba(0,0,0,.4); }
  .scanner { position:absolute; right:26px; top:18px; width:118px; height:196px;
             background:linear-gradient(#3d566e,#2e4053); border:4px solid #85929e;
             border-radius:14px; text-align:center; color:#f5b041;
             font-family:ui-monospace,monospace; font-size:13px; letter-spacing:.2em;
             padding-top:10px; z-index:3; }
  .scanner::before { content:""; display:block; width:12px; height:12px; margin:0 auto 6px;
             border-radius:50%; background:#e74c3c; box-shadow:0 0 12px #e74c3c;
             animation:piscar 1.1s steps(2) infinite; }
  .scanner::after { content:""; position:absolute; left:14px; right:14px; top:52px; bottom:0;
             background:#0d1319; border-radius:8px 8px 0 0; }
  @keyframes piscar { 50% { opacity:.25; } }
  .malas { display:flex; gap:12px; align-items:flex-end; min-height:128px;
           padding-right:150px; overflow-x:auto; }
  .mala { flex:0 0 auto; width:74px; text-align:center; position:relative;
          animation:chegar .5s ease both; }
  @keyframes chegar { from { transform:translateX(-26px); opacity:0; } }
  .mala .alca { width:34px; height:18px; margin:0 auto -4px; border:5px solid #aeb6bf;
                border-bottom:none; border-radius:10px 10px 0 0; }
  .mala .corpo { height:96px; border-radius:10px; border:3px solid #0d1319; position:relative;
                 box-shadow:inset -10px 0 0 rgba(0,0,0,.22), inset 0 0 0 3px rgba(255,255,255,.12); }
  .mala .corpo::before { content:""; position:absolute; left:50%; top:0; bottom:0; width:5px;
                 background:rgba(0,0,0,.35); transform:translateX(-50%); }
  .etiqueta { position:absolute; left:8px; top:30px; background:#fdfefe; color:#17202a;
              font-family:ui-monospace,monospace; font-size:12px; font-weight:bold;
              padding:3px 6px; border-radius:3px; transform:rotate(-9deg);
              box-shadow:0 2px 5px rgba(0,0,0,.4); }
  .etiqueta.passou { color:#1e8449; } .etiqueta.falhou { color:#c0392b; }
  .etiqueta.pulado { color:#7f8c8d; }
  .mala small { display:block; margin-top:6px; color:#aeb6bf; font-size:11px;
                font-family:ui-monospace,monospace; }
  .cinta { height:40px; margin:10px -18px 0; border-top:4px solid #5d6d7e;
           background:repeating-linear-gradient(90deg,#5d6d7e 0 26px,#2e4053 26px 30px,
                      #1b2631 30px 56px); position:relative; }
  .cinta::after { content:""; position:absolute; left:0; right:0; top:14px; height:12px;
           background:radial-gradient(circle at 16px 6px,#85929e 5px,#2e4053 6px,transparent 7px);
           background-size:56px 12px; }
  /* ---------- manifesto (relatório passo a passo) ---------- */
  main { max-width:1040px; margin:0 auto; padding:26px 22px 56px; }
  h2 { color:#17202a; margin:28px 0 10px; }
  .manifesto { background:#fdfefe; color:#17202a; border-radius:8px; overflow:hidden;
               box-shadow:0 8px 22px rgba(0,0,0,.35); }
  .manifesto table { width:100%; border-collapse:collapse; font-size:15px; }
  .manifesto th { background:#17202a; color:#f5b041; text-align:left; padding:10px 14px;
                  font-family:ui-monospace,monospace; letter-spacing:.12em; font-size:12px; }
  .manifesto td { padding:9px 14px; border-top:1px dashed #aeb6bf; vertical-align:top; }
  .manifesto tr.falhou td { background:#fdedec; }
  .manifesto tr.pulado td { color:#7f8c8d; }
  .selo { font-family:ui-monospace,monospace; font-weight:bold; padding:2px 9px;
          border-radius:11px; color:#fdfefe; white-space:nowrap; }
  .selo.passou { background:#1e8449; } .selo.falhou { background:#c0392b; }
  .selo.pulado { background:#7f8c8d; }
  .manifesto code { font-family:ui-monospace,monospace; font-size:13px; }
  /* ---------- balcão de check-in ---------- */
  .balcao { background:linear-gradient(#2471a3,#1a5276); border-radius:12px;
            padding:20px 22px 22px; box-shadow:0 10px 26px rgba(0,0,0,.4); }
  .balcao h2 { color:#fdfefe; margin-top:0; }
  .balcao p { color:#d6eaf8; }
  .balcao textarea { width:100%; height:190px; font-family:ui-monospace,Menlo,Consolas,monospace;
            font-size:12.5px; padding:13px; border:none; border-radius:6px;
            background:#fdfefe; color:#17202a; }
  button { font-family:inherit; font-size:17px; font-weight:bold; cursor:pointer;
           border:none; border-radius:8px; padding:12px 26px;
           background:#f5b041; color:#17202a; box-shadow:0 4px 0 #b9770e; }
  button:hover { background:#f7c05f; } button:active { transform:translateY(3px); box-shadow:none; }
  .acoes { display:flex; gap:16px; align-items:center; margin-top:14px; flex-wrap:wrap; }
  footer { text-align:center; padding:0 20px 36px; color:#2e4053; font-style:italic; }
  @media (max-width:760px){ .relogio{display:none} .malas{padding-right:0}
    .scanner{position:static; margin:0 auto 12px; height:120px} .esteira-wrap{padding-top:18px} }
</style>
</head>
<body>
<header class="saguao">
  <div class="painel">
    <h1><small>ARA 735 · EMBARQUE IMEDIATO</small>Testes de Ponta a Ponta</h1>
    <p>Jornadas completas do usuário validadas no navegador — cada passo é uma
       mala na esteira: se uma é retida no scanner, o resto não embarca.</p>
  </div>
  <div class="relogio" aria-hidden="true"></div>
</header>

<section class="terminal" aria-label="Esteira de bagagens com os passos da jornada">
  <div class="placar">
    <div class="cartao-voo"><b id="score">…</b><span>score da jornada</span></div>
    <div class="cartao-voo"><b id="liberadas">…</b><span>malas liberadas</span></div>
    <div class="cartao-voo retida"><b id="retidas">…</b><span>retidas / não embarcaram</span></div>
    <div class="cartao-voo veredito" id="veredito">despachando a jornada de demonstração…</div>
  </div>
  <div class="esteira-wrap">
    <div class="scanner">SCANNER</div>
    <div class="malas" id="malas"></div>
    <div class="cinta" aria-hidden="true"></div>
  </div>
</section>

<main>
  <h2>Manifesto da jornada — passo a passo</h2>
  <div class="manifesto"><table>
    <thead><tr><th>#</th><th>PASSO</th><th>ALVO</th><th>STATUS</th><th>O QUE ACONTECEU</th><th>ms</th></tr></thead>
    <tbody id="manifesto"></tbody>
  </table></div>

  <h2>Balcão de check-in — despache a sua jornada</h2>
  <div class="balcao">
    <p>Edite a jornada em JSON (páginas HTML locais + passos
       <code>navegar</code>, <code>clicar</code>, <code>preencher</code>,
       <code>esperar</code>, <code>afirmar</code>) e despache: a validação
       roda aqui, em 127.0.0.1, sem sair da máquina.</p>
    <label for="jornada" style="position:absolute;left:-9999px">Jornada em JSON</label>
    <textarea id="jornada" spellcheck="false">__JORNADA_DEMO__</textarea>
    <div class="acoes">
      <button id="despachar" type="button">Despachar jornada ✈</button>
      <span id="aviso" role="status"></span>
    </div>
  </div>
</main>
<footer>ARA 735 roda só na sua máquina (127.0.0.1:7350) — nenhuma página sai daqui.
  Validação estática de jornada: não substitui o teste no navegador real.</footer>

<script>
const $ = id => document.getElementById(id);
const esc = s => String(s).replace(/[&<>"']/g, c =>
  ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
const CORES = ['#c0392b','#2471a3','#1e8449','#b7950b','#7d3c98','#ca6f1e'];
const MARCA = { passou:'✓ liberada', falhou:'✗ retida', pulado:'↷ ficou' };
function renderizar(r) {
  $('score').textContent = r.score + '/100';
  $('liberadas').textContent = r.passou + '/' + r.total;
  $('retidas').textContent = (r.falhou + r.pulou);
  $('veredito').textContent = '“' + r.nome + '” — ' + r.veredito +
    (r.pagina_final ? ', última página: ' + r.pagina_final : '') +
    ' · ' + r.ms_total + ' ms simulados.';
  $('malas').innerHTML = r.passos.map((p, i) =>
    '<div class="mala" style="animation-delay:' + (i * 90) + 'ms">' +
    '<div class="alca"></div><div class="corpo" style="background:' +
    CORES[i % CORES.length] + '"><span class="etiqueta ' + p.status + '">' +
    MARCA[p.status] + '</span></div><small>' + p.indice + ' · ' + esc(p.tipo) +
    '</small></div>').join('');
  $('manifesto').innerHTML = r.passos.map(p =>
    '<tr class="' + p.status + '"><td>' + p.indice + '</td><td><code>' +
    esc(p.tipo) + '</code></td><td><code>' + esc(p.alvo) + '</code></td>' +
    '<td><span class="selo ' + p.status + '">' + p.status + '</span></td><td>' +
    esc(p.detalhe) + '</td><td>' + p.ms + '</td></tr>').join('');
}
fetch('/api/demo').then(r => r.json()).then(renderizar)
  .catch(() => { $('veredito').textContent = 'Não consegui falar com a API local.'; });
$('despachar').addEventListener('click', () => {
  $('aviso').textContent = 'passando pelo scanner…';
  fetch('/api/validar', { method:'POST', headers:{'Content-Type':'application/json'},
    body: $('jornada').value })
    .then(r => r.json()).then(r => {
      if (r.erro) { $('aviso').textContent = 'Jornada recusada no balcão: ' + r.erro; return; }
      $('aviso').textContent = 'despachada: ' + r.passou + '/' + r.total + ' malas liberadas.';
      renderizar(r);
      window.scrollTo({ top: 0, behavior: 'smooth' });
    }).catch(() => { $('aviso').textContent = 'Falha ao chamar a API local.'; });
});
</script>
</body>
</html>
"##;
