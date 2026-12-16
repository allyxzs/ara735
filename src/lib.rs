//! ARA 735 · Testes de Ponta a Ponta — jornadas completas do usuário
//! validadas passo a passo, 100% local.
//!
//! Máquina de estados própria (só stdlib) que executa passos
//! navegar/clicar/preencher/esperar/afirmar sobre páginas HTML locais
//! declaradas na jornada em JSON. Nenhuma crate externa, nenhuma rede
//! (o servidor escuta apenas em 127.0.0.1:7350).

pub mod exemplo;
pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod web;
