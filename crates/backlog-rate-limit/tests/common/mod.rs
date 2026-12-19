use serde_json::{json, Value};

pub fn rate_limit_json() -> Value {
    json!({
        "rateLimit": {
            "read":   { "limit": 600, "remaining": 598, "reset": 1_603_881_873 },
            "update": { "limit": 150, "remaining": 149, "reset": 1_603_881_874 },
            "search": { "limit": 150, "remaining": 150, "reset": 1_603_881_875 },
            "icon":   { "limit": 60,  "remaining": 59,  "reset": 1_603_881_876 }
        }
    })
}
