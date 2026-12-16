//! Núcleo do ARA 735: máquina de estados que executa uma jornada de
//! ponta a ponta (navegar/clicar/preencher/esperar/afirmar) sobre páginas
//! HTML locais fornecidas na própria jornada — sem navegador, sem rede.
//! Cada passo vira uma "mala" no relatório: passou, falhou ou foi pulado
//! (depois da primeira falha, como num teste e2e de verdade).

use std::collections::BTreeMap;

use crate::json::{self, Valor};

#[derive(Debug, Clone)]
pub struct Passo {
    pub tipo: String,
    pub alvo: String,
    pub valor: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Jornada {
    pub nome: String,
    pub paginas: Vec<(String, String)>,
    pub passos: Vec<Passo>,
}

#[derive(Debug, Clone)]
pub struct ResultadoPasso {
    pub indice: usize,
    pub tipo: String,
    pub alvo: String,
    pub status: &'static str, // "passou" | "falhou" | "pulado"
    pub detalhe: String,
    pub pagina_apos: Option<String>,
    pub ms: u64,
}

#[derive(Debug, Clone)]
pub struct Relatorio {
    pub nome: String,
    pub total: usize,
    pub passou: usize,
    pub falhou: usize,
    pub pulou: usize,
    pub score: u32,
    pub veredito: &'static str,
    pub pagina_final: Option<String>,
    pub ms_total: u64,
    pub passos: Vec<ResultadoPasso>,
}

/// Lê a jornada do JSON: {"nome", "paginas": {nome: html}, "passos": [...]}.
pub fn parse_jornada(texto: &str) -> Result<Jornada, String> {
    let v = json::parse(texto)?;
    let nome = v
        .get("nome")
        .and_then(|n| n.as_texto())
        .unwrap_or("Jornada sem nome")
        .to_string();
    let paginas_obj = v
        .get("paginas")
        .and_then(|p| p.as_objeto())
        .ok_or("jornada precisa de \"paginas\": {\"nome\": \"<html>...\"}")?;
    let mut paginas = Vec::new();
    for (nome_pagina, html) in paginas_obj {
        let html = html
            .as_texto()
            .ok_or_else(|| format!("página \"{nome_pagina}\" precisa ser texto HTML"))?;
        paginas.push((nome_pagina.clone(), html.to_string()));
    }
    if paginas.is_empty() {
        return Err("jornada sem nenhuma página".into());
    }
    let passos_lista = v
        .get("passos")
        .and_then(|p| p.as_lista())
        .ok_or("jornada precisa de \"passos\": [...]")?;
    let mut passos = Vec::new();
    for (i, p) in passos_lista.iter().enumerate() {
        let tipo = p
            .get("tipo")
            .and_then(|t| t.as_texto())
            .ok_or_else(|| format!("passo {} sem \"tipo\"", i + 1))?
            .to_lowercase();
        if !["navegar", "clicar", "preencher", "esperar", "afirmar"].contains(&tipo.as_str()) {
            return Err(format!(
                "passo {}: tipo \"{tipo}\" desconhecido (use navegar/clicar/preencher/esperar/afirmar)",
                i + 1
            ));
        }
        let alvo = p
            .get("alvo")
            .and_then(|a| a.as_texto())
            .ok_or_else(|| format!("passo {} sem \"alvo\"", i + 1))?
            .to_string();
        let valor = p.get("valor").and_then(|x| match x {
            Valor::Texto(s) => Some(s.clone()),
            Valor::Num(n) => Some(format!("{n}")),
            Valor::Bool(b) => Some(b.to_string()),
            _ => None,
        });
        passos.push(Passo { tipo, alvo, valor });
    }
    if passos.is_empty() {
        return Err("jornada sem nenhum passo".into());
    }
    Ok(Jornada {
        nome,
        paginas,
        passos,
    })
}

// ---------- leitura simples de HTML (só o que a jornada precisa) ----------

#[derive(Debug, Clone)]
pub struct Elemento {
    pub tag: String,
    pub attrs: Vec<(String, String)>,
    pub texto: String,
}

impl Elemento {
    pub fn attr(&self, nome: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == nome)
            .map(|(_, v)| v.as_str())
    }
    pub fn tem_attr(&self, nome: &str) -> bool {
        self.attrs.iter().any(|(k, _)| k == nome)
    }
}

