# euromail

Official Rust SDK for the [EuroMail.dev](https://euromail.dev/) transactional email API. We run the delivery engine and email databases in Finland.

[![Crates.io](https://img.shields.io/crates/v/euromail.svg)](https://crates.io/crates/euromail)
[![docs.rs](https://docs.rs/euromail/badge.svg)](https://docs.rs/euromail)

## Installation

```toml
[dependencies]
euromail = "0.11"
tokio = { version = "1", features = ["full"] }
```

### Build requirements

TLS is provided by `reqwest`'s `rustls` feature backed by `aws-lc-rs`, which
compiles native code, so building this crate requires a C toolchain. On
Windows, `aws-lc-rs` additionally requires CMake and NASM.

## Quick Start

```rust
use euromail::{EuroMail, SendEmailParams};

#[tokio::main]
async fn main() -> Result<(), euromail::EuroMailError> {
    let client = EuroMail::new("em_live_your_api_key_here");

    let response = client.send_email(
        &SendEmailParams::new("sender@yourdomain.com", "recipient@example.com")
            .subject("Hello from EuroMail")
            .html_body("<h1>Welcome!</h1>"),
    ).await?;

    println!("Email queued: {}", response.id);
    Ok(())
}
```

## Configuration

```rust
let client = EuroMail::new("em_live_...");
```

## Sending Emails

### Direct send

```rust
use euromail::SendEmailParams;

let response = client.send_email(
    &SendEmailParams::new("noreply@yourdomain.com", "user@example.com")
        .subject("Order Confirmation")
        .html_body("<h1>Thanks for your order!</h1>")
        .text_body("Thanks for your order!")
        .reply_to("support@yourdomain.com")
        .tag("order")
        .tag("confirmation")
        .metadatum("order_id", "12345"),
).await?;
```

### Send with template

```rust
use serde_json::json;

let response = client.send_email(
    &SendEmailParams::new("noreply@yourdomain.com", "user@example.com")
        .template_alias("welcome-email")
        .template_data(json!({
            "name": "John",
            "activation_url": "https://example.com/activate/abc123"
        })),
).await?;
```

### Schedule a send

```rust
let response = client.send_email(
    &SendEmailParams::new("noreply@yourdomain.com", "user@example.com")
        .subject("Reminder")
        .text_body("Your trial ends tomorrow.")
        .send_at("2026-05-01T09:00:00Z"),
).await?;

assert_eq!(response.status, "scheduled");
// response.scheduled_at echoes back the release time.
```

### Scheduling, tracking, and marketing sends

Single sends default to `transactional = true`, which omits `List-Unsubscribe`
headers so Gmail routes the message to Primary instead of Promotions.
Keep that for password resets and receipts. For marketing or newsletter
mail, opt in to `List-Unsubscribe` with `transactional(false)` and name the
`marketing` stream:

```rust
client.send_email(
    &SendEmailParams::new("news@yourdomain.com", "user@example.com")
        .subject("This week in your inbox")
        .html_body("<p>Latest updates...</p>")
        .send_at("2026-08-01T09:00:00Z") // schedule delivery
        .tracking(true) // per-email open/click override
        .transactional(false) // adds List-Unsubscribe for marketing/newsletter mail
        .stream("marketing"), // the stream for campaigns
).await?;
```

### Send with attachments

```rust
use euromail::{SendEmailParams, Attachment};

let response = client.send_email(
    &SendEmailParams::new("noreply@yourdomain.com", "user@example.com")
        .subject("Your Invoice")
        .html_body("<p>Please find your invoice attached.</p>")
        .attach(Attachment {
            filename: "invoice.pdf".into(),
            content: base64_encoded_content,
            content_type: "application/pdf".into(),
        }),
).await?;
```

### Batch send

```rust
use euromail::SendBatchParams;

let batch = client.send_batch(&SendBatchParams {
    emails: vec![
        SendEmailParams::new("noreply@yourdomain.com", "user1@example.com")
            .subject("Hello User 1")
            .text_body("Welcome!"),
        SendEmailParams::new("noreply@yourdomain.com", "user2@example.com")
            .subject("Hello User 2")
            .text_body("Welcome!"),
    ],
}).await?;

println!("Sent: {}, Errors: {}", batch.data.len(), batch.errors.len());
```

### Retrieve and list emails

```rust
let email = client.get_email("email-uuid").await?;

let emails = client.list_emails(Some(&euromail::ListParams {
    page: Some(1),
    per_page: Some(50),
})).await?;
```

## Domains

```rust
// Register a sending domain
let domain = client.add_domain("mail.yourdomain.com").await?;
println!("Configure DNS records: {:?}", domain.dns_records);

// Trigger verification
let verification = client.verify_domain(&domain.id).await?;
if verification.fully_verified {
    println!("Domain verified!");
}

// Never send this domain's mail in plain text (needs the domains:manage scope)
let domain = client
    .update_domain(&domain.id, &UpdateDomainParams { require_tls: Some(true) })
    .await?;
assert!(domain.require_tls);

// List all domains
let domains = client.list_domains(None).await?;

// Remove a domain
client.delete_domain(&domain.id).await?;
```

## Templates

```rust
use euromail::{CreateTemplateParams, UpdateTemplateParams};

let template = client.create_template(&CreateTemplateParams {
    alias: "welcome".into(),
    name: "Welcome Email".into(),
    subject: "Welcome, {{name}}!".into(),
    html_body: Some("<h1>Welcome, {{name}}!</h1>".into()),
    text_body: None,
}).await?;

// Update
client.update_template(&template.id, &UpdateTemplateParams {
    subject: Some("Welcome to {{company}}, {{name}}!".into()),
    ..Default::default()
}).await?;

// List and delete
let templates = client.list_templates(None).await?;
client.delete_template(&template.id).await?;
```

## Webhooks

```rust
use euromail::{CreateWebhookParams, UpdateWebhookParams};

let webhook = client.create_webhook(&CreateWebhookParams {
    url: "https://yourdomain.com/webhooks/euromail".into(),
    events: vec!["sent".into(), "bounced".into(), "complained".into()],
}).await?;

// Update
client.update_webhook(&webhook.id, &UpdateWebhookParams {
    url: "https://yourdomain.com/webhooks/v2".into(),
    events: vec!["sent".into(), "bounced".into()],
    is_active: true,
}).await?;

// Send test event
let test = client.test_webhook(&webhook.id).await?;

// List and delete
let webhooks = client.list_webhooks(None).await?;
client.delete_webhook(&webhook.id).await?;
```

Supported events: `sent`, `deferred`, `bounced`, `failed`, `opened`, `clicked`, `complained`, `email.inbound`, `mailbox.message.received`, `account.auto_paused`, `insights.generated`. `sent` means the recipient's mail server accepted the message.

## Suppressions

```rust
client.add_suppression("bounced@example.com", Some("hard_bounce")).await?;

let suppressions = client.list_suppressions(None).await?;

client.delete_suppression("bounced@example.com").await?;
```

## Contact Lists

```rust
use euromail::{CreateContactListParams, AddContactParams, BulkAddContactsParams};

let list = client.create_contact_list(&CreateContactListParams {
    name: "Newsletter".into(),
    description: Some("Monthly product updates".into()),
    double_opt_in: Some(true),
}).await?;

// Add a single contact
let contact = client.add_contact(&list.id, &AddContactParams {
    email: "user@example.com".into(),
    metadata: None,
}).await?;

// Bulk add
let result = client.bulk_add_contacts(&list.id, &BulkAddContactsParams {
    contacts: vec![
        AddContactParams { email: "a@example.com".into(), metadata: None },
        AddContactParams { email: "b@example.com".into(), metadata: None },
    ],
}).await?;
println!("Inserted: {} of {}", result.inserted, result.total_requested);

// List contacts
let contacts = client.list_contacts(&list.id, None).await?;

// Remove contact and delete list
client.remove_contact(&list.id, "user@example.com").await?;
client.delete_contact_list(&list.id).await?;
```

### Welcome Email

Configure an automatic welcome email that fires when a contact becomes active.

```rust
use euromail::ConfigureWelcomeEmailParams;

client.configure_welcome_email(
    &list.id,
    &ConfigureWelcomeEmailParams::new()
        .enable()
        .subject("Welcome to the list!")
        .html_body("<h1>Thanks for subscribing.</h1>"),
).await?;

let config = client.get_welcome_email(&list.id).await?;
assert!(config.enabled);
```

`template_id` and inline bodies are mutually exclusive. `delay_seconds` accepts
`0..=MAX_WELCOME_DELAY_SECONDS` (up to 7 days).

## Inbound Email

```rust
let inbound = client.list_inbound_emails(None).await?;

let email = client.get_inbound_email("inbound-uuid").await?;
println!("From: {}, Subject: {}", email.from_address, email.subject);

client.delete_inbound_email("inbound-uuid").await?;
```

## Inbound Routes

```rust
use euromail::CreateInboundRouteParams;

// Route incoming email to a webhook
let route = client.create_inbound_route(&CreateInboundRouteParams {
    domain_id: "domain-uuid".into(),
    pattern: "support@".into(),
    match_type: "prefix".into(),
    priority: Some(10),
    webhook_url: Some("https://yourdomain.com/inbound/support".into()),
}).await?;

// List and delete
let routes = client.list_inbound_routes(None).await?;
client.delete_inbound_route(&route.id).await?;
```

## Analytics

```rust
use euromail::{AnalyticsQuery, TimeseriesQuery, DomainAnalyticsQuery};

// Overview for the last 30 days
let overview = client.get_analytics_overview(Some(&AnalyticsQuery {
    period: Some("30d".into()),
    from: None,
    to: None,
})).await?;

// Time series
let timeseries = client.get_analytics_timeseries(Some(&TimeseriesQuery {
    period: Some("7d".into()),
    from: None,
    to: None,
    metrics: Some("sent,delivered,bounced".into()),
})).await?;

// Per-domain breakdown
let domains = client.get_analytics_domains(Some(&DomainAnalyticsQuery {
    period: Some("30d".into()),
    from: None,
    to: None,
    limit: Some(10),
})).await?;

// Export as CSV
let csv = client.export_analytics_csv(None).await?;
```

## Account

```rust
let account = client.get_account().await?;
println!("Plan: {}, Used: {}/{}", account.plan, account.emails_sent_this_month, account.monthly_quota);

// Export account data (GDPR)
let export = client.export_account().await?;

// Delete account permanently
client.delete_account().await?;
```

## Audit Logs

```rust
let logs = client.list_audit_logs(None).await?;
for log in &logs.data {
    println!("{}: {} on {}", log.created_at, log.action, log.resource_type);
}
```

## Dead Letters

```rust
let dead_letters = client.list_dead_letters(None).await?;

client.retry_dead_letter("dead-letter-uuid").await?;

client.delete_dead_letter("dead-letter-uuid").await?;
```

## Error Handling

All methods return `Result<T, EuroMailError>`:

```rust
use euromail::EuroMailError;

match client.send_email(&params).await {
    Ok(response) => println!("Sent: {}", response.id),
    Err(EuroMailError::Authentication(msg)) => {
        eprintln!("Invalid API key: {msg}");
    }
    Err(EuroMailError::Validation { code, message }) => {
        eprintln!("Validation error [{code}]: {message}");
    }
    Err(EuroMailError::RateLimit { retry_after, message }) => {
        eprintln!("Rate limited: {message}");
        if let Some(secs) = retry_after {
            tokio::time::sleep(std::time::Duration::from_secs(secs)).await;
        }
    }
    Err(EuroMailError::NotFound(msg)) => {
        eprintln!("Not found: {msg}");
    }
    Err(EuroMailError::Api { status, code, message }) => {
        eprintln!("API error [{status}] {code}: {message}");
    }
    Err(EuroMailError::Http(e)) => {
        eprintln!("Network error: {e}");
    }
}
```

| Variant | HTTP Status | Description |
|---|---|---|
| `Authentication` | 401 | Invalid or missing API key |
| `Validation` | 422 | Invalid request parameters |
| `RateLimit` | 429 | Too many requests (includes `retry_after`) |
| `NotFound` | 404 | Resource does not exist |
| `Api` | 4xx/5xx | Other API errors |
| `Http` | - | Network or transport errors |

## Agent Mailboxes

Agent mailboxes provide persistent email addresses for AI agents with at-least-once message delivery via a lease/ack/nack model. The SDK wraps the full flow natively:

```rust
use euromail::{CreateMailboxParams, EuroMail};

# async fn run() -> Result<(), euromail::EuroMailError> {
let client = EuroMail::from_env();

// Create a mailbox (omit local_part/domain_id for a server-generated address)
let mailbox = client.create_mailbox(&CreateMailboxParams {
    display_name: Some("Support Agent".into()),
    ..Default::default()
}).await?;

loop {
    // Long-poll for the next message. Returns Ok(None) on HTTP 408
    // (no message available within the timeout window).
    let Some(leased) = client.wait_for_next_message(&mailbox.id, Some(30)).await? else {
        continue;
    };

    match handle(&leased.data).await {
        Ok(_) => {
            // Ack when done. The message will not be redelivered
            client.ack_message(&mailbox.id, &leased.data.id, &leased.lease_token).await?;
        }
        Err(_) => {
            // Nack returns the message to the queue for retry
            client.nack_message(&mailbox.id, &leased.data.id, &leased.lease_token).await?;
        }
    }
}
# }
# async fn handle(_msg: &euromail::MailboxMessage) -> Result<(), euromail::EuroMailError> { Ok(()) }
```

### Retrying a mailbox send

`reply_to_message`, `reply_to_thread` and `send_mailbox_message` take an optional `idempotency_key`. Say a send times out and you send it again with the same key: the API doesn't send a second email. It returns the first one, with the same `id`, `message_id` and `thread_id`, and the retry costs no quota.

```rust
use euromail::{EuroMail, ReplyToMessageParams};

# async fn run(mailbox_id: &str, message_id: &str) -> Result<(), euromail::EuroMailError> {
let client = EuroMail::from_env();

// One key per message you mean to send.
let params = ReplyToMessageParams::new()
    .text_body("Thanks, your order is on its way.")
    .idempotency_key(format!("reply-{message_id}"));

let first = client.reply_to_message(mailbox_id, message_id, params.clone()).await?;
// The same request again, for example after a timeout: nothing new is sent.
let retry = client.reply_to_message(mailbox_id, message_id, params).await?;
assert_eq!(first.id, retry.id);
# Ok(())
# }
```

A key is kept for 7 days and belongs to one mailbox. If you reuse it for a different message, or on another of the three methods, the call fails with `EuroMailError::Api { status: 409, .. }` and nothing is sent. Retrying won't help; use a new key. These keys have nothing to do with `SendEmailParams::idempotency_key` on `send_email`.

Other methods:

- Mailboxes: `list_mailboxes`, `get_mailbox`, `delete_mailbox`
- Messages: `list_mailbox_messages`, `delete_mailbox_message`, `search_mailbox_messages`, `reply_to_message`, `send_mailbox_message`, `update_message_labels`, `get_message_attachment_urls`
- Threads: `list_mailbox_threads`, `get_mailbox_thread`, `reply_to_thread`
- Contacts & analytics: `list_mailbox_contacts`, `get_mailbox_analytics`
- Auto-responder: `update_auto_responder`

See the [Agent Mailboxes guide](https://euromail.dev/docs/guides/agent-mailboxes/) for the full flow, duplicate handling, and horizontal scaling patterns.

## License

MIT

## Tracking and mailbox settings

Changing the sending subdomain with `update_sending_subdomain` resets DNS verification. Publish the returned records and verify the domain again. Use `update_mailbox` to skip spam webhooks while retaining messages. Set both open and click tracking defaults with `set_account_tracking` using an account admin key.

An `opened_proxy` event records an image fetch. Keep these out of human open counts. A `cc_failed` or `bcc_failed` event describes the copy recipient in the event payload, independently of the primary recipient.
