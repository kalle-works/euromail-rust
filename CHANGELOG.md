# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.11.0] - 2026-12-30

### Changed

- Breaking for code that builds `CheckoutParams` with a struct literal: it has new public fields, listed below. It now implements `Default`, so `..Default::default()` fills the ones you leave out.

### Added

- Checkout takes the buyer's country, which the API now asks for with an account's first purchase: `country`, `company_name`, `tax_number` and `billing_period` on `CheckoutParams`. Outside the EU, Norway, Iceland and Liechtenstein, paid plans are sold only to businesses, so the business name and tax number are required there. The billing period can be set too.

## [0.10.0] - 2026-12-25

### Changed

- Breaking: `DomainAnalytics::open_rate` and `click_rate` are now `Option<f64>` and can be `None`. The API returns `null` when no delivered mail to that domain had open or click tracking, because 0% would say nobody opened it. This changes the field's type, so code that reads these fields needs updating.
- Breaking for code that builds these types with struct literals: `Account`, `EmailEvent`, `Domain`, `InboundEmail`, `AgentMailbox` and `MailboxMessage` have new public fields, listed below.

### Added

- `DomainAnalytics::opens_tracked` and `clicks_tracked` show how many delivered emails each rate is out of. They are `None` when not known for every day in the period.
- `EuroMail::set_account_tracking` and `AccountTracking`: set the account's default open and click tracking. `Account` gains `open_tracking` and `click_tracking`.
- `EuroMail::update_sending_subdomain` and `Domain::sending_subdomain`: change and read a domain's sending subdomain.
- `EuroMail::update_mailbox` and `AgentMailbox::skip_spam_webhooks`: choose whether a mailbox skips webhooks for spam.
- `EmailEvent` gains `diagnostic_code`, `remote_mta`, `raw_payload`, `link_url`, `ip_address` and `user_agent`.
- `InboundEmail` and `MailboxMessage` gain `sender_hostname`, `sender_hostname_status`, `sender_helo`, `sender_service`, `sender_country` and `sender_country_name`: what is known about the server that sent the message.

## [0.9.0] - 2026-12-07

### Added

- `EuroMail::update_domain` and `UpdateDomainParams`: change a domain's settings with `PATCH /v1/domains/{id}`. Only fields that are set are sent.
- `Domain::require_tls`: whether mail from the domain is never sent in plain text. Reads as `false` when the server omits it.
- `EuroMail::reply_to_thread`: reply to a conversation. It answers the newest message the mailbox received in the thread.
- `EuroMail::send_mailbox_message` and `SendMailboxMessageParams`: send a new message from a mailbox, or continue one of its threads with `thread_id`. Build the params with `SendMailboxMessageParams::new(to, subject)` and the setters `cc`, `text_body`, `html_body`, `thread_id` and `idempotency_key`.
- `ReplyToMessageParams::idempotency_key` and `SendMailboxMessageParams::idempotency_key`: sending the same request again with the same key sends nothing and returns the first send. A key reused for a different message is refused with HTTP 409.
- `MailboxReplyResult::cc`, `thread_id`, `mailbox_message_id` and `recorded`. They take a default value when the server leaves them out, and a `null` `cc` reads as an empty list.

### Changed

- Breaking: `ReplyToMessageParams` and `SendMailboxMessageParams` are now `#[non_exhaustive]`, so struct literals of these two types no longer compile outside this crate, with or without `..Default::default()`. Use the constructor and setters instead, as with `SendEmailParams`: `ReplyToMessageParams::new().text_body("...").idempotency_key("...")`. `ReplyToMessageParams` has the setters `text_body`, `html_body` and `idempotency_key`.

### Security

- The minimum `serde_json` is now 1.0.157, which fixes RUSTSEC-2026-0649 and RUSTSEC-2026-0650.
- The lockfile moves `url` to 2.5.9 (RUSTSEC-2026-0592) and replaces the yanked `pin-project-lite` 0.2.17 with 0.2.19. `url` comes in through `reqwest`, so this crate cannot raise its minimum; run `cargo update -p url` in your own project if your lockfile still has 2.5.8.

