//! Installed-app OAuth. Optional Windows Credential Manager storage; Python token is never written.
use crate::{
    google::SCOPES,
    request_control::{Control, REQUEST_TIMEOUT_SECS},
};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use rand::{rngs::OsRng, RngCore};
use reqwest::blocking::Client;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    time::{Duration, Instant},
};
use url::Url;

const AUTH: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const TOKEN: &str = "https://oauth2.googleapis.com/token";
#[derive(Deserialize)]
struct Installed {
    client_id: String,
    client_secret: String,
}
#[derive(Deserialize)]
struct SecretFile {
    installed: Installed,
}
#[derive(Deserialize)]
struct OldToken {
    client_id: String,
    refresh_token: String,
    #[serde(default)]
    scopes: Vec<String>,
}
#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    refresh_token: Option<String>,
    expires_in: Option<u64>,
    scope: Option<String>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionOrigin {
    Browser,
    WindowsVault,
    Python,
}
impl SessionOrigin {
    pub fn label(self) -> &'static str {
        match self {
            Self::Browser => "Yeni tarayıcı girişi",
            Self::WindowsVault => "Windows kasasından",
            Self::Python => "Python oturumundan",
        }
    }
}
pub struct Session {
    config: Installed,
    access: String,
    refresh: Option<String>,
    expires: Instant,
    remember: bool,
    origin: SessionOrigin,
    granted: Option<Vec<String>>,
    vault_dirty: bool,
    vault_attempts: u8,
    warnings: Vec<String>,
}
fn random() -> String {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}
fn sufficient<'a>(scopes: impl Iterator<Item = &'a str>) -> bool {
    let scopes: Vec<_> = scopes.collect();
    SCOPES.iter().all(|s| scopes.contains(s))
}
fn exchange(http: &Client, form: &[(&str, &str)]) -> Result<TokenResponse, String> {
    let resp = http
        .post(TOKEN)
        .form(form)
        .send()
        .map_err(|_| "Google OAuth bağlantısı başarısız".to_owned())?;
    if !resp.status().is_success() {
        return Err(format!(
            "Google OAuth isteği reddedildi (HTTP {})",
            resp.status().as_u16()
        ));
    }
    let t: TokenResponse = resp
        .json()
        .map_err(|_| "Google OAuth yanıtı geçersiz".to_owned())?;
    if t.access_token.is_empty() {
        return Err("Google erişim anahtarı boş".into());
    }
    if let Some(s) = &t.scope {
        if !SCOPES
            .iter()
            .any(|scope| s.split_whitespace().any(|value| value == *scope))
        {
            return Err("İstenen salt okunur Google izinlerinden hiçbiri verilmedi".into());
        }
    }
    Ok(t)
}
fn refresh(http: &Client, c: &Installed, r: &str) -> Result<TokenResponse, String> {
    exchange(
        http,
        &[
            ("grant_type", "refresh_token"),
            ("client_id", &c.client_id),
            ("client_secret", &c.client_secret),
            ("refresh_token", r),
        ],
    )
}
impl Session {
    fn new(
        config: Installed,
        t: TokenResponse,
        old: Option<String>,
        origin: SessionOrigin,
    ) -> Self {
        Self {
            config,
            access: t.access_token,
            refresh: t.refresh_token.or(old),
            expires: Instant::now()
                + Duration::from_secs(t.expires_in.unwrap_or(3600).min(86400).saturating_sub(60)),
            remember: false,
            origin,
            granted: t
                .scope
                .map(|s| s.split_whitespace().map(str::to_owned).collect()),
            vault_dirty: false,
            vault_attempts: 0,
            warnings: Vec::new(),
        }
    }
    pub fn origin(&self) -> SessionOrigin {
        self.origin
    }
    pub fn scope_allowed(&self, scope: &str) -> bool {
        // A refresh response may omit scope. Unknown grants are checked by the service itself.
        self.granted
            .as_ref()
            .is_none_or(|scopes| scopes.iter().any(|s| s == scope))
    }
    pub fn require_scope(&self, scope: &str) -> Result<(), String> {
        if self.scope_allowed(scope) {
            Ok(())
        } else {
            Err("Bu Google hizmetinin salt okunur izni verilmedi veya geri alındı".into())
        }
    }
    pub fn invalidate(&mut self) {
        self.expires = Instant::now();
    }
    pub fn take_warnings(&mut self) -> Vec<String> {
        std::mem::take(&mut self.warnings)
    }
    pub fn token(&mut self, http: &Client) -> Result<&str, String> {
        self.token_with(
            |config, old| refresh(http, config, old),
            crate::credential::store,
        )
    }
    fn token_with(
        &mut self,
        mut refresh_token: impl FnMut(&Installed, &str) -> Result<TokenResponse, String>,
        mut store: impl FnMut(&str, &str) -> Result<(), String>,
    ) -> Result<&str, String> {
        if Instant::now() >= self.expires {
            let old = self
                .refresh
                .as_deref()
                .ok_or("Oturum süresi doldu. Yeniden bağlanın.")?;
            let t = refresh_token(&self.config, old)?;
            self.access = t.access_token;
            self.expires = Instant::now()
                + Duration::from_secs(t.expires_in.unwrap_or(3600).min(86400).saturating_sub(60));
            if let Some(s) = t.scope {
                self.granted = Some(s.split_whitespace().map(str::to_owned).collect());
            }
            if let Some(new) = t.refresh_token.filter(|s| !s.is_empty()) {
                self.refresh = Some(new);
                self.vault_dirty = self.remember;
                self.vault_attempts = 0;
            }
        }
        // A persistence failure cannot invalidate the usable access token.
        // One immediate write and one retry on a subsequent token request.
        if self.vault_dirty && self.vault_attempts < 2 {
            self.vault_attempts += 1;
            if let Some(r) = self.refresh.as_deref() {
                if store(&self.config.client_id, r).is_ok() {
                    self.vault_dirty = false;
                    if self.vault_attempts > 1 {
                        self.warnings
                            .push("Windows oturum kaydı yeniden yazıldı.".into());
                    }
                } else {
                    self.warnings.push(if self.vault_attempts == 1 {
                        "Windows oturum kaydı yazılamadı; mevcut giriş kullanılabilir. Bir kez yeniden denenecek.".into()
                    } else {
                        "Windows oturum kaydı güncellenemedi. Eski kayıt geçersiz olabilir; uygulamayı yeniden açınca yeni tarayıcı girişi gerekebilir.".into()
                    });
                }
            }
        }
        Ok(&self.access)
    }
}
pub fn http_client() -> Result<Client, String> {
    Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECS))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| "HTTP istemcisi başlatılamadı".into())
}
fn load_config(secret: &Path) -> Result<Installed, String> {
    let data =
        fs::read(secret).map_err(|_| "client_secret.json bulunamadı veya okunamadı".to_owned())?;
    let config = serde_json::from_slice::<SecretFile>(&data)
        .map_err(|_| "Masaüstü OAuth istemci JSON dosyası gerekli".to_owned())?
        .installed;
    if config.client_id.is_empty() || config.client_secret.is_empty() {
        return Err("OAuth istemci bilgisi eksik".into());
    }
    Ok(config)
}
pub fn forget(secret: &Path) -> Result<(), String> {
    crate::credential::forget(&load_config(secret)?.client_id)
}
fn remembered(
    mut session: Session,
    remember: bool,
    mut warnings: Vec<String>,
) -> (Session, Vec<String>) {
    if let Some(scopes) = &session.granted {
        if !sufficient(scopes.iter().map(String::as_str)) {
            warnings.push("Yalnız izin verilen Google hizmetleri kullanılabilir; eksik izinler için yeni tarayıcı girişi yapın.".into());
        }
    }
    if remember && crate::credential::available() {
        if let Some(r) = session.refresh.as_deref() {
            match crate::credential::store(&session.config.client_id, r) {
                Ok(()) => session.remember = true,
                Err(e) => warnings.push(e),
            }
        } else {
            warnings.push("Google yenileme anahtarı vermedi; oturum hatırlanamayacak".into());
        }
    }
    (session, warnings)
}
pub fn connect(
    http: &Client,
    secret: &Path,
    old_token: Option<&Path>,
    remember: bool,
    fresh: bool,
    control: &Control,
) -> Result<(Session, Vec<String>), String> {
    control.check()?;
    let config = load_config(secret)?;
    let mut warnings = vec![];
    if !fresh && remember && crate::credential::available() {
        match crate::credential::read(&config.client_id) {
            Ok(Some(r)) => {
                if let Ok(t) = refresh(http, &config, &r) {
                    control.check()?;
                    return Ok(remembered(
                        Session::new(config, t, Some(r), SessionOrigin::WindowsVault),
                        true,
                        warnings,
                    ));
                }
            }
            Ok(None) => {}
            Err(e) => warnings.push(e),
        }
    }
    control.check()?;
    if let Some(old) = old_token
        .filter(|_| !fresh)
        .and_then(|p| fs::read(p).ok())
        .and_then(|b| serde_json::from_slice::<OldToken>(&b).ok())
    {
        if old.client_id == config.client_id
            && !old.refresh_token.is_empty()
            && old.scopes.iter().any(|s| SCOPES.contains(&s.as_str()))
        {
            if let Ok(t) = refresh(http, &config, &old.refresh_token) {
                control.check()?;
                return Ok(remembered(
                    {
                        let mut session =
                            Session::new(config, t, Some(old.refresh_token), SessionOrigin::Python);
                        if session.granted.is_none() {
                            session.granted = Some(old.scopes);
                        }
                        session
                    },
                    remember,
                    warnings,
                ));
            }
        }
    }
    control.check()?;
    let listener = TcpListener::bind(("127.0.0.1", 0))
        .map_err(|_| "Yerel OAuth bağlantı noktası açılamadı")?;
    listener
        .set_nonblocking(true)
        .map_err(|_| "Yerel OAuth dinleyicisi başlatılamadı")?;
    let port = listener
        .local_addr()
        .map_err(|_| "OAuth adresi alınamadı")?
        .port();
    let redirect = format!("http://127.0.0.1:{port}/");
    let state = random();
    let verifier = random();
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let mut auth = Url::parse(AUTH).map_err(|_| "OAuth adresi geçersiz")?;
    auth.query_pairs_mut()
        .append_pair("client_id", &config.client_id)
        .append_pair("redirect_uri", &redirect)
        .append_pair("response_type", "code")
        .append_pair("scope", &SCOPES.join(" "))
        .append_pair("state", &state)
        .append_pair("code_challenge", &challenge)
        .append_pair("code_challenge_method", "S256")
        .append_pair("access_type", "offline")
        .append_pair(
            "prompt",
            if fresh {
                "select_account consent"
            } else {
                "consent"
            },
        );
    open::that(auth.as_str()).map_err(|_| "Varsayılan tarayıcı açılamadı")?;
    let deadline = Instant::now() + Duration::from_secs(180);
    let code = loop {
        control.check()?;
        if Instant::now() >= deadline {
            return Err("Google girişi zaman aşımına uğradı".into());
        }
        match listener.accept() {
            Ok((mut stream, _)) => match callback(&mut stream, &redirect, &state) {
                Ok(Some(code)) => break code,
                Ok(None) => continue,
                Err(e) => return Err(e),
            },
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(50))
            }
            Err(_) => return Err("OAuth geri dönüş bağlantısı başarısız".into()),
        }
    };
    control.check()?;
    let t = exchange(
        http,
        &[
            ("grant_type", "authorization_code"),
            ("client_id", &config.client_id),
            ("client_secret", &config.client_secret),
            ("code", &code),
            ("redirect_uri", &redirect),
            ("code_verifier", &verifier),
        ],
    )?;
    control.check()?;
    Ok(remembered(
        Session::new(config, t, None, SessionOrigin::Browser),
        remember,
        warnings,
    ))
}
fn reply(s: &mut TcpStream, ok: bool) {
    let body = if ok {
        "GMetrics Desk: Browser response received. Return to the app."
    } else {
        "GMetrics Desk: Invalid or denied response."
    };
    let status = if ok { "200 OK" } else { "400 Bad Request" };
    let _=write!(s,"HTTP/1.1 {status}\r\nContent-Type: text/plain; charset=utf-8\r\nCache-Control: no-store\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",body.len());
}
fn parse_callback(target: &str, redirect: &str, state: &str) -> Result<Option<String>, String> {
    if !target.starts_with("/?") {
        return Ok(None);
    }
    let url = Url::parse(&format!("{redirect}{}", target.trim_start_matches('/')))
        .map_err(|_| "OAuth geri dönüşü geçersiz")?;
    let pairs: Vec<_> = url.query_pairs().collect();
    let get = |name: &str| {
        let values: Vec<_> = pairs
            .iter()
            .filter(|(k, _)| k == name)
            .map(|(_, v)| v.as_ref())
            .collect();
        if values.len() == 1 {
            Some(values[0])
        } else {
            None
        }
    };
    if get("state") != Some(state) {
        return Ok(None);
    }
    if pairs.iter().any(|(key, _)| key == "error") {
        return Err("Google giriş izni verilmedi".into());
    }
    get("code")
        .filter(|c| !c.is_empty())
        .map(|c| Some(c.to_owned()))
        .ok_or_else(|| "Google yetkilendirme kodu eksik".into())
}
fn callback(s: &mut TcpStream, redirect: &str, state: &str) -> Result<Option<String>, String> {
    s.set_nonblocking(false)
        .and_then(|()| s.set_read_timeout(Some(Duration::from_secs(2))))
        .and_then(|()| s.set_write_timeout(Some(Duration::from_secs(2))))
        .map_err(|_| "OAuth geri dönüş bağlantısı yapılandırılamadı")?;
    let mut request = Vec::new();
    let mut buf = [0u8; 1024];
    let deadline = Instant::now() + Duration::from_secs(3);
    while request.len() < 8192 && Instant::now() < deadline {
        match s.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                request.extend_from_slice(&buf[..n]);
                if request.windows(2).any(|w| w == b"\r\n") {
                    break;
                }
            }
        }
    }
    let line = std::str::from_utf8(&request)
        .ok()
        .and_then(|s| s.lines().next())
        .unwrap_or("");
    let mut parts = line.split_whitespace();
    if parts.next() != Some("GET") {
        reply(s, false);
        return Ok(None);
    }
    let result = parse_callback(parts.next().unwrap_or(""), redirect, state);
    reply(s, matches!(&result, Ok(Some(_))));
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn callback_state() {
        let r = "http://127.0.0.1:4321/";
        assert_eq!(
            parse_callback("/?code=abc&state=x", r, "x").unwrap(),
            Some("abc".into())
        );
        assert_eq!(parse_callback("/?code=abc&state=y", r, "x").unwrap(), None);
        assert_eq!(
            parse_callback("/?code=abc&state=x&state=x", r, "x").unwrap(),
            None
        );
        assert!(parse_callback("/?error=access_denied&state=x", r, "x").is_err());
        assert!(parse_callback("/?error=denied&error=denied&code=abc&state=x", r, "x").is_err());
    }
    #[test]
    fn scopes() {
        assert!(sufficient(SCOPES.iter().copied()));
        assert!(!sufficient(SCOPES[..2].iter().copied()));
    }
}

