use crate::{
    error::AppError,
    handlers::{admin, auth, public},
    middleware::{auth::require_session, origin, rate_limit},
    state::AppState,
};
use axum::{
    Router,
    extract::DefaultBodyLimit,
    http::{HeaderName, HeaderValue, Method, header},
    middleware::{from_fn_with_state, map_response},
    response::Response,
    routing::{get, post, put},
};
use distrup_shared::CSRF_HEADER;
use tower_http::{
    cors::{AllowOrigin, CorsLayer},
    trace::TraceLayer,
};

const FORM_LIMIT: usize = 16 * 1024;
const ADMIN_LIMIT: usize = 256 * 1024;

pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .merge(public_routes(&state))
        .nest("/admin", admin_routes(&state));

    Router::new()
        .nest("/api/v1", api)
        .fallback(async || AppError::NotFound)
        .layer(from_fn_with_state(state.clone(), origin::check))
        .layer(from_fn_with_state(state.clone(), rate_limit::global))
        // Hors limitation : interrogée en continu par l'hébergement.
        .route("/health", get(public::health))
        .layer(cors(&state.config.allowed_origins))
        .layer(map_response(security_headers))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

fn public_routes(state: &AppState) -> Router<AppState> {
    let forms = Router::new()
        .route("/suggestions", post(public::suggest))
        .route("/reports", post(public::report))
        .layer(DefaultBodyLimit::max(FORM_LIMIT))
        .route_layer(from_fn_with_state(state.clone(), rate_limit::forms));

    Router::new()
        .route("/cities", get(public::cities))
        .route("/cities/{slug}", get(public::city))
        .route("/categories", get(public::categories))
        .route("/associations", get(public::associations))
        .route("/associations/{slug}", get(public::association))
        .route("/distributions", get(public::distributions))
        .route("/collections", get(public::collections))
        .merge(forms)
}

fn admin_routes(state: &AppState) -> Router<AppState> {
    let login = Router::new()
        .route("/login", post(auth::login))
        .layer(DefaultBodyLimit::max(FORM_LIMIT))
        .route_layer(from_fn_with_state(state.clone(), rate_limit::login));

    // Toute route ajoutée ici exige une session : la barrière est commune.
    let protected = Router::new()
        .route("/logout", post(auth::logout))
        .route("/session", get(auth::session))
        .route("/dashboard", get(admin::dashboard))
        .route("/suggestions", get(admin::suggestions))
        .route("/suggestions/{id}/approve", post(admin::approve))
        .route("/suggestions/{id}/reject", post(admin::reject))
        .route("/reports", get(admin::reports))
        .route("/reports/{id}/resolve", post(admin::resolve_report))
        .route(
            "/associations",
            get(admin::associations).post(admin::create_association),
        )
        .route(
            "/associations/{id}",
            get(admin::association)
                .put(admin::update_association)
                .delete(admin::archive_association),
        )
        .route("/cities", post(admin::create_city))
        .route("/cities/{id}", put(admin::update_city))
        .route("/audit-logs", get(admin::audit_logs))
        .layer(DefaultBodyLimit::max(ADMIN_LIMIT))
        .route_layer(from_fn_with_state(state.clone(), require_session));

    login.merge(protected)
}

fn cors(origins: &[String]) -> CorsLayer {
    let origins: Vec<HeaderValue> = origins.iter().filter_map(|o| o.parse().ok()).collect();
    CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers([header::CONTENT_TYPE, HeaderName::from_static(CSRF_HEADER)])
        .allow_credentials(true)
}

/// L'API ne renvoie que du JSON : rien ne doit y être exécuté ni encadré.
async fn security_headers(mut response: Response) -> Response {
    for (name, value) in [
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::X_FRAME_OPTIONS, "DENY"),
        (header::REFERRER_POLICY, "no-referrer"),
        (
            header::CONTENT_SECURITY_POLICY,
            "default-src 'none'; frame-ancestors 'none'",
        ),
        (header::CACHE_CONTROL, "no-store"),
    ] {
        response
            .headers_mut()
            .insert(name, HeaderValue::from_static(value));
    }
    response
}