## [0.8.0] - 2026-10-28

### Added

- `Domain::detected_provider`: the DNS host detected for the domain (for example `"cloudflare"`), or `None` until the first DNS check.

### Changed

- The minimum supported Rust version is now 1.87. The `ctutils` release that fixes RUSTSEC-2026-0385 needs it.
- `reqwest` 0.12 → 0.13, `hmac` 0.12 → 0.13, `sha2` 0.10 → 0.11.
- TLS is now provided by `reqwest`'s `rustls` feature backed by `aws-lc-rs`
  (the renamed `rustls-tls` feature used `ring`), so building this crate now
  requires a C toolchain — see the "Build requirements" note in the README.

### Security

- Cleared 8 RUSTSEC advisories inherited transitively through `reqwest`
  0.12.28's `h2`, `quinn-proto`, `rustls`, and `rustls-webpki` versions
  (RUSTSEC-2026-0258, -0185, -0037, -0285, -0104, -0098, -0099, -0049) by
  updating to `reqwest` 0.13.
- The lockfile moves `rustls` to 0.23.46, `rustls-webpki` to 0.103.16, `webpki-root-certs` to 1.0.11, `ctutils` to 0.4.4 and `tokio` to 1.54.1, which clears RUSTSEC-2026-0346, -0347, -0348, -0349, -0382, -0383 and -0385, and the `tokio` soundness warning RUSTSEC-2026-0386. The yanked `yoke-derive` 0.8.3 is replaced by 0.8.4.

## [0.7.0] - 2026-07-07

### Added

- Agent mailbox parity methods on `EuroMail`:
  - `reply_to_message` — send a reply to a mailbox message.
  - `list_mailbox_threads` / `get_mailbox_thread` — browse threads and read a
    full thread chronologically.
  - `search_mailbox_messages` — full-text search within a mailbox.
  - `update_message_labels` — replace the labels on a message.
  - `get_message_attachment_urls` — fetch pre-signed attachment download URLs.
  - `list_mailbox_contacts` — list contacts derived from a mailbox's messages.
  - `get_mailbox_analytics` — aggregate message statistics for a mailbox.
  - `update_auto_responder` — configure a mailbox's auto-responder.
- New public types: `MailboxReplyResult`, `MailboxAttachmentUrl`,
  `MailboxContact`, `MailboxAnalytics`, `AutoResponderConfig`,
  `ReplyToMessageParams`, `UpdateAutoResponderParams`.
- Additional fields on `AgentMailbox` (`webhook_filters`,
  `auto_responder_rules`, `auto_responder_enabled`) and `MailboxMessage`
  (`in_reply_to`, `references_header`, `attachments_stored`,
  `attachments_metadata`, `classification`, `classification_confidence`,
  `classified_at`, `leased_until`, `lease_token`).

## [0.6.0] - 2026-07-07

### Added

- `SendEmailParams` builder: `.transactional(bool)` and `.stream(impl Into<String>)`,
  matching the current `/v1/emails` API (added 2026-05).
- `BroadcastParams`: `tracking` and `transactional` fields.

### Changed

- **BREAKING:** Removed `SendEmailParams::suppress_list_management_header` (field
  and builder method). The server dropped this field from the public API on
  2026-05-03 in favor of `transactional`, so it had become a silent no-op —
  callers relying on it got no error, but the field was never read server-side.
  Since single-send `transactional` defaults to `true` server-side and this
  crate had no way to set it to `false`, every email sent through this SDK was
  silently treated as transactional (no `List-Unsubscribe` header), even
  intentional marketing/newsletter sends. Replace
  `.suppress_list_management_header(true)` with `.transactional(true)` (the
  default) and `.suppress_list_management_header(false)` with
  `.transactional(false)`.

## [0.5.0] - 2026-04-23