fn normalizar(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// Texto visível aproximado: remove tags, script e style.
pub fn texto_visivel(html: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = html.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '<' {
            let resto: String = chars[i..].iter().take(10).collect::<String>().to_lowercase();
            let fecha = if resto.starts_with("<script") {
                Some("</script>")
            } else if resto.starts_with("<style") {
                Some("</style>")
            } else {
                None
            };
            if let Some(f) = fecha {
                let todo: String = chars[i..].iter().collect::<String>().to_lowercase();
                match todo.find(f) {
                    Some(p) => {
                        i += todo[..p].chars().count() + f.len();
                        continue;
                    }
                    None => break,
                }
            }
            while i < chars.len() && chars[i] != '>' {
                i += 1;
            }
            i += 1;
            out.push(' ');
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn titulo_pagina(html: &str) -> Option<String> {
    let baixo = html.to_lowercase();
    let ini = baixo.find("<title")?;
    let abre = baixo[ini..].find('>')? + ini + 1;
    let fim = baixo[abre..].find("</title>")? + abre;
    let t = texto_visivel(&html[abre..fim]);
    if t.is_empty() {
        None
    } else {
        Some(t)
    }
}

/// Elementos clicáveis/preenchíveis: a, button, input, textarea, select.
pub fn elementos(html: &str) -> Vec<Elemento> {
    let chars: Vec<char> = html.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] != '<' {
            i += 1;
            continue;
        }
        // nome da tag
        let mut j = i + 1;
        let mut tag = String::new();
        while j < chars.len() && (chars[j].is_alphanumeric()) {
            tag.push(chars[j].to_ascii_lowercase());
            j += 1;
        }
        if !["a", "button", "input", "textarea", "select"].contains(&tag.as_str()) {
            i += 1;
            continue;
        }
        // atributos até '>'
        let mut attrs: Vec<(String, String)> = Vec::new();
        while j < chars.len() && chars[j] != '>' {
            while j < chars.len() && (chars[j].is_whitespace() || chars[j] == '/') {
                j += 1;
            }
            if j >= chars.len() || chars[j] == '>' {
                break;
            }
            let mut nome = String::new();
            while j < chars.len()
                && !chars[j].is_whitespace()
                && chars[j] != '='
                && chars[j] != '>'
                && chars[j] != '/'
            {
                nome.push(chars[j].to_ascii_lowercase());
                j += 1;
            }
            let mut valor = String::new();
            while j < chars.len() && chars[j].is_whitespace() {
                j += 1;
            }
            if j < chars.len() && chars[j] == '=' {
                j += 1;
                while j < chars.len() && chars[j].is_whitespace() {
                    j += 1;
                }
                if j < chars.len() && (chars[j] == '"' || chars[j] == '\'') {
                    let aspas = chars[j];
                    j += 1;
                    while j < chars.len() && chars[j] != aspas {
                        valor.push(chars[j]);
                        j += 1;
                    }
                    j += 1;
                } else {
                    while j < chars.len() && !chars[j].is_whitespace() && chars[j] != '>' {
                        valor.push(chars[j]);
                        j += 1;
                    }
                }
            }
            if !nome.is_empty() {
                attrs.push((nome, valor));
            }
        }
        let fim_abertura = (j + 1).min(chars.len());
        // texto interno para a/button/textarea/select
        let mut texto = String::new();
        if tag != "input" {
            let fecha = format!("</{tag}>");
            let resto: String = chars[fim_abertura..].iter().collect();
            if let Some(p) = resto.to_lowercase().find(&fecha) {
                texto = texto_visivel(&resto[..p]);
            }
        }
        out.push(Elemento { tag, attrs, texto });
        i = fim_abertura;
    }
    out
}

fn chave_pagina(destino: &str) -> String {
    let d = destino.trim().trim_start_matches('#').trim_start_matches('/');
    let d = d.split(['?', '#']).next().unwrap_or(d);
    let d = d.strip_suffix(".html").unwrap_or(d);
    let d = d.strip_suffix(".htm").unwrap_or(d);
    d.rsplit('/').next().unwrap_or(d).to_string()
}

// ---------- a máquina de estados da jornada ----------

struct Estado<'a> {
    jornada: &'a Jornada,
    atual: Option<String>,
    campos: BTreeMap<String, String>,
    historico: Vec<String>,
}

