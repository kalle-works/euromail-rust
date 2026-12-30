use euromail::{CheckoutParams, EuroMail};
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

/// The buyer's details are sent when given and left out when not.
#[tokio::test]
async fn test_create_checkout_sends_the_buyer() {
    let server = MockServer::start().await;
    let client = EuroMail::with_base_url("test-key", server.uri());
    let bare = serde_json::json!({
        "plan": "starter",
        "success_url": "https://a.example",
        "cancel_url": "https://b.example"
    });
    let mut full = bare.clone();
    full["country"] = "CL".into();
    full["company_name"] = "Acme SpA".into();
    full["tax_number"] = "12.345.678-K".into();
    for body in [bare, full] {
        Mock::given(method("POST"))
            .and(path("/v1/billing/checkout"))
            .and(body_json(body))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "data": { "checkout_url": "https://checkout.example/1" }
            })))
            .expect(1)
            .mount(&server)
            .await;
    }
    let params = CheckoutParams {
        plan: "starter".into(),
        success_url: "https://a.example".into(),
        cancel_url: "https://b.example".into(),
        ..Default::default()
    };
    client.create_checkout(&params).await.unwrap();
    client
        .create_checkout(&CheckoutParams {
            country: Some("CL".into()),
            company_name: Some("Acme SpA".into()),
            tax_number: Some("12.345.678-K".into()),
            ..params
        })
        .await
        .unwrap();
}
