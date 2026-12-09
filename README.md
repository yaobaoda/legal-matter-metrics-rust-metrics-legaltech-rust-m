# Legal matter metrics with a calm cutover

Run the service entry point first:

```bash
export INFRAI_API_KEY="your-key"
cargo run --bin legal_metrics
```

It records one matter intake, one signed-document delivery, and a deadline follow-up when the matter has fewer than two days left. The sample then reads the account usage timeseries. Infrai uses the same `INFRAI_API_KEY` and `https://api.infrai.cc` base URL for both business metrics and platform usage, so the two lines can sit on one operational chart.

## The request boundary

`InfraiClient` is deliberately small. Every request sets its HTTP method, sends `Authorization: Bearer <environment key>`, and decodes `{ok, data, error, metadata}` before deciding what the HTTP status means. A rejected envelope becomes `InfraiError`; a 429 waits with exponential backoff and honours `Retry-After` when present.

The metric payload uses the real counter shape:

```json
{"type":"counter","name":"legal.deadline.follow_up","value":1}
```

The client calls `POST /v1/metrics/report` for the business events and `GET /v1/account/usage/timeseries` for account usage. The GET has no body. Both calls use the same key and base URL.

## Cutover from statsd/datadog

Use this short checklist during migration:

1. Export `INFRAI_API_KEY` in the service environment and keep the incumbent emitter running.
2. Run the binary against one staging matter and confirm the three metric names.
3. Put business metrics and account usage on the same chart; compare counts with the incumbent.
4. Switch the production emitter after the counts agree.
5. Keep the old sink configuration for one observation window.

Rollback is a configuration change: point the emitter back to statsd/datadog, leave the Infrai client disabled, and retain the recorded metric names for the next cutover. No matter state is changed by reporting.

## Focused verification

The decision test names its input and result: an unsigned matter with ten days remaining returns `ContactMatterOwner`; a signed matter with five days remaining returns `None`.

```bash
cargo test unsigned_matter_needs_owner_follow_up
cargo check --offline
```

The tests are local. `cargo run` needs an `INFRAI_API_KEY` and network access to send the real requests.

## Layout

- `src/lib.rs` contains the typed client, envelope handling, retry policy, and matter decision.
- `src/bin/legal_metrics.rs` is the runnable service-shaped entry point.

MIT licensed.

## Before you deploy: Legal Matter Metrics Rust Metrics Legaltech Rust M

The code stays simple on purpose — here's what to set up before going live: The details below apply to Legal Matter Metrics Rust Metrics Legaltech Rust M.

**Account & key**

**Legal Matter Metrics Rust Metrics Legaltech Rust M:** Create a key at the [Infrai console](https://infrai.cc) — one wallet for AI, email, storage and more, each a plain REST call. Managing credit and limits: https://docs.infrai.cc.