impl<'a> Estado<'a> {
    fn html_atual(&self) -> Option<&'a str> {
        let atual = self.atual.as_ref()?;
        self.jornada
            .paginas
            .iter()
            .find(|(n, _)| n == atual)
            .map(|(_, h)| h.as_str())
    }
    fn ir_para(&mut self, destino: &str) -> Result<String, String> {
        let chave = chave_pagina(destino);
        if self.jornada.paginas.iter().any(|(n, _)| n == &chave) {
            self.atual = Some(chave.clone());
            self.historico.push(chave.clone());
            Ok(chave)
        } else {
            let nomes: Vec<&str> = self.jornada.paginas.iter().map(|(n, _)| n.as_str()).collect();
            Err(format!(
                "página \"{destino}\" não existe na jornada (páginas: {})",
                nomes.join(", ")
            ))
        }
    }
}

fn ms_base(tipo: &str, alvo: &str) -> u64 {
    let base = match tipo {
        "navegar" => 240,
        "clicar" => 90,
        "preencher" => 60,
        "esperar" => 120,
        "afirmar" => 15,
        _ => 50,
    };
    base + (alvo.chars().count() as u64 % 37)
}

/// Executa a jornada inteira; após a primeira falha os passos restantes
/// são pulados (a esteira para, como num e2e real).
pub fn executar(jornada: &Jornada) -> Relatorio {
    let mut estado = Estado {
        jornada,
        atual: None,
        campos: BTreeMap::new(),
        historico: Vec::new(),
    };
    let mut resultados = Vec::new();
    let mut ja_falhou = false;
    for (i, passo) in jornada.passos.iter().enumerate() {
        if ja_falhou {
            resultados.push(ResultadoPasso {
                indice: i + 1,
                tipo: passo.tipo.clone(),
                alvo: passo.alvo.clone(),
                status: "pulado",
                detalhe: "pulado: a jornada parou na primeira falha".into(),
                pagina_apos: estado.atual.clone(),
                ms: 0,
            });
            continue;
        }
        let (ok, detalhe, ms) = executar_passo(&mut estado, passo);
        if !ok {
            ja_falhou = true;
        }
        resultados.push(ResultadoPasso {
            indice: i + 1,
            tipo: passo.tipo.clone(),
            alvo: passo.alvo.clone(),
            status: if ok { "passou" } else { "falhou" },
            detalhe,
            pagina_apos: estado.atual.clone(),
            ms,
        });
    }
    let total = resultados.len();
    let passou = resultados.iter().filter(|p| p.status == "passou").count();
    let falhou = resultados.iter().filter(|p| p.status == "falhou").count();
    let pulou = resultados.iter().filter(|p| p.status == "pulado").count();
    let score = if total == 0 {
        0
    } else {
        (passou as f64 * 100.0 / total as f64).round() as u32
    };
    Relatorio {
        nome: jornada.nome.clone(),
        total,
        passou,
        falhou,
        pulou,
        score,
        veredito: if falhou == 0 {
            "jornada completa"
        } else {
            "jornada interrompida"
        },
        pagina_final: estado.atual.clone(),
        ms_total: resultados.iter().map(|p| p.ms).sum(),
        passos: resultados,
    }
}

fn executar_passo(estado: &mut Estado, passo: &Passo) -> (bool, String, u64) {
    let ms = ms_base(&passo.tipo, &passo.alvo);
    match passo.tipo.as_str() {
        "navegar" => match estado.ir_para(&passo.alvo) {
            Ok(pagina) => {
                let titulo = estado
                    .html_atual()
                    .and_then(titulo_pagina)
                    .unwrap_or_else(|| "(sem título)".into());
                (true, format!("chegou em \"{pagina}\" — título: {titulo}"), ms)
            }
            Err(e) => (false, e, ms),
        },
        "clicar" => clicar(estado, passo, ms),
        "preencher" => preencher(estado, passo, ms),
        "esperar" => esperar(estado, passo, ms),
        "afirmar" => afirmar(estado, passo, ms),
        outro => (false, format!("tipo de passo desconhecido: {outro}"), ms),
    }
}

fn sem_pagina(tipo: &str) -> (bool, String, u64) {
    (
        false,
        format!("{tipo} sem página aberta — comece a jornada com um passo \"navegar\""),
        10,
    )
}

fn achar_clicavel<'a>(els: &'a [Elemento], alvo: &str) -> Option<&'a Elemento> {
    let clicaveis: Vec<&Elemento> = els
        .iter()
        .filter(|e| e.tag == "a" || e.tag == "button")
        .collect();
    if let Some(id) = alvo.strip_prefix('#') {
        return clicaveis.into_iter().find(|e| e.attr("id") == Some(id));
    }
    let alvo_norm = normalizar(alvo);
    clicaveis
        .iter()
        .find(|e| normalizar(&e.texto) == alvo_norm)
        .copied()
        .or_else(|| {
            clicaveis
                .into_iter()
                .find(|e| normalizar(&e.texto).contains(&alvo_norm))
        })
}

