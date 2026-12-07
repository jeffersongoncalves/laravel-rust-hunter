//! Hunter.io API v2 client for Laravel for Rust: domain search, email finder and verifier, email
//! count, account, leads, leads lists and campaigns.

use std::fmt;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::http::client::{self, PendingRequest};
use serde_json::{Map, Value, json};

/// Package config, read from `HUNTER_*` env vars.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HunterConfig {
    /// `HUNTER_API_KEY`, sent as the `api_key` query parameter.
    pub api_key: String,
    /// `HUNTER_BASE_URL`, default `https://api.hunter.io/v2`.
    pub base_url: String,
}

impl Default for HunterConfig {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            base_url: "https://api.hunter.io/v2".into(),
        }
    }
}

/// A failed call.
#[derive(Debug)]
pub enum HunterError {
    /// A required argument is empty; nothing was sent.
    InvalidArgument(String),
    /// Hunter refused the call: its first error's `details` (or the raw body), the HTTP status
    /// and the whole JSON body.
    Api {
        status: u16,
        message: String,
        body: Value,
    },
    Http(client::Error),
}

impl fmt::Display for HunterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidArgument(message) => f.write_str(message),
            Self::Api { message, .. } => f.write_str(message),
            Self::Http(error) => write!(f, "Hunter.io request failed: {error}"),
        }
    }
}

impl std::error::Error for HunterError {}

pub type Result<T> = std::result::Result<T, HunterError>;

/// A lead for [`Hunter::create_lead`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lead {
    pub email: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub company: Option<String>,
}

/// Hunter.io API v2 client.
#[derive(Debug, Clone, Default)]
pub struct Hunter {
    config: HunterConfig,
}

fn required(value: &str, field: &str) -> Result<()> {
    if value.trim().is_empty() {
        Err(HunterError::InvalidArgument(format!(
            "The [{field}] parameter is required."
        )))
    } else {
        Ok(())
    }
}

/// Drops `None` values.
fn params<'a>(pairs: &[(&'a str, Option<String>)]) -> Vec<(&'a str, String)> {
    pairs
        .iter()
        .filter_map(|(k, v)| Some((*k, v.clone()?)))
        .collect()
}

fn paging(limit: Option<u32>, offset: Option<u32>) -> Vec<(&'static str, String)> {
    params(&[
        ("limit", limit.map(|v| v.to_string())),
        ("offset", offset.map(|v| v.to_string())),
    ])
}

#[allow(clippy::missing_errors_doc)]
impl Hunter {
    #[must_use]
    pub fn new(config: HunterConfig) -> Self {
        Self { config }
    }

    async fn send(&self, request: impl FnOnce(PendingRequest) -> PendingRequest) -> Result<Value> {
        let pending = PendingRequest::new()
            .base_url(self.config.base_url.trim_end_matches('/'))
            .accept_json();
        let response = request(pending).send().await.map_err(HunterError::Http)?;
        let body: Value = response.json().unwrap_or(Value::Null);
        if response.failed() {
            let status = response.status().as_u16();
            let message = body["errors"][0]["details"].as_str().map_or_else(
                || {
                    let text = response.text();
                    if text.is_empty() {
                        format!("Hunter.io API request failed with status {status}.")
                    } else {
                        text.into_owned()
                    }
                },
                str::to_owned,
            );
            return Err(HunterError::Api {
                status,
                message,
                body,
            });
        }
        Ok(body)
    }

