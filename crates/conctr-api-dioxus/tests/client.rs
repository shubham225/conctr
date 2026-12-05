#![cfg(feature = "server")]
use conctr_api_dioxus::{current_session, forgot_password, logout, router, system_details};
use dioxus::prelude::ServerFnError;

#[tokio::test]
async fn client_reads_success_problem_and_empty_bodies() {
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
        .await
        .unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    dioxus::fullstack::set_server_url(Box::leak(origin.into_boxed_str()));
    let server = tokio::spawn(async {
        use dioxus::server::axum::{
            extract::Request,
            http::StatusCode,
            middleware::{Next, from_fn},
            response::IntoResponse,
            serve,
        };
        let router = router().layer(from_fn(|request: Request, next: Next| async {
            if request.uri().path().ends_with("/auth/forgot-password") {
                return (StatusCode::SERVICE_UNAVAILABLE, "proxy response").into_response();
            }
            next.run(request).await
        }));
        serve(listener, router).await.unwrap()
    });
    assert!(current_session().await.unwrap().is_none());
    assert!(matches!(
        system_details().await,
        Err(ServerFnError::ServerError { code: 401, .. })
    ));
    assert!(matches!(
        forgot_password("operator".into()).await,
        Err(ServerFnError::ServerError { code: 503, message, .. })
            if message == "The management request failed."
    ));
    logout().await.unwrap();
    server.abort();
}
