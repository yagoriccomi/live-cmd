//! Terminal de administrador (ticket 071): regra de autorização no daemon, que não roda elevado.
//! Abrir exige autorização válida (código TOTP do PC, prazo `PRAZO_ADMIN`); o UAC só é chamado depois dela.
//! Vencida a autorização, entrada nova é recusada (o comando em andamento segue). Reiniciar o app revoga
//! e fecha os terminais de administrador. Relógio injetado (segundos Unix). O código nunca vai para log.

use crate::totp::{Autorizacao, Recusa, Segredo, Verificador, PRAZO_ADMIN};
use std::collections::HashSet;

type Sid = [u8; 16];

#[derive(Debug, PartialEq, Eq)]
pub enum Erro { SemSegundoFator, Codigo(Recusa), Uac(String) }

#[derive(Default)]
pub struct Admin { v: Verificador, a: Autorizacao, sids: HashSet<Sid> }

impl Admin {
    /// Abre um terminal de administrador. `codigo`: obrigatório se a autorização não estiver válida.
    /// `uac` só roda com autorização válida; devolve o id da sessão criada pelo ajudante elevado.
    pub fn abrir(&mut self, segredo: Option<&Segredo>, codigo: Option<&str>, agora: u64, uac: impl FnOnce() -> Result<Sid, String>) -> Result<Sid, Erro> {
        if !self.a.valida(agora) { self.autorizar(segredo, codigo.unwrap_or_default(), agora)?; }
        let sid = uac().map_err(Erro::Uac)?;
        self.sids.insert(sid);
        Ok(sid)
    }
    /// Desbloqueio (`admin_unlock`): confere o código e concede `PRAZO_ADMIN`. Devolve o fim (segundos Unix).
    pub fn autorizar(&mut self, segredo: Option<&Segredo>, codigo: &str, agora: u64) -> Result<u64, Erro> {
        let s = segredo.ok_or(Erro::SemSegundoFator)?;
        self.v.verifica(s, codigo, agora).map_err(Erro::Codigo)?;
        self.a.conceder(agora, PRAZO_ADMIN);
        Ok(agora + PRAZO_ADMIN)
    }
    /// Fim da autorização, se ainda vale.
    pub fn ate(&self, agora: u64) -> Option<u64> { self.a.ate(agora) }
    /// Entrada nesta sessão pode seguir? Sessão comum: sempre.
    pub fn entrada(&self, sid: &Sid, agora: u64) -> bool { !self.sids.contains(sid) || self.a.valida(agora) }
    pub fn e_admin(&self, sid: &Sid) -> bool { self.sids.contains(sid) }
    /// Reinício do app: revoga e devolve os terminais de administrador a fechar.
    pub fn reinicio(&mut self) -> Vec<Sid> { self.a.revogar(); self.sids.drain().collect() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::totp::codigo;

    const T: u64 = 1_800_000_000;
    fn seg() -> (Segredo, [u8; 20]) { let b = [7u8; 20]; (Segredo::de_bytes(b), b) }

    #[test]
    fn sem_codigo_recusa_antes_do_uac() {
        let (s, _) = seg();
        let mut a = Admin::default();
        let mut chamou = false;
        let r = a.abrir(Some(&s), Some("000000x"), T, || { chamou = true; Ok([1; 16]) });
        assert_eq!(r, Err(Erro::Codigo(Recusa::Invalido)));
        assert!(!chamou, "UAC chamado sem autorização");
        let r = a.abrir(None, None, T, || { chamou = true; Ok([1; 16]) });
        assert_eq!(r, Err(Erro::SemSegundoFator));
        assert!(!chamou);
    }

    #[test]
    fn codigo_valido_autoriza_e_entrada_vence_em_4h() {
        let (s, b) = seg();
        let mut a = Admin::default();
        let c = format!("{:06}", codigo(&b, T));
        let sid = a.abrir(Some(&s), Some(&c), T, || Ok([2; 16])).unwrap();
        assert!(a.e_admin(&sid));
        assert!(a.entrada(&sid, T + PRAZO_ADMIN - 1));
        assert!(!a.entrada(&sid, T + PRAZO_ADMIN), "entrada aceita depois de vencer");
        assert!(a.entrada(&[9; 16], T + PRAZO_ADMIN), "sessão comum não depende da autorização");
        // Dentro do prazo, segundo terminal abre sem código novo.
        assert!(a.abrir(Some(&s), None, T + 60, || Ok([3; 16])).is_ok());
        // Vencida, pede código de novo.
        assert!(a.abrir(Some(&s), None, T + PRAZO_ADMIN, || Ok([4; 16])).is_err());
    }

    #[test]
    fn reinicio_revoga_e_fecha_os_de_administrador() {
        let (s, b) = seg();
        let mut a = Admin::default();
        let c = format!("{:06}", codigo(&b, T));
        let sid = a.abrir(Some(&s), Some(&c), T, || Ok([5; 16])).unwrap();
        assert_eq!(a.reinicio(), vec![sid]);
        assert!(!a.e_admin(&sid));
        let mut chamou = false;
        assert!(a.abrir(Some(&s), None, T + 1, || { chamou = true; Ok([6; 16]) }).is_err());
        assert!(!chamou, "reinício manteve a autorização");
    }
}
