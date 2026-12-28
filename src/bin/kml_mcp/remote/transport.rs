use super::{
    config::{AuthConfig, RemoteLimits},
    server::KmlMcpRemoteServer,
};
use axum::{
    body::{to_bytes, Body},
    extract::State,
    http::{header, Request, Response, StatusCode},
};
use rmcp::transport::{
    streamable_http_server::session::never::NeverSessionManager, StreamableHttpServerConfig,
    StreamableHttpService,
};
use std::{sync::Arc, time::Duration};
use tokio::sync::Semaphore;

const SSE_KEEP_ALIVE_SECONDS: u64 = 15;

type RemoteMcpService = StreamableHttpService<KmlMcpRemoteServer, NeverSessionManager>;

#[derive(Clone)]
pub(super) struct RemoteHttpState {
    auth: AuthConfig,
    limits: RemoteLimits,
    semaphore: Arc<Semaphore>,
    service: RemoteMcpService,
}

impl RemoteHttpState {
    pub(super) fn new(auth: AuthConfig, limits: RemoteLimits, allowed_hosts: Vec<String>) -> Self {
        let service = StreamableHttpService::new(
            || Ok(KmlMcpRemoteServer::new()),
            Arc::new(NeverSessionManager::default()),
            StreamableHttpServerConfig::default()
                .with_allowed_hosts(allowed_hosts)
                .with_legacy_session_mode(false)
                .with_json_response(true)
                .with_sse_keep_alive(Some(Duration::from_secs(SSE_KEEP_ALIVE_SECONDS))),
        );
        Self {
            auth,
            semaphore: Arc::new(Semaphore::new(limits.max_concurrency)),
            limits,
            service,
        }
    }
}

pub(super) async fn handle_mcp(
    State(state): State<RemoteHttpState>,
    request: Request<Body>,
) -> Response<Body> {
    if !authorized(&state.auth, &request) {
        return plain_response(StatusCode::UNAUTHORIZED, "missing or invalid bearer token");
    }
    let Ok(_permit) = state.semaphore.clone().try_acquire_owned() else {
        return plain_response(
            StatusCode::TOO_MANY_REQUESTS,
            "too many concurrent requests",
        );
    };
    /* WHY: 本文の到着が止まった場合も同時実行枠を期限内に返す。 */
    let timeout = state.limits.request_timeout;
    tokio::time::timeout(timeout, dispatch(&state, request))
        .await
        .unwrap_or_else(|_| plain_response(StatusCode::REQUEST_TIMEOUT, "request timed out"))
}

async fn dispatch(state: &RemoteHttpState, request: Request<Body>) -> Response<Body> {
    let request = match read_limited_body(request, state.limits.max_body_bytes).await {
        Ok(request) => request,
        Err(error) => return error.into_response(),
    };
    let (parts, body) = state.service.handle(request).await.into_parts();
    Response::from_parts(parts, Body::new(body))
}

fn authorized(auth: &AuthConfig, request: &Request<Body>) -> bool {
    match auth {
        AuthConfig::AnonymousTextOnly => true,
        AuthConfig::Bearer(token) => {
            let expected = format!("Bearer {token}");
            let actual = request
                .headers()
                .get(header::AUTHORIZATION)
                .and_then(|value| value.to_str().ok());
            actual == Some(expected.as_str())
        }
    }
}

async fn read_limited_body(
    request: Request<Body>,
    max_body_bytes: usize,
) -> Result<Request<Body>, ReadLimitedBodyError> {
    let (parts, body) = request.into_parts();
    match to_bytes(body, max_body_bytes).await {
        Ok(bytes) => Ok(Request::from_parts(parts, Body::from(bytes))),
        Err(_) => Err(ReadLimitedBodyError::PayloadTooLarge),
    }
}

#[derive(Debug)]
enum ReadLimitedBodyError {
    PayloadTooLarge,
}

impl ReadLimitedBodyError {
    fn into_response(self) -> Response<Body> {
        plain_response(
            StatusCode::PAYLOAD_TOO_LARGE,
            "request body exceeds KML_MCP_REMOTE_MAX_BODY_BYTES",
        )
    }
}

fn plain_response(status: StatusCode, message: &str) -> Response<Body> {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
        .body(Body::from(message.to_string()))
        .expect("valid response")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn missing_authorization_is_rejected_before_body_processing() {
        let limits = RemoteLimits {
            max_body_bytes: 8,
            request_timeout: Duration::from_secs(1),
            max_concurrency: 1,
        };
        let state = RemoteHttpState::new(
            AuthConfig::Bearer("required".into()),
            limits,
            vec!["localhost".into()],
        );
        let denied = handle_mcp(State(state.clone()), Request::new(Body::from("123456789"))).await;
        assert_eq!(denied.status(), StatusCode::UNAUTHORIZED);
        let request = Request::builder()
            .header(header::AUTHORIZATION, "Bearer required")
            .body(Body::from("ok"))
            .unwrap();
        assert!(authorized(&state.auth, &request));
    }

    #[tokio::test]
    async fn requests_do_not_queue_behind_the_concurrency_limit() {
        let limits = RemoteLimits {
            max_body_bytes: 8,
            request_timeout: Duration::from_secs(1),
            max_concurrency: 1,
        };
        let state = RemoteHttpState::new(
            AuthConfig::AnonymousTextOnly,
            limits,
            vec!["localhost".into()],
        );
        let permit = state.semaphore.acquire().await.unwrap();
        let response = handle_mcp(State(state.clone()), Request::new(Body::empty())).await;
        assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
        drop(permit);
        let response = handle_mcp(State(state), Request::new(Body::from("123456789"))).await;
        assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    }

    #[tokio::test]
    async fn read_limited_body_rejects_payload_over_limit() {
        let request = Request::builder()
            .body(Body::from(vec![0u8; 10]))
            .expect("valid request");
        let err = read_limited_body(request, 1)
            .await
            .expect_err("request should exceed limit");
        let response = err.into_response();
        assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    }
}
