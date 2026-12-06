#![cfg(feature = "server")]
use axum::{
    body::{Body, to_bytes},
    http::{HeaderMap, Request},
};
use conctr_api::http::router;
use serde_json::{Value, json};
use tower::ServiceExt;

async fn call(
    router: &axum::Router,
    path: &str,
    body: String,
    cookie: &str,
) -> (u16, HeaderMap, Value) {
    let method = if path == "system/details" {
        "GET"
    } else {
        "POST"
    };
    call_method(router, method, path, body, cookie).await
}

async fn call_method(
    router: &axum::Router,
    method: &str,
    path: &str,
    body: String,
    cookie: &str,
) -> (u16, HeaderMap, Value) {
    let request = Request::builder()
        .method(method)
        .uri(format!("/api/v1/{path}"))
        .header("x-request-client", "conctr")
        .header("x-request-id", "contract-test")
        .header("content-type", "application/json")
        .header("cookie", cookie)
        .body(Body::from(body))
        .unwrap();
    let response = router.clone().oneshot(request).await.unwrap();
    let (parts, body) = response.into_parts();
    assert_eq!(parts.headers["x-request-id"], "contract-test");
    let bytes = to_bytes(body, 1024 * 1024).await.unwrap();
    let json = if parts.status == 204 {
        assert!(bytes.is_empty());
        Value::Null
    } else {
        let value: Value = serde_json::from_slice(&bytes).unwrap();
        if parts.status.is_success() {
            assert_eq!(parts.headers["content-type"], "application/json");
        } else {
            assert_eq!(parts.headers["content-type"], "application/problem+json");
            assert_eq!(value["status"], parts.status.as_u16());
        }
        value
    };
    (parts.status.as_u16(), parts.headers, json)
}

#[cfg(unix)]
#[sqlx::test(migrations = false)]
#[ignore = "requires DATABASE_URL on a PostgreSQL test server"]
async fn management_contract(pool: sqlx::PgPool) {
    use sqlx::ConnectOptions;
    // Process-local settings and signing keys must stay isolated from the operator's workspace.
    {
        let dir = tempfile::tempdir().unwrap();
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", "management_contract_child"])
            .current_dir(dir.path())
            .env("CONCTR_CONTRACT_TEST_CHILD", "1")
            .env(
                "CONCTR_DATABASE_URL",
                pool.connect_options().to_url_lossy().as_str(),
            )
            .env("XDG_CONFIG_HOME", dir.path())
            .env("HOME", dir.path())
            .status()
            .unwrap();
        assert!(status.success());
    }
}