fn clicar(estado: &mut Estado, passo: &Passo, ms: u64) -> (bool, String, u64) {
    let Some(html) = estado.html_atual().map(|h| h.to_string()) else {
        return sem_pagina("clicar");
    };
    let els = elementos(&html);
    let Some(el) = achar_clicavel(&els, &passo.alvo) else {
        let disponiveis: Vec<String> = els
            .iter()
            .filter(|e| e.tag == "a" || e.tag == "button")
            .map(|e| format!("\"{}\"", e.texto))
            .collect();
        return (
            false,
            format!(
                "nenhum link/botão \"{}\" na página \"{}\" (clicáveis: {})",
                passo.alvo,
                estado.atual.as_deref().unwrap_or("?"),
                if disponiveis.is_empty() {
                    "nenhum".into()
                } else {
                    disponiveis.join(", ")
                }
            ),
            ms,
        );
    };
    if el.tem_attr("disabled") {
        return (
            false,
            format!("\"{}\" está desabilitado (disabled) — o clique não acontece", el.texto),
            ms,
        );
    }
    let rotulo = if el.texto.is_empty() {
        passo.alvo.clone()
    } else {
        el.texto.clone()
    };
    let destino = el
        .attr("data-ir")
        .map(|s| s.to_string())
        .or_else(|| el.attr("href").map(|s| s.to_string()));
    match destino {
        Some(d) if !d.starts_with("http://") && !d.starts_with("https://") && d != "#" => {
            match estado.ir_para(&d) {
                Ok(pagina) => (
                    true,
                    format!("clicou em \"{rotulo}\" e navegou para \"{pagina}\""),
                    ms,
                ),
                Err(e) => (false, format!("clicou em \"{rotulo}\", mas {e}"), ms),
            }
        }
        Some(d) if d.starts_with("http") => (
            false,
            format!("\"{rotulo}\" aponta para fora ({d}) — jornada local não sai da máquina"),
            ms,
        ),
        _ => (
            true,
            format!("clicou em \"{rotulo}\" (sem navegação — permaneceu na página)"),
            ms,
        ),
    }
}

fn preencher(estado: &mut Estado, passo: &Passo, ms: u64) -> (bool, String, u64) {
    let Some(html) = estado.html_atual().map(|h| h.to_string()) else {
        return sem_pagina("preencher");
    };
    let valor = passo.valor.clone().unwrap_or_default();
    let els = elementos(&html);
    let campos: Vec<&Elemento> = els
        .iter()
        .filter(|e| ["input", "textarea", "select"].contains(&e.tag.as_str()))
        .collect();
    let alvo = passo.alvo.trim_start_matches('#');
    let campo = campos.iter().find(|e| {
        e.attr("id") == Some(alvo)
            || e.attr("name") == Some(alvo)
            || e.attr("placeholder").map(normalizar) == Some(normalizar(&passo.alvo))
    });
    let Some(campo) = campo else {
        let nomes: Vec<String> = campos
            .iter()
            .map(|e| {
                e.attr("id")
                    .or_else(|| e.attr("name"))
                    .unwrap_or("(sem id)")
                    .to_string()
            })
            .collect();
        return (
            false,
            format!(
                "campo \"{}\" não existe na página \"{}\" (campos: {})",
                passo.alvo,
                estado.atual.as_deref().unwrap_or("?"),
                if nomes.is_empty() {
                    "nenhum".into()
                } else {
                    nomes.join(", ")
                }
            ),
            ms,
        );
    };
    if campo.tem_attr("disabled") || campo.tem_attr("readonly") {
        return (
            false,
            format!("campo \"{alvo}\" está desabilitado/somente leitura"),
            ms,
        );
    }
    let tipo_campo = campo.attr("type").unwrap_or("text").to_lowercase();
    if campo.tem_attr("required") && valor.trim().is_empty() {
        return (false, format!("campo obrigatório \"{alvo}\" ficou vazio"), ms);
    }
    if tipo_campo == "email" && !valor.is_empty() {
        let partes: Vec<&str> = valor.split('@').collect();
        let ok = partes.len() == 2
            && !partes[0].is_empty()
            && partes[1].contains('.')
            && !partes[1].starts_with('.')
            && !partes[1].ends_with('.');
        if !ok {
            return (
                false,
                format!("\"{valor}\" não é um e-mail válido para o campo \"{alvo}\""),
                ms,
            );
        }
    }
    if tipo_campo == "number" && !valor.is_empty() && valor.replace(',', ".").parse::<f64>().is_err()
    {
        return (
            false,
            format!("\"{valor}\" não é número para o campo \"{alvo}\""),
            ms,
        );
    }
    estado.campos.insert(alvo.to_string(), valor.clone());
    (
        true,
        format!("preencheu \"{alvo}\" ({tipo_campo}) com \"{valor}\""),
        ms,
    )
}

