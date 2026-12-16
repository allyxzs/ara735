# Changelog

## 1.0.0 — 2026-12-16

- Lançamento inicial do ARA 735 · Testes de Ponta a Ponta (família 7xx,
  Engenharia & Qualidade).
- Máquina de estados local em Rust (só stdlib, nenhuma crate externa) que
  executa jornadas completas do usuário sobre páginas HTML declaradas em
  JSON: passos `navegar`, `clicar` (link/botão por texto ou `#id`, com
  `href`/`data-ir`, `disabled` e link externo detectados), `preencher`
  (validação de obrigatório, e-mail e número), `esperar` (texto ou tempo
  simulado, com timeout) e `afirmar` (texto, `titulo:`, `campo:id=valor`,
  `ausente:`). Após a primeira falha, os passos restantes são pulados,
  como num teste e2e real.
- Relatório passo a passo com detalhe, página após cada passo, tempos
  simulados determinísticos e score 0–100.
- CLI: `demo`, `validar <jornada.json> [--json]`, `grafico`, `serve`,
  `--version`, `--help`. `validar` sai com código 1 havendo passo falho.
- Interface web-objeto: esteira de bagagens de aeroporto em
  http://127.0.0.1:7350/ (HTML/CSS/JS inline, sem CDN) — cada mala é um
  passo passando pelo scanner, com manifesto da jornada e balcão de
  check-in para despachar a sua jornada.
- API JSON local: `GET /api/health`, `GET /api/demo`, `POST /api/validar`.
- `assets/grafico.svg` gerado pelo próprio código, determinístico.
