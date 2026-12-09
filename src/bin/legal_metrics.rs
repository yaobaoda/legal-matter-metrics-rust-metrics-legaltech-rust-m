use legal_matter_metrics::{report_matter, InfraiClient, MatterIntake, FollowUp};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = InfraiClient::from_env()?;
    let matter = MatterIntake { signed: true, days_until_deadline: 1 };
    let decision = report_matter(&client, &matter).await?;
    let usage = client.usage_timeseries().await?;
    match decision {
        FollowUp::ContactMatterOwner => println!("follow-up queued; business metrics and account usage share one chart"),
        FollowUp::None => println!("matter is on track; account usage: {usage}"),
    }
    Ok(())
}

