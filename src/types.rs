use std::collections::HashMap;

use serde::{Deserialize, Deserializer, Serialize};

/// Deserialize `null` JSON values as `Default::default()` instead of failing.
pub(crate) fn deserialize_null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}

// ---- Account ----

/// Your EuroMail account details and quota usage.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub open_tracking: Option<bool>,
    pub click_tracking: Option<bool>,
    pub id: String,
    pub name: String,
    pub email: String,
    /// Current plan name (e.g. `"free"`, `"pro"`, `"enterprise"`).
    pub plan: String,
    /// Maximum emails allowed per billing cycle.
    pub monthly_quota: i64,
    /// Emails already sent in the current billing cycle.
    pub emails_sent_this_month: i64,
    /// ISO 8601 timestamp when the quota counter resets.
    pub quota_reset_at: String,
    pub created_at: String,
}

// ---- Email Types ----

/// Parameters for sending a single email.
///
/// At minimum, `from` and `to` are required. Provide either `html_body`/`text_body`
/// directly, or reference a template via `template_alias` with `template_data`.
///
/// # Example
///
/// ```rust
/// use euromail::SendEmailParams;
///
/// let params = SendEmailParams::new("hello@yourdomain.com", "user@example.com")
///     .subject("Welcome")
///     .html_body("<h1>Hello!</h1>");
/// ```
/// Accepts a single recipient or a list of recipients.
///
/// Serializes as a string when there's exactly one recipient, or as an array
/// when there are multiple.
#[derive(Debug, Clone)]
pub enum Recipient {
    /// Single recipient: `"user@example.com"`
    One(String),
    /// Multiple recipients: `["a@example.com", "b@example.com"]`
    Many(Vec<String>),
}

impl Default for Recipient {
    fn default() -> Self {
        Recipient::One(String::new())
    }
}

impl From<String> for Recipient {
    fn from(s: String) -> Self {
        Recipient::One(s)
    }
}

impl From<&str> for Recipient {
    fn from(s: &str) -> Self {
        Recipient::One(s.to_string())
    }
}

impl From<Vec<String>> for Recipient {
    fn from(v: Vec<String>) -> Self {
        if v.len() == 1 {
            Recipient::One(v.into_iter().next().unwrap())
        } else {
            Recipient::Many(v)
        }
    }
}

impl Serialize for Recipient {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Recipient::One(s) => serializer.serialize_str(s),
            Recipient::Many(v) => v.serialize(serializer),
        }
    }
}

#[derive(Debug, Clone, Serialize, Default)]
#[non_exhaustive]
pub struct SendEmailParams {
    /// Sender address (must belong to a verified domain).
    pub from: String,
    /// Single recipient or list of recipients.
    pub to: Recipient,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cc: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bcc: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html_body: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_body: Option<String>,
    /// Use a stored template by alias instead of inline body.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_alias: Option<String>,
    /// Variables to interpolate into the template.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_data: Option<serde_json::Value>,
    /// Custom SMTP headers to include.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<serde_json::Value>,
    /// Tags for categorizing and filtering emails in analytics.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Arbitrary key-value metadata attached to the email.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, String>>,
    /// File attachments (base64-encoded content).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<Attachment>>,
    /// Prevents duplicate sends when retrying. The API de-duplicates on this key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    /// RFC 3339 timestamp for delayed sending (e.g. `"2026-05-01T09:00:00Z"`).
    /// The email is queued immediately but held until this time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_at: Option<String>,
    /// Per-email tracking override. `Some(false)` disables open/click tracking
    /// even if the account has tracking enabled; `Some(true)` forces tracking
    /// on even if the account default is off. Leave `None` to use the account default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracking: Option<bool>,
    /// Whether this is a transactional email (password reset, receipt,
    /// notification). When `Some(true)` (the server default), `List-Unsubscribe`
    /// headers are omitted so Gmail routes the message to Primary instead of
    /// Promotions. Set to `Some(false)` for marketing/newsletter emails that
    /// need one-click unsubscribe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactional: Option<bool>,
    /// Message stream slug. Routes this email through the named stream,
    /// enabling separate reputation tracking for transactional vs. marketing
    /// email. Defaults to `"transactional"`; the stream must exist on the account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<String>,
}

impl SendEmailParams {
    /// Start a new email with the required sender and recipient.
    ///
    /// Optional fields are set with chainable setters:
    ///
    /// ```rust,no_run
    /// use euromail::SendEmailParams;
    ///
    /// let params = SendEmailParams::new("sender@example.com", "user@example.com")
    ///     .subject("Hello")
    ///     .html_body("<h1>Hi</h1>")
    ///     .tag("welcome");
    /// ```
    pub fn new(from: impl Into<String>, to: impl Into<Recipient>) -> Self {
        Self {
            from: from.into(),
            to: to.into(),
            ..Self::default()
        }
    }

    /// Set the subject line.
    pub fn subject(mut self, subject: impl Into<String>) -> Self {
        self.subject = Some(subject.into());
        self
    }

    /// Set the CC recipients, replacing any previously set list.
    pub fn cc(mut self, cc: Vec<String>) -> Self {
        self.cc = Some(cc);
        self
    }

    /// Set the BCC recipients, replacing any previously set list.
    pub fn bcc(mut self, bcc: Vec<String>) -> Self {
        self.bcc = Some(bcc);
        self
    }

