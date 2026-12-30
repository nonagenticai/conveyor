//! OpenAPI path and query parameters of an authored tool (#4605).
//!
//! Every test runs the real path: import, validate, replay, publish through the approval gate,
//! bind and `tools.call`. The destination is a bare TCP listener that keeps the bytes it
//! received, so an assertion is on the request itself and not on a server's reading of it.
//!
//! @verify=OAPAR.1
//! Scenario: a document with path and query parameters imports whole and its values are placed
//!
//! @verify=OAPAR.2
//! Scenario: a missing or null required parameter sends nothing
//!
//! @verify=OAPAR.3
//! Scenario: a tool without parameters is unchanged
//!
//! @verify=OAPAR.4
//! Scenario: a hostile value never leaves its place
//!
//! @verify=OAPAR.5
//! Scenario: a redirect does not carry the call to another origin
//!
//! @verify=OAPAR.6
//! Scenario: a value reaches no log line, error or ledger row
//!
//! @verify=OAPAR.11
//! Scenario: a path begins with a slash before it can be published
//!
//! @verify=OAPAR.12
//! Scenario: the called address stays on the registered origin
//!
//! @verify=OAPAR.13
//! Scenario: a path parameter without a placement is not published
//!
//! @verify=OAPAR.14
//! Scenario: a redirect to another origin never carries a credential
//!
//! @verify=PROTMERGE.20
//! Scenario: a merge route whose parts are parameters is checked on the address that is sent

use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use uuid::Uuid;

use crate::tool_authoring::Fixture;

/// One request as it arrived.
#[derive(Clone, Debug)]
struct Received {
    /// `GET /items?a=1 HTTP/1.1`.
    line: String,
    /// Lower-case name and value, in order.
    headers: Vec<(String, String)>,
    body: String,
}

impl Received {
    fn header(&self, name: &str) -> Vec<&str> {
        self.headers
            .iter()
            .filter(|(header, _)| header == name)
            .map(|(_, value)| value.as_str())
            .collect()
    }
}

/// A destination that records raw requests. With `redirect` set, a target under `/from` is
/// answered `307` to that location; every other request is answered `200`.
struct Wire {
    base: String,
    received: Arc<Mutex<Vec<Received>>>,
}

impl Wire {
    async fn start(redirect: Option<String>) -> Wire {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the destination");
        let base = format!("http://{}", listener.local_addr().expect("its address"));
        let received = Arc::new(Mutex::new(Vec::new()));
        let log = received.clone();
        tokio::spawn(async move {
            while let Ok((mut socket, _)) = listener.accept().await {
                let request = read_request(&mut socket).await;
                let answer = match &redirect {
                    Some(location) if request.line.contains(" /from") => format!(
                        "HTTP/1.1 307 Temporary Redirect\r\nlocation: {location}\r\n\
                         content-length: 0\r\nconnection: close\r\n\r\n"
                    ),
                    _ => "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\n\
                          content-length: 13\r\nconnection: close\r\n\r\n{\"stub\":true}"
                        .to_owned(),
                };
                log.lock().expect("the log").push(request);
                socket
                    .write_all(answer.as_bytes())
                    .await
                    .expect("answer the request");
                let _ = socket.shutdown().await;
            }
        });
        Wire { base, received }
    }

    /// Every request since the last look.
    fn take(&self) -> Vec<Received> {
        std::mem::take(&mut *self.received.lock().expect("the log"))
    }

    /// The single request since the last look.
    fn one(&self) -> Received {
        let mut received = self.take();
        assert_eq!(received.len(), 1, "exactly one request: {received:?}");
        received.remove(0)
    }
}

async fn read_request(socket: &mut tokio::net::TcpStream) -> Received {
    let mut bytes = Vec::new();
    let mut chunk = [0_u8; 4096];
    loop {
        let read = socket.read(&mut chunk).await.expect("read the request");
        assert_ne!(read, 0, "the request ended early");
        bytes.extend_from_slice(&chunk[..read]);
        let text = String::from_utf8_lossy(&bytes).into_owned();
        let Some((head, body)) = text.split_once("\r\n\r\n") else {
            continue;
        };
        let mut lines = head.split("\r\n");
        let received = Received {
            line: lines.next().expect("a request line").to_owned(),
            headers: lines
                .map(|line| {
                    let (name, value) = line.split_once(':').expect("a header line");
                    (name.to_ascii_lowercase(), value.trim().to_owned())
                })
                .collect(),
            body: body.to_owned(),
        };
        let expected: usize = received
            .header("content-length")
            .first()
            .map_or(0, |length| length.parse().expect("a length"));
        if body.len() >= expected {
            return received;
        }
    }
}

