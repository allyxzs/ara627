//! ARA 627 · Espelho de Sites — cópias navegáveis de páginas, 100% locais.
//!
//! Analisa HTML, reescreve links internos para os nomes locais do espelho,
//! grava manifesto com SHA-256 de cada cópia e verifica o reflexo depois.
//! Só stdlib: nenhuma crate externa. Rede apenas quando o usuário indica
//! uma URL http:// explicitamente no comando `espelhar --url`.

pub mod exemplo;
pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod web;
