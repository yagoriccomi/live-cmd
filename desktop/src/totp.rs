//! Segundo fator por app autenticador (ticket 070, fatia 6; SPEC-controle-externo-app-ativo §4).
//! TOTP RFC 6238: SHA-1, 6 dígitos, passo de 30 s. Segredo de 160 bits por PC, cifrado com DPAPI do usuário.
//! O segredo nunca vai para log: `Segredo` não implementa `Debug`. Tempos em segundos Unix, injetados.

use hmac::{Hmac, Mac};
use std::path::Path;

const PASSO: u64 = 30;
const ARQUIVO: &str = "totp.bin";
const JANELA_ERROS: u64 = 600;
const MAX_ERROS: usize = 5;
const BLOQUEIO: u64 = 600;
/// Prazo da autorização do terminal de administrador no próprio PC (ticket 071).
pub const PRAZO_ADMIN: u64 = 4 * 3600;

/// Código de 6 dígitos para o instante `t`.
pub fn codigo(segredo: &[u8], t: u64) -> u32 { codigo_passo(segredo, t / PASSO) }

fn codigo_passo(segredo: &[u8], passo: u64) -> u32 {
    let mut mac = Hmac::<sha1::Sha1>::new_from_slice(segredo).expect("HMAC aceita qualquer tamanho");
    mac.update(&passo.to_be_bytes());
    let h = mac.finalize().into_bytes();
    let o = (h[19] & 0x0f) as usize;
    (u32::from_be_bytes([h[o], h[o + 1], h[o + 2], h[o + 3]]) & 0x7fff_ffff) % 1_000_000
}

/// Base32 RFC 4648 sem padding.
fn base32(dados: &[u8]) -> String {
    const ALFA: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let (mut s, mut buf, mut bits) = (String::new(), 0u32, 0);
    for &b in dados {
        buf = (buf << 8) | b as u32;
        bits += 8;
        while bits >= 5 { bits -= 5; s.push(ALFA[((buf >> bits) & 31) as usize] as char); }
    }
    if bits > 0 { s.push(ALFA[((buf << (5 - bits)) & 31) as usize] as char); }
    s
}

/// Segredo TOTP do PC (160 bits).
pub struct Segredo([u8; 20]);