#[cfg(test)]
mod partial_grant_tests {
    use super::*;
    #[test]
    fn single_service_grant_does_not_claim_other_permissions() {
        let config = Installed {
            client_id: "fixture".into(),
            client_secret: "fixture".into(),
        };
        let response = TokenResponse {
            access_token: "fixture".into(),
            refresh_token: None,
            expires_in: Some(3600),
            scope: Some(SCOPES[1].into()),
        };
        let session = Session::new(config, response, None, SessionOrigin::Browser);
        assert!(session.scope_allowed(SCOPES[1]));
        assert!(!session.scope_allowed(SCOPES[0]));
        assert!(!session.scope_allowed(SCOPES[2]));
    }
}

#[cfg(test)]
mod refresh_vault_regressions {
    use super::*;
    #[test]
    fn failed_vault_write_keeps_access_and_limits_retries() {
        let config = Installed {
            client_id: "fixture".into(),
            client_secret: "fixture".into(),
        };
        let initial = TokenResponse {
            access_token: "old-access".into(),
            refresh_token: Some("old-refresh".into()),
            expires_in: Some(0),
            scope: Some(SCOPES.join(" ")),
        };
        let mut session = Session::new(config, initial, None, SessionOrigin::WindowsVault);
        session.remember = true;
        let mut refreshes = 0;
        let mut writes = 0;
        for _ in 0..3 {
            let access = session
                .token_with(
                    |_, old| {
                        assert_eq!(old, "old-refresh");
                        refreshes += 1;
                        Ok(TokenResponse {
                            access_token: "new-access".into(),
                            refresh_token: Some("new-refresh".into()),
                            expires_in: Some(3600),
                            scope: Some(SCOPES[1].into()),
                        })
                    },
                    |_, token| {
                        assert_eq!(token, "new-refresh");
                        writes += 1;
                        Err("fixture vault blocked".into())
                    },
                )
                .unwrap();
            assert_eq!(access, "new-access");
        }
        assert_eq!(refreshes, 1);
        assert_eq!(writes, 2);
        assert_eq!(session.take_warnings().len(), 2);
        assert!(session.require_scope(SCOPES[1]).is_ok());
        assert!(session.require_scope(SCOPES[0]).is_err());
        assert!(session.require_scope(SCOPES[2]).is_err());
    }
}

