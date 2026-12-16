//! Windows Credential Manager only. No plaintext Rust refresh-token file.
#[cfg(windows)]
fn entry(id: &str) -> Result<keyring::Entry, String> {
    keyring::Entry::new("GMetrics Desk Rust", id)
        .map_err(|_| "Windows kimlik deposu açılamadı".into())
}
pub fn available() -> bool {
    cfg!(windows)
}
#[cfg(windows)]
pub fn read(id: &str) -> Result<Option<String>, String> {
    match entry(id)?.get_password() {
        Ok(s) => Ok(Some(s)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(_) => Err("Windows kayıtlı oturumu okunamadı".into()),
    }
}
#[cfg(windows)]
pub fn store(id: &str, refresh: &str) -> Result<(), String> {
    entry(id)?
        .set_password(refresh)
        .map_err(|_| "Oturum Windows kimlik deposuna kaydedilemedi".into())
}
#[cfg(windows)]
pub fn forget(id: &str) -> Result<(), String> {
    match entry(id)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(_) => Err("Windows kayıtlı oturumu silinemedi".into()),
    }
}
#[cfg(not(windows))]
pub fn read(_: &str) -> Result<Option<String>, String> {
    Ok(None)
}
#[cfg(not(windows))]
pub fn store(_: &str, _: &str) -> Result<(), String> {
    Err("Kalıcı oturum yalnız Windows'ta desteklenir".into())
}
#[cfg(not(windows))]
pub fn forget(_: &str) -> Result<(), String> {
    Err("Kalıcı oturum yalnız Windows'ta desteklenir".into())
}