### Added

- Fluent builder API on `SendEmailParams`: `new(from, to)` plus chainable
  setters for every optional field (`subject`, `html_body`, `text_body`,
  `template_alias`, `template_data`, `headers`, `tags`, `tag`, `metadata`,
  `metadatum`, `attachments`, `attach`, `reply_to`, `cc`, `bcc`,
  `idempotency_key`, `send_at`, `tracking`, `suppress_list_management_header`)
- Fluent builder API on `ConfigureWelcomeEmailParams`: `new`, `enable`,
  `disable`, plus chainable `subject`, `html_body`, `text_body`, `template_id`,
  `from_address`, `delay_seconds`

### Changed

- **BREAKING:** `SendEmailParams` and `ConfigureWelcomeEmailParams` are now
  marked `#[non_exhaustive]`. Downstream crates can no longer construct these
  types with a struct literal — use the builder constructors (`::new(...)`)
  and chained setters instead. This makes future field additions non-breaking.

## [0.4.0] - 2026-04-23

### Added

- `SendEmailParams` now carries `send_at` (RFC 3339 delayed delivery), `tracking`
  (per-email open/click tracking override), and `suppress_list_management_header`
  (strip `List-Unsubscribe` headers on transactional mail)
- `SendEmailResponse` now exposes `sandbox` and `scheduled_at` returned by the API,
  and is marked `#[non_exhaustive]` so future fields are additive
- Contact list welcome-email configuration: `get_welcome_email` and
  `configure_welcome_email`, backed by new `WelcomeEmailConfig` (marked
  `#[non_exhaustive]`) and `ConfigureWelcomeEmailParams` types
- `ContactList` gains `welcome_email_enabled`, `welcome_email_subject`,
  `welcome_email_html_body`, `welcome_email_text_body`, `welcome_email_template_id`,
  `welcome_email_from_address`, `welcome_email_delay_seconds` so the value returned
  by `configure_welcome_email` surfaces the saved config (all default when the
  plain list/get endpoints omit them)
- `MAX_WELCOME_DELAY_SECONDS` constant (7 days) for client-side bounds checking

## [0.3.0] - 2026-04-13

### Added

- Native agent mailbox support: `create_mailbox`, `list_mailboxes`, `get_mailbox`,
  `delete_mailbox`, `list_mailbox_messages`, `delete_mailbox_message`
- `wait_for_next_message` long-poll method that returns `Ok(None)` on HTTP 408
  when no message arrives within the timeout window
- `ack_message` / `nack_message` for the at-least-once lease/ack/nack delivery model
- New types: `AgentMailbox`, `MailboxMessage`, `LeasedMessage`, `CreateMailboxParams`,
  `ListMessagesParams`

### Changed

- README "Agent Mailboxes" section now demonstrates native SDK usage instead of
  raw `reqwest` calls

## [0.2.0] - 2026-04-13

### Added

- `EuroMail::from_env()` constructor that reads `EUROMAIL_API_KEY` from environment
- `get_email_links` method for retrieving tracked links from sent emails
- `generate_insights` method for triggering AI-generated operational reports
- New response types for links and insights endpoints

### Fixed

- Repository URL in Cargo.toml now points to the correct `euromail-rust` repo

## [0.1.0] - 2026-03-15

### Added

- Initial Rust SDK for euromail transactional email API
- Email sending, batch send, cancel, and delivery status tracking
- Template management (create, update, delete, list)
- Domain registration and verification (SPF, DKIM, DMARC)
- Webhook subscriptions for delivery events
- Contact list management with bulk operations
- Suppression list management (bounces, complaints)
- Analytics queries (delivery metrics, timeseries, per-domain breakdowns)
- Inbound email receiving and routing
- API key management with scoped permissions
- GDPR data export and erasure
- Audit log access
- Dead letter inspection and retry
- Comprehensive error handling with typed error variants
- `EUROMAIL_API_URL` environment variable support for custom base URLs
