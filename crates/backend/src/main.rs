use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    routing::{get, post, put},
    Json, Router,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::Digest;
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::{env, net::SocketAddr};
use tower_http::{limit::RequestBodyLimitLayer, trace::TraceLayer};
use uuid::Uuid;

#[derive(Clone)]
struct AppState { db: PgPool, admin_key: String }

#[derive(Serialize)]
struct ApiError { error: String }
type ApiResult<T> = Result<Json<T>, (StatusCode, Json<ApiError>)>;
fn fail(code: StatusCode, message: impl Into<String>) -> (StatusCode, Json<ApiError>) {
    (code, Json(ApiError { error: message.into() }))
}
fn authorized(headers: &HeaderMap, state: &AppState) -> bool {
    headers.get("x-pack-guardian-key")
        .and_then(|v| v.to_str().ok())
        .map(|v| v == state.admin_key)
        .unwrap_or(false)
}
fn require_admin(headers: &HeaderMap, state: &AppState) -> Result<(), (StatusCode, Json<ApiError>)> {
    if authorized(headers, state) { Ok(()) } else { Err(fail(StatusCode::UNAUTHORIZED, "Valid x-pack-guardian-key required")) }
}

#[derive(Deserialize)]
struct OrganizationInput { name: String }
#[derive(Serialize)]
struct OrganizationOutput { id: Uuid, name: String }
async fn create_org(State(s): State<AppState>, headers: HeaderMap, Json(input): Json<OrganizationInput>) -> ApiResult<OrganizationOutput> {
    require_admin(&headers, &s)?;
    let name = input.name.trim();
    if name.is_empty() || name.len() > 120 { return Err(fail(StatusCode::BAD_REQUEST, "Organization name must be 1-120 characters")); }
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO organizations(id,name) VALUES($1,$2)")
        .bind(id).bind(name).execute(&s.db).await.map_err(|_| fail(StatusCode::INTERNAL_SERVER_ERROR, "Database write failed"))?;
    Ok(Json(OrganizationOutput { id, name: name.to_owned() }))
}

#[derive(Deserialize)]
struct DeviceInput { name: String, platform: String }
#[derive(Serialize)]
struct DeviceOutput { id: Uuid, enrollment_secret: String, status: &'static str }
async fn enroll_device(State(s): State<AppState>, headers: HeaderMap, Path(org): Path<Uuid>, Json(input): Json<DeviceInput>) -> ApiResult<DeviceOutput> {
    require_admin(&headers, &s)?;
    let name = input.name.trim();
    if name.is_empty() || name.len() > 120 { return Err(fail(StatusCode::BAD_REQUEST, "Device name must be 1-120 characters")); }
    if !["windows","linux","android","extension"].contains(&input.platform.as_str()) {
        return Err(fail(StatusCode::BAD_REQUEST, "Unsupported platform"));
    }
    let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM organizations WHERE id=$1)")
        .bind(org).fetch_one(&s.db).await.map_err(|_| fail(StatusCode::INTERNAL_SERVER_ERROR, "Database read failed"))?;
    if !exists { return Err(fail(StatusCode::NOT_FOUND, "Organization not found")); }
    let id = Uuid::new_v4();
    let secret = format!("pg_{}", Uuid::new_v4().simple());
    // Store only a SHA-256 digest; the enrollment secret is returned once.
    let digest = format!("{:x}", sha2::Sha256::digest(secret.as_bytes()));
    sqlx::query("INSERT INTO devices(id,organization_id,name,platform,enrollment_secret_hash) VALUES($1,$2,$3,$4,$5)")
        .bind(id).bind(org).bind(name).bind(input.platform).bind(digest)
        .execute(&s.db).await.map_err(|_| fail(StatusCode::INTERNAL_SERVER_ERROR, "Database write failed"))?;
    audit(&s.db, org, "admin", "device.enrolled.pending", &id.to_string(), json!({"name":name})).await?;
    Ok(Json(DeviceOutput { id, enrollment_secret: secret, status: "pending" }))
}