fn esperar(estado: &mut Estado, passo: &Passo, ms: u64) -> (bool, String, u64) {
    if let Ok(espera) = passo.alvo.trim().parse::<u64>() {
        return (true, format!("esperou {espera} ms (tempo simulado)"), espera);
    }
    let Some(html) = estado.html_atual() else {
        return sem_pagina("esperar");
    };
    let texto = normalizar(&texto_visivel(html));
    if texto.contains(&normalizar(&passo.alvo)) {
        (
            true,
            format!("\"{}\" já estava visível na página", passo.alvo),
            ms,
        )
    } else {
        (
            false,
            format!(
                "timeout: \"{}\" não apareceu na página \"{}\" em 3000 ms simulados",
                passo.alvo,
                estado.atual.as_deref().unwrap_or("?")
            ),
            3000,
        )
    }
}

fn afirmar(estado: &mut Estado, passo: &Passo, ms: u64) -> (bool, String, u64) {
    let Some(html) = estado.html_atual().map(|h| h.to_string()) else {
        return sem_pagina("afirmar");
    };
    let alvo = passo.alvo.as_str();
    if let Some(esperado) = alvo.strip_prefix("titulo:") {
        let titulo = titulo_pagina(&html).unwrap_or_default();
        if normalizar(&titulo) == normalizar(esperado) {
            return (true, format!("título confere: \"{titulo}\""), ms);
        }
        return (
            false,
            format!("título esperado \"{esperado}\", mas a página diz \"{titulo}\""),
            ms,
        );
    }
    if let Some(resto) = alvo.strip_prefix("campo:") {
        let (campo, esperado) = resto.split_once('=').unwrap_or((resto, ""));
        return match estado.campos.get(campo.trim()) {
            Some(v) if v == esperado.trim() => (
                true,
                format!("campo \"{}\" guarda \"{v}\"", campo.trim()),
                ms,
            ),
            Some(v) => (
                false,
                format!(
                    "campo \"{}\" guarda \"{v}\", esperado \"{}\"",
                    campo.trim(),
                    esperado.trim()
                ),
                ms,
            ),
            None => (
                false,
                format!("campo \"{}\" nunca foi preenchido na jornada", campo.trim()),
                ms,
            ),
        };
    }
    let texto = normalizar(&texto_visivel(&html));
    if let Some(ausente) = alvo.strip_prefix("ausente:") {
        if texto.contains(&normalizar(ausente)) {
            return (
                false,
                format!("\"{ausente}\" deveria estar ausente, mas está na página"),
                ms,
            );
        }
        return (true, format!("\"{ausente}\" ausente, como esperado"), ms);
    }
    if texto.contains(&normalizar(alvo)) {
        (true, format!("texto \"{alvo}\" presente na página"), ms)
    } else {
        (
            false,
            format!(
                "texto \"{alvo}\" NÃO encontrado na página \"{}\"",
                estado.atual.as_deref().unwrap_or("?")
            ),
            ms,
        )
    }
}

pub fn relatorio_texto(r: &Relatorio) -> String {
    let mut out = String::new();
    out.push_str(&format!("Jornada: {}\n", r.nome));
    out.push_str(&format!(
        "Placar: {}/{} passos passaram · {} falhou · {} pulado · score {}/100 — {} ({} ms simulados)\n",
        r.passou, r.total, r.falhou, r.pulou, r.score, r.veredito, r.ms_total
    ));
    for p in &r.passos {
        let marca = match p.status {
            "passou" => "✓",
            "falhou" => "✗",
            _ => "↷",
        };
        out.push_str(&format!(
            "  {marca} {:>2}. {:<9} {:<28} {} [{} ms]\n",
            p.indice, p.tipo, p.alvo, p.detalhe, p.ms
        ));
    }
    if let Some(p) = &r.pagina_final {
        out.push_str(&format!("Página final: {p}\n"));
    }
    out
}
