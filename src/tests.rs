use std::{
    io::{self, BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    thread::{self, JoinHandle},
};

use serde_json::{Value, json};

use super::*;

const CANARY: &str = "test-canary-key-not-for-use";

enum Reply<'a> {
    Json(&'a str, String),
    Drop,
    IncompleteBody,
}

struct Mock {
    url: String,
    listener: TcpListener,
    thread: JoinHandle<(Vec<String>, Value)>,
}

impl Mock {
    fn start(reply: Reply<'static>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/search", listener.local_addr().unwrap());
        let server = listener.try_clone().unwrap();
        let thread = thread::spawn(move || {
            let (mut stream, _) = server.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let request = read_request(&stream);
            match reply {
                Reply::Json(status, body) => {
                    write!(
                        stream,
                        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    )
                    .unwrap();
                }
                Reply::Drop => {}
                Reply::IncompleteBody => {
                    stream
                        .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 20\r\n\r\n{")
                        .unwrap();
                    // Wait for the client to close the connection on timeout.
                    let _ = stream.read(&mut [0]);
                }
            }
            request
        });
        Self {
            url,
            listener,
            thread,
        }
    }

    fn finish(self) -> (Vec<String>, Value) {
        let request = self.thread.join().unwrap();
        self.listener.set_nonblocking(true).unwrap();
        assert_eq!(
            self.listener.accept().unwrap_err().kind(),
            io::ErrorKind::WouldBlock,
            "client opened an unexpected second connection"
        );
        request
    }
}

fn read_request(stream: &TcpStream) -> (Vec<String>, Value) {
    let mut reader = BufReader::new(stream);
    let mut headers = Vec::new();
    let mut content_length = None;
    loop {
        let mut line = String::new();
        assert_ne!(reader.read_line(&mut line).unwrap(), 0);
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("content-length")
        {
            content_length = Some(value.trim().parse().unwrap());
        }
        headers.push(line.to_owned());
    }

    let mut body = vec![0; content_length.unwrap()];
    reader.read_exact(&mut body).unwrap();
    (headers, serde_json::from_slice(&body).unwrap())
}

#[test]
fn minimal_request_uses_api_defaults() {
    assert_eq!(
        serde_json::to_value(SearchRequest::new("Rust ownership guide")).unwrap(),
        json!({"query": "Rust ownership guide"})
    );
    assert_eq!(
        serde_json::to_value(SearchMode::Balanced).unwrap(),
        "balanced"
    );
}

#[test]
fn credential_header_is_sensitive_and_rejects_invalid_input() {
    let header = authorization(CANARY).unwrap();
    assert!(header.is_sensitive());
    assert!(!format!("{header:?}").contains(CANARY));
    for invalid in ["", " ", "Bearer key", " key", "key\r\n", "clé"] {
        assert_eq!(Client::new(invalid).err(), Some(Error::InvalidApiKey));
    }
}

#[tokio::test]
async fn sends_all_options_and_decodes_results_summary_and_billing() {
    let documented_response = json!({
        "results": [{
            "url": "https://www.nobelprize.org/prizes/physics/2024/summary/",
            "title": "The Nobel Prize in Physics 2024",
            "published_date": "2024-10-08",
            "highlights": ["The prize went to John J. Hopfield and Geoffrey Hinton."],
            "page_text": "The prize announcement."
        }],
        "summary": {
            "text": "John J. Hopfield and Geoffrey Hinton [1].",
            "citations": [{
                "index": 1,
                "url": "https://www.nobelprize.org/prizes/physics/2024/summary/",
                "title": "The Nobel Prize in Physics 2024"
            }]
        },
        "meta": {"notices": []},
        "cost_usd": 0.003,
        "usage_count": 10,
        "service": "Search API",
        "currency": "USD"
    });
    let mock = Mock::start(Reply::Json("200 OK", documented_response.to_string()));
    let client = Client::new(CANARY).unwrap();
    let request = SearchRequest {
        query: "2024 Nobel Prize in Physics".into(),
        mode: Some(SearchMode::Fast),
        count: Some(15),
        start_date: Some("2024-10-01".into()),
        end_date: Some("2024-12-31".into()),
        highlights: Some(true),
        page_text: Some(true),
        summary: Some(true),
        include_domains: Some(vec!["nobelprize.org".into()]),
        exclude_domains: Some(vec!["example.org".into()]),
    };
    let result = client.search_at(&mock.url, &request).await.unwrap();
    let (headers, body) = mock.finish();
    assert_eq!(headers[0], "POST /search HTTP/1.1");
    assert!(headers.contains(&format!("authorization: {CANARY}")));
    assert!(headers.contains(&format!("user-agent: {USER_AGENT}")));
    assert!(headers.contains(&"content-type: application/json".to_owned()));
    assert_eq!(
        body,
        json!({
            "query": "2024 Nobel Prize in Physics",
            "mode": "fast",
            "count": 15,
            "start_date": "2024-10-01",
            "end_date": "2024-12-31",
            "highlights": true,
            "page_text": true,
            "summary": true,
            "include_domains": ["nobelprize.org"],
            "exclude_domains": ["example.org"]
        })
    );
    assert_eq!(serde_json::to_value(result).unwrap(), documented_response);
}

#[test]
fn accepts_omitted_or_null_optional_fields() {
    let response: SearchResponse = serde_json::from_value(json!({
        "results": [{"url": "https://example.com", "title": "Example", "published_date": null}],
        "summary": null,
        "meta": {},
        "cost_usd": 0.003,
        "usage_count": 10,
        "service": "Search API",
        "currency": "USD"
    }))
    .unwrap();
    assert!(response.summary.is_none());
    assert!(response.results[0].published_date.is_none());
    assert!(response.results[0].highlights.is_none());
    assert!(response.results[0].page_text.is_none());
    assert!(response.meta.notices.is_empty());
}

#[tokio::test]
async fn failures_expose_only_safe_diagnostics() {
    let failures = [
        ("401 Unauthorized", Error::Unauthorized),
        ("403 Forbidden", Error::HttpStatus(403)),
        ("422 Unprocessable Content", Error::HttpStatus(422)),
        ("429 Too Many Requests", Error::HttpStatus(429)),
        ("503 Service Unavailable", Error::HttpStatus(503)),
        ("200 OK", Error::Decode),
    ];
    for (status, expected) in failures {
        let mock = Mock::start(Reply::Json(status, format!("private response {CANARY}")));
        let client = Client::new(CANARY).unwrap();
        let error = client
            .search_at(&mock.url, &SearchRequest::new("test"))
            .await
            .unwrap_err();
        assert_eq!(error, expected);
        assert!(std::error::Error::source(&error).is_none());
        let diagnostics = format!("{error:?} {error}");
        assert!(!diagnostics.contains(CANARY));
        assert!(!diagnostics.contains("private response"));
        mock.finish();
    }
}

#[tokio::test]
async fn does_not_replay_a_dropped_request() {
    let mock = Mock::start(Reply::Drop);
    let client = Client::with_timeout(CANARY, Duration::from_secs(2)).unwrap();
    let error = client
        .search_at(&mock.url, &SearchRequest::new("test"))
        .await
        .unwrap_err();
    assert_eq!(error, Error::Transport);
    mock.finish();
}

#[tokio::test]
async fn times_out_while_reading_the_body_without_replay() {
    let mock = Mock::start(Reply::IncompleteBody);
    let client = Client::with_timeout(CANARY, Duration::from_secs(1)).unwrap();
    let error = client
        .search_at(&mock.url, &SearchRequest::new("test"))
        .await
        .unwrap_err();
    assert_eq!(error, Error::Timeout);
    mock.finish();
}
