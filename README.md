![Laravel Rust Hunter](banners/laravel-rust-hunter.png)

# Laravel Rust Hunter

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-hunter?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-hunter/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-hunter/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-hunter/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-hunter?style=flat-square)](LICENSE.md)

[Hunter.io](https://hunter.io/) API v2 client for [Laravel for Rust](https://laravel.com/rust): domain search, email finder and verifier, email count, account, leads, leads lists and campaigns.

Rust port of [jeffersongoncalves/laravel-hunter](https://github.com/jeffersongoncalves/laravel-hunter).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
laravel-rust-hunter = { git = "https://github.com/jeffersongoncalves/laravel-rust-hunter" }
```

```rust
providers.add(laravel_rust_hunter::HunterServiceProvider);
```

| Env | Default | |
|---|---|---|
| `HUNTER_API_KEY` | empty | Sent as the `api_key` query parameter |
| `HUNTER_BASE_URL` | `https://api.hunter.io/v2` | |

## Usage

```rust
use laravel::container::Inject;
use laravel_rust_hunter::{Hunter, Lead};

async fn prospect(hunter: Inject<Hunter>) -> laravel::Result<()> {
    let emails = hunter.domain_search("acme.com", Some(10), Some("personal")).await?;
    let ann = hunter.find_email("acme.com", "Ann", "Lee").await?;
    let check = hunter.verify_email("ann@acme.com").await?;
    hunter
        .create_lead(&Lead { email: "ann@acme.com".into(), company: Some("Acme".into()), ..Lead::default() })
        .await?;
    Ok(())
}
```

| Call | |
|---|---|
| `domain_search(domain, limit, type)`, `email_count(domain, type)` | |
| `find_email(domain, first, last)`, `verify_email(email)`, `account()` | |
| `leads(limit, offset)`, `lead(id)`, `create_lead(&Lead)`, `delete_lead(id)` | |
| `leads_lists(limit, offset)`, `leads_list(id)` | |
| `campaigns(limit, offset)`, `campaign(id)`, `start_campaign(id)`, `pause_campaign(id)` | |

Every call returns the API's JSON as `serde_json::Value`; `get/post/delete` reach any other endpoint.

## Errors

`Result<Value, HunterError>`: `InvalidArgument` (empty required argument; nothing was sent), `Api { status, message, body }` with Hunter's first error `details`, `Http(..)`.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
