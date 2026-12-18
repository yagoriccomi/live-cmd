//! Controle externo por agente (ticket 070; SPEC-controle-externo-app-ativo).
//! Chave "aceitar agente" (§4.5): persistida em `agent.json` na pasta de dados; ligada vale 12 h, renovadas ao ligar de novo.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const ARQUIVO: &str = "agent.json";
/// Prazo da chave ligada no próprio PC.
pub const PRAZO_MS: u64 = 12 * 3600 * 1000;

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Chave { pub on: bool, pub until_ms: u64 }
impl Chave {
    /// Arquivo ausente ou ilegível: desligada.
    pub fn carregar(dir: &Path) -> Chave {
        std::fs::read(dir.join(ARQUIVO)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }
    pub fn gravar(dir: &Path, on: bool, agora_ms: u64) -> Result<Chave, String> {
        let c = Chave { on, until_ms: if on { agora_ms + PRAZO_MS } else { 0 } };
        std::fs::create_dir_all(dir).map_err(|_| "IO_ERROR")?;
        std::fs::write(dir.join(ARQUIVO), serde_json::to_vec(&c).unwrap()).map_err(|_| "IO_ERROR")?;
        Ok(c)
    }
    pub fn aceita(&self, agora_ms: u64) -> bool { self.on && agora_ms < self.until_ms }
}

static DIR: Mutex<Option<PathBuf>> = Mutex::new(None);
/// Pasta de dados do daemon (o termd chama no início; testes apontam para uma pasta temporária).
pub fn init(dir: PathBuf) { *DIR.lock().unwrap() = Some(dir); }
pub(crate) fn dir() -> PathBuf {
    DIR.lock().unwrap().clone().or_else(|| crate::default_data_dir().ok()).unwrap_or_else(std::env::temp_dir)
}
pub(crate) fn now_ms() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chave_desligada_por_padrao_e_expira_em_12h() {
        let dir = std::env::temp_dir().join(format!("live-cmd-agente-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(!Chave::carregar(&dir).aceita(0));
        Chave::gravar(&dir, true, 1000).unwrap();
        let c = Chave::carregar(&dir);
        assert!(c.aceita(1000 + PRAZO_MS - 1));
        assert!(!c.aceita(1000 + PRAZO_MS));
        Chave::gravar(&dir, false, 2000).unwrap();
        assert!(!Chave::carregar(&dir).aceita(2000));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