#[cfg(unix)]
#[tokio::test]
#[ignore = "spawned by management_contract with an isolated database"]
async fn management_contract_child() {
    if std::env::var_os("CONCTR_CONTRACT_TEST_CHILD").is_none() {
        return;
    }
    let config = conctr_config::load_server().unwrap();
    let router = conctr_api::http::initialize(&config.workspace).unwrap();
    let handoffs = conctr_auth::local_accounts::LocalAccounts::handoff_directory().unwrap();
    let secret = std::fs::read_to_string(handoffs.join("initial-admin-password")).unwrap();
    let password = "contract test permanent password";
    let (status, _, body) = call(&router, "auth/session", "{}".into(), "").await;
    assert_eq!((status, body), (200, json!({"data":null})));
    assert_eq!(call(&router, "system/details", "".into(), "").await.0, 401);
    let (status, _, body) = call(&router, "auth/login", "{private input".into(), "").await;
    assert_eq!(status, 400);
    assert!(!body.to_string().contains("private input"));
    let (_, _, body) = call(
        &router,
        "auth/login",
        json!({"username":"admin","password":secret}).to_string(),
        "",
    )
    .await;
    assert_eq!(body, json!({"data":"SetPassword"}));
    let (status, headers, _) = call(
        &router,
        "auth/first-password",
        json!({"username":"admin","temporary":secret,"password":password}).to_string(),
        "",
    )
    .await;
    assert_eq!(status, 204);
    let cookie = headers["set-cookie"]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap();
    credential_contract(&router, cookie).await;
    let (status, _, body) = call(&router, "system/details", "".into(), cookie).await;
    assert_eq!(status, 200);
    assert_eq!(body["data"]["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(body["data"]["os"], std::env::consts::OS);
    assert_eq!(body["data"]["architecture"], std::env::consts::ARCH);
    assert_eq!(
        call(&router, "auth/logout", "{}".into(), cookie).await.0,
        204
    );
    assert_eq!(
        call(&router, "system/details", "{}".into(), cookie).await.0,
        401
    );
}

#[cfg(unix)]
async fn credential_contract(router: &axum::Router, cookie: &str) {
    let list = "credentials";
    assert_eq!(
        call_method(router, "GET", list, String::new(), "").await.0,
        401
    );
    let invalid = json!({"name":" ", "material":{"kind":"bearer","token":"fixture-token"}});
    assert_eq!(call(router, list, invalid.to_string(), cookie).await.0, 422);
    let methods = [
        json!({"kind":"oauth1","consumer_key":"consumer","consumer_secret":"fixture-secret","token":"access","token_secret":"access-secret"}),
        json!({"kind":"oauth2","token_url":"https://example.test/token","client_id":"client","client_secret":"fixture-secret"}),
        json!({"kind":"jwt","token":"eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJmaXh0dXJlIn0.c2lnbmF0dXJl"}),
        json!({"kind":"bearer","token":"fixture-secret"}),
        json!({"kind":"api_key","header":"x-api-key","key":"fixture-secret"}),
        json!({"kind":"basic","username":"user","password":"fixture-secret"}),
        json!({"kind":"username_password","username":"user","password":"fixture-secret"}),
    ];
    for material in methods {
        let method = material["kind"].clone();
        let input = json!({"name":"Invoice target", "material":material});
        let (status, _, body) = call(router, list, input.to_string(), cookie).await;
        assert_eq!(status, 201, "{body}");
        assert_eq!(body["data"]["kind"], method);
        assert_eq!(body["data"].as_object().unwrap().len(), 3);
        assert!(!body.to_string().contains("fixture-secret"));
        let id = body["data"]["id"].as_str().unwrap();
        let path = format!("credentials/{id}");
        let (_, _, body) = call_method(
            router,
            "GET",
            "credentials?search=invoice",
            String::new(),
            cookie,
        )
        .await;
        assert_eq!(body["data"][0]["id"], id);
        assert!(!body.to_string().contains("fixture-secret"));
        let (status, _, body) = call_method(
            router,
            "PUT",
            &path,
            json!({"name":"Billing API"}).to_string(),
            cookie,
        )
        .await;
        assert_eq!(status, 200);
        assert_eq!(body["data"]["name"], "Billing API");
        assert_eq!(body["data"]["kind"], method);
        let (status, _, body) = call_method(
            router,
            "PUT",
            &path,
            json!({"name":"Billing API","material":{"kind":"bearer","token":"rotated-fixture"}})
                .to_string(),
            cookie,
        )
        .await;
        assert_eq!(status, 200);
        assert_eq!(body["data"]["kind"], "bearer");
        assert!(!body.to_string().contains("rotated-fixture"));
        assert_eq!(
            call_method(router, "DELETE", &path, String::new(), cookie)
                .await
                .0,
            204
        );
        assert_eq!(
            call_method(router, "DELETE", &path, String::new(), cookie)
                .await
                .0,
            404
        );
    }
    let (_, _, body) = call_method(router, "GET", list, String::new(), cookie).await;
    assert_eq!(body["data"], json!([]));
}

#[tokio::test]
async fn cross_site_requests_are_rejected_and_receive_request_ids() {
    for path in ["/api/v1/auth/login", "/api/v1/auth/logout"] {
        let request = Request::post(path)
            .header("x-request-client", "dioxus")
            .header("sec-fetch-site", "cross-site")
            .body(Body::empty())
            .unwrap();
        let response = router().oneshot(request).await.unwrap();
        assert_eq!(response.status(), 403);
        assert!(
            uuid::Uuid::parse_str(response.headers()["x-request-id"].to_str().unwrap()).is_ok()
        );
    }
}

#[tokio::test]
async fn accepted_execution_can_use_the_shared_success_contract() {
    use axum::{Json, http::StatusCode, response::IntoResponse};
    use conctr_api::response::ApiResponse;
    let queued = json!({"id":"test-run","status":"queued"});
    let response = (StatusCode::ACCEPTED, Json(ApiResponse::new(&queued))).into_response();
    assert_eq!(response.status(), 202);
    assert_eq!(response.headers()["content-type"], "application/json");
    let bytes = to_bytes(response.into_body(), 1024).await.unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).unwrap(),
        json!({"data":queued})
    );
}

#[tokio::test]
async fn trace_records_request_metadata_without_recording_input() {
    let output = tempfile::NamedTempFile::new().unwrap();
    let subscriber = tracing_subscriber::fmt()
        .json()
        .without_time()
        .with_writer(output.reopen().unwrap())
        .finish();
    tracing::subscriber::set_global_default(subscriber).unwrap();
    let request = Request::post("/api/v1/auth/login?private=query-value")
        .header("x-request-id", "trace-contract")
        .header("x-request-client", "conctr")
        .header("content-type", "application/json")
        .header("cookie", "session=cookie-value")
        .body(Body::from(r#"{"private":"body-value"}"#))
        .unwrap();
    let response = router().oneshot(request).await.unwrap();
    assert_eq!(response.status(), 400);
    let logs = std::fs::read_to_string(output.path()).unwrap();
    assert!(!logs.contains("query-value"));
    assert!(!logs.contains("cookie-value"));
    assert!(!logs.contains("body-value"));
    let line = logs
        .lines()
        .find(|line| line.contains("trace-contract"))
        .unwrap();
    let event: Value = serde_json::from_str(line).unwrap();
    assert_eq!(event["level"], "WARN");
    let fields = &event["fields"];
    assert_eq!(fields["message"], "management.request.rejected");
    for field in [
        "request_id",
        "http.request.method",
        "http.route",
        "http.response.status_code",
        "duration_ms",
    ] {
        assert_eq!(line.matches(&format!("\"{field}\":")).count(), 1, "{field}");
    }
    assert_eq!(fields["request_id"], "trace-contract");
    assert_eq!(fields["http.request.method"], "POST");
    assert_eq!(fields["http.route"], "/api/v1/auth/login");
    assert_eq!(fields["http.response.status_code"], 400);
    let duration_ms = &fields["duration_ms"];
    assert!(duration_ms.as_f64().unwrap() >= 0.0);
    if let Some((_, decimals)) = duration_ms.to_string().split_once('.') {
        assert!(decimals.len() <= 3);
    }
}