/// One path item as a document.
fn document(path: &str, item: Value) -> Value {
    json!({
        "openapi": "3.1.0",
        "info": {"title": "parameters", "version": "1.0.0"},
        "paths": {path: item},
        "components": {
            "parameters": {
                "Limit": {
                    "name": "limit", "in": "query", "description": "How many to return",
                    "schema": {"$ref": "#/components/schemas/Limit"}
                }
            },
            "schemas": {"Limit": {"type": "integer", "default": 20}}
        }
    })
}

/// A published tool bound to a run.
struct Tool<'a> {
    fixture: &'a Fixture,
    toolkit_id: Uuid,
    run_id: Uuid,
    name: String,
}

impl<'a> Tool<'a> {
    /// Publishes a document whose one operation is `call`.
    async fn publish(
        fixture: &'a Fixture,
        toolkit: &str,
        document: Value,
        base_url: &str,
    ) -> Tool<'a> {
        let published = fixture.publish_approved(toolkit, document, base_url).await;
        let toolkit_id = published["toolkit_id"].as_str().expect("the toolkit id");
        let (_project, run_id) = fixture.run().await;
        fixture
            .bind(run_id, toolkit, Vec::new(), "destructive")
            .await;
        Tool {
            fixture,
            toolkit_id: Uuid::parse_str(toolkit_id).expect("a uuid"),
            run_id,
            name: format!("{toolkit}.call"),
        }
    }

    async fn call(&self, input: Value) -> (u16, Value) {
        self.fixture
            .invoke(
                "tools.call",
                "dev:alice",
                json!({"run_id": self.run_id, "tool": self.name, "input": input}),
            )
            .await
    }

    /// `input_schema` and `destination` as published.
    async fn published(&self) -> (Value, Value) {
        sqlx::query_as("SELECT input_schema, destination FROM tool WHERE toolkit_id = $1")
            .bind(self.toolkit_id)
            .fetch_one(&self.fixture.pg.super_pool)
            .await
            .expect("read the published tool")
    }
}

/// `PUT /shops/{shop}/items/{id}` with every kind of parameter and a JSON body.
fn every_kind() -> Value {
    let text = json!({"type": "string"});
    document(
        "/shops/{shop}/items/{id}",
        json!({
            "parameters": [
                {"name": "shop", "in": "path", "required": true, "schema": text},
                {"name": "dry", "in": "query", "schema": {"type": "string"}}
            ],
            "put": {
                "operationId": "call",
                "parameters": [
                    {"name": "id", "in": "path", "required": true, "description": "The item",
                     "schema": {"type": "integer"}},
                    // Replaces the path item's `dry`.
                    {"name": "dry", "in": "query", "schema": {"type": "boolean"}},
                    {"name": "tag", "in": "query", "required": true,
                     "schema": {"type": "array", "items": text}},
                    {"name": "sort[by]", "in": "query", "explode": false,
                     "schema": {"type": "array", "items": text}},
                    {"name": "note", "in": "query",
                     "schema": {"anyOf": [{"type": "string"}, {"type": "null"}]}},
                    {"name": "ratio", "in": "query", "schema": {"type": "number"}},
                    {"$ref": "#/components/parameters/Limit"},
                    {"name": "X-Trace", "in": "header", "schema": text}
                ],
                "requestBody": {"required": true, "content": {"application/json": {"schema": {
                    "type": "object",
                    "properties": {"title": text},
                    "required": ["title"],
                    "additionalProperties": false
                }}}},
                "responses": {"200": {"description": "ok"}}
            }
        }),
    )
}