    fn with_key<'a>(&self, mut query: Vec<(&'a str, String)>) -> Vec<(&'a str, String)> {
        query.push(("api_key", self.config.api_key.clone()));
        query
    }

    pub async fn get(&self, path: &str, query: Vec<(&str, String)>) -> Result<Value> {
        let query = self.with_key(query);
        self.send(|r| r.get(path).query(query)).await
    }

    pub async fn post(&self, path: &str, body: Value) -> Result<Value> {
        let query = self.with_key(Vec::new());
        self.send(|r| r.post(path).query(query).json(body)).await
    }

    pub async fn delete(&self, path: &str) -> Result<Value> {
        let query = self.with_key(Vec::new());
        self.send(|r| r.delete(path).query(query)).await
    }

    /// Emails found for a domain; `kind` is `personal` or `generic`.
    pub async fn domain_search(
        &self,
        domain: &str,
        limit: Option<u32>,
        kind: Option<&str>,
    ) -> Result<Value> {
        required(domain, "domain")?;
        self.get(
            "/domain-search",
            params(&[
                ("domain", Some(domain.to_owned())),
                ("limit", limit.map(|v| v.to_string())),
                ("type", kind.map(str::to_owned)),
            ]),
        )
        .await
    }

    pub async fn email_count(&self, domain: &str, kind: Option<&str>) -> Result<Value> {
        required(domain, "domain")?;
        self.get(
            "/email-count",
            params(&[
                ("domain", Some(domain.to_owned())),
                ("type", kind.map(str::to_owned)),
            ]),
        )
        .await
    }

    pub async fn find_email(
        &self,
        domain: &str,
        first_name: &str,
        last_name: &str,
    ) -> Result<Value> {
        required(domain, "domain")?;
        required(first_name, "first_name")?;
        required(last_name, "last_name")?;
        self.get(
            "/email-finder",
            vec![
                ("domain", domain.to_owned()),
                ("first_name", first_name.to_owned()),
                ("last_name", last_name.to_owned()),
            ],
        )
        .await
    }

    pub async fn verify_email(&self, email: &str) -> Result<Value> {
        required(email, "email")?;
        self.get("/email-verifier", vec![("email", email.to_owned())])
            .await
    }

    pub async fn account(&self) -> Result<Value> {
        self.get("/account", Vec::new()).await
    }

    pub async fn leads(&self, limit: Option<u32>, offset: Option<u32>) -> Result<Value> {
        self.get("/leads", paging(limit, offset)).await
    }

    pub async fn lead(&self, id: &str) -> Result<Value> {
        required(id, "id")?;
        self.get(&format!("/leads/{id}"), Vec::new()).await
    }

    pub async fn create_lead(&self, lead: &Lead) -> Result<Value> {
        required(&lead.email, "email")?;
        let mut body = Map::new();
        body.insert("email".into(), json!(lead.email));
        for (key, value) in [
            ("first_name", &lead.first_name),
            ("last_name", &lead.last_name),
            ("company", &lead.company),
        ] {
            if let Some(value) = value {
                body.insert(key.into(), json!(value));
            }
        }
        self.post("/leads", Value::Object(body)).await
    }

    pub async fn delete_lead(&self, id: &str) -> Result<Value> {
        required(id, "id")?;
        self.delete(&format!("/leads/{id}")).await
    }

    pub async fn campaigns(&self, limit: Option<u32>, offset: Option<u32>) -> Result<Value> {
        self.get("/campaigns", paging(limit, offset)).await
    }

    pub async fn campaign(&self, id: &str) -> Result<Value> {
        required(id, "id")?;
        self.get(&format!("/campaigns/{id}"), Vec::new()).await
    }

    pub async fn start_campaign(&self, id: &str) -> Result<Value> {
        required(id, "id")?;
        self.post(&format!("/campaigns/{id}/start"), json!({}))
            .await
    }

    pub async fn pause_campaign(&self, id: &str) -> Result<Value> {
        required(id, "id")?;
        self.post(&format!("/campaigns/{id}/pause"), json!({}))
            .await
    }

    pub async fn leads_lists(&self, limit: Option<u32>, offset: Option<u32>) -> Result<Value> {
        self.get("/leads_lists", paging(limit, offset)).await
    }

    pub async fn leads_list(&self, id: &str) -> Result<Value> {
        required(id, "id")?;
        self.get(&format!("/leads_lists/{id}"), Vec::new()).await
    }
}

/// Reads `HUNTER_*` and registers a shared [`Hunter`] (`Inject<Hunter>`).
pub struct HunterServiceProvider;

impl ServiceProvider for HunterServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        let defaults = HunterConfig::default();
        config.set(HunterConfig {
            api_key: env.get("HUNTER_API_KEY").unwrap_or_default(),
            base_url: env
                .get::<String>("HUNTER_BASE_URL")
                .filter(|v| !v.is_empty())
                .unwrap_or(defaults.base_url),
        });
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<HunterConfig>().clone();
        app.instance(Hunter::new(config));
    }
}