#[cfg(test)]
mod vault_recovery_tests {
    use super::*;

    #[test]
    fn second_vault_write_recovers_without_refresh_or_scope_expansion() {
        let config = Installed {
            client_id: "fixture".into(),
            client_secret: "fixture".into(),
        };
        let initial = TokenResponse {
            access_token: "old".into(),
            refresh_token: Some("old-refresh".into()),
            expires_in: Some(0),
            scope: Some(SCOPES[1].into()),
        };
        let mut session = Session::new(config, initial, None, SessionOrigin::WindowsVault);
        session.remember = true;
        let mut refreshes = 0;
        let mut writes = 0;
        for _ in 0..3 {
            let access = session
                .token_with(
                    |_, old| {
                        assert_eq!(old, "old-refresh");
                        refreshes += 1;
                        Ok(TokenResponse {
                            access_token: "new".into(),
                            refresh_token: Some("rotated".into()),
                            expires_in: Some(3600),
                            scope: None,
                        })
                    },
                    |_, token| {
                        assert_eq!(token, "rotated");
                        writes += 1;
                        if writes == 1 {
                            Err("temporary vault error".into())
                        } else {
                            Ok(())
                        }
                    },
                )
                .unwrap();
            assert_eq!(access, "new");
        }
        assert_eq!(refreshes, 1);
        assert_eq!(writes, 2);
        assert!(!session.vault_dirty);
        assert!(session.scope_allowed(SCOPES[1]));
        assert!(!session.scope_allowed(SCOPES[0]));
        assert!(!session.scope_allowed(SCOPES[2]));
        let warnings = session.take_warnings();
        assert_eq!(warnings.len(), 2);
        assert!(warnings[1].contains("yeniden yazıldı"));
    }
}
