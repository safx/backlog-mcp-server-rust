#![cfg(feature = "client")]

use backlog_api_core::Result;
use backlog_client::Client;
use backlog_rate_limit::RateLimitApi;
use std::env;

/// Checks a live space when both `BACKLOG_BASE_URL` and `BACKLOG_API_KEY` are set.
#[tokio::test]
async fn test_get_rate_limit_integration() -> Result<()> {
    let (Ok(base_url), Ok(api_key)) = (env::var("BACKLOG_BASE_URL"), env::var("BACKLOG_API_KEY"))
    else {
        eprintln!("Skipping live test. Set BACKLOG_BASE_URL and BACKLOG_API_KEY to run it.");
        return Ok(());
    };

    let client = Client::new(&base_url)?.with_api_key(api_key);
    let limits = RateLimitApi::new(client).get_rate_limit().await?.rate_limit;
    for (operation, quota) in [
        ("read", limits.read),
        ("update", limits.update),
        ("search", limits.search),
        ("icon", limits.icon),
    ] {
        println!(
            "{operation} operations remaining {}/{}",
            quota.remaining, quota.limit
        );
        assert!(quota.limit > 0, "{operation} limit must be positive");
        assert!(
            (0..=quota.limit).contains(&quota.remaining),
            "{operation} remaining count is out of range"
        );
        assert!(quota.reset > 0, "{operation} reset time must be positive");
    }
    Ok(())
}
