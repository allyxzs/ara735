# ARA 735 — Testes de Ponta a Ponta

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo ARA 735">

**Jornadas completas do usuário validadas passo a passo — cada passo é uma mala na esteira do aeroporto: se uma é retida no scanner, o resto não embarca.**

O ARA 735 executa uma jornada de ponta a ponta (navegar → clicar → preencher → esperar → afirmar) sobre páginas HTML locais declaradas em JSON, com uma máquina de estados própria em Rust (só biblioteca padrão, sem navegador e sem rede). Cada passo produz um veredito com detalhe — qual link foi clicado, para onde navegou, por que o campo recusou o valor, qual texto não apareceu — e, como num teste e2e de verdade, **após a primeira falha os passos restantes são pulados**. O relatório traz placar, score 0–100 e tempos simulados determinísticos: a mesma jornada sempre produz o mesmo relatório.

![print da esteira de bagagens](assets/print.png)

## Os passos da jornada

| Passo | Alvo | O que valida |
|---|---|---|
| `navegar` | nome da página | a página existe na jornada; registra o título |
| `clicar` | texto do link/botão ou `#id` | elemento existe, não está `disabled`, segue `href`/`data-ir` para outra página da jornada (link externo é recusado: nada sai da máquina) |
| `preencher` | `#id`, `name` ou placeholder + `valor` | campo existe, não é readonly/disabled, obrigatório não fica vazio, `type=email` e `type=number` são validados |
| `esperar` | texto ou milissegundos | texto já visível na página, ou timeout simulado de 3000 ms |
| `afirmar` | texto, `titulo:...`, `campo:id=valor` ou `ausente:...` | texto presente, título exato, valor guardado no campo, ou ausência esperada |

A jornada é um JSON com `nome`, `paginas` (nome → HTML) e `passos`. Veja [`exemplo/jornada.json`](exemplo/jornada.json): a compra completa numa loja fictícia, da vitrine à confirmação do pedido — com uma afirmação final de "frete grátis" que a página não promete, para você ver uma mala retida no scanner.

## Exemplo real (demo)

`./bin/ara735 demo` executa a jornada de demonstração embutida (a mesma de `exemplo/jornada.json`):

```text
ARA 735 · Testes de Ponta a Ponta — jornada de demonstração
Jornada: Compra na Loja Exemplo (demonstração)
Placar: 10/11 passos passaram · 1 falhou · 0 pulado · score 91/100 — jornada interrompida (959 ms simulados)
  ✓  1. navegar   inicio                       chegou em "inicio" — título: Loja Exemplo — Início [246 ms]
  ✓  2. afirmar   titulo:Loja Exemplo — Início título confere: "Loja Exemplo — Início" [43 ms]
  ✓  3. clicar    Ver a mochila urbana         clicou em "Ver a mochila urbana" e navegou para "produto" [110 ms]
  ✓  4. afirmar   Em estoque                   texto "Em estoque" presente na página [25 ms]
  ✓  5. clicar    Comprar agora                clicou em "Comprar agora" e navegou para "checkout" [103 ms]
  ✓  6. preencher #nome                        preencheu "nome" (text) com "Maria Exemplo" [65 ms]
  ✓  7. preencher #email                       preencheu "email" (email) com "maria@exemplo.com.br" [66 ms]
  ✓  8. esperar   Confirmar pedido             "Confirmar pedido" já estava visível na página [136 ms]
  ✓  9. clicar    Confirmar pedido             clicou em "Confirmar pedido" e navegou para "confirmacao" [106 ms]
  ✓ 10. afirmar   Pedido confirmado            texto "Pedido confirmado" presente na página [32 ms]
  ✗ 11. afirmar   frete grátis                 texto "frete grátis" NÃO encontrado na página "confirmacao" [27 ms]
Página final: confirmacao
```

![gráfico da esteira](assets/grafico.svg)

## Como rodar (CLI)

Requer Rust/cargo (só biblioteca padrão, nenhuma crate externa). O lançador compila na primeira chamada.

```bash
./bin/ara735 demo                            # jornada determinística de exemplo
./bin/ara735 validar exemplo/jornada.json    # valida a sua jornada (exit 1 se algum passo falhar)
./bin/ara735 validar minha.json --json       # relatório em JSON (CI/scripts)
./bin/ara735 grafico assets/grafico.svg      # regenera o gráfico (determinístico)
./bin/ara735 serve                           # esteira interativa local
./bin/ara735 --version
```

## Interface web

`./bin/ara735 serve` abre a **esteira de bagagens do aeroporto** em <http://127.0.0.1:7350>: painel de voos com o placar, relógio do terminal, uma mala colorida por passo andando até o scanner (etiqueta ✓ liberada, ✗ retida, ↷ não embarcou), o manifesto da jornada passo a passo e o **balcão de check-in** para editar a jornada em JSON e despachar na hora.

API JSON (só localhost):

- `GET /api/health` → `{"ok":true,"agente":"ara735","nome":"Testes de Ponta a Ponta","porta":7350}`
- `GET /api/demo` → relatório da jornada de demonstração
- `POST /api/validar` com a jornada em JSON no corpo (`{"nome":...,"paginas":{...},"passos":[...]}`) → relatório completo passo a passo

## Testes

```bash
make test    # cargo test (máquina de estados, falhas/pulados, JSON, gráfico, servidor, CLI)
make check   # testes + gráfico byte a byte + demo
```

## Privacidade

Tudo roda localmente: sem rede externa, sem CDN, sem telemetria, sem dependências além da stdlib do Rust. O servidor escuta só em `127.0.0.1:7350` e links para fora da jornada são recusados. Ressalva honesta: é uma validação estática de jornada sobre o HTML declarado — ela pega fluxo quebrado, campo errado e texto que sumiu, mas **não substitui o teste no navegador real** (JavaScript, layout e rede de verdade só aparecem lá).

## Licença

MIT © 2026 allyxzs. Família ARA 7xx — Engenharia & Qualidade.
