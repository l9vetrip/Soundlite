use reqwest::{Client, Proxy};
use serde::{Deserialize, Serialize};
use std::net::{IpAddr, SocketAddr};
use std::time::{Duration, Instant};
use tauri::State;
use tokio::sync::RwLock;
use url::Url;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RequestContour {
    Api,
    Auth,
    AudioStream,
    Artwork,
    Metadata,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkConfig {
    pub proxy_mode: String, // "system" | "custom" | "direct"
    pub custom_proxy_url: String,
    pub doh_enabled: bool,
    pub doh_url: String,
    pub fallback_api_base: String,
    pub fallback_media_base: String,
    pub timeout_ms: u64,
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            proxy_mode: "system".to_string(),
            custom_proxy_url: String::new(),
            doh_enabled: true,
            doh_url: "https://1.1.1.1/dns-query".to_string(),
            fallback_api_base: String::new(),
            fallback_media_base: String::new(),
            timeout_ms: 8000,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EndpointCheck {
    pub name: String,
    pub contour: RequestContour,
    pub url: String,
    pub ok: bool,
    pub used_fallback: bool,
    pub latency_ms: u64,
    pub status_code: Option<u16>,
    pub error_reason: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticsReport {
    pub checks: Vec<EndpointCheck>,
    pub summary: String,
}

#[derive(Deserialize)]
struct DohResponse {
    #[serde(rename = "Answer")]
    answer: Option<Vec<DohAnswer>>,
}

#[derive(Deserialize)]
struct DohAnswer {
    #[serde(rename = "type")]
    record_type: u16,
    data: String,
}

pub struct NetworkManager {
    config: RwLock<NetworkConfig>,
}

impl NetworkManager {
    pub fn new() -> Self {
        Self {
            config: RwLock::new(NetworkConfig::default()),
        }
    }

    pub async fn get_config(&self) -> NetworkConfig {
        self.config.read().await.clone()
    }

    pub async fn set_config(&self, cfg: NetworkConfig) {
        *self.config.write().await = cfg;
    }

    async fn resolve_doh_ip(&self, host: &str, doh_url: &str, timeout_ms: u64) -> Option<IpAddr> {
        let client = Client::builder()
            .timeout(Duration::from_millis(timeout_ms.min(4000)))
            .build()
            .ok()?;

        let mut req_url = Url::parse(doh_url).ok()?;
        req_url
            .query_pairs_mut()
            .append_pair("name", host)
            .append_pair("type", "A");

        let resp = client
            .get(req_url)
            .header("Accept", "application/dns-json")
            .send()
            .await
            .ok()?;

        let json: DohResponse = resp.json().await.ok()?;
        let answers = json.answer?;
        for ans in answers {
            if ans.record_type == 1 {
                if let Ok(ip) = ans.data.parse::<IpAddr>() {
                    return Some(ip);
                }
            }
        }
        None
    }

    pub async fn build_client(
        &self,
        contour: RequestContour,
        target_host: Option<&str>,
    ) -> Result<Client, String> {
        let cfg = self.get_config().await;
        let timeout = match contour {
            RequestContour::AudioStream => Duration::from_millis(cfg.timeout_ms.max(15000)),
            _ => Duration::from_millis(cfg.timeout_ms.clamp(2000, 30000)),
        };

        let mut builder = Client::builder()
            .timeout(timeout)
            .user_agent("SoundLite/0.1.0 (Windows x64)");

        match cfg.proxy_mode.as_str() {
            "direct" => {
                builder = builder.no_proxy();
            }
            "custom" => {
                let p = cfg.custom_proxy_url.trim();
                if !p.is_empty() {
                    let proxy = Proxy::all(p).map_err(|e| format!("Неверный адрес прокси: {e}"))?;
                    builder = builder.proxy(proxy);
                }
            }
            _ => {
                // "system": reqwest uses system proxy on Windows automatically
            }
        }

        if cfg.doh_enabled && cfg.proxy_mode != "custom" {
            if let Some(host) = target_host {
                if let Some(ip) = self
                    .resolve_doh_ip(host, &cfg.doh_url, cfg.timeout_ms)
                    .await
                {
                    builder = builder.resolve(host, SocketAddr::new(ip, 443));
                }
            }
        }

        builder
            .build()
            .map_err(|e| format!("Ошибка инициализации HTTP-клиента: {e}"))
    }

    pub async fn get_with_fallback(
        &self,
        contour: RequestContour,
        primary_url: &str,
        fallback_base: Option<&str>,
    ) -> Result<(reqwest::Response, bool), String> {
        let parsed = Url::parse(primary_url).map_err(|e| format!("Некорректный URL: {e}"))?;
        let host = parsed.host_str();
        let client = self.build_client(contour, host).await?;

        match client.get(primary_url).send().await {
            Ok(resp) if resp.status().is_success() || resp.status().as_u16() == 401 => {
                Ok((resp, false))
            }
            primary_res => {
                if let Some(fb_base) = fallback_base.filter(|s| !s.trim().is_empty()) {
                    let mut fb_url = Url::parse(fb_base.trim())
                        .map_err(|e| format!("Некорректный резервный URL: {e}"))?;
                    fb_url.set_path(parsed.path());
                    fb_url.set_query(parsed.query());
                    let fb_client = self.build_client(contour, fb_url.host_str()).await?;
                    match fb_client.get(fb_url.as_str()).send().await {
                        Ok(resp) => return Ok((resp, true)),
                        Err(e) => return Err(classify_reqwest_error(&e)),
                    }
                }
                match primary_res {
                    Ok(resp) => Ok((resp, false)),
                    Err(e) => Err(classify_reqwest_error(&e)),
                }
            }
        }
    }
}

pub fn classify_reqwest_error(err: &reqwest::Error) -> String {
    if err.is_timeout() {
        "Таймаут соединения. Возможна блокировка по IP/SNI или медленный прокси.".to_string()
    } else if err.is_connect() {
        "Не удалось установить соединение (DNS, прокси или блокировка провайдером).".to_string()
    } else if err.is_request() {
        format!("Ошибка запроса или TLS-сертификата: {err}")
    } else {
        format!("Сетевая ошибка: {err}")
    }
}

async fn check_single_endpoint(
    net: &NetworkManager,
    name: &str,
    contour: RequestContour,
    url: &str,
    fallback_base: Option<&str>,
) -> EndpointCheck {
    let start = Instant::now();
    match net.get_with_fallback(contour, url, fallback_base).await {
        Ok((resp, used_fallback)) => {
            let code = resp.status().as_u16();
            let ok = code < 500;
            EndpointCheck {
                name: name.to_string(),
                contour,
                url: url.to_string(),
                ok,
                used_fallback,
                latency_ms: start.elapsed().as_millis() as u64,
                status_code: Some(code),
                error_reason: if ok {
                    None
                } else {
                    Some(format!("Сервер вернул код {code}"))
                },
            }
        }
        Err(reason) => EndpointCheck {
            name: name.to_string(),
            contour,
            url: url.to_string(),
            ok: false,
            used_fallback: false,
            latency_ms: start.elapsed().as_millis() as u64,
            status_code: None,
            error_reason: Some(reason),
        },
    }
}

#[tauri::command]
pub async fn net_set_config(
    net: State<'_, NetworkManager>,
    config: NetworkConfig,
) -> Result<(), String> {
    net.set_config(config).await;
    Ok(())
}

#[tauri::command]
pub async fn net_get_config(net: State<'_, NetworkManager>) -> Result<NetworkConfig, String> {
    Ok(net.get_config().await)
}

#[tauri::command]
pub async fn net_run_diagnostics(net: State<'_, NetworkManager>) -> Result<DiagnosticsReport, String> {
    let cfg = net.get_config().await;
    let fb_api = if cfg.fallback_api_base.trim().is_empty() {
        None
    } else {
        Some(cfg.fallback_api_base.as_str())
    };
    let fb_media = if cfg.fallback_media_base.trim().is_empty() {
        None
    } else {
        Some(cfg.fallback_media_base.as_str())
    };

    let (c_api, c_auth, c_art, c_stream) = tokio::join!(
        check_single_endpoint(
            &net,
            "SoundCloud API",
            RequestContour::Api,
            "https://api.soundcloud.com/",
            fb_api
        ),
        check_single_endpoint(
            &net,
            "Авторизация (OAuth)",
            RequestContour::Auth,
            "https://secure.soundcloud.com/",
            fb_api
        ),
        check_single_endpoint(
            &net,
            "Сервер обложек",
            RequestContour::Artwork,
            "https://i1.sndcdn.com/",
            fb_media
        ),
        check_single_endpoint(
            &net,
            "Аудиопотоки",
            RequestContour::AudioStream,
            "https://cf-media.sndcdn.com/",
            fb_media
        )
    );

    let checks = vec![c_api, c_auth, c_art, c_stream];
    let ok_count = checks.iter().filter(|c| c.ok).count();
    let summary = if ok_count == checks.len() {
        "Все сетевые маршруты доступны.".to_string()
    } else if ok_count == 0 {
        "Нет доступа к серверам SoundCloud. Включите системный/пользовательский прокси, VPN или укажите резервный маршрут.".to_string()
    } else {
        format!(
            "Доступно {ok_count} из {} маршрутов. Проверьте проблемные узлы ниже.",
            checks.len()
        )
    };

    Ok(DiagnosticsReport { checks, summary })
}