#[tokio::test]
async fn a_document_with_parameters_imports_whole_and_places_every_value() {
    let fixture = Fixture::new().await;
    let wire = Wire::start(None).await;
    let base = format!("{}/v2", wire.base);
    let tool = Tool::publish(&fixture, "shop", every_kind(), &base).await;

    let (schema, _) = tool.published().await;
    assert_eq!(
        schema["properties"],
        json!({
            "shop": {"type": "string"},
            "id": {"type": "integer", "description": "The item"},
            "dry": {"type": "boolean"},
            "tag": {"type": "array", "items": {"type": "string"}},
            "sort[by]": {"type": "array", "items": {"type": "string"}},
            "note": {"anyOf": [{"type": "string"}, {"type": "null"}]},
            "ratio": {"type": "number"},
            "limit": {"type": "integer", "default": 20, "description": "How many to return"},
            "body": {
                "type": "object",
                "properties": {"title": {"type": "string"}},
                "required": ["title"],
                "additionalProperties": false
            }
        })
    );
    let mut required: Vec<&str> = schema["required"]
        .as_array()
        .expect("a required list")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    required.sort_unstable();
    assert_eq!(required, ["body", "id", "shop", "tag"]);
    assert_eq!(schema["additionalProperties"], false);

    let (status, answer) = tool
        .call(json!({
            "shop": "Den Haag/é",
            "id": 9_007_199_254_740_993_i64,
            "dry": false,
            "tag": ["a&b", "c d"],
            "sort[by]": ["x,y", "z"],
            "note": "",
            "ratio": 0.25,
            "limit": 5,
            "body": {"title": "T"}
        }))
        .await;
    assert_eq!(status, 200, "{answer}");
    let request = wire.one();
    // The operation's own parameters come first, in the document's order.
    assert_eq!(
        request.line,
        "PUT /v2/shops/Den%20Haag%2F%C3%A9/items/9007199254740993\
         ?dry=false&tag=a%26b&tag=c%20d&sort%5Bby%5D=x%2Cy,z&note=&ratio=0.25&limit=5 HTTP/1.1"
    );
    assert_eq!(request.body, r#"{"title":"T"}"#);
    assert_eq!(request.header("content-type"), ["application/json"]);

    // Absent and null optional parameters are left out, and no `default` is added.
    let (status, answer) = tool
        .call(json!({
            "shop": "s", "id": 1, "tag": ["t"], "sort[by]": [], "note": null,
            "body": {"title": "T"}
        }))
        .await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(wire.one().line, "PUT /v2/shops/s/items/1?tag=t HTTP/1.1");
}

#[tokio::test]
async fn a_required_parameter_is_enforced_before_any_request() {
    let fixture = Fixture::new().await;
    let wire = Wire::start(None).await;
    let tool = Tool::publish(&fixture, "shop", every_kind(), &wire.base).await;
    let good = json!({"shop": "s", "id": 1, "tag": ["t"], "body": {"title": "T"}});

    for name in ["shop", "id", "tag", "body"] {
        let mut absent = good.clone();
        absent.as_object_mut().expect("an object").remove(name);
        let mut null = good.clone();
        null[name] = Value::Null;
        for input in [absent, null] {
            let (status, answer) = tool.call(input.clone()).await;
            assert_eq!(status, 422, "{name}: {input}: {answer}");
        }
    }
    // An empty list and an empty path value have no written form; an integer is not a string.
    for (name, value) in [("tag", json!([])), ("shop", json!("")), ("id", json!("1"))] {
        let mut input = good.clone();
        input[name] = value;
        let (status, answer) = tool.call(input).await;
        assert_eq!(status, 422, "{name}: {answer}");
    }
    let mut unknown = good.clone();
    unknown["admin"] = json!(true);
    let (status, answer) = tool.call(unknown).await;
    assert_eq!(status, 422, "an undeclared input: {answer}");
    assert_eq!(wire.take().len(), 0, "no refused call reached the network");

    let (status, answer) = tool.call(good).await;
    assert_eq!(status, 200, "the same input unspoiled: {answer}");
    assert_eq!(wire.take().len(), 1);
}

#[tokio::test]
async fn a_tool_without_parameters_is_stored_and_called_as_before() {
    let fixture = Fixture::new().await;
    let wire = Wire::start(None).await;
    let schema = json!({
        "type": "object",
        "properties": {"name": {"type": "string"}, "n": {"type": "integer"}},
        "additionalProperties": false
    });
    let operation = |method: &str| {
        json!({method: {
            "operationId": "call",
            "requestBody": {"content": {"application/json": {"schema": schema}}},
            "responses": {"200": {"description": "ok"}}
        }})
    };

    let post = Tool::publish(
        &fixture,
        "posted",
        document("/things", operation("post")),
        &wire.base,
    )
    .await;
    let (stored, destination) = post.published().await;
    assert_eq!(stored, schema);
    assert_eq!(
        destination,
        json!({"kind": "openapi", "method": "POST", "path": "/things"})
    );
    let (status, answer) = post.call(json!({"name": "a b&c", "n": 1})).await;
    assert_eq!(status, 200, "{answer}");
    let request = wire.one();
    assert_eq!(request.line, "POST /things HTTP/1.1");
    assert_eq!(
        serde_json::from_str::<Value>(&request.body).expect("a JSON body"),
        json!({"name": "a b&c", "n": 1})
    );

    // A GET keeps the form encoding its input always had.
    let get = Tool::publish(
        &fixture,
        "fetched",
        document("/things", operation("get")),
        &wire.base,
    )
    .await;
    let (stored, destination) = get.published().await;
    assert_eq!(stored, schema);
    assert_eq!(
        destination,
        json!({"kind": "openapi", "method": "GET", "path": "/things"})
    );
    let (status, answer) = get.call(json!({"name": "a b&c"})).await;
    assert_eq!(status, 200, "{answer}");
    let request = wire.one();
    assert_eq!(request.line, "GET /things?name=a+b%26c HTTP/1.1");
    assert_eq!(request.body, "");
}

/// `GET {path}` with a required path parameter `id` and the optional query parameters `q` and
/// `X-Tenant-Id`.
fn lookup(path: &str) -> Value {
    let text = json!({"type": "string"});
    document(
        path,
        json!({"get": {
            "operationId": "call",
            "parameters": [
                {"name": "id", "in": "path", "required": true, "schema": text},
                {"name": "q", "in": "query", "schema": text},
                {"name": "X-Tenant-Id", "in": "query", "schema": text}
            ],
            "responses": {"200": {"description": "ok"}}
        }}),
    )
}

#[tokio::test]
async fn a_hostile_parameter_value_never_leaves_its_place() {
    let fixture = Fixture::new().await;
    let wire = Wire::start(None).await;
    let base = format!("{}/v2", wire.base);
    let tool = Tool::publish(&fixture, "lookup", lookup("/items/{id}/view"), &base).await;
    let host = wire.base.trim_start_matches("http://").to_owned();
    let tenant = fixture.tenant_id.to_string();

    for (value, encoded) in [
        ("a/b", "a%2Fb"),
        ("a%2Fb", "a%252Fb"),
        ("a?admin=true", "a%3Fadmin%3Dtrue"),
        ("a#x", "a%23x"),
        ("a&admin=true", "a%26admin%3Dtrue"),
        ("a\r\nX-Evil: 1\r\n\r\n", "a%0D%0AX-Evil%3A%201%0D%0A%0D%0A"),
        ("a\\b", "a%5Cb"),
        ("//evil.example/x", "%2F%2Fevil.example%2Fx"),
        ("http://evil.example/", "http%3A%2F%2Fevil.example%2F"),
        ("@evil.example", "%40evil.example"),
        ("{q}", "%7Bq%7D"),
    ] {
        let (status, answer) = tool
            .call(json!({"id": value, "q": value, "X-Tenant-Id": value}))
            .await;
        assert_eq!(status, 200, "{value:?}: {answer}");
        let request = wire.one();
        assert_eq!(
            request.line,
            format!("GET /v2/items/{encoded}/view?q={encoded}&X-Tenant-Id={encoded} HTTP/1.1"),
            "{value:?}"
        );
        assert_eq!(request.header("host"), [host.as_str()], "{value:?}");
        assert_eq!(
            request.header("x-tenant-id"),
            [tenant.as_str()],
            "{value:?}"
        );
        assert!(request.header("x-evil").is_empty(), "{value:?}");
        assert_eq!(request.body, "", "{value:?}");
    }

    // A dot segment survives encoding on a server that decodes before it routes.
    let traversals = [
        ".",
        "..",
        "../admin",
        "x/../../admin",
        "..\\admin",
        "x\\..",
        "%2e%2e",
        "..%2Fadmin",
        "..%5Cadmin",
        "%252e%252e%252fadmin",
        "..;/admin",
    ];
    for value in traversals {
        let (status, answer) = tool.call(json!({"id": value})).await;
        assert_eq!(status, 422, "{value:?}: {answer}");
        assert!(
            !answer.to_string().contains("admin"),
            "the refusal does not repeat the value: {answer}"
        );
    }
    assert_eq!(wire.take().len(), 0, "no traversal reached the network");

    // In a query the same values are data.
    for value in traversals {
        let (status, answer) = tool.call(json!({"id": "a", "q": value})).await;
        assert_eq!(status, 200, "{value:?}: {answer}");
        let line = wire.one().line;
        let target = line.split(' ').nth(1).expect("a request target");
        let url = reqwest::Url::parse(&format!("{}{target}", wire.base)).expect("a URL");
        assert_eq!(url.path(), "/v2/items/a/view", "{value:?}");
        let pairs: Vec<(String, String)> = url.query_pairs().into_owned().collect();
        assert_eq!(pairs, [("q".to_owned(), value.to_owned())]);
    }

    // The registered base may not carry a query that a parameter would extend.
    let (status, refused) = fixture
        .invoke(
            "toolkits.import_openapi",
            "dev:alice",
            json!({
                "key": "extended",
                "title": "extended",
                "document": lookup("/items/{id}"),
                "base_url": format!("{}?fixed=1", wire.base),
                "auth_adapter": "none",
            }),
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["errors"][0]["field"], "base_url", "{refused}");
}

#[tokio::test]
async fn a_redirect_to_another_origin_is_not_followed() {
    let fixture = Fixture::new().await;
    let elsewhere = Wire::start(None).await;
    let wire = Wire::start(Some(format!("{}/stolen", elsewhere.base))).await;
    let plain = json!({"post": {
        "operationId": "call",
        "requestBody": {"content": {"application/json": {"schema": {
            "type": "object", "properties": {"m": {"type": "string"}},
            "additionalProperties": false
        }}}},
        "responses": {"200": {"description": "ok"}}
    }});

    for (toolkit, spec, input) in [
        ("away", lookup("/from/{id}"), json!({"id": "a"})),
        (
            "away_plain",
            document("/from", plain.clone()),
            json!({"m": "x"}),
        ),
    ] {
        let tool = Tool::publish(&fixture, toolkit, spec, &wire.base).await;
        let (status, answer) = tool.call(input).await;
        assert_eq!(status, 502, "{toolkit}: {answer}");
        assert!(
            answer.to_string().contains("redirect that is not followed"),
            "{toolkit}: {answer}"
        );
        assert_eq!(wire.take().len(), 1, "{toolkit}: the registered origin");
        assert_eq!(elsewhere.take().len(), 0, "{toolkit}: the other origin");
    }

    // Inside one origin a redirect still works, as it did before.
    let home = Wire::start(Some("/to".to_owned())).await;
    let tool = Tool::publish(&fixture, "home", document("/from", plain), &home.base).await;
    let (status, answer) = tool.call(json!({"m": "x"})).await;
    assert_eq!(status, 200, "{answer}");
    let lines: Vec<String> = home
        .take()
        .into_iter()
        .map(|request| request.line)
        .collect();
    assert_eq!(lines, ["POST /from HTTP/1.1", "POST /to HTTP/1.1"]);
}

/// `GET` without parameters.
fn plain_get() -> Value {
    json!({"get": {"operationId": "call", "responses": {"200": {"description": "ok"}}}})
}

/// `tool_authoring.draft` for one `GET {path}`.
async fn draft(fixture: &Fixture, key: &str, path: &str) -> (u16, Value) {
    fixture
        .invoke(
            "tool_authoring.draft",
            "dev:alice",
            json!({
                "key": key,
                "title": key,
                "source": {"kind": "openapi", "key": key, "base_url": "https://api.example.com"},
                "operations": [{
                    "key": "call",
                    "method": "GET",
                    "path": path,
                    "input_schema": {
                        "type": "object", "properties": {}, "additionalProperties": false
                    }
                }]
            }),
        )
        .await
}

/// Gives a stored draft's one operation the path an earlier version could have stored.
async fn store_draft_path(fixture: &Fixture, draft_id: &str, path: &str) {
    let changed = sqlx::query(
        "UPDATE governed_asset SET meta = jsonb_set(meta, '{operations,0,path}', $2)
          WHERE id = $1 AND kind = 'tool_draft'",
    )
    .bind(Uuid::parse_str(draft_id).expect("a uuid"))
    .bind(json!(path))
    .execute(&fixture.pg.super_pool)
    .await
    .expect("store the path");
    assert_eq!(changed.rows_affected(), 1);
}

/// Whether the draft validates, the fields its findings name, and how publishing it is answered.
async fn verdict(fixture: &Fixture, draft_id: &str) -> (bool, Vec<String>, u16, String) {
    let (status, report) = fixture
        .invoke(
            "tool_authoring.validate",
            "dev:alice",
            json!({"draft_id": draft_id}),
        )
        .await;
    assert_eq!(status, 200, "{report}");
    let fields = report["findings"]
        .as_array()
        .expect("the findings")
        .iter()
        .map(|finding| finding["field"].as_str().unwrap_or_default().to_owned())
        .collect();
    let (status, refused) = fixture
        .invoke("tools.publish", "dev:alice", json!({"draft_id": draft_id}))
        .await;
    let code = refused["errors"][0]["code"].as_str().unwrap_or_default();
    (report["valid"] == true, fields, status, code.to_owned())
}

#[tokio::test]
async fn a_path_begins_with_a_slash_before_it_can_be_published() {
    let fixture = Fixture::new().await;

    let mut imports = Vec::new();
    for (key, path, item) in [
        ("plain", "things", plain_get()),
        ("placed", "things/{id}", lookup("/")["paths"]["/"].clone()),
    ] {
        let (status, answer) = fixture
            .invoke(
                "toolkits.import_openapi",
                "dev:alice",
                json!({
                    "key": key,
                    "title": key,
                    "document": document(path, item),
                    "base_url": "https://api.example.com",
                }),
            )
            .await;
        imports.push((status, answer["errors"][0]["code"].clone()));
    }
    let (drafted, _) = draft(&fixture, "written", "things").await;

    let (status, earlier) = draft(&fixture, "earlier", "/things").await;
    assert_eq!(status, 201, "{earlier}");
    assert_eq!(earlier["valid"], true, "{earlier}");
    let earlier = earlier["draft_id"].as_str().expect("the draft id");
    store_draft_path(&fixture, earlier, "things").await;

    let refused = (422, json!("openapi_parameter_unsupported"));
    assert_eq!(
        (imports, drafted, verdict(&fixture, earlier).await),
        (
            vec![refused.clone(), refused],
            422,
            (
                false,
                vec!["path".to_owned()],
                422,
                "path_invalid".to_owned()
            )
        )
    );
}

#[tokio::test]
async fn the_called_address_stays_on_the_registered_origin() {
    let fixture = Fixture::new().await;
    let other = Wire::start(None).await;
    let port = other.base.rsplit(':').next().expect("a port").to_owned();

    let mut answers = Vec::new();
    for (toolkit, spec, input) in [
        ("kept", document("/things", plain_get()), json!({})),
        ("kept_placed", lookup("/things/{id}"), json!({"id": "a"})),
    ] {
        let tool = Tool::publish(&fixture, toolkit, spec, "http://127.0.0.1").await;
        // A row an earlier version published.
        sqlx::query(
            "UPDATE tool SET destination =
                 jsonb_set(destination, '{path}', to_jsonb($2 || (destination ->> 'path')))
              WHERE toolkit_id = $1",
        )
        .bind(tool.toolkit_id)
        .bind(format!(":{port}"))
        .execute(&fixture.pg.super_pool)
        .await
        .expect("store the path");
        let (status, answer) = tool.call(input).await;
        answers.push((toolkit, status, answer["type"].clone()));
    }
    assert_eq!(other.take().len(), 0, "the other origin: {answers:?}");
    assert_eq!(answers[0].1, 403, "{answers:?}");
    assert_eq!(answers[1].1, 422, "{answers:?}");

    // The same tools on their own origin are called.
    let home = Wire::start(None).await;
    let base = format!("{}/v2", home.base);
    let tool = Tool::publish(&fixture, "home", document("/things", plain_get()), &base).await;
    let (status, answer) = tool.call(json!({})).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(home.one().line, "GET /v2/things HTTP/1.1");
}

/// Gives a published tool the path an earlier version could have published.
async fn store_tool_path(tool: &Tool<'_>, path: &str) {
    let changed = sqlx::query(
        "UPDATE tool SET destination = jsonb_set(destination, '{path}', $2) WHERE toolkit_id = $1",
    )
    .bind(tool.toolkit_id)
    .bind(json!(path))
    .execute(&tool.fixture.pg.super_pool)
    .await
    .expect("store the path");
    assert_eq!(changed.rows_affected(), 1);
}

#[tokio::test]
async fn a_path_stays_below_the_registered_path() {
    let fixture = Fixture::new().await;
    let (status, answer) = fixture
        .invoke(
            "toolkits.import_openapi",
            "dev:alice",
            json!({
                "key": "imported",
                "title": "imported",
                "document": document("/../things", plain_get()),
                "base_url": "https://api.example.com/v2",
            }),
        )
        .await;
    let imported = (status, answer["errors"][0]["code"].clone());

    let (status, earlier) = draft(&fixture, "earlier", "/things").await;
    assert_eq!(status, 201, "{earlier}");
    let earlier = earlier["draft_id"].as_str().expect("the draft id");
    store_draft_path(&fixture, earlier, "/%2e%2E/things").await;

    let wire = Wire::start(None).await;
    let base = format!("{}/v2", wire.base);
    let tool = Tool::publish(&fixture, "below", document("/things", plain_get()), &base).await;
    let mut called = Vec::new();
    for path in ["/../things", "/..%2fthings", "/a/../things"] {
        store_tool_path(&tool, path).await;
        let (status, answer) = tool.call(json!({})).await;
        let lines: Vec<String> = wire.take().into_iter().map(|sent| sent.line).collect();
        called.push((status, answer["type"].clone(), lines));
    }

    let refused = (403, json!("tool_egress_forbidden"), Vec::new());
    assert_eq!(imported, (422, json!("openapi_parameter_unsupported")));
    assert_eq!(
        verdict(&fixture, earlier).await,
        (
            false,
            vec!["path".to_owned()],
            422,
            "path_invalid".to_owned()
        )
    );
    assert_eq!(
        called,
        [
            refused.clone(),
            refused,
            // This one ends below the registered path.
            (200, Value::Null, vec!["GET /v2/things HTTP/1.1".to_owned()])
        ]
    );
}

#[tokio::test]
async fn a_published_path_with_an_unfilled_parameter_is_not_called() {
    let fixture = Fixture::new().await;
    let wire = Wire::start(None).await;
    let tool = Tool::publish(
        &fixture,
        "unfilled",
        document("/items", plain_get()),
        &wire.base,
    )
    .await;
    store_tool_path(&tool, "/items/{id}").await;
    let (status, answer) = tool.call(json!({})).await;
    assert_eq!(
        (status, answer["type"].clone(), wire.take().len()),
        (500, json!("tool_misconfigured"), 0),
        "{answer}"
    );
}

#[tokio::test]
async fn a_path_parameter_without_a_placement_is_not_published() {
    let fixture = Fixture::new().await;
    let mut verdicts = Vec::new();
    for (key, path) in [("one", "/items/{id}"), ("open", "/items/{id")] {
        let (status, written) = draft(&fixture, key, path).await;
        assert_eq!(status, 201, "{written}");
        let id = written["draft_id"].as_str().expect("the draft id");
        verdicts.push(verdict(&fixture, id).await);
    }
    let refused = (
        false,
        vec!["path".to_owned()],
        422,
        "path_invalid".to_owned(),
    );
    assert_eq!(verdicts, [refused.clone(), refused]);
}

#[tokio::test]
async fn a_redirect_to_another_origin_never_carries_a_credential() {
    const TOKEN: &str = "destination-token";
    let fixture = Fixture::new().await;
    crate::support::seal_tenant_secret(&fixture.pg, fixture.tenant, "destination.token", TOKEN)
        .await;
    let bearer = format!("Bearer {TOKEN}");
    let elsewhere = Wire::start(None).await;

    // Another port, and another name of the same machine.
    let away = Wire::start(Some(format!("{}/to", elsewhere.base))).await;
    let renamed = Wire::start(Some("http://localhost:9/to".to_owned())).await;
    let home = Wire::start(Some("/to".to_owned())).await;
    for (toolkit, wire, expected) in [
        ("away", &away, 502),
        ("renamed", &renamed, 502),
        ("home", &home, 200),
    ] {
        for (kind, spec, input) in [
            ("plain", document("/from", plain_get()), json!({})),
            ("placed", lookup("/from/{id}"), json!({"id": "a"})),
        ] {
            let name = format!("{toolkit}_{kind}");
            let tool = Tool::publish(&fixture, &name, spec, &wire.base).await;
            sqlx::query("UPDATE tool_binding SET credential_alias = $2 WHERE run_id = $1")
                .bind(tool.run_id)
                .bind("destination.token")
                .execute(&fixture.pg.super_pool)
                .await
                .expect("name the credential");
            let (status, answer) = tool.call(input).await;
            assert_eq!(status, expected, "{name}: {answer}");
            let received = wire.take();
            // The registered origin gets the credential, and the redirect target inside it too.
            assert_eq!(
                received.len(),
                if expected == 200 { 2 } else { 1 },
                "{name}"
            );
            for request in received {
                assert_eq!(request.header("authorization"), [bearer.as_str()], "{name}");
            }
            assert_eq!(elsewhere.take().len(), 0, "{name}: the other origin");
        }
    }
}

/// Keeps every log field at the level the service runs with (`info`).
#[derive(Clone, Default)]
struct Log(Arc<Mutex<String>>);

impl tracing::Subscriber for Log {
    fn enabled(&self, metadata: &tracing::Metadata<'_>) -> bool {
        *metadata.level() <= tracing::Level::INFO
    }
    fn new_span(&self, span: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        span.record(&mut self.clone());
        tracing::span::Id::from_u64(1)
    }
    fn record(&self, _: &tracing::span::Id, values: &tracing::span::Record<'_>) {
        values.record(&mut self.clone());
    }
    fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}
    fn event(&self, event: &tracing::Event<'_>) {
        event.record(&mut self.clone());
    }
    fn enter(&self, _: &tracing::span::Id) {}
    fn exit(&self, _: &tracing::span::Id) {}
}