    /// Set the `Reply-To` address.
    pub fn reply_to(mut self, reply_to: impl Into<String>) -> Self {
        self.reply_to = Some(reply_to.into());
        self
    }

    /// Set the HTML body. Mutually exclusive with `template_alias`.
    pub fn html_body(mut self, html: impl Into<String>) -> Self {
        self.html_body = Some(html.into());
        self
    }

    /// Set the plain-text body.
    pub fn text_body(mut self, text: impl Into<String>) -> Self {
        self.text_body = Some(text.into());
        self
    }

    /// Send via a stored template alias instead of an inline body.
    pub fn template_alias(mut self, alias: impl Into<String>) -> Self {
        self.template_alias = Some(alias.into());
        self
    }

    /// Attach template variables for interpolation.
    pub fn template_data(mut self, data: serde_json::Value) -> Self {
        self.template_data = Some(data);
        self
    }

    /// Set custom SMTP headers.
    pub fn headers(mut self, headers: serde_json::Value) -> Self {
        self.headers = Some(headers);
        self
    }

    /// Replace the tag list.
    pub fn tags(mut self, tags: Vec<String>) -> Self {
        self.tags = Some(tags);
        self
    }

    /// Append a single tag, allocating the list on first call.
    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.get_or_insert_with(Vec::new).push(tag.into());
        self
    }

    /// Replace the metadata map.
    pub fn metadata(mut self, metadata: HashMap<String, String>) -> Self {
        self.metadata = Some(metadata);
        self
    }

    /// Insert a single metadata key/value, allocating the map on first call.
    pub fn metadatum(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata
            .get_or_insert_with(HashMap::new)
            .insert(key.into(), value.into());
        self
    }

    /// Replace the attachment list.
    pub fn attachments(mut self, attachments: Vec<Attachment>) -> Self {
        self.attachments = Some(attachments);
        self
    }

    /// Append a single attachment, allocating the list on first call.
    pub fn attach(mut self, attachment: Attachment) -> Self {
        self.attachments
            .get_or_insert_with(Vec::new)
            .push(attachment);
        self
    }

    /// Set an idempotency key to de-duplicate retries.
    pub fn idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }

    /// Schedule delivery for a future RFC 3339 timestamp.
    pub fn send_at(mut self, timestamp: impl Into<String>) -> Self {
        self.send_at = Some(timestamp.into());
        self
    }

    /// Override per-email open/click tracking.
    pub fn tracking(mut self, enabled: bool) -> Self {
        self.tracking = Some(enabled);
        self
    }

    /// Mark this email as transactional (`Some(true)`) or marketing (`Some(false)`).
    /// Transactional mail omits `List-Unsubscribe` headers; marketing mail
    /// includes them for Gmail/Yahoo bulk-sender compliance.
    pub fn transactional(mut self, transactional: bool) -> Self {
        self.transactional = Some(transactional);
        self
    }

    /// Route this email through a named message stream, isolating its
    /// reputation tracking from other streams on the account.
    pub fn stream(mut self, stream: impl Into<String>) -> Self {
        self.stream = Some(stream.into());
        self
    }
}

/// A file attachment for an email.
#[derive(Debug, Clone, Serialize)]
pub struct Attachment {
    pub filename: String,
    /// Base64-encoded file content.
    pub content: String,
    /// MIME type (e.g. `"application/pdf"`).
    pub content_type: String,
}

/// Response after successfully queuing an email for delivery.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SendEmailResponse {
    pub id: String,
    /// RFC 5322 Message-ID assigned by EuroMail.
    pub message_id: String,
    pub status: String,
    pub to: String,
    /// `true` when the email was sent through the sandbox transport because the
    /// sending domain is not yet verified. Sandbox sends do not reach the real
    /// recipient and are flagged with a `sandbox` tag in analytics.
    #[serde(default)]
    pub sandbox: bool,
    /// When `send_at` was supplied on the request, the RFC 3339 timestamp at
    /// which the email will be released for delivery.
    #[serde(default)]
    pub scheduled_at: Option<String>,
    pub created_at: String,
}

/// Parameters for sending multiple emails in a single request (up to 500).
#[derive(Debug, Clone, Serialize)]
pub struct SendBatchParams {
    pub emails: Vec<SendEmailParams>,
}

/// Response from a batch send. Contains both successes and per-email errors.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendBatchResponse {
    /// Successfully queued emails.
    pub data: Vec<SendEmailResponse>,
    /// Emails that failed validation, identified by their index in the request.
    #[serde(default)]
    pub errors: Vec<BatchError>,
}

/// A single error within a batch send response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchError {
    /// Zero-based index of the failed email in the request array.
    pub index: i32,
    pub error: String,
}

/// Delivery status of an email.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum EmailStatus {
    Queued,
    Processing,
    Sent,
    Delivered,
    Bounced,
    Failed,
    Rejected,
}

