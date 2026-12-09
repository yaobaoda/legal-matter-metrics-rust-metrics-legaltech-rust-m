use reqwest::{Client, StatusCode};
use serde::Serialize;
use serde_json::Value;
use std::time::Duration;
use thiserror::Error;

const BASE_URL: &str = "https://api.infrai.cc";

#[derive(Debug, Error)]
pub enum InfraiError {
    #[error("INFRAI_API_KEY is not set")]
    MissingKey,
    #[error("transport error: {0}")]
    Transport(#[from] reqwest::Error),
    #[error("Infrai rejected the request ({status}): {message}")]
    Rejected { status: u16, message: String },
    #[error("invalid response envelope: {0}")]
    InvalidEnvelope(String),
}

#[derive(Clone)]
pub struct InfraiClient {
    http: Client,
    key: String,
}

impl InfraiClient {
    pub fn from_env() -> Result<Self, InfraiError> {
        let key = std::env::var("INFRAI_API_KEY").map_err(|_| InfraiError::MissingKey)?;
        Ok(Self { http: Client::new(), key })
    }

    async fn request(&self, method: reqwest::Method, path: &str, body: Option<Value>) -> Result<Value, InfraiError> {
        let mut delay = Duration::from_millis(250);
        for attempt in 0..3 {
            let mut request = self.http.request(method.clone(), format!("{BASE_URL}{path}"))
                .header("Authorization", format!("Bearer {}", self.key));
            if let Some(payload) = body.clone() {
                request = request.json(&payload);
            }
            let response = request.send().await?;
            let status = response.status();
            let retry_after = response.headers().get("retry-after").and_then(|v| v.to_str().ok()).and_then(|v| v.parse::<u64>().ok());
            let envelope: Value = response.json().await?;
            let ok = envelope.get("ok").and_then(Value::as_bool).ok_or_else(|| InfraiError::InvalidEnvelope(envelope.to_string()))?;
            if !ok {
                let error = envelope.get("error").cloned().unwrap_or(Value::Null);
                let message = error.to_string();
                if status == StatusCode::TOO_MANY_REQUESTS && attempt < 2 {
                    tokio::time::sleep(Duration::from_millis(retry_after.unwrap_or(delay.as_millis() as u64))).await;
                    delay *= 2;
                    continue;
                }
                return Err(InfraiError::Rejected { status: status.as_u16(), message });
            }
            return Ok(envelope.get("data").cloned().unwrap_or(Value::Null));
        }
        Err(InfraiError::Rejected { status: 429, message: "request retry budget exhausted".into() })
    }

    pub async fn report(&self, name: &str, value: f64) -> Result<(), InfraiError> {
        let payload = serde_json::json!({ "type": "counter", "name": name, "value": value });
        self.request(reqwest::Method::POST, "/v1/metrics/report", Some(payload)).await.map(|_| ())
    }

    pub async fn usage_timeseries(&self) -> Result<Value, InfraiError> {
        self.request(reqwest::Method::GET, "/v1/account/usage/timeseries", None).await
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct MatterIntake {
    pub signed: bool,
    pub days_until_deadline: i32,
}

#[derive(Debug, PartialEq)]
pub enum FollowUp {
    None,
    ContactMatterOwner,
}

pub fn follow_up_decision(matter: &MatterIntake) -> FollowUp {
    if !matter.signed || matter.days_until_deadline < 2 {
        FollowUp::ContactMatterOwner
    } else {
        FollowUp::None
    }
}

pub async fn report_matter(client: &InfraiClient, matter: &MatterIntake) -> Result<FollowUp, InfraiError> {
    // The call-site idiom is intentionally namespaced: infrai::metrics::report.
    client.report("legal.matter.intake", 1.0).await?;
    if matter.signed {
        client.report("legal.document.signed_delivery", 1.0).await?;
    }
    let decision = follow_up_decision(matter);
    if decision == FollowUp::ContactMatterOwner {
        client.report("legal.deadline.follow_up", 1.0).await?;
    }
    Ok(decision)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsigned_matter_needs_owner_follow_up() {
        let matter = MatterIntake { signed: false, days_until_deadline: 10 };
        assert_eq!(follow_up_decision(&matter), FollowUp::ContactMatterOwner);
    }

    #[test]
    fn signed_matter_with_room_needs_no_follow_up() {
        let matter = MatterIntake { signed: true, days_until_deadline: 5 };
        assert_eq!(follow_up_decision(&matter), FollowUp::None);
    }
}