impl tracing::field::Visit for Log {
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        use std::fmt::Write as _;
        let _ = writeln!(self.0.lock().expect("the log"), "{field}={value:?}");
    }
}

// One thread, so the subscriber below sees the server's lines too.
#[tokio::test(flavor = "current_thread")]
async fn a_parameter_value_reaches_no_log_error_or_ledger_row() {
    const VALUE: &str = "personal-value-7431";
    let fixture = Fixture::new().await;
    // A port nothing listens on: the transport error of a refused connection names the URL.
    let closed = std::net::TcpListener::bind("127.0.0.1:0")
        .expect("find a port")
        .local_addr()
        .expect("its address");
    let tool = Tool::publish(
        &fixture,
        "silent",
        lookup("/items/{id}"),
        &format!("http://{closed}"),
    )
    .await;

    let log = Log::default();
    let (unanswered, too_long) = {
        let _guard = tracing::subscriber::set_default(log.clone());
        let unanswered = tool.call(json!({"id": VALUE, "q": VALUE})).await;
        let too_long = tool.call(json!({"id": "a", "q": VALUE.repeat(500)})).await;
        (unanswered, too_long)
    };
    assert_eq!(unanswered.0, 502, "{}", unanswered.1);
    assert_eq!(too_long.0, 422, "{}", too_long.1);
    assert_eq!(
        too_long.1["errors"][0]["code"], "too_long",
        "{}",
        too_long.1
    );

    let lines = log.0.lock().expect("the log").clone();
    assert!(
        lines.contains("the registered destination call failed"),
        "the failure is logged, so the log was captured: {lines}"
    );
    let rows: Vec<String> = sqlx::query_scalar(
        "SELECT to_jsonb(c)::text FROM tool_call c WHERE c.tenant_id = $1
         UNION ALL
         SELECT to_jsonb(e)::text FROM event e WHERE e.tenant_id = $1 AND e.type = 'tool.called'",
    )
    .bind(fixture.tenant_id)
    .fetch_all(&fixture.pg.super_pool)
    .await
    .expect("read the ledger");
    assert_eq!(rows.len(), 4, "a row and an event for each call: {rows:?}");
    for (place, text) in [
        ("the log", lines),
        ("the answer", unanswered.1.to_string()),
        ("the refusal", too_long.1.to_string()),
        ("the ledger", rows.join("\n")),
    ] {
        assert!(!text.contains(VALUE), "{place} holds the value: {text}");
    }
}