/// Full email record with delivery metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Email {
    pub id: String,
    pub account_id: String,
    pub domain_id: Option<String>,
    pub message_id: String,
    pub from_address: String,
    pub to_address: String,
    pub cc: Option<Vec<String>>,
    pub bcc: Option<Vec<String>>,
    pub reply_to: Option<String>,
    pub subject: String,
    pub html_body: Option<String>,
    pub text_body: Option<String>,
    pub template_id: Option<String>,
    pub template_data: Option<serde_json::Value>,
    pub status: EmailStatus,
    /// Number of delivery attempts made so far.
    pub attempts: i32,
    pub max_attempts: i32,
    /// Last error message if delivery failed.
    pub error_message: Option<String>,
    /// Raw SMTP response from the receiving server.
    pub smtp_response: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub metadata: HashMap<String, String>,
    pub headers: Option<serde_json::Value>,
    pub attachments: Option<serde_json::Value>,
    pub idempotency_key: Option<String>,
    pub operation_id: Option<String>,
    pub next_retry_at: Option<String>,
    pub scheduled_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub sent_at: Option<String>,
}

/// A delivery lifecycle event (sent, delivered, bounced, opened, clicked, etc.).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailEvent {
    #[serde(default)]
    pub raw_payload: Option<serde_json::Value>,
    #[serde(default)]
    pub link_url: Option<String>,
    #[serde(default)]
    pub ip_address: Option<String>,
    #[serde(default)]
    pub user_agent: Option<String>,
    #[serde(default)]
    pub diagnostic_code: Option<String>,
    #[serde(default)]
    pub remote_mta: Option<String>,
    pub id: String,
    pub email_id: String,
    pub account_id: String,
    /// Event type: `"sent"`, `"delivered"`, `"bounced"`, `"opened"`, `"clicked"`, etc.
    pub event_type: String,
    /// Set for bounce events: `"hard"` or `"soft"`.
    pub bounce_type: Option<String>,
    pub bounce_category: Option<String>,
    pub created_at: String,
}

/// An email together with its delivery events.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailDetail {
    pub email: Email,
    pub events: Vec<EmailEvent>,
}

// ---- Template Types ----

/// A reusable email template stored in your account.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Template {
    pub id: String,
    pub account_id: String,
    /// Unique alias used to reference this template when sending.
    pub alias: String,
    pub name: String,
    /// Subject line (supports `{{variable}}` interpolation).
    pub subject: String,
    pub html_body: Option<String>,
    pub text_body: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// Parameters for creating a new template.
#[derive(Debug, Clone, Serialize)]
pub struct CreateTemplateParams {
    /// Unique alias for referencing this template in send calls.
    pub alias: String,
    pub name: String,
    pub subject: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html_body: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_body: Option<String>,
}

/// Parameters for updating an existing template. Only provided fields are changed.
#[derive(Debug, Clone, Serialize, Default)]
pub struct UpdateTemplateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html_body: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_body: Option<String>,
}

// ---- Domain Types ----

/// A sending domain registered with your account.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Domain {
    #[serde(default)]
    pub sending_subdomain: Option<String>,
    pub id: String,
    pub account_id: String,
    pub domain: String,
    /// DKIM selector (used in the `s=` DNS record).
    pub dkim_selector: String,
    /// DKIM public key (RSA).
    #[serde(default)]
    pub dkim_public_key: Option<String>,
    pub spf_verified: bool,
    pub dkim_verified: bool,
    pub dmarc_verified: bool,
    pub return_path_verified: bool,
    pub mx_verified: bool,
    pub mx_verified_at: Option<String>,
    pub inbound_enabled: bool,
    /// DNS records keyed by purpose (e.g. `"spf"`, `"dkim"`, `"dmarc"`, `"return_path"`, `"bounce_spf"`).
    pub dns_records: HashMap<String, DnsRecord>,
    /// DNS host detected for the domain (e.g. `"cloudflare"`), or `None` before the first check.
    #[serde(default)]
    pub detected_provider: Option<String>,
    /// When `true`, mail from this domain is never sent in plain text. Missing in
    /// responses from older servers, which read as `false`.
    #[serde(default)]
    pub require_tls: bool,
    pub verified_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// Parameters for updating a domain. Only provided fields are changed; an empty
/// body changes nothing.
#[derive(Debug, Clone, Serialize, Default)]
pub struct UpdateDomainParams {
    /// Never send this domain's mail in plain text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_tls: Option<bool>,
}

/// A DNS record required for domain verification.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DnsRecord {
    /// Record type: `"TXT"`, `"CNAME"`, or `"MX"`.
    #[serde(rename = "type")]
    pub type_: String,
    /// DNS hostname (e.g. `"euromail._domainkey.yourdomain.com"`).
    pub host: String,
    /// Record value to set.
    pub value: String,
    /// MX priority (only present for MX records).
    pub priority: Option<u32>,
}

/// Result of a single DNS verification check.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationCheck {
    pub verified: bool,
    pub detail: String,
}

/// Result of a domain verification check.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainVerificationResult {
    pub domain: Domain,
    pub checks: HashMap<String, VerificationCheck>,
}

// ---- Webhook Types ----

/// A webhook endpoint subscribed to delivery events.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Webhook {
    pub id: String,
    pub account_id: String,
    /// HTTPS URL that receives POST requests with event payloads.
    pub url: String,
    /// Event types this webhook listens for (e.g. `["sent", "bounced", "opened"]`).
    pub events: Vec<String>,
    pub is_active: bool,
    /// Number of consecutive delivery failures.
    pub failure_count: Option<i32>,
    pub last_success_at: Option<String>,
    pub last_failure_at: Option<String>,
    pub last_failure_reason: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// Parameters for creating a new webhook.
