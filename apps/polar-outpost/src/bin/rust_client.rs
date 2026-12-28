//! The Outpost conformance adapter: Polar's vendored scenario harness
//! (`vendor/polar/sdk/e2e`) drives Outpost SDKs through a newline-JSON RPC
//! over stdin/stdout. On launch print `{"result": null}` (ready), then for
//! each stdin line `{"operation": ..., "arguments": ...}` respond
//! `{"result": ...}` or `{"error": "TypeName: message"}`.
//!
//! ```text
//! rust_client REDIS_URL BASE_URL
//! ```

use std::io::Write as _;

use polar_outpost::{
    BenefitQuery, EventInput, MeterQuery, Outpost, OutpostError, ReqwestTransport,
};
use polar_rsh::v2026_10::client::AccessToken;
use serde_json::{Value, json};
use tokio::io::AsyncBufReadExt as _;
use url::Url;

/// The client the harness launches: one transport, one Outpost.
type HarnessOutpost = Outpost<ReqwestTransport>;

fn main() -> std::process::ExitCode {
    let mut runtime = tokio::runtime::Builder::new_current_thread();
    runtime.enable_all();
    let runtime = match runtime.build() {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("rust_client: {error}");
            return std::process::ExitCode::FAILURE;
        }
    };
    runtime.block_on(run())
}

async fn run() -> std::process::ExitCode {
    let Some(redis_url) = std::env::args().nth(1) else {
        eprintln!("rust_client: expected REDIS_URL BASE_URL");
        return std::process::ExitCode::FAILURE;
    };
    let Some(base_url) = std::env::args().nth(2) else {
        eprintln!("rust_client: expected REDIS_URL BASE_URL");
        return std::process::ExitCode::FAILURE;
    };
    let transport = match ReqwestTransport::new() {
        Ok(transport) => transport,
        Err(error) => {
            eprintln!("rust_client: {error}");
            return std::process::ExitCode::FAILURE;
        }
    };
    let outpost = match Outpost::builder(
        AccessToken::try_new("harness-token").expect("the harness token forms a header"),
    )
    .base_url(Url::parse(&base_url).expect("the harness base URL parses"))
    .build_with(transport, &redis_url)
    {
        Ok(outpost) => outpost,
        Err(error) => {
            eprintln!("rust_client: {error}");
            return std::process::ExitCode::FAILURE;
        }
    };
    let mut outpost = outpost;
    if let Err(error) = outpost.start().await {
        eprintln!("rust_client: {error}");
        return std::process::ExitCode::FAILURE;
    }
    respond(&json!({"result": null}));
    let stdin = tokio::io::stdin();
    let mut lines = tokio::io::BufReader::new(stdin).lines();
    loop {
        let Some(line) = lines.next_line().await.expect("stdin stays readable") else {
            break;
        };
        if line.is_empty() {
            continue;
        }
        match handle(&outpost, &line).await {
            Outcome::Closed => {
                respond(&json!({"result": null}));
                break;
            }
            Outcome::Respond(response) => respond(&response),
        }
    }
    outpost.close().await;
    std::process::ExitCode::SUCCESS
}

enum Outcome {
    Respond(Value),
    Closed,
}

async fn handle(outpost: &HarnessOutpost, line: &str) -> Outcome {
    let command: Value = match serde_json::from_str(line) {
        Ok(command) => command,
        Err(error) => {
            return Outcome::Respond(error_response(&OutpostError::DecodeResponse(
                error.to_string(),
            )));
        }
    };
    let operation = command.get("operation").and_then(Value::as_str).unwrap_or("");
    let arguments = command.get("arguments").cloned().unwrap_or(Value::Null);
    match operation {
        "close" => Outcome::Closed,
        "ingest" => {
            let Ok(events) = serde_json::from_value::<Vec<EventInput>>(
                arguments.get("events").cloned().unwrap_or(Value::Null),
            ) else {
                return Outcome::Respond(error_response(&OutpostError::DecodeResponse(
                    "expected ingest arguments: {{\"events\": [...]}}".to_owned(),
                )));
            };
            for event in events {
                if let Err(error) = outpost.track(event).await {
                    return Outcome::Respond(error_response(&error));
                }
            }
            Outcome::Respond(json!({"result": null}))
        }
        "read" => {
            let Ok(query) = serde_json::from_value::<MeterQuery>(arguments) else {
                return Outcome::Respond(error_response(&OutpostError::DecodeResponse(
                    "malformed read arguments".to_owned(),
                )));
            };
            match outpost.meter(query).await {
                Ok(Some(meter)) => Outcome::Respond(json!({"result": meter})),
                Ok(None) => Outcome::Respond(json!({"result": null})),
                Err(error) => Outcome::Respond(error_response(&error)),
            }
        }
        "benefit" => {
            let Ok(query) = serde_json::from_value::<BenefitQuery>(arguments) else {
                return Outcome::Respond(error_response(&OutpostError::DecodeResponse(
                    "malformed benefit arguments".to_owned(),
                )));
            };
            match outpost.benefit(query).await {
                Ok(Some(benefit)) => Outcome::Respond(json!({"result": benefit})),
                Ok(None) => Outcome::Respond(json!({"result": null})),
                Err(error) => Outcome::Respond(error_response(&error)),
            }
        }
        "actor" => {
            let customer_id = arguments.get("customer_id").and_then(Value::as_str);
            let external_customer_id =
                arguments.get("external_customer_id").and_then(Value::as_str);
            match outpost
                .actor(customer_id.map(str::to_owned), external_customer_id.map(str::to_owned))
                .await
            {
                Ok(()) => Outcome::Respond(json!({"result": null})),
                Err(error) => Outcome::Respond(error_response(&error)),
            }
        }
        other => Outcome::Respond(json!({
            "error": format!("KeyError: '{other}'"),
        })),
    }
}

fn error_response(error: &OutpostError) -> Value {
    json!({ "error": format!("{}: {error}", error.kind()) })
}

fn respond(response: &Value) {
    let mut stdout = std::io::stdout().lock();
    serde_json::to_writer(&mut stdout, response).expect("stdout stays writable");
    stdout.write_all(b"\n").expect("stdout stays writable");
    stdout.flush().expect("stdout stays writable");
}