#[derive(Deserialize)]
struct PolicyInput { name: String, document: Value }
#[derive(Serialize)]
struct PolicyOutput { id: Uuid, name: String, version: i64, document: Value }
async fn put_policy(State(s): State<AppState>, headers: HeaderMap, Path(org): Path<Uuid>, Json(input): Json<PolicyInput>) -> ApiResult<PolicyOutput> {
    require_admin(&headers, &s)?;
    if input.name.trim().is_empty() || input.name.len() > 120 { return Err(fail(StatusCode::BAD_REQUEST, "Policy name must be 1-120 characters")); }
    if !input.document.is_object() { return Err(fail(StatusCode::BAD_REQUEST, "Policy document must be a JSON object")); }
    let id = Uuid::new_v4();
    let row = sqlx::query_as::<_, (Uuid, String, i64, Value)>(
        "INSERT INTO policies(id,organization_id,name,document) VALUES($1,$2,$3,$4)          ON CONFLICT(organization_id,name) DO UPDATE SET document=EXCLUDED.document, version=policies.version+1, updated_at=NOW()          RETURNING id,name,version,document")
        .bind(id).bind(org).bind(input.name.trim()).bind(input.document)
        .fetch_one(&s.db).await.map_err(|_| fail(StatusCode::INTERNAL_SERVER_ERROR, "Policy save failed"))?;
    audit(&s.db, org, "admin", "policy.saved", &row.0.to_string(), json!({"version":row.2})).await?;
    Ok(Json(PolicyOutput { id: row.0, name: row.1, version: row.2, document: row.3 }))
}
async fn list_policies(State(s): State<AppState>, headers: HeaderMap, Path(org): Path<Uuid>) -> ApiResult<Vec<PolicyOutput>> {
    require_admin(&headers, &s)?;
    let rows = sqlx::query_as::<_, (Uuid,String,i64,Value)>("SELECT id,name,version,document FROM policies WHERE organization_id=$1 ORDER BY name")
        .bind(org).fetch_all(&s.db).await.map_err(|_| fail(StatusCode::INTERNAL_SERVER_ERROR, "Policy read failed"))?;
    Ok(Json(rows.into_iter().map(|r| PolicyOutput{id:r.0,name:r.1,version:r.2,document:r.3}).collect()))
}
async fn audit(db: &PgPool, org: Uuid, actor: &str, kind: &str, target: &str, detail: Value) -> Result<(), (StatusCode, Json<ApiError>)> {
    sqlx::query("INSERT INTO audit_events(organization_id,actor,event_type,target_id,detail) VALUES($1,$2,$3,$4,$5)")
        .bind(org).bind(actor).bind(kind).bind(target).bind(detail).execute(db).await
        .map(|_|()).map_err(|_| fail(StatusCode::INTERNAL_SERVER_ERROR, "Audit write failed"))
}
async fn health() -> Json<Value> { Json(json!({"status":"ok","service":"pack-guardian-backend","time":Utc::now()})) }

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt().with_env_filter(env::var("RUST_LOG").unwrap_or_else(|_| "info".into())).init();
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL is required");
    let admin_key = env::var("PACK_GUARDIAN_ADMIN_KEY").expect("PACK_GUARDIAN_ADMIN_KEY is required");
    if admin_key.len() < 32 { return Err("PACK_GUARDIAN_ADMIN_KEY must be at least 32 characters".into()); }
    let db = PgPoolOptions::new().max_connections(10).connect(&database_url).await?;
    sqlx::migrate!("./migrations").run(&db).await?;
    let state = AppState { db, admin_key };
    let app = Router::new()
        .route("/health", get(health))
        .route("/v1/organizations", post(create_org))
        .route("/v1/organizations/:org/devices", post(enroll_device))
        .route("/v1/organizations/:org/policies", get(list_policies).put(put_policy))
        .with_state(state)
        .layer(RequestBodyLimitLayer::new(1024 * 1024))
        .layer(TraceLayer::new_for_http());
    let addr: SocketAddr = env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".into()).parse()?;
    tracing::info!("Pack Guardian API listening on {addr}");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