#[derive(Debug, Clone, Serialize)]
pub struct CreateWebhookParams {
    /// HTTPS URL to receive webhook POST requests.
    pub url: String,
    /// Event types to subscribe to (e.g. `["sent", "bounced", "opened"]`).
    pub events: Vec<String>,
}

/// Parameters for updating a webhook.
#[derive(Debug, Clone, Serialize)]
pub struct UpdateWebhookParams {
    pub url: String,
    pub events: Vec<String>,
    pub is_active: bool,
}

/// Response from testing a webhook endpoint.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebhookTestResponse {
    pub message: String,
    /// The test payload that was sent to the webhook URL.
    pub payload: serde_json::Value,
}

// ---- Suppression Types ----

/// A suppressed email address that will not receive emails.
///
/// Suppressions are automatically created for hard bounces and spam complaints.
/// You can also add them manually.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Suppression {
    pub id: String,
    pub account_id: String,
    pub email_address: String,
    /// Reason for suppression: `"hard_bounce"`, `"complaint"`, `"manual"`, `"unsubscribe"`, or `"fbl"` (ISP feedback loop).
    pub reason: String,
    /// The email that triggered this suppression, if any.
    pub source_email_id: Option<String>,
    pub created_at: String,
}

/// Parameters for bulk-importing addresses onto the suppression list.
#[derive(Debug, Clone, Serialize)]
pub struct ImportSuppressionsParams {
    /// Addresses to suppress. Maximum 10,000 per request.
    pub emails: Vec<String>,
    /// Reason recorded for every imported address. Defaults to `"import"` if omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl ImportSuppressionsParams {
    /// Start an import with the given addresses and the server's default reason (`"import"`).
    pub fn new(emails: Vec<String>) -> Self {
        Self {
            emails,
            reason: None,
        }
    }

    /// Override the reason recorded for every imported address.
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into());
        self
    }
}

/// Result of a bulk suppression import.
#[derive(Debug, Clone, Deserialize)]
pub struct ImportSuppressionsResult {
    /// Number of addresses newly added to the suppression list (duplicates are skipped).
    pub inserted: i64,
    /// Number of addresses submitted in the request.
    pub total_requested: usize,
    /// Addresses that failed email-address validation and were not imported.
    pub invalid_addresses: Vec<String>,
}

// ---- Contact List Types ----

/// A named list of email contacts for batch operations.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContactList {
    pub id: String,
    pub account_id: String,
    pub name: String,
    pub description: Option<String>,
    /// Whether new contacts require email confirmation before becoming active.
    pub double_opt_in: bool,
    #[serde(default)]
    pub contact_count: i64,
    /// `true` when the list has a welcome email configured and enabled.
    /// Populated by responses from welcome-email endpoints; the plain list/get
    /// endpoints omit this field and it defaults to `false`.
    #[serde(default)]
    pub welcome_email_enabled: bool,
    #[serde(default)]
    pub welcome_email_subject: Option<String>,
    #[serde(default)]
    pub welcome_email_html_body: Option<String>,
    #[serde(default)]
    pub welcome_email_text_body: Option<String>,
    #[serde(default)]
    pub welcome_email_template_id: Option<String>,
    #[serde(default)]
    pub welcome_email_from_address: Option<String>,
    #[serde(default)]
    pub welcome_email_delay_seconds: i32,
    pub created_at: String,
    pub updated_at: String,
}

/// Parameters for creating a new contact list.
#[derive(Debug, Clone, Serialize)]
pub struct CreateContactListParams {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub double_opt_in: Option<bool>,
}

/// Parameters for updating a contact list.
#[derive(Debug, Clone, Serialize)]
pub struct UpdateContactListParams {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub double_opt_in: bool,
}

/// A contact within a contact list.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Contact {
    pub id: String,
    pub list_id: String,
    pub email: String,
    pub metadata: Option<serde_json::Value>,
    /// Contact status: `"active"`, `"unsubscribed"`, `"bounced"`, or `"pending"`.
    pub status: String,
    pub created_at: String,
}

/// Parameters for adding a single contact to a list.
#[derive(Debug, Clone, Serialize)]
pub struct AddContactParams {
    pub email: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,
}

/// Parameters for adding multiple contacts in a single request.
#[derive(Debug, Clone, Serialize)]
pub struct BulkAddContactsParams {
    pub contacts: Vec<AddContactParams>,
}

/// Response from a bulk contact add operation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BulkAddContactsResponse {
    /// Number of contacts actually inserted (duplicates are skipped).
    pub inserted: i64,
    pub total_requested: i64,
}

/// Query parameters for listing contacts with optional filters.
#[derive(Debug, Clone)]
pub struct ListContactsParams {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    /// Filter by contact status (e.g. `"active"`, `"unsubscribed"`).
    pub status: Option<String>,
}

/// Maximum delay (in seconds) the API accepts for a welcome email: 7 days.
pub const MAX_WELCOME_DELAY_SECONDS: i32 = 604_800;

