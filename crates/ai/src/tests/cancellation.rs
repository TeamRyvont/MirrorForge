//! Cancellation at the provider boundary, measured by requests reaching a local HTTP server.
//! Responses are original synthetic messages using the providers' documented streaming formats.

use crate::anthropic::Anthropic;
use crate::model::{ChatModel, Delta, Effort, Msg, Stop, ToolDef, TurnRequest};
use crate::openai::OpenAi;
use craft_anything_evidence::ErrorCode;
use craft_anything_testkit::http::read_request;
use serde_json::json;
use std::io::Write;
use std::net::TcpListener;
use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
enum CancelAt {
    BeforeTurn,
    DuringPacing,
    BeforeRetry,
}

/// Run the actual provider while this thread counts its HTTP requests. Unlike a fixed-response
/// mock, the listener is also closed when cancellation correctly sends no request.
fn requests_before_cancellation(anthropic: bool, when: CancelAt) -> usize {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let stop = Stop::default();
    if matches!(when, CancelAt::BeforeTurn) {
        stop.stop();
    }
    let worker_stop = stop.clone();
    let worker = std::thread::spawn(move || {
        let mut model: Box<dyn ChatModel> = if anthropic {
            Box::new(Anthropic::new(Some(&url), "fixture-key".into(), "fixture-model"))
        } else {
            Box::new(OpenAi::compatible("Fixture", &format!("{url}/v1"), None, "fixture-model"))
        };
        let messages = [Msg::user_text("Read the project")];
        let tools = [ToolDef { name: "read_project".into(), description: "Read the project".into(), schema: json!({"type":"object"}) }];
        let request =
            TurnRequest { system: "Test conversation", messages: &messages, tools: &tools, effort: Effort::High, max_tokens: 100, tag: Default::default() };
        if matches!(when, CancelAt::DuringPacing) {
            model = Box::new(crate::pace::Paced { inner: model, backend: format!("cancel-before-send-{anthropic}"), gap: Duration::from_secs(60) });
            model.turn(&request, &mut |_| {}, &worker_stop).unwrap();
        }
        model.turn(
            &request,
            &mut |delta| {
                if matches!(when, CancelAt::DuringPacing) && matches!(delta, Delta::Status(_)) {
                    worker_stop.stop();
                }
            },
            &worker_stop,
        )
    });
    let mut requests = 0;
    let deadline = Instant::now() + Duration::from_secs(10);
    while !worker.is_finished() {
        assert!(Instant::now() < deadline, "provider did not finish the cancelled turn");
        let mut stream = match listener.accept() {
            Ok((stream, _)) => stream,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(1));
                continue;
            }
            Err(e) => panic!("accept: {e}"),
        };
        let (line, _) = read_request(&mut stream).unwrap();
        assert!(line.starts_with("POST "), "{line}");
        requests += 1;
        let (status, body) = if matches!(when, CancelAt::BeforeRetry) && requests == 1 {
            // Cancel before returning a recoverable refusal. The provider must check again
            // before sending its retry, not only at the beginning of the overall turn.
            stop.stop();
            (400, json!({"error":{"message":"tools are unsupported"}}).to_string())
        } else if anthropic {
            (
                200,
                super::sse(&[
                    json!({"type":"content_block_start","index":0,"content_block":{"type":"text","text":"Finished"}}),
                    json!({"type":"message_delta","delta":{"stop_reason":"end_turn"}}),
                    json!({"type":"message_stop"}),
                ]),
            )
        } else {
            (200, super::chat_sse(&[json!({"choices":[{"delta":{"content":"Finished"},"finish_reason":"stop"}]})]))
        };
        let _ =
            write!(stream, "HTTP/1.1 {status} Test\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
    }
    assert_eq!(worker.join().unwrap().unwrap_err().code, ErrorCode::Cancelled);
    requests
}

#[test]
fn stopped_providers_send_no_request() {
    let requests = [false, true].map(|anthropic| requests_before_cancellation(anthropic, CancelAt::BeforeTurn));
    assert_eq!(requests, [0, 0], "OpenAI and Anthropic must both stop before sending");
}

#[test]
fn stopping_a_paced_provider_does_not_send_the_waiting_request() {
    let requests = [false, true].map(|anthropic| requests_before_cancellation(anthropic, CancelAt::DuringPacing));
    assert_eq!(requests, [1, 1], "only the completed first turn reaches either provider");
}

#[test]
fn stopping_before_a_recoverable_refusal_prevents_the_retry() {
    assert_eq!(requests_before_cancellation(false, CancelAt::BeforeRetry), 1, "the refused request must not be retried after Stop");
}
