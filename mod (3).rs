use crate::audio::AudioEngine;
use crate::database::DbState;
use crate::network::{NetworkManager, RequestContour};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::State;
use tauri_plugin_shell::ShellExt;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::RwLock;
use url::Url;

const REDIRECT_URI: &str = "http://127.0.0.1:45821/callback";

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SoundCloudTokens {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_at: u64,
    pub client_id: String,
    pub client_secret: Option<String>,
    pub relay_url: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackDto {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub artist_id: Option<u64>,
    pub duration_ms: u64,
    pub artwork_url: Option<String>,
    pub permalink_url: Option<String>,
    pub playback_count: Option<u64>,
    pub likes_count: Option<u64>,
    pub access: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistDto {
    pub id: String,
    pub title: String,
    pub track_count: u64,
    pub artwork_url: Option<String>,
    pub tracks: Vec<TrackDto>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HomeFeedDto {
    pub trending: Vec<TrackDto>,
    pub likes: Vec<TrackDto>,
    pub playlists: Vec<PlaylistDto>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserProfileDto {
    pub id: u64,
    pub username: String,
    pub full_name: Option<String>,
    pub city: Option<String>,
    pub description: Option<String>,
    pub avatar_url: Option<String>,
    pub followers_count: u64,
    pub followings_count: u64,
    pub track_count: u64,
    pub likes_count: u64,
    pub created_at: Option<String>,
}

#[derive(Deserialize)]
struct ScApiUser {
    id: u64,
    username: String,
    full_name: Option<String>,
    city: Option<String>,
    description: Option<String>,
    avatar_url: Option<String>,
    followers_count: Option<u64>,
    followings_count: Option<u64>,
    track_count: Option<u64>,
    public_favorites_count: Option<u64>,
    created_at: Option<String>,
}

#[derive(Deserialize)]
struct ScApiTrack {
    id: u64,
    title: String,
    duration: Option<u64>,
    artwork_url: Option<String>,
    permalink_url: Option<String>,
    playback_count: Option<u64>,
    favoritings_count: Option<u64>,
    access: Option<String>,
    user: Option<ScApiUser>,
}

#[derive(Deserialize)]
struct ScApiPlaylist {
    id: u64,
    title: String,
    track_count: Option<u64>,
    artwork_url: Option<String>,
    tracks: Option<Vec<ScApiTrack>>,
}

#[derive(Deserialize)]
struct ScStreamsResponse {
    http_mp3_128_url: Option<String>,
    preview_mp3_128_url: Option<String>,
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    refresh_token: Option<String>,
    expires_in: Option<u64>,
}

pub struct SoundCloudState {
    tokens: RwLock<Option<SoundCloudTokens>>,
    active_play_gen: AtomicU64,
}

impl SoundCloudState {
    pub fn new() -> Self {
        Self {
            tokens: RwLock::new(None),
            active_play_gen: AtomicU64::new(0),
        }
    }

    async fn get_relay_url(&self) -> Option<String> {
        self.tokens
            .read()
            .await
            .as_ref()
            .and_then(|t| t.relay_url.clone())
            .filter(|s| !s.trim().is_empty())
    }
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn generate_pkce() -> (String, String, String) {
    let mut verifier_bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut verifier_bytes);
    let code_verifier = URL_SAFE_NO_PAD.encode(verifier_bytes);
    let challenge_hash = Sha256::digest(code_verifier.as_bytes());
    let code_challenge = URL_SAFE_NO_PAD.encode(challenge_hash);

    let mut state_bytes = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut state_bytes);
    let expected_state = URL_SAFE_NO_PAD.encode(state_bytes);

    (code_verifier, code_challenge, expected_state)
}

async fn wait_for_oauth_callback(
    listener: TcpListener,
    expected_state: &str,
) -> Result<String, String> {
    let (mut socket, _) = tokio::time::timeout(
        std::time::Duration::from_secs(120),
        listener.accept(),
    )
    .await
    .map_err(|_| "Время ожидания авторизации в браузере истекло".to_string())?
    .map_err(|e| e.to_string())?;

    let mut buf = [0u8; 2048];
    let n = socket.read(&mut buf).await.map_err(|e| e.to_string())?;
    let req_str = String::from_utf8_lossy(&buf[..n]);
    let first_line = req_str.lines().next().unwrap_or("");
    let path_part = first_line.split_whitespace().nth(1).unwrap_or("/");
    let callback_url = Url::parse(&format!("http://127.0.0.1:45821{path_part}"))
        .map_err(|_| "Некорректный ответ OAuth".to_string())?;

    let mut auth_code = None;
    let mut returned_state = None;
    let mut err_param = None;
    for (k, v) in callback_url.query_pairs() {
        if k == "code" {
            auth_code = Some(v.to_string());
        } else if k == "state" {
            returned_state = Some(v.to_string());
        } else if k == "error" {
            err_param = Some(v.to_string());
        }
    }

    let html = "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\n\r\n<html><body style='background:#0e0e10;color:#fff;font-family:sans-serif;text-align:center;padding-top:60px'><h2>Вход в SoundLite выполнен</h2><p>Эту вкладку можно закрыть.</p></body></html>";
    let _ = socket.write_all(html.as_bytes()).await;

    if let Some(err) = err_param {
        return Err(format!("SoundCloud отклонил авторизацию: {err}"));
    }
    if returned_state.as_deref() != Some(expected_state) {
        return Err("Ошибка проверки OAuth state".to_string());
    }
    auth_code.ok_or_else(|| "Код авторизации не получен".to_string())
}

fn persist_tokens(db: &DbState, tokens: &SoundCloudTokens) {
    if let Ok(json_str) = serde_json::to_string(tokens) {
        if let Ok(conn) = db.conn.lock() {
            let _ = conn.execute(
                "INSERT INTO kv_settings (key, value) VALUES ('sc_tokens', ?1)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                rusqlite::params![json_str],
            );
        }
    }
}

fn map_track(t: ScApiTrack) -> TrackDto {
    let artwork = t.artwork_url.map(|u| u.replace("-large.", "-t300x300."));
    TrackDto {
        id: t.id.to_string(),
        title: t.title,
        artist: t
            .user
            .as_ref()
            .map(|u| u.username.clone())
            .unwrap_or_else(|| "Unknown".to_string()),
        artist_id: t.user.map(|u| u.id),
        duration_ms: t.duration.unwrap_or(0),
        artwork_url: artwork,
        permalink_url: t.permalink_url,
        playback_count: t.playback_count,
        likes_count: t.favoritings_count,
        access: t.access.unwrap_or_else(|| "playable".to_string()),
    }
}

fn map_playlist(p: ScApiPlaylist) -> PlaylistDto {
    let mapped_tracks: Vec<TrackDto> = p
        .tracks
        .unwrap_or_default()
        .into_iter()
        .map(map_track)
        .collect();
    let art = p
        .artwork_url
        .map(|u| u.replace("-large.", "-t300x300."))
        .or_else(|| mapped_tracks.first().and_then(|t| t.artwork_url.clone()));
    PlaylistDto {
        id: p.id.to_string(),
        title: p.title,
        track_count: p.track_count.unwrap_or(mapped_tracks.len() as u64),
        artwork_url: art,
        tracks: mapped_tracks,
    }
}

fn map_profile(u: ScApiUser) -> UserProfileDto {
    UserProfileDto {
        id: u.id,
        username: u.username,
        full_name: u.full_name,
        city: u.city,
        description: u.description,
        avatar_url: u.avatar_url.map(|s| s.replace("-large.", "-t300x300.")),
        followers_count: u.followers_count.unwrap_or(0),
        followings_count: u.followings_count.unwrap_or(0),
        track_count: u.track_count.unwrap_or(0),
        likes_count: u.public_favorites_count.unwrap_or(0),
        created_at: u.created_at,
    }
}

/// Performs GET directly; if it fails (e.g., VPN off in Russia) and a relay_url is configured,
/// automatically retries through `{relay_url}/proxy?url=<encoded_target>`.
async fn smart_get(
    sc: &SoundCloudState,
    net: &NetworkManager,
    contour: RequestContour,
    target_url: &str,
    auth_token: Option<&str>,
) -> Result<reqwest::Response, String> {
    let parsed = Url::parse(target_url).map_err(|e| format!("Некорректный URL: {e}"))?;
    let client = net.build_client(contour, parsed.host_str()).await?;
    let mut req = client.get(target_url);
    if let Some(tok) = auth_token {
        req = req.header("Authorization", format!("OAuth {tok}"));
    }

    match req.send().await {
        Ok(resp) => Ok(resp),
        Err(direct_err) => {
            if let Some(relay_base) = sc.get_relay_url().await {
                let mut proxy_url = Url::parse(&format!(
                    "{}/proxy",
                    relay_base.trim_end_matches('/')
                ))
                .map_err(|e| format!("Некорректный адрес relay: {e}"))?;
                proxy_url.query_pairs_mut().append_pair("url", target_url);
                let proxy_client = net.build_client(contour, proxy_url.host_str()).await?;
                let mut preq = proxy_client.get(proxy_url);
                if let Some(tok) = auth_token {
                    preq = preq.header("Authorization", format!("OAuth {tok}"));
                }
                preq.send()
                    .await
                    .map_err(|e| crate::network::classify_reqwest_error(&e))
            } else {
                Err(crate::network::classify_reqwest_error(&direct_err))
            }
        }
    }
}

async fn refresh_tokens(
    sc: &SoundCloudState,
    net: &NetworkManager,
    db: &DbState,
    current: &SoundCloudTokens,
) -> Result<SoundCloudTokens, String> {
    let refresh = current
        .refresh_token
        .clone()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Refresh token отсутствует — войдите заново".to_string())?;

    let token_res: TokenResponse = if let Some(relay_base) = current.relay_url.as_ref().filter(|s| !s.is_empty()) {
        let refresh_url = Url::parse(&format!("{}/auth/refresh", relay_base.trim_end_matches('/')))
            .map_err(|e| e.to_string())?;
        let client = net.build_client(RequestContour::Auth, refresh_url.host_str()).await?;
        let resp = client
            .post(refresh_url)
            .json(&serde_json::json!({ "refresh_token": refresh }))
            .send()
            .await
            .map_err(|e| crate::network::classify_reqwest_error(&e))?;
        if !resp.status().is_success() {
            return Err(format!("Не удалось обновить сессию (HTTP {})", resp.status()));
        }
        resp.json().await.map_err(|e| e.to_string())?
    } else {
        let client = net.build_client(RequestContour::Auth, Some("secure.soundcloud.com")).await?;
        let mut form = vec![
            ("grant_type", "refresh_token"),
            ("client_id", current.client_id.as_str()),
            ("refresh_token", refresh.as_str()),
        ];
        let secret_val = current.client_secret.clone().unwrap_or_default();
        if !secret_val.is_empty() {
            form.push(("client_secret", secret_val.as_str()));
        }
        let resp = client
            .post("https://secure.soundcloud.com/oauth/token")
            .form(&form)
            .send()
            .await
            .map_err(|e| crate::network::classify_reqwest_error(&e))?;
        if !resp.status().is_success() {
            return Err(format!("Не удалось обновить токен SoundCloud (HTTP {})", resp.status()));
        }
        resp.json().await.map_err(|e| e.to_string())?
    };

    let updated = SoundCloudTokens {
        access_token: token_res.access_token,
        refresh_token: token_res.refresh_token.or(current.refresh_token.clone()),
        expires_at: now_secs() + token_res.expires_in.unwrap_or(3600),
        client_id: current.client_id.clone(),
        client_secret: current.client_secret.clone(),
        relay_url: current.relay_url.clone(),
    };
    persist_tokens(db, &updated);
    *sc.tokens.write().await = Some(updated.clone());
    Ok(updated)
}

async fn ensure_valid_token(
    sc: &SoundCloudState,
    net: &NetworkManager,
    db: &DbState,
) -> Result<String, String> {
    let current = sc
        .tokens
        .read()
        .await
        .clone()
        .ok_or_else(|| "Требуется авторизация в аккаунте SoundCloud".to_string())?;

    if current.expires_at > 0 && now_secs() + 90 >= current.expires_at {
        if let Ok(refreshed) = refresh_tokens(sc, net, db, &current).await {
            return Ok(refreshed.access_token);
        }
    }
    Ok(current.access_token)
}

#[tauri::command]
pub async fn sc_start_oauth(
    app: tauri::AppHandle,
    sc: State<'_, SoundCloudState>,
    net: State<'_, NetworkManager>,
    db: State<'_, DbState>,
    client_id: String,
    client_secret: Option<String>,
) -> Result<UserProfileDto, String> {
    let cid = client_id.trim().to_string();
    if cid.is_empty() {
        return Err("Укажите SoundCloud Client ID".to_string());
    }

    let (code_verifier, code_challenge, expected_state) = generate_pkce();
    let listener = TcpListener::bind("127.0.0.1:45821")
        .await
        .map_err(|e| format!("Не удалось открыть порт обратного вызова 45821: {e}"))?;

    let mut auth_url = Url::parse("https://secure.soundcloud.com/authorize").unwrap();
    auth_url
        .query_pairs_mut()
        .append_pair("client_id", &cid)
        .append_pair("redirect_uri", REDIRECT_URI)
        .append_pair("response_type", "code")
        .append_pair("code_challenge", &code_challenge)
        .append_pair("code_challenge_method", "S256")
        .append_pair("state", &expected_state);

    app.shell()
        .open(auth_url.as_str(), None)
        .map_err(|e| format!("Не удалось открыть браузер: {e}"))?;

    let code = wait_for_oauth_callback(listener, &expected_state).await?;

    let client = net
        .build_client(RequestContour::Auth, Some("secure.soundcloud.com"))
        .await?;
    let mut form = vec![
        ("grant_type", "authorization_code"),
        ("client_id", cid.as_str()),
        ("redirect_uri", REDIRECT_URI),
        ("code_verifier", code_verifier.as_str()),
        ("code", code.as_str()),
    ];
    let secret_owned = client_secret.unwrap_or_default();
    if !secret_owned.trim().is_empty() {
        form.push(("client_secret", secret_owned.trim()));
    }

    let resp = client
        .post("https://secure.soundcloud.com/oauth/token")
        .form(&form)
        .send()
        .await
        .map_err(|e| crate::network::classify_reqwest_error(&e))?;

    if !resp.status().is_success() {
        return Err(format!("Ошибка обмена токена SoundCloud: HTTP {}", resp.status()));
    }
    let token_res: TokenResponse = resp.json().await.map_err(|e| e.to_string())?;

    let tokens = SoundCloudTokens {
        access_token: token_res.access_token,
        refresh_token: token_res.refresh_token,
        expires_at: now_secs() + token_res.expires_in.unwrap_or(3600),
        client_id: cid,
        client_secret: if secret_owned.trim().is_empty() {
            None
        } else {
            Some(secret_owned.trim().to_string())
        },
        relay_url: None,
    };

    persist_tokens(&db, &tokens);
    *sc.tokens.write().await = Some(tokens);

    sc_get_me_inner(&sc, &net, &db).await
}

#[tauri::command]
pub async fn sc_start_relay_oauth(
    app: tauri::AppHandle,
    sc: State<'_, SoundCloudState>,
    net: State<'_, NetworkManager>,
    db: State<'_, DbState>,
    relay_url: String,
) -> Result<UserProfileDto, String> {
    let base = relay_url.trim().trim_end_matches('/').to_string();
    if !base.starts_with("https://") && !base.starts_with("http://") {
        return Err("Укажите корректный адрес сервера (начинается с https://)".to_string());
    }

    let (code_verifier, code_challenge, expected_state) = generate_pkce();
    let listener = TcpListener::bind("127.0.0.1:45821")
        .await
        .map_err(|e| format!("Не удалось открыть порт обратного вызова 45821: {e}"))?;

    let mut login_url = Url::parse(&format!("{base}/auth/login"))
        .map_err(|e| format!("Некорректный адрес сервера: {e}"))?;
    login_url
        .query_pairs_mut()
        .append_pair("code_challenge", &code_challenge)
        .append_pair("state", &expected_state);

    app.shell()
        .open(login_url.as_str(), None)
        .map_err(|e| format!("Не удалось открыть браузер: {e}"))?;

    let code = wait_for_oauth_callback(listener, &expected_state).await?;

    let token_url = Url::parse(&format!("{base}/auth/token"))
        .map_err(|e| format!("Некорректный URL обмена токена: {e}"))?;
    let client = net
        .build_client(RequestContour::Auth, token_url.host_str())
        .await?;

    let resp = client
        .post(token_url)
        .json(&serde_json::json!({
            "code": code,
            "code_verifier": code_verifier
        }))
        .send()
        .await
        .map_err(|e| crate::network::classify_reqwest_error(&e))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("Сервер авторизации вернул ошибку HTTP {status}: {body}"));
    }

    let token_res: TokenResponse = resp.json().await.map_err(|e| e.to_string())?;
    let tokens = SoundCloudTokens {
        access_token: token_res.access_token,
        refresh_token: token_res.refresh_token,
        expires_at: now_secs() + token_res.expires_in.unwrap_or(3600),
        client_id: String::new(),
        client_secret: None,
        relay_url: Some(base),
    };

    persist_tokens(&db, &tokens);
    *sc.tokens.write().await = Some(tokens);

    sc_get_me_inner(&sc, &net, &db).await
}

async fn sc_get_me_inner(
    sc: &SoundCloudState,
    net: &NetworkManager,
    db: &DbState,
) -> Result<UserProfileDto, String> {
    let token = ensure_valid_token(sc, net, db).await?;
    let resp = smart_get(
        sc,
        net,
        RequestContour::Api,
        "https://api.soundcloud.com/me",
        Some(&token),
    )
    .await?;

    if resp.status().as_u16() == 401 {
        let current = sc.tokens.read().await.clone();
        if let Some(tok) = current {
            let refreshed = refresh_tokens(sc, net, db, &tok).await?;
            let retry = smart_get(
                sc,
                net,
                RequestContour::Api,
                "https://api.soundcloud.com/me",
                Some(&refreshed.access_token),
            )
            .await?;
            if !retry.status().is_success() {
                return Err(format!("Ошибка загрузки профиля: HTTP {}", retry.status()));
            }
            let user: ScApiUser = retry.json().await.map_err(|e| e.to_string())?;
            return Ok(map_profile(user));
        }
    }

    if !resp.status().is_success() {
        return Err(format!("Ошибка загрузки профиля: HTTP {}", resp.status()));
    }
    let user: ScApiUser = resp.json().await.map_err(|e| e.to_string())?;
    Ok(map_profile(user))
}

#[tauri::command]
pub async fn sc_restore_session(
    sc: State<'_, SoundCloudState>,
    net: State<'_, NetworkManager>,
    db: State<'_, DbState>,
) -> Result<Option<UserProfileDto>, String> {
    let saved_json: Option<String> = {
        let conn = db.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT value FROM kv_settings WHERE key = 'sc_tokens'")
            .map_err(|e| e.to_string())?;
        let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
        if let Some(row) = rows.next().map_err(|e| e.to_string())? {
            Some(row.get(0).map_err(|e| e.to_string())?)
        } else {
            None
        }
    };
    let Some(json) = saved_json else {
        return Ok(None);
    };
    let tokens: SoundCloudTokens = match serde_json::from_str(&json) {
        Ok(t) => t,
        Err(_) => return Ok(None),
    };
    *sc.tokens.write().await = Some(tokens);
    match sc_get_me_inner(&sc, &net, &db).await {
        Ok(profile) => Ok(Some(profile)),
        Err(_) => Ok(None),
    }
}

#[tauri::command]
pub async fn sc_logout(
    sc: State<'_, SoundCloudState>,
    db: State<'_, DbState>,
) -> Result<(), String> {
    *sc.tokens.write().await = None;
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM kv_settings WHERE key = 'sc_tokens'", [])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn sc_search_tracks(
    sc: State<'_, SoundCloudState>,
    net: State<'_, NetworkManager>,
    db: State<'_, DbState>,
    query: String,
) -> Result<Vec<TrackDto>, String> {
    let token = ensure_valid_token(&sc, &net, &db).await?;
    let mut url = Url::parse("https://api.soundcloud.com/tracks").unwrap();
    url.query_pairs_mut()
        .append_pair("q", query.trim())
        .append_pair("access", "playable,preview")
        .append_pair("limit", "40");

    let resp = smart_get(&sc, &net, RequestContour::Api, url.as_str(), Some(&token)).await?;

    if resp.status().as_u16() == 429 {
        return Err("Превышен лимит запросов SoundCloud API (429). Повторите чуть позже.".to_string());
    }
    if !resp.status().is_success() {
        return Err(format!("Ошибка поиска SoundCloud: HTTP {}", resp.status()));
    }
    let list: Vec<ScApiTrack> = resp.json().await.map_err(|e| e.to_string())?;
    Ok(list.into_iter().map(map_track).collect())
}

#[tauri::command]
pub async fn sc_get_likes(
    sc: State<'_, SoundCloudState>,
    net: State<'_, NetworkManager>,
    db: State<'_, DbState>,
) -> Result<Vec<TrackDto>, String> {
    let token = ensure_valid_token(&sc, &net, &db).await?;
    let resp = smart_get(
        &sc,
        &net,
        RequestContour::Api,
        "https://api.soundcloud.com/me/likes/tracks?limit=50",
        Some(&token),
    )
    .await?;

    if !resp.status().is_success() {
        return Err(format!("Ошибка загрузки избранного: HTTP {}", resp.status()));
    }
    let list: Vec<ScApiTrack> = resp.json().await.map_err(|e| e.to_string())?;
    Ok(list.into_iter().map(map_track).collect())
}

#[tauri::command]
pub async fn sc_get_home_feed(
    sc: State<'_, SoundCloudState>,
    net: State<'_, NetworkManager>,
    db: State<'_, DbState>,
) -> Result<HomeFeedDto, String> {
    let token = ensure_valid_token(&sc, &net, &db).await?;

    let (likes_res, trending_res, playlists_res) = tokio::join!(
        smart_get(
            &sc,
            &net,
            RequestContour::Api,
            "https://api.soundcloud.com/me/likes/tracks?limit=30",
            Some(&token)
        ),
        smart_get(
            &sc,
            &net,
            RequestContour::Api,
            "https://api.soundcloud.com/tracks?access=playable,preview&limit=24",
            Some(&token)
        ),
        smart_get(
            &sc,
            &net,
            RequestContour::Api,
            "https://api.soundcloud.com/me/playlists?limit=15",
            Some(&token)
        )
    );

    let likes: Vec<TrackDto> = match likes_res {
        Ok(r) if r.status().is_success() => r
            .json::<Vec<ScApiTrack>>()
            .await
            .unwrap_or_default()
            .into_iter()
            .map(map_track)
            .collect(),
        _ => Vec::new(),
    };

    let trending: Vec<TrackDto> = match trending_res {
        Ok(r) if r.status().is_success() => r
            .json::<Vec<ScApiTrack>>()
            .await
            .unwrap_or_default()
            .into_iter()
            .map(map_track)
            .collect(),
        _ => Vec::new(),
    };

    let playlists: Vec<PlaylistDto> = match playlists_res {
        Ok(r) if r.status().is_success() => r
            .json::<Vec<ScApiPlaylist>>()
            .await
            .unwrap_or_default()
            .into_iter()
            .map(map_playlist)
            .collect(),
        _ => Vec::new(),
    };

    Ok(HomeFeedDto {
        trending,
        likes,
        playlists,
    })
}

#[tauri::command]
pub async fn sc_play_track(
    sc: State<'_, SoundCloudState>,
    net: State<'_, NetworkManager>,
    db: State<'_, DbState>,
    audio: State<'_, AudioEngine>,
    track_id: String,
    generation: u64,
) -> Result<(), String> {
    sc.active_play_gen.store(generation, Ordering::SeqCst);
    audio.stop_immediately();

    let token = ensure_valid_token(&sc, &net, &db).await?;
    let stream_meta_url = format!("https://api.soundcloud.com/tracks/{track_id}/streams");
    let resp = smart_get(
        &sc,
        &net,
        RequestContour::Api,
        &stream_meta_url,
        Some(&token),
    )
    .await?;

    // Check if user already clicked another track while waiting
    if sc.active_play_gen.load(Ordering::SeqCst) != generation {
        return Ok(());
    }

    if !resp.status().is_success() {
        return Err(format!(
            "Трек недоступен для потокового воспроизведения (HTTP {})",
            resp.status()
        ));
    }
    let streams: ScStreamsResponse = resp.json().await.map_err(|e| e.to_string())?;
    let stream_url = streams
        .http_mp3_128_url
        .or(streams.preview_mp3_128_url)
        .ok_or_else(|| "Для этого трека нет доступного MP3-потока".to_string())?;

    if sc.active_play_gen.load(Ordering::SeqCst) != generation {
        return Ok(());
    }

    let audio_resp = smart_get(
        &sc,
        &net,
        RequestContour::AudioStream,
        &stream_url,
        Some(&token),
    )
    .await?;

    if sc.active_play_gen.load(Ordering::SeqCst) != generation {
        return Ok(());
    }

    if !audio_resp.status().is_success() {
        return Err(format!(
            "Ошибка загрузки аудиопотока: HTTP {}",
            audio_resp.status()
        ));
    }
    let bytes = audio_resp.bytes().await.map_err(|e| e.to_string())?;

    if sc.active_play_gen.load(Ordering::SeqCst) != generation {
        return Ok(());
    }

    audio.play_bytes(bytes.to_vec(), generation)
}
