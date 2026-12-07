use laravel::config::Env;
use laravel::http::client;
use laravel::testing::prelude::*;
use laravel_rust_hunter::{Hunter, HunterConfig, HunterError, Lead};
use serde_json::{Value, json};

fn hunter() -> Hunter {
    Hunter::new(HunterConfig {
        api_key: "key".into(),
        ..HunterConfig::default()
    })
}

fn app() -> Application {
    Application::configure()
        .replace_env(Env::default())
        .create()
}

#[tokio::test]
async fn calls_the_api() {
    app()
        .scope(async || {
            let http = client::fake().with("*", json!({ "data": { "email": "ann@acme.com", "score": 94 } }));
            let hunter = hunter();
            let found = hunter.find_email("acme.com", "Ann", "Lee").await?;
            assert_eq!(found["data"]["score"], 94);
            hunter.domain_search("acme.com", Some(5), None).await?;
            hunter
                .create_lead(&Lead { email: "ann@acme.com".into(), company: Some("Acme".into()), ..Lead::default() })
                .await?;

            let sent = http.sent();
            assert_eq!(
                sent[0].url(),
                "https://api.hunter.io/v2/email-finder?domain=acme.com&first_name=Ann&last_name=Lee&api_key=key"
            );
            assert_eq!(sent[1].url(), "https://api.hunter.io/v2/domain-search?domain=acme.com&limit=5&api_key=key");
            assert_eq!(sent[2].url(), "https://api.hunter.io/v2/leads?api_key=key");
            assert_eq!(sent[2].json::<Value>().unwrap(), json!({ "email": "ann@acme.com", "company": "Acme" }));
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn errors() {
    app()
        .scope(async || {
            let _http = client::fake().with(
                "*",
                client::response()
                    .status(401)
                    .json(json!({ "errors": [{ "id": "authentication_failed", "details": "No user found for the API key supplied" }] })),
            );
            let hunter = hunter();
            assert!(matches!(hunter.find_email("acme.com", " ", "Lee").await, Err(HunterError::InvalidArgument(_))));
            match hunter.account().await {
                Err(HunterError::Api { status, message, .. }) => {
                    assert_eq!((status, message.as_str()), (401, "No user found for the API key supplied"));
                }
                other => panic!("{other:?}"),
            }
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}