/// Welcome email configuration for a contact list.
///
/// Returned by [`crate::EuroMail::get_welcome_email`]. The same shape (minus
/// defaults) is submitted via [`ConfigureWelcomeEmailParams`] to update it.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct WelcomeEmailConfig {
    /// When `true`, new active contacts receive a welcome email.
    pub enabled: bool,
    /// Subject line. Required when `enabled` and no `template_id` is set.
    pub subject: Option<String>,
    /// Inline HTML body. Mutually exclusive with `template_id`.
    pub html_body: Option<String>,
    /// Inline plain-text body. Mutually exclusive with `template_id`.
    pub text_body: Option<String>,
    /// When set, the template's subject/body are used and `html_body`/`text_body`
    /// are ignored. Mutually exclusive with inline bodies.
    pub template_id: Option<String>,
    /// Override the sender address. Must belong to a verified domain on this
    /// account. When `None`, the account's default from address is used.
    pub from_address: Option<String>,
    /// Delay before the welcome email is sent, in seconds. `0` is immediate.
    /// Maximum is [`MAX_WELCOME_DELAY_SECONDS`] (7 days).
    #[serde(default)]
    pub delay_seconds: i32,
}

/// Parameters for `PUT /v1/contact-lists/{id}/welcome-email`.
///
/// When `enabled` is `true`, either `template_id` or one of `html_body` /
/// `text_body` must be supplied. `template_id` and inline bodies are mutually
/// exclusive.
#[derive(Debug, Clone, Serialize, Default)]
#[non_exhaustive]
pub struct ConfigureWelcomeEmailParams {
    /// When `true`, new active contacts receive a welcome email.
    pub enabled: bool,
    /// Subject line. Required when `enabled` and no `template_id` is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Inline HTML body. Mutually exclusive with `template_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html_body: Option<String>,
    /// Inline plain-text body. Mutually exclusive with `template_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_body: Option<String>,
    /// When set, the template's subject/body are used and `html_body`/`text_body`
    /// are ignored. Mutually exclusive with inline bodies.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<String>,
    /// Override the sender address. Must belong to a verified domain on this
    /// account. When `None`, the account's default from address is used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_address: Option<String>,
    /// Delay before the welcome email is sent, in seconds. `0` is immediate.
    /// Maximum is [`MAX_WELCOME_DELAY_SECONDS`] (7 days).
    pub delay_seconds: i32,
}

impl ConfigureWelcomeEmailParams {
    /// Start a disabled welcome-email config. Turns the feature off when sent.
    ///
    /// Use [`enable`](Self::enable) to switch on, then chain setters:
    ///
    /// ```rust,no_run
    /// use euromail::ConfigureWelcomeEmailParams;
    ///
    /// let params = ConfigureWelcomeEmailParams::new()
    ///     .enable()
    ///     .subject("Welcome!")
    ///     .html_body("<h1>Hi</h1>")
    ///     .delay_seconds(120);
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// Enable the welcome email (sets `enabled: true`).
    pub fn enable(mut self) -> Self {
        self.enabled = true;
        self
    }

    /// Disable the welcome email (sets `enabled: false`).
    pub fn disable(mut self) -> Self {
        self.enabled = false;
        self
    }

    /// Set the subject line. Required when `enabled` and no `template_id` is set.
    pub fn subject(mut self, subject: impl Into<String>) -> Self {
        self.subject = Some(subject.into());
        self
    }

    /// Set the inline HTML body. Mutually exclusive with `template_id`.
    pub fn html_body(mut self, html: impl Into<String>) -> Self {
        self.html_body = Some(html.into());
        self
    }

    /// Set the inline plain-text body. Mutually exclusive with `template_id`.
    pub fn text_body(mut self, text: impl Into<String>) -> Self {
        self.text_body = Some(text.into());
        self
    }

    /// Use a stored template. Mutually exclusive with inline bodies.
    pub fn template_id(mut self, id: impl Into<String>) -> Self {
        self.template_id = Some(id.into());
        self
    }

    /// Override the sender address. Must belong to a verified domain.
    pub fn from_address(mut self, from: impl Into<String>) -> Self {
        self.from_address = Some(from.into());
        self
    }

    /// Set the delay before sending, in seconds. Capped server-side at
    /// [`MAX_WELCOME_DELAY_SECONDS`].
    pub fn delay_seconds(mut self, seconds: i32) -> Self {
        self.delay_seconds = seconds;
        self
    }
}

// ---- Analytics Types ----

/// Query parameters for analytics endpoints.
#[derive(Debug, Clone)]
pub struct AnalyticsQuery {
    /// Preset period: `"24h"`, `"7d"`, `"30d"`, or `"90d"`.
    pub period: Option<String>,
    /// Custom start date (ISO 8601).
    pub from: Option<String>,
    /// Custom end date (ISO 8601).
    pub to: Option<String>,
}

/// The time period covered by an analytics response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyticsPeriod {
    pub from: String,
    pub to: String,
    #[serde(default)]
    pub period: Option<String>,
}

/// Aggregated analytics overview (totals for the period).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyticsOverviewResponse {
    pub data: serde_json::Value,
    pub period: AnalyticsPeriod,
}

/// Query parameters for timeseries analytics.
#[derive(Debug, Clone)]
pub struct TimeseriesQuery {
    pub period: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
    /// Comma-separated metric names: `"sent,delivered,bounced,opens,clicks"`.
    pub metrics: Option<String>,
}

