//! Terminal de administrador (ticket 071): autorização no daemon e cadastro do autenticador (TOTP).
//! O segredo nunca vai para log nem para mensagem de erro; só sai na resposta de `totp_begin`, para a tela.
use std::sync::Mutex;

use live_cmd_echo::totp::{Recusa, Segredo, Verificador};
use serde_json::{Value, json};
use tauri::{AppHandle, State};

use crate::term::{LOCAL, client};
use crate::App;

/// Segredo pendente (gerado e ainda não confirmado) e o verificador do segredo atual (anti-replay, bloqueio).
#[derive(Default)]
pub struct Totp { pendente: Mutex<Option<Segredo>>, atual: Mutex<Verificador> }

fn agora() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()) }

/// Autorização de administrador só vale para este PC: em outro PC o código é pedido pelo daemon de lá.
pub(crate) fn so_local(conn: &str) -> Result<(), String> {
    if conn == LOCAL { Ok(()) } else { Err("ADMIN_LOCAL_ONLY".into()) }
}

fn recusa(r: Recusa) -> String {
    match r { Recusa::Invalido => "CODE_INVALID", Recusa::Reusado => "CODE_REUSED", Recusa::Bloqueado => "CODE_BLOCKED" }.into()
}

/// Segredo em base32 tirado do URI (`secret=...`), para digitar no celular.
fn base32_do_uri(uri: &str) -> String {
    uri.split("secret=").nth(1).and_then(|s| s.split('&').next()).unwrap_or_default().to_owned()
}

#[tauri::command(async)]
pub fn term_admin_unlock(app: AppHandle, conn: String, code: String) -> Result<Value, String> {
    so_local(&conn)?;
    client(&app, &conn)?.request(json!({ "type": "admin_unlock", "code": code }))
}

#[tauri::command(async)]
pub fn term_admin_status(app: AppHandle, conn: String) -> Result<Value, String> {
    so_local(&conn)?;
    client(&app, &conn)?.request(json!({ "type": "admin_status" }))
}

#[tauri::command]
pub fn totp_status(app: State<App>) -> Result<Value, String> {
    Ok(json!({ "configured": Segredo::carregar(&app.data_dir)?.is_some() }))
}

/// Gera um segredo pendente (só em memória) e devolve o URI, o segredo em texto e o QR.
#[tauri::command]
pub fn totp_begin(t: State<Totp>) -> Result<Value, String> {
    let s = Segredo::gerar()?;
    let uri = s.uri(&std::env::var("COMPUTERNAME").unwrap_or_else(|_| "PC".into()));
    let r = json!({ "uri": uri, "secret": base32_do_uri(&uri), "qr_svg": crate::qr_svg_data_url(&uri)? });
    *t.pendente.lock().unwrap() = Some(s);
    Ok(r)
}

/// Grava o pendente se `code` bater com ele. Já havendo segredo, exige `old_code` válido do atual:
/// sem isso qualquer um neste PC trocaria o segredo e passaria pelo segundo fator.
#[tauri::command]
pub fn totp_confirm(app: State<App>, t: State<Totp>, code: String, old_code: Option<String>) -> Result<Value, String> {
    let now = agora();
    if let Some(atual) = Segredo::carregar(&app.data_dir)? {
        let old = old_code.ok_or("OLD_CODE_REQUIRED")?;
        t.atual.lock().unwrap().verifica(&atual, &old, now).map_err(recusa)?;
    }
    let mut p = t.pendente.lock().unwrap();
    let s = p.as_ref().ok_or("NOT_FOUND")?;
    Verificador::default().verifica(s, &code, now).map_err(recusa)?;
    s.salvar(&app.data_dir)?;
    *p = None;
    Ok(json!({ "configured": true }))
}

/// Modo `--totp-reset` (processo elevado): apaga o `totp.bin` da pasta de dados e sai. Código de saída 0 = apagado.
pub fn reset_mode() -> i32 {
    let Ok(dir) = crate::settings::data_dir() else { return 2 };
    match std::fs::remove_file(dir.join("totp.bin")) {
        Ok(()) => 0,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => 0,
        Err(_) => 1,
    }
}

/// "Perdi o celular": relança o exe com `runas` e `--totp-reset`, espera e confere que o segredo sumiu.
/// Depois disso `totp_confirm` aceita cadastrar sem `old_code` (não há segredo atual).
#[tauri::command(async)]
pub fn totp_reset(app: State<'_, App>) -> Result<Value, String> {
    use windows::Win32::Foundation::{CloseHandle, ERROR_CANCELLED};
    use windows::Win32::System::Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject};
    use windows::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
    use windows::core::{HSTRING, w};
    let exe = HSTRING::from(std::env::current_exe().map_err(|_| "IO_ERROR")?.as_os_str());
    let mut i = SHELLEXECUTEINFOW { cbSize: size_of::<SHELLEXECUTEINFOW>() as u32, fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"), lpFile: windows::core::PCWSTR(exe.as_ptr()), lpParameters: w!("--totp-reset"), nShow: 0, ..Default::default() };
    if let Err(e) = unsafe { ShellExecuteExW(&mut i) } {
        return Err(if e.code() == ERROR_CANCELLED.to_hresult() { "UAC_DENIED" } else { "UAC_FAILED" }.into());
    }
    let mut code = 1u32;
    unsafe { WaitForSingleObject(i.hProcess, INFINITE); let _ = GetExitCodeProcess(i.hProcess, &mut code); let _ = CloseHandle(i.hProcess); }
    if code != 0 || app.data_dir.join("totp.bin").exists() { return Err("RESET_FAILED".into()); }
    Ok(json!({ "configured": false }))
}

/// Aviso 045 item 1: UAC mudo (`ConsentPromptBehaviorAdmin` = 0 ou `EnableLUA` = 0). Só lê.
#[tauri::command]
pub fn uac_silent() -> bool {
    use windows::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RegGetValueW};
    use windows::core::{HSTRING, w};
    let key = HSTRING::from(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System");
    let get = |name| { let mut v = 0u32; let mut n = 4u32;
        unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, &key, name, RRF_RT_REG_DWORD, None, Some(&mut v as *mut u32 as _), Some(&mut n)) }.is_ok().then_some(v) };
    get(w!("ConsentPromptBehaviorAdmin")) == Some(0) || get(w!("EnableLUA")) == Some(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_so_no_proprio_pc() {
        assert!(so_local(LOCAL).is_ok());
        assert_eq!(so_local("pc-1"), Err("ADMIN_LOCAL_ONLY".into()));
    }

    #[test]
    fn segredo_em_texto_vem_do_uri() {
        assert_eq!(base32_do_uri("otpauth://totp/Live%20CMD:PC?secret=ABC234&issuer=Live%20CMD"), "ABC234");
    }
}