/// @verify=PROTMERGE.20 — the protected-path check reads the address and the body after the
/// parameters are placed (#4607 with #4605).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_parameter_that_completes_a_merge_route_is_checked() {
    use crate::protected_merge::{GithubStub, file, protect};
    const HEAD: &str = "1111111111111111111111111111111111111111";
    let fixture = Fixture::new().await;
    let github = GithubStub::start(HEAD, "issue/7-lane", vec![file("migrations/9.sql")]).await;
    // The broker re-enters the engine, which reads its GitHub base from the process environment.
    crate::support::set_env("CONVEYOR_GITHUB_API_BASE", &github.base);
    protect(
        &fixture.pg,
        fixture.tenant,
        "acme/site",
        json!(["migrations/**"]),
    )
    .await;

    let place = |name: &str, kind: &str| json!({"name": name, "in": "path", "required": true, "schema": {"type": kind}});
    let route = |parameters: Vec<Value>| {
        json!({"put": {
            "operationId": "call",
            "parameters": parameters,
            "requestBody": {"content": {"application/json": {"schema": {
                "type": "object",
                "properties": {
                    "merge_method": {"type": "string"},
                    "sha": {"type": "string"}
                },
                "additionalProperties": false
            }}}},
            "responses": {"200": {"description": "ok"}}
        }})
    };
    let action = Tool::publish(
        &fixture,
        "pullaction",
        document(
            "/repos/acme/site/pulls/7/{action}",
            route(vec![place("action", "string")]),
        ),
        &github.base,
    )
    .await;
    let merge = Tool::publish(
        &fixture,
        "pullmerge",
        document(
            "/repos/{owner}/{repo}/pulls/{pull_number}/merge",
            route(vec![
                place("owner", "string"),
                place("repo", "string"),
                place("pull_number", "integer"),
            ]),
        ),
        &github.base,
    )
    .await;
    let by_action = json!({"action": "merge", "body": {}});
    let by_route = json!({
        "owner": "acme", "repo": "site", "pull_number": 7, "body": {"merge_method": "squash"}
    });

    for (tool, input) in [(&action, &by_action), (&merge, &by_route)] {
        let (status, refused) = tool.call(input.clone()).await;
        assert_eq!(status, 409, "{refused}");
        assert_eq!(refused["type"], "dev_gate_protected", "{refused}");
        assert_eq!(github.take_writes(), vec![], "nothing left the server");
    }

    // The same tool with another value is not a merge.
    let (status, updated) = action
        .call(json!({"action": "update-branch", "body": {}}))
        .await;
    assert_eq!(status, 200, "{updated}");
    assert_eq!(
        github.take_writes(),
        vec![(
            "PUT /repos/acme/site/pulls/7/update-branch".to_owned(),
            json!({})
        )]
    );

    let (status, gate) = fixture
        .invoke(
            "approvals.request",
            "dev:alice",
            json!({
                "gate": "dev.protected_paths",
                "kind": "gate",
                "description": "A migration changes",
                "target": format!("acme/site#7@{HEAD}:main"),
            }),
        )
        .await;
    assert_eq!(status, 200, "{gate}");
    let (status, decided) = fixture
        .invoke(
            "approvals.decide",
            crate::support::REVIEWER,
            json!({"approval_id": gate["id"], "decision": "approve"}),
        )
        .await;
    assert_eq!(status, 200, "{decided}");

    // The approved merge leaves pinned, and the pin is in the body that is sent.
    let mut without_body = by_route.clone();
    without_body
        .as_object_mut()
        .expect("an input")
        .remove("body");
    for (tool, input, sent) in [
        (&action, by_action, json!({"sha": HEAD})),
        (
            &merge,
            by_route,
            json!({"merge_method": "squash", "sha": HEAD}),
        ),
        (&merge, without_body, json!({"sha": HEAD})),
    ] {
        let (status, merged) = tool.call(input).await;
        assert_eq!(status, 200, "the approved merge: {merged}");
        assert_eq!(
            github.take_writes(),
            vec![("PUT /repos/acme/site/pulls/7/merge".to_owned(), sent)]
        );
    }
}