/// A single data point in a timeseries response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeseriesPoint {
    /// Date in `YYYY-MM-DD` format.
    pub date: String,
    pub sent: Option<i64>,
    pub delivered: Option<i64>,
    pub bounced: Option<i64>,
    pub opens: Option<i64>,
    pub clicks: Option<i64>,
}

/// Timeseries analytics response with daily data points.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeseriesResponse {
    pub data: Vec<TimeseriesPoint>,
    pub period: AnalyticsPeriod,
}

/// Query parameters for per-domain analytics.
#[derive(Debug, Clone)]
pub struct DomainAnalyticsQuery {
    pub period: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
    /// Maximum number of domains to return.
    pub limit: Option<i64>,
}

/// Deserialize a float that may be encoded as a JSON string (e.g. `"0.0"`), where
/// `null` means the value is unknown.
fn deserialize_optional_f64_or_string<'de, D>(deserializer: D) -> Result<Option<f64>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum FloatOrString {
        Float(f64),
        Str(String),
    }
    match Option::<FloatOrString>::deserialize(deserializer)? {
        None => Ok(None),
        Some(FloatOrString::Float(f)) => Ok(Some(f)),
        Some(FloatOrString::Str(s)) => s.parse().map(Some).map_err(serde::de::Error::custom),
    }
}

/// Analytics breakdown for a single sending domain.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainAnalytics {
    pub domain: String,
    pub sent: i64,
    pub delivered: i64,
    pub bounced: i64,
    /// Delivered emails to this domain that carried an open pixel. `None` when not
    /// known for every day in the period.
    #[serde(default)]
    pub opens_tracked: Option<i64>,
    /// Delivered emails to this domain whose links were tracked. `None` when not
    /// known for every day in the period.
    #[serde(default)]
    pub clicks_tracked: Option<i64>,
    /// `None` when `opens_tracked` is zero or unknown.
    #[serde(default, deserialize_with = "deserialize_optional_f64_or_string")]
    pub open_rate: Option<f64>,
    /// `None` when `clicks_tracked` is zero or unknown.
    #[serde(default, deserialize_with = "deserialize_optional_f64_or_string")]
    pub click_rate: Option<f64>,
}

/// Per-domain analytics response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainAnalyticsResponse {
    pub data: Vec<DomainAnalytics>,
    pub period: AnalyticsPeriod,
}

// ---- Audit Log Types ----

/// An audit log entry recording an account action.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLog {
    pub id: String,
    pub account_id: String,
    /// Action performed (e.g. `"domain.created"`, `"api_key.deleted"`).
    pub action: String,
    pub resource_type: String,
    pub resource_id: Option<String>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub details: Option<serde_json::Value>,
    pub created_at: String,
}

// ---- Dead Letter Types ----

/// An email that permanently failed delivery after all retry attempts.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeadLetter {
    pub stream_id: String,
    pub original_stream: String,
    pub email_id: String,
    pub account_id: String,
    pub failure_reason: String,
    pub attempt_count: i32,
    pub last_error: String,
    pub failed_at: String,
    pub payload: serde_json::Value,
}

// ---- Inbound Email Types ----

/// An email received on one of your verified domains.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InboundEmail {
    #[serde(default)]
    pub sender_country_name: Option<String>,
    #[serde(default)]
    pub sender_country: Option<String>,
    #[serde(default)]
    pub sender_helo: Option<String>,
    #[serde(default)]
    pub sender_service: Option<String>,
    #[serde(default)]
    pub sender_hostname_status: Option<String>,
    #[serde(default)]
    pub sender_hostname: Option<String>,
    pub id: String,
    pub account_id: String,
    pub domain_id: String,
    pub from_address: String,
    pub to_addresses: Vec<String>,
    pub subject: String,
    pub text_body: Option<String>,
    pub html_body: Option<String>,
    /// Size of the raw email in bytes.
    pub raw_size: i64,
    pub created_at: String,
}

// ---- Inbound Route Types ----

/// A routing rule that forwards inbound emails to a webhook URL.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InboundRoute {
    pub id: String,
    pub account_id: String,
    pub domain_id: String,
    /// Address pattern to match (e.g. `"support@"`, `"*@"`).
    pub pattern: String,
    /// Match strategy: `"prefix"`, `"exact"`, or `"catchall"`.
    pub match_type: String,
    /// Lower numbers are evaluated first.
    pub priority: i32,
    /// URL that receives matched inbound emails via POST.
    pub webhook_url: Option<String>,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
}

/// Parameters for creating an inbound routing rule.
#[derive(Debug, Clone, Serialize)]
pub struct CreateInboundRouteParams {
    /// ID of the domain this route applies to.
    pub domain_id: String,
    pub pattern: String,
    pub match_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}

/// Parameters for updating an inbound route. Only provided fields are changed.
#[derive(Debug, Clone, Serialize)]
pub struct UpdateInboundRouteParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub match_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
}

// ---- API Key Types ----

/// Parameters for creating a new API key.
#[derive(Debug, Clone, Serialize)]
pub struct CreateApiKeyParams {
    /// Human-readable name for the key.
    pub name: String,
    /// Permission scopes (e.g. `["email:send", "domains:read"]`). Omit for full access.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scopes: Option<Vec<String>>,
}