impl Segredo {
    #[cfg(test)]
    pub(crate) fn de_bytes(b: [u8; 20]) -> Self { Self(b) }
    pub fn gerar() -> Result<Self, String> {
        let mut b = [0u8; 20];
        getrandom::getrandom(&mut b).map_err(|_| "RANDOM".to_string())?;
        Ok(Self(b))
    }
    /// URI para o QR do app autenticador. Mostrar uma vez, ao ligar o recurso.
    pub fn uri(&self, nome_pc: &str) -> String {
        let nome: String = nome_pc.bytes().map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        }).collect();
        format!("otpauth://totp/Live%20CMD:{nome}?secret={}&issuer=Live%20CMD", base32(&self.0))
    }
    /// Grava em `dir/totp.bin`, cifrado com DPAPI do usuário.
    pub fn salvar(&self, dir: &Path) -> Result<(), String> {
        let cifrado = crate::dpapi(&self.0, true).ok_or("DPAPI")?;
        std::fs::create_dir_all(dir).map_err(|_| "IO_ERROR")?;
        let tmp = dir.join(format!("{ARQUIVO}.tmp"));
        std::fs::write(&tmp, cifrado).map_err(|_| "IO_ERROR")?;
        std::fs::rename(&tmp, dir.join(ARQUIVO)).map_err(|_| "IO_ERROR".into())
    }
    /// `Ok(None)` se o recurso nunca foi ligado neste PC.
    pub fn carregar(dir: &Path) -> Result<Option<Self>, String> {
        let Ok(c) = std::fs::read(dir.join(ARQUIVO)) else { return Ok(None) };
        let b: [u8; 20] = crate::dpapi(&c, false).ok_or("DPAPI")?.try_into().map_err(|_| "TOTP_CORROMPIDO")?;
        Ok(Some(Self(b)))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Recusa { Bloqueado, Invalido, Reusado }

/// Conferência com anti-replay e bloqueio por tentativas. Estado só em memória.
#[derive(Default)]
pub struct Verificador { ultimo_passo: Option<u64>, erros: Vec<u64>, bloqueado_ate: u64 }

impl Verificador {
    /// Aceita o passo atual e o anterior, cada um uma vez só.
    // ponytail: bloqueio e último passo somem ao reiniciar; persistir se reinício virar via de força bruta.
    pub fn verifica(&mut self, s: &Segredo, digitado: &str, agora: u64) -> Result<(), Recusa> {
        if agora < self.bloqueado_ate { return Err(Recusa::Bloqueado); }
        let d = digitado.trim().as_bytes();
        let atual = agora / PASSO;
        let mut aceito = None;
        for p in [atual.saturating_sub(1), atual] {
            let esperado = format!("{:06}", codigo_passo(&s.0, p));
            if iguais(d, esperado.as_bytes()) { aceito = Some(p); }
        }
        match aceito {
            Some(p) if self.ultimo_passo.is_some_and(|u| p <= u) => Err(Recusa::Reusado),
            Some(p) => { self.ultimo_passo = Some(p); self.erros.clear(); Ok(()) }
            None => {
                self.erros.retain(|&t| agora.saturating_sub(t) < JANELA_ERROS);
                self.erros.push(agora);
                if self.erros.len() >= MAX_ERROS { self.bloqueado_ate = agora + BLOQUEIO; self.erros.clear(); }
                Err(Recusa::Invalido)
            }
        }
    }
}

/// Comparação em tempo constante (para entradas de mesmo tamanho).
fn iguais(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// Autorização local em memória; reiniciar o processo a apaga.
#[derive(Default)]
pub struct Autorizacao { ate: Option<u64> }

impl Autorizacao {
    pub fn conceder(&mut self, agora: u64, prazo: u64) { self.ate = Some(agora + prazo); }
    pub fn valida(&self, agora: u64) -> bool { self.ate.is_some_and(|a| agora < a) }
    pub fn revogar(&mut self) { self.ate = None; }
    pub fn ate(&self, agora: u64) -> Option<u64> { self.ate.filter(|_| self.valida(agora)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    const RFC: &[u8] = b"12345678901234567890";
    fn seg() -> Segredo { Segredo(RFC.try_into().unwrap()) }
    fn cod(t: u64) -> String { format!("{:06}", codigo(RFC, t)) }

    #[test]
    fn vetores_rfc6238_sha1() {
        for (t, c) in [(59, 287082), (1111111109, 81804), (1111111111, 50471), (1234567890, 5924), (2000000000, 279037)] {
            assert_eq!(codigo(RFC, t), c, "t={t}");
        }
    }

    #[test]
    fn base32_e_uri() {
        assert_eq!(base32(b"foobar"), "MZXW6YTBOI");
        assert_eq!(seg().uri("PC Sala"), "otpauth://totp/Live%20CMD:PC%20Sala?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&issuer=Live%20CMD");
    }

    #[test]
    fn codigo_reusado_recusado() {
        let mut v = Verificador::default();
        let t = 1_000_000_020;
        assert_eq!(v.verifica(&seg(), &cod(t), t), Ok(()));
        assert_eq!(v.verifica(&seg(), &cod(t), t + 5), Err(Recusa::Reusado));
    }

    #[test]
    fn passo_anterior_aceito_uma_vez() {
        let mut v = Verificador::default();
        let t = 1_000_000_020;
        let anterior = cod(t - PASSO);
        assert_eq!(v.verifica(&seg(), &anterior, t), Ok(()));
        assert_eq!(v.verifica(&seg(), &anterior, t), Err(Recusa::Reusado));
        assert_eq!(v.verifica(&seg(), &cod(t), t), Ok(()));
        assert_eq!(v.verifica(&seg(), &cod(t - 2 * PASSO), t), Err(Recusa::Invalido));
    }

    #[test]
    fn bloqueio_apos_5_erros_e_liberacao() {
        let mut v = Verificador::default();
        let t = 1_000_000_020;
        for i in 0..5 { assert_eq!(v.verifica(&seg(), "000000x", t + i), Err(Recusa::Invalido)); }
        assert_eq!(v.verifica(&seg(), &cod(t + 10), t + 10), Err(Recusa::Bloqueado));
        let depois = t + 4 + BLOQUEIO;
        assert_eq!(v.verifica(&seg(), &cod(depois), depois), Ok(()));
    }

    #[test]
    fn erros_espalhados_alem_de_10_min_nao_bloqueiam() {
        let mut v = Verificador::default();
        for i in 0..6 { let _ = v.verifica(&seg(), "x", 1_000_000_000 + i * 200); }
        let t = 1_000_002_000;
        assert_eq!(v.verifica(&seg(), &cod(t), t), Ok(()));
    }

    #[test]
    fn autorizacao_vence() {
        let mut a = Autorizacao::default();
        assert!(!a.valida(100));
        a.conceder(100, PRAZO_ADMIN);
        assert!(a.valida(100 + PRAZO_ADMIN - 1));
        assert!(!a.valida(100 + PRAZO_ADMIN));
        a.revogar();
        assert!(!a.valida(101));
    }

    #[cfg(windows)]
    #[test]
    fn dpapi_ida_e_volta() {
        let dir = std::env::temp_dir().join(format!("livecmd-totp-{}", std::process::id()));
        assert!(Segredo::carregar(&dir).unwrap().is_none());
        let s = Segredo::gerar().unwrap();
        s.salvar(&dir).unwrap();
        assert_ne!(std::fs::read(dir.join(ARQUIVO)).unwrap(), s.0.to_vec());
        assert!(Segredo::carregar(&dir).unwrap().unwrap().0 == s.0);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
