//! Axum HTTP layer: handlers and router for the task API.
//!
//! Handlers depend only on [`TaskRepo`], keeping the API layer independent of
//! the concrete database implementation.

use std::sync::Arc;
use std::time::Duration;

use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use tower_http::cors::CorsLayer;
use uuid::Uuid;

use crate::domain::{NewTask, Task, TaskFilter, TaskPatch, TaskRepo, TaskStatus};
use crate::error::AppError;

/// The repository handle stored in the router state.
pub type Repo = Arc<dyn TaskRepo>;

/// Authentication is not implemented yet, so every request acts as this user.
const LOCAL_USER: &str = "local";
const DEFAULT_LIMIT: u32 = 20;
const MAX_LIMIT: u32 = 100;

/// CORS policy for the SvelteKit dev server.
fn cors_layer() -> CorsLayer {
    CorsLayer::new()
        .allow_origin([
            HeaderValue::from_static("http://localhost:5173"),
            HeaderValue::from_static("http://127.0.0.1:5173"),
        ])
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE])
        .allow_headers([header::CONTENT_TYPE, header::ACCEPT])
        .max_age(Duration::from_secs(86_400))
}

/// Builds the application router.
pub fn router(repo: Repo) -> Router {
    Router::new()
        .route("/api/v1/tasks", get(list_tasks).post(create_task))
        .route(
            "/api/v1/tasks/{id}",
            get(get_task).patch(patch_task).delete(delete_task),
        )
        .with_state(repo)
        .layer(cors_layer())
}

#[derive(Debug, Deserialize)]
struct ListParams {
    status: Option<TaskStatus>,
    cursor: Option<Uuid>,
    limit: Option<u32>,
}

async fn list_tasks(
    State(repo): State<Repo>,
    params: Result<Query<ListParams>, QueryRejection>,
) -> Result<Json<Vec<Task>>, AppError> {
    let Query(params) = params?;
    let limit = params.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let filter = TaskFilter {
        status: params.status,
    };

    let tasks = repo.list(LOCAL_USER, filter, params.cursor, limit).await?;

    Ok(Json(tasks))
}

async fn create_task(
    State(repo): State<Repo>,
    payload: Result<Json<NewTask>, JsonRejection>,
) -> Result<(StatusCode, Json<Task>), AppError> {
    let Json(new_task) = payload?;
    let task = repo.create(LOCAL_USER, new_task).await?;

    Ok((StatusCode::CREATED, Json(task)))
}