/// Response from creating an API key. Includes the full key (shown only once).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateApiKeyResponse {
    pub id: String,
    pub name: String,
    /// The full API key. Store this securely. It cannot be retrieved again.
    pub key: String,
    /// First characters of the key for identification (e.g. `"em_live_abc"`).
    pub key_prefix: String,
    pub scopes: Vec<String>,
    pub created_at: String,
}

/// An API key (without the secret portion).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKey {
    pub id: String,
    pub name: String,
    pub key_prefix: String,
    pub scopes: Vec<String>,
    pub last_used_at: Option<String>,
    pub is_active: bool,
    pub created_at: String,
}

// ---- GDPR Types ----

/// Response from a GDPR data export request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GdprExportResponse {
    pub data: GdprExportData,
    pub exported_at: String,
}

/// All personal data associated with an email address.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GdprExportData {
    pub email_address: String,
    pub emails: Vec<serde_json::Value>,
    pub events: Vec<serde_json::Value>,
    pub suppressions: Vec<serde_json::Value>,
    pub unsubscribe_events: Vec<serde_json::Value>,
    pub inbound_emails: Vec<serde_json::Value>,
}

/// Response from a GDPR erasure request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GdprEraseResponse {
    pub data: GdprEraseData,
}

/// Result of erasing all data for an email address.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GdprEraseData {
    pub email_address: String,
    /// Total number of database rows deleted across all tables.
    pub rows_deleted: i64,
    pub message: String,
}

// ---- Sub-Account Types ----

/// A sub-account managed by a parent account.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubAccount {
    pub id: String,
    pub name: String,
    pub email: String,
    pub plan: String,
    pub monthly_quota: i64,
    pub emails_sent_this_month: i64,
    pub parent_account_id: String,
    pub is_active: bool,
    pub created_at: String,
}

/// Parameters for creating a new sub-account.
#[derive(Debug, Clone, Serialize)]
pub struct CreateSubAccountParams {
    pub name: String,
    pub email: String,
    pub password: String,
    pub monthly_quota: i32,
}

/// Parameters for updating a sub-account. Only provided fields are changed.
#[derive(Debug, Clone, Serialize, Default)]
pub struct UpdateSubAccountParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub monthly_quota: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
}

// ---- Broadcast Types ----

/// Parameters for broadcasting an email to a contact list.
#[derive(Debug, Clone, Serialize, Default)]
pub struct BroadcastParams {
    pub contact_list_id: String,
    pub from_address: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html_body: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_body: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_alias: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_data: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_at: Option<String>,
    /// Per-broadcast open/click tracking override. Leave `None` to use the
    /// account default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracking: Option<bool>,
    /// Whether this is a transactional broadcast. Defaults to `false`
    /// server-side because bulk sends are typically marketing email that
    /// needs `List-Unsubscribe` headers for Gmail/Yahoo compliance. Set to
    /// `Some(true)` only for operational bulk sends (e.g. account migration
    /// notices) where unsubscribe headers are inappropriate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactional: Option<bool>,
}

/// Response from a broadcast send.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BroadcastResponse {
    pub operation_id: String,
    pub total_recipients: i32,
    pub message: String,
}

// ---- Tracking Domain Types ----

/// Response from setting a tracking domain.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackingDomainResponse {
    pub data: Domain,
    pub cname_target: String,
}

/// Response from verifying a tracking domain.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackingDomainVerification {
    pub data: Domain,
    pub tracking_check: TrackingCheck,
}

/// Result of a tracking domain CNAME check.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackingCheck {
    pub verified: bool,
    pub detail: String,
}

// ---- Newsletter Types ----

/// A newsletter draft or sent newsletter.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Newsletter {
    pub id: String,
    pub account_id: String,
    pub list_id: Option<String>,
    pub subject: String,
    pub from_address: String,
    pub html_body: Option<String>,
    pub text_body: Option<String>,
    pub template_id: Option<String>,
    pub template_data: Option<serde_json::Value>,
    pub reply_to: Option<String>,
    pub status: String,
    pub operation_id: Option<String>,
    pub scheduled_at: Option<String>,
    pub sent_at: Option<String>,
    pub total_recipients: Option<i32>,
    pub created_at: String,
    pub updated_at: String,
}

/// Parameters for creating a newsletter.
#[derive(Debug, Clone, Serialize)]
pub struct CreateNewsletterParams {
    pub list_id: String,
    pub subject: String,
    pub from_address: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html_body: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_body: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_data: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<String>,
}

/// Parameters for updating a newsletter. Only provided fields are changed.
#[derive(Debug, Clone, Serialize, Default)]
pub struct UpdateNewsletterParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html_body: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_body: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_data: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<String>,
}

/// Response from sending a newsletter.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewsletterSendResponse {
    pub operation_id: String,
    pub total_recipients: i32,
    pub message: String,
}

// ---- Signup Form Types ----

/// A signup form for collecting newsletter subscribers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignupForm {
    pub id: String,
    pub account_id: String,
    pub list_id: String,
    pub slug: String,
    pub title: String,
    pub description: Option<String>,
    pub success_message: Option<String>,
    pub redirect_url: Option<String>,
    pub custom_fields: serde_json::Value,
    pub theme: serde_json::Value,
    pub is_active: bool,
    pub form_url: String,
    pub embed_code: String,
    pub created_at: String,
    pub updated_at: String,
}

/// Parameters for creating a signup form.
#[derive(Debug, Clone, Serialize)]
pub struct CreateSignupFormParams {
    pub list_id: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub success_message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_fields: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme: Option<serde_json::Value>,
}

/// Parameters for updating a signup form. Only provided fields are changed.
#[derive(Debug, Clone, Serialize)]
pub struct UpdateSignupFormParams {
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub success_message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_fields: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme: Option<serde_json::Value>,
}

// ---- Email Validation Types ----

/// Response from validating an email address.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailValidation {
    pub email: String,
    pub valid: bool,
    pub deliverable: String,
    pub is_disposable: bool,
    pub is_role: bool,
    pub is_free: bool,
    pub mx_found: bool,
    pub reason: Option<String>,
}

// ---- Operation Types ----

/// An async operation (broadcast, newsletter send, bulk import).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Operation {
    pub id: String,
    pub account_id: String,
    pub operation_type: String,
    pub status: String,
    pub total_items: i32,
    pub completed_items: i32,
    pub failed_items: i32,
    pub error_summary: Option<serde_json::Value>,
    pub metadata: Option<serde_json::Value>,
    pub created_at: String,
    pub updated_at: String,
    pub completed_at: Option<String>,
    pub expires_at: String,
}

// ---- Billing Types ----

/// A billing plan.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BillingPlan {
    pub plan: String,
    pub monthly_quota: i64,
    pub max_domains: i32,
    pub max_templates: i32,
    pub max_webhooks: i32,
    pub max_contact_lists: i32,
    pub max_sub_accounts: i32,
    pub tracking_enabled: bool,
    pub price_cents: i32,
    pub stripe_price_id: Option<String>,
}

/// Subscription limits.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionLimits {
    pub max_domains: i32,
    pub max_templates: i32,
    pub max_webhooks: i32,
    pub tracking_enabled: bool,
    pub price_cents: i32,
}

/// Current billing subscription.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subscription {
    pub plan: String,
    pub subscription_status: String,
    pub stripe_subscription_id: Option<String>,
    pub billing_email: Option<String>,
    pub trial_ends_at: Option<String>,
    pub monthly_quota: i64,
    pub emails_sent_this_month: i64,
    pub limits: SubscriptionLimits,
}

/// Parameters for creating a Stripe checkout session.
#[derive(Debug, Clone, Default, Serialize)]
pub struct CheckoutParams {
    pub plan: String,
    pub success_url: String,
    pub cancel_url: String,
    /// `monthly` (the default) or `annual`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_period: Option<String>,
    /// Two-letter code of the country where the buyer lives or the business is
    /// based. Required for the first purchase.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Required, with `tax_number`, when `country` is outside the EU, Norway,
    /// Iceland and Liechtenstein, where only businesses can buy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_number: Option<String>,
}

/// Response containing a Stripe checkout URL.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckoutResponse {
    pub checkout_url: String,
}

/// Parameters for creating a Stripe billing portal session.
#[derive(Debug, Clone, Serialize)]
pub struct PortalParams {
    pub return_url: String,
}

/// Response containing a Stripe billing portal URL.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortalResponse {
    pub portal_url: String,
}

// ---- Link Click Stats ----

/// Per-link click statistics for a sent email.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkClickStat {
    /// The tracked URL.
    pub url: String,
    /// Total number of clicks on this link.
    pub clicks: i64,
    /// Number of unique recipients who clicked this link.
    pub unique_clicks: i64,
}

// ---- Insight Types ----

/// A single finding produced by the AI insights engine.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InsightFinding {
    /// Severity level: `"info"`, `"warn"`, or `"critical"`.
    pub severity: String,
    /// Functional area: `"deliverability"`, `"reputation"`, `"performance"`, or `"security"`.
    pub area: String,
    /// What was observed in the operational data.
    pub observation: String,
    /// Recommended action to address the finding.
    pub recommendation: String,
}

/// An AI-generated operational insights report for an account.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InsightReport {
    pub id: String,
    pub account_id: Option<String>,
    pub generated_at: String,
    pub period_start: String,
    pub period_end: String,
    /// Claude model used to generate this report.
    pub model: String,
    pub input_tokens: Option<i64>,
    pub output_tokens: Option<i64>,
    /// One- or two-sentence headline summary.
    pub summary: String,
    /// Structured findings with severity, area, observation, and recommendation.
    pub findings: Vec<InsightFinding>,
    /// Full markdown report body as returned by Claude.
    pub raw_markdown: Option<String>,
    pub acknowledged_at: Option<String>,
}

// ---- Pagination ----

/// Pagination parameters for list endpoints.
#[derive(Debug, Clone)]
pub struct ListParams {
    /// Page number (1-based).
    pub page: Option<i64>,
    /// Items per page (default varies by endpoint, max 100).
    pub per_page: Option<i64>,
}

/// A paginated response wrapping a list of items.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(bound(
    serialize = "T: Serialize",
    deserialize = "T: serde::de::DeserializeOwned"
))]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub pagination: Pagination,
}

/// Pagination metadata returned with list responses.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pagination {
    pub page: i64,
    pub per_page: i64,
    pub total: i64,
    pub total_pages: i64,
}

/// Account defaults before domain or message overrides.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct AccountTracking {
    pub open_tracking: bool,
    pub click_tracking: bool,
}