async fn get_task(
    State(repo): State<Repo>,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<Task>, AppError> {
    let Path(id) = id?;
    let task = repo.get(LOCAL_USER, id).await?.ok_or(AppError::NotFound)?;

    Ok(Json(task))
}

async fn patch_task(
    State(repo): State<Repo>,
    id: Result<Path<Uuid>, PathRejection>,
    payload: Result<Json<TaskPatch>, JsonRejection>,
) -> Result<Json<Task>, AppError> {
    let Path(id) = id?;
    let Json(patch) = payload?;
    let task = repo.update(LOCAL_USER, id, patch).await?;

    Ok(Json(task))
}

async fn delete_task(
    State(repo): State<Repo>,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<StatusCode, AppError> {
    let Path(id) = id?;
    repo.delete(LOCAL_USER, id).await?;

    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::MemoryTaskRepo;
    use axum::body::{Body, to_bytes};
    use axum::http::{Request, header};
    use serde_json::{Value, json};
    use tower::ServiceExt;

    fn app() -> Router {
        router(Arc::new(MemoryTaskRepo::new()))
    }

    async fn send(app: Router, request: Request<Body>) -> (StatusCode, Value) {
        let response = app.oneshot(request).await.expect("router call failed");
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("failed to read response body");

        let body = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).expect("response body was not valid JSON")
        };

        (status, body)
    }

    fn get_request(uri: &str) -> Request<Body> {
        Request::builder()
            .uri(uri)
            .body(Body::empty())
            .expect("failed to build request")
    }

    fn json_request(method: &str, uri: &str, body: Value) -> Request<Body> {
        Request::builder()
            .method(method)
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .expect("failed to build request")
    }

    async fn create(app: &Router, body: Value) -> Value {
        let (status, task) = send(app.clone(), json_request("POST", "/api/v1/tasks", body)).await;

        assert_eq!(status, StatusCode::CREATED);
        task
    }

    #[tokio::test]
    async fn create_returns_201_and_persists_the_task() {
        let app = app();

        let (status, task) = send(
            app.clone(),
            json_request(
                "POST",
                "/api/v1/tasks",
                json!({
                    "title": "Write the API layer",
                    "notes": "use axum",
                    "due_at": "2026-12-12T17:00:00Z"
                }),
            ),
        )
        .await;

        assert_eq!(status, StatusCode::CREATED);
        assert_eq!(task["user_id"], "local");
        assert_eq!(task["title"], "Write the API layer");
        assert_eq!(task["notes"], "use axum");
        assert_eq!(task["status"], "open");
        assert_eq!(task["due_at"], "2026-12-12T17:00:00Z");

        let id = task["id"].as_str().unwrap();
        let (status, fetched) = send(app, get_request(&format!("/api/v1/tasks/{id}"))).await;

        assert_eq!(status, StatusCode::OK);
        assert_eq!(fetched, task);
    }

    #[tokio::test]
    async fn create_rejects_malformed_json() {
        let app = app();
        let request = Request::builder()
            .method("POST")
            .uri("/api/v1/tasks")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from("{"))
            .unwrap();

        let (status, body) = send(app, request).await;

        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"], "invalid_input");
    }

    #[tokio::test]
    async fn create_rejects_unknown_status() {
        let app = app();

        let (status, body) = send(
            app,
            json_request(
                "POST",
                "/api/v1/tasks",
                json!({ "title": "bad status", "status": "bogus" }),
            ),
        )
        .await;

        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"], "invalid_input");
    }

    #[tokio::test]
    async fn list_returns_empty_array_when_no_tasks_exist() {
        let (status, body) = send(app(), get_request("/api/v1/tasks")).await;

        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, json!([]));
    }

    #[tokio::test]
    async fn list_filters_by_status() {
        let app = app();
        create(&app, json!({ "title": "open task", "status": "open" })).await;
        create(&app, json!({ "title": "done task", "status": "done" })).await;

        let (status, body) = send(app, get_request("/api/v1/tasks?status=done")).await;

        assert_eq!(status, StatusCode::OK);
        let tasks = body.as_array().unwrap();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0]["title"], "done task");
    }

    #[tokio::test]
    async fn list_applies_limit_and_cursor() {
        let app = app();
        let first = create(&app, json!({ "title": "first" })).await;
        let second = create(&app, json!({ "title": "second" })).await;
        let third = create(&app, json!({ "title": "third" })).await;

        let mut expected = [
            first["id"].as_str().unwrap().to_owned(),
            second["id"].as_str().unwrap().to_owned(),
            third["id"].as_str().unwrap().to_owned(),
        ];
        expected.sort();

        let (status, body) = send(app.clone(), get_request("/api/v1/tasks?limit=1")).await;
        assert_eq!(status, StatusCode::OK);
        let page = body.as_array().unwrap();
        assert_eq!(page.len(), 1);
        assert_eq!(page[0]["id"], expected[0]);

        let cursor = page[0]["id"].as_str().unwrap();
        let (status, body) = send(
            app.clone(),
            get_request(&format!("/api/v1/tasks?limit=10&cursor={cursor}")),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let remaining: Vec<&str> = body
            .as_array()
            .unwrap()
            .iter()
            .map(|task| task["id"].as_str().unwrap())
            .collect();
        assert_eq!(remaining, vec![expected[1].as_str(), expected[2].as_str()]);

        let (status, body) = send(app, get_request("/api/v1/tasks?limit=0")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body.as_array().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn list_rejects_invalid_query_parameters() {
        let (status, body) = send(app(), get_request("/api/v1/tasks?status=bogus")).await;

        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"], "invalid_input");
    }

    #[tokio::test]
    async fn get_returns_404_for_unknown_task() {
        let (status, body) = send(
            app(),
            get_request("/api/v1/tasks/01930000-0000-7000-8000-000000000000"),
        )
        .await;

        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body["error"], "not_found");
        assert_eq!(body["message"], "task not found");
    }

    #[tokio::test]
    async fn get_rejects_invalid_uuid() {
        let (status, body) = send(app(), get_request("/api/v1/tasks/not-a-uuid")).await;

        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"], "invalid_input");
    }

    #[tokio::test]
    async fn patch_updates_fields_and_clears_nullable_ones() {
        let app = app();
        let task = create(
            &app,
            json!({
                "title": "old title",
                "notes": "temporary",
                "due_at": "2026-12-12T17:00:00Z"
            }),
        )
        .await;
        let id = task["id"].as_str().unwrap();

        let (status, patched) = send(
            app.clone(),
            json_request(
                "PATCH",
                &format!("/api/v1/tasks/{id}"),
                json!({
                    "title": "new title",
                    "status": "done",
                    "notes": null,
                    "due_at": null
                }),
            ),
        )
        .await;

        assert_eq!(status, StatusCode::OK);
        assert_eq!(patched["title"], "new title");
        assert_eq!(patched["status"], "done");
        assert_eq!(patched["notes"], Value::Null);
        assert_eq!(patched["due_at"], Value::Null);
        assert_eq!(patched["created_at"], task["created_at"]);

        let (status, fetched) = send(app, get_request(&format!("/api/v1/tasks/{id}"))).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(fetched, patched);
    }

    #[tokio::test]
    async fn patch_returns_404_for_unknown_task() {
        let (status, body) = send(
            app(),
            json_request(
                "PATCH",
                "/api/v1/tasks/01930000-0000-7000-8000-000000000000",
                json!({ "title": "nope" }),
            ),
        )
        .await;

        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body["error"], "not_found");
    }

    #[tokio::test]
    async fn delete_returns_204_then_404() {
        let app = app();
        let task = create(&app, json!({ "title": "delete me" })).await;
        let id = task["id"].as_str().unwrap();
        let uri = format!("/api/v1/tasks/{id}");

        let (status, body) = send(
            app.clone(),
            Request::builder()
                .method("DELETE")
                .uri(&uri)
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        assert_eq!(body, Value::Null);

        let (status, body) = send(app.clone(), get_request(&uri)).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body["error"], "not_found");

        let (status, body) = send(
            app,
            Request::builder()
                .method("DELETE")
                .uri(&uri)
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body["error"], "not_found");
    }

    const FRONTEND_ORIGIN: &str = "http://localhost:5173";

    fn allow_origin(response: &axum::response::Response) -> Option<&str> {
        response
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .and_then(|value| value.to_str().ok())
    }

    #[tokio::test]
    async fn cors_preflight_for_create_is_allowed() {
        let request = Request::builder()
            .method("OPTIONS")
            .uri("/api/v1/tasks")
            .header(header::ORIGIN, FRONTEND_ORIGIN)
            .header(header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
            .header(header::ACCESS_CONTROL_REQUEST_HEADERS, "content-type")
            .body(Body::empty())
            .unwrap();

        let response = app().oneshot(request).await.expect("router call failed");

        assert!(response.status().is_success());
        assert_eq!(allow_origin(&response), Some(FRONTEND_ORIGIN));

        let allowed_methods = response
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_METHODS)
            .and_then(|value| value.to_str().ok())
            .expect("missing Access-Control-Allow-Methods");
        assert!(allowed_methods.contains("POST"));

        let allowed_headers = response
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_HEADERS)
            .and_then(|value| value.to_str().ok())
            .expect("missing Access-Control-Allow-Headers");
        assert!(
            allowed_headers
                .to_ascii_lowercase()
                .contains("content-type")
        );
    }

    #[tokio::test]
    async fn cors_preflight_for_patch_is_allowed() {
        let request = Request::builder()
            .method("OPTIONS")
            .uri("/api/v1/tasks/01930000-0000-7000-8000-000000000000")
            .header(header::ORIGIN, FRONTEND_ORIGIN)
            .header(header::ACCESS_CONTROL_REQUEST_METHOD, "PATCH")
            .header(header::ACCESS_CONTROL_REQUEST_HEADERS, "content-type")
            .body(Body::empty())
            .unwrap();

        let response = app().oneshot(request).await.expect("router call failed");

        assert!(response.status().is_success());
        assert_eq!(allow_origin(&response), Some(FRONTEND_ORIGIN));

        let allowed_methods = response
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_METHODS)
            .and_then(|value| value.to_str().ok())
            .expect("missing Access-Control-Allow-Methods");
        assert!(allowed_methods.contains("PATCH"));
    }

    #[tokio::test]
    async fn cors_headers_are_added_to_normal_responses() {
        let request = Request::builder()
            .uri("/api/v1/tasks")
            .header(header::ORIGIN, FRONTEND_ORIGIN)
            .body(Body::empty())
            .unwrap();

        let response = app().oneshot(request).await.expect("router call failed");

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(allow_origin(&response), Some(FRONTEND_ORIGIN));
    }

    #[tokio::test]
    async fn cors_rejects_unknown_origin() {
        let request = Request::builder()
            .uri("/api/v1/tasks")
            .header(header::ORIGIN, "http://evil.example")
            .body(Body::empty())
            .unwrap();

        let response = app().oneshot(request).await.expect("router call failed");

        assert!(allow_origin(&response).is_none());
    }
}
