//! L'API complète, de la requête HTTP à PostgreSQL.

#![allow(clippy::unwrap_used)]

use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Method, Request, StatusCode, header},
};
use distrup_api::{AppState, router, services};
use distrup_config::Config;
use distrup_database::{MIGRATOR, PgPool};
use distrup_domain::AdminRole;
use distrup_shared::CSRF_HEADER;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

const PASSWORD: &str = "un mot de passe de test";

struct Client {
    app: Router,
    cookie: Option<String>,
    csrf: Option<String>,
}

struct Reply {
    status: StatusCode,
    headers: HeaderMap,
    body: Value,
}

impl Reply {
    fn len(&self) -> usize {
        self.body.as_array().expect("liste JSON").len()
    }
}

impl Client {
    fn new(pool: &PgPool) -> Self {
        let config = Config::from_lookup(|key| match key {
            "DATABASE_URL" => Some("inutilisée".into()),
            "ALLOWED_ORIGINS" => Some("https://distrup.example".into()),
            _ => None,
        })
        .unwrap();
        Self {
            app: router(AppState::new(pool.clone(), config)),
            cookie: None,
            csrf: None,
        }
    }

    async fn admin(pool: &PgPool, role: AdminRole) -> Self {
        let email = format!("{role}@example.org");
        services::auth::create_admin(pool, &email, PASSWORD, role)
            .await
            .unwrap();
        let mut client = Self::new(pool);
        let login = json!({"email": email, "password": PASSWORD});
        let reply = client.post("/admin/login", login).await;
        assert_eq!(reply.status, StatusCode::OK);
        let cookie = reply.headers[header::SET_COOKIE].to_str().unwrap();
        for attribute in [
            "HttpOnly",
            "Secure",
            "SameSite=Strict",
            "Path=/api/v1/admin",
        ] {
            assert!(cookie.contains(attribute), "{attribute} absent : {cookie}");
        }
        client.cookie = Some(cookie.split(';').next().unwrap().to_owned());
        client.csrf = Some(reply.body["csrf_token"].as_str().unwrap().to_owned());
        client
    }

    async fn send(&self, request: Request<Body>) -> Reply {
        let response = self.app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let headers = response.headers().clone();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        Reply {
            status,
            headers,
            body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        }
    }

    fn request(&self, method: Method, path: &str, body: Option<Value>) -> Request<Body> {
        let mut request = Request::builder()
            .method(method)
            .uri(format!("/api/v1{path}"));
        if let Some(cookie) = &self.cookie {
            request = request.header(header::COOKIE, cookie);
        }
        if let Some(csrf) = &self.csrf {
            request = request.header(CSRF_HEADER, csrf);
        }
        match body {
            Some(body) => request
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string())),
            None => request.body(Body::empty()),
        }
        .unwrap()
    }

    async fn get(&self, path: &str) -> Reply {
        self.send(self.request(Method::GET, path, None)).await
    }

    async fn post(&self, path: &str, body: Value) -> Reply {
        self.send(self.request(Method::POST, path, Some(body)))
            .await
    }

    async fn put(&self, path: &str, body: &Value) -> Reply {
        self.send(self.request(Method::PUT, path, Some(body.clone())))
            .await
    }

    async fn delete(&self, path: &str) -> Reply {
        self.send(self.request(Method::DELETE, path, None)).await
    }
}

fn suggestion(name: &str, city: &str) -> Value {
    json!({
        "name": name, "city": city, "schedule": "Jeudi, 18h",
        "source_url": "https://example.org/source"
    })
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn public_directory(pool: PgPool) {
    assert_eq!(services::demo::seed(&pool).await.unwrap(), 17);
    assert_eq!(services::demo::seed(&pool).await.unwrap(), 0);
    let client = Client::new(&pool);

    let cities = client.get("/cities").await;
    assert_eq!(cities.status, StatusCode::OK);
    assert_eq!(cities.len(), 15);
    assert_eq!(cities.headers[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
    let nancy = client.get("/cities/nancy").await;
    assert_eq!(nancy.body["association_count"], 3);
    assert_eq!(client.get("/categories").await.len(), 4);

    let page = client
        .get("/associations?q=%C3%A9picerie&city=nancy&kind=grocery")
        .await;
    assert_eq!(page.body["total"], 1);
    // Le brouillon et l'archive des fixtures restent invisibles.
    let all = client.get("/associations?per_page=50").await;
    assert_eq!(all.body["total"], 15);
    let draft = client.get("/associations/frigo-du-parc").await;
    assert_eq!(draft.status, StatusCode::NOT_FOUND);
    let detail = client.get("/associations/le-panier-lorrain").await;
    assert_eq!(detail.body["distributions"].as_array().unwrap().len(), 2);

    assert!(client.get("/distributions?city=lyon").await.len() > 0);
    assert!(client.get("/collections").await.len() > 0);

    let bad = client.get("/associations?kind=inconnu").await;
    assert_eq!(bad.status, StatusCode::BAD_REQUEST);
    assert_eq!(bad.body["code"], "bad_request");
    assert_eq!(client.get("/inconnu").await.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn public_forms(pool: PgPool) {
    services::demo::seed(&pool).await.unwrap();
    let client = Client::new(&pool);

    let bad = json!({"name": "", "website": "javascript:alert(1)"});
    let invalid = client.post("/suggestions", bad).await;
    assert_eq!(invalid.status, StatusCode::UNPROCESSABLE_ENTITY);
    for field in ["name", "city", "source_url", "website"] {
        assert!(invalid.body["fields"][field].is_string(), "{field}");
    }

    let ok = client
        .post("/suggestions", suggestion("Nouvelle", "Nancy"))
        .await;
    assert_eq!(ok.status, StatusCode::ACCEPTED);
    // Un robot reçoit la même réponse, mais rien n'est enregistré.
    let mut bot = suggestion("Robot", "Nancy");
    bot["nickname"] = json!("x");
    let trapped = client.post("/suggestions", bot).await;
    assert_eq!(trapped.status, StatusCode::ACCEPTED);
    let names: Vec<String> = sqlx::query_scalar("SELECT proposed_name FROM suggestions")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(names, ["Nouvelle"]);

    // Un brouillon ne se révèle pas par le formulaire de signalement.
    for (slug, expected) in [
        ("le-panier-lorrain", StatusCode::ACCEPTED),
        ("frigo-du-parc", StatusCode::UNPROCESSABLE_ENTITY),
        // Sixième envoi en dix minutes.
        ("le-panier-lorrain", StatusCode::TOO_MANY_REQUESTS),
    ] {
        let report =
            json!({"association": slug, "kind": "closed", "message": "Le local est fermé."});
        assert_eq!(client.post("/reports", report).await.status, expected);
    }
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn oversized_and_cross_site_requests_are_refused(pool: PgPool) {
    let client = Client::new(&pool);
    let mut huge = suggestion("Grande", "Nancy");
    huge["description"] = json!("a".repeat(20_000));
    let reply = client.post("/suggestions", huge).await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST);

    for (origin, expected) in [
        ("https://evil.example", StatusCode::FORBIDDEN),
        ("https://distrup.example", StatusCode::ACCEPTED),
    ] {
        let body = suggestion("X", "Nancy");
        let mut request = client.request(Method::POST, "/suggestions", Some(body));
        request
            .headers_mut()
            .insert(header::ORIGIN, origin.parse().unwrap());
        assert_eq!(client.send(request).await.status, expected, "{origin}");
    }
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn every_admin_route_requires_a_session(pool: PgPool) {
    let client = Client::new(&pool);
    let id = uuid::Uuid::nil();
    for (method, path) in [
        (Method::GET, "/admin/session".to_owned()),
        (Method::POST, "/admin/logout".into()),
        (Method::GET, "/admin/dashboard".into()),
        (Method::GET, "/admin/suggestions".into()),
        (Method::POST, format!("/admin/suggestions/{id}/approve")),
        (Method::POST, format!("/admin/suggestions/{id}/reject")),
        (Method::GET, "/admin/reports".into()),
        (Method::POST, format!("/admin/reports/{id}/resolve")),
        (Method::GET, "/admin/associations".into()),
        (Method::POST, "/admin/associations".into()),
        (Method::GET, format!("/admin/associations/{id}")),
        (Method::PUT, format!("/admin/associations/{id}")),
        (Method::DELETE, format!("/admin/associations/{id}")),
        (Method::POST, "/admin/cities".into()),
        (Method::PUT, format!("/admin/cities/{id}")),
        (Method::GET, "/admin/audit-logs".into()),
    ] {
        let request = client.request(method.clone(), &path, Some(json!({})));
        let status = client.send(request).await.status;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {path}");
    }
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn login_does_not_reveal_accounts_and_is_limited(pool: PgPool) {
    services::auth::create_admin(&pool, "a@example.org", PASSWORD, AdminRole::Admin)
        .await
        .unwrap();
    let client = Client::new(&pool);
    let login = |email: &str, password: &str| json!({"email": email, "password": password});

    let known = client
        .post("/admin/login", login("a@example.org", "faux"))
        .await;
    let unknown = client
        .post("/admin/login", login("b@example.org", "faux"))
        .await;
    assert_eq!(known.status, StatusCode::UNAUTHORIZED);
    assert_eq!((known.status, known.body), (unknown.status, unknown.body));

    for _ in 0..3 {
        client.post("/admin/login", login("x", "y")).await;
    }
    // Bloqué même avec le bon mot de passe.
    let blocked = client
        .post("/admin/login", login("a@example.org", PASSWORD))
        .await;
    assert_eq!(blocked.status, StatusCode::TOO_MANY_REQUESTS);

    let hash: String = sqlx::query_scalar("SELECT password_hash FROM admin_users")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(hash.starts_with("$argon2id$") && !hash.contains(PASSWORD));
    let short = services::auth::create_admin(&pool, "b@example.org", "court", AdminRole::Admin);
    assert!(short.await.is_err());
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn changes_need_the_csrf_token(pool: PgPool) {
    let mut admin = Client::admin(&pool, AdminRole::Admin).await;
    let session = admin.get("/admin/session").await;
    assert_eq!(session.body["role"], "admin");
    assert_eq!(session.body["csrf_token"], json!(admin.csrf));

    let metz = json!({"name": "Metz"});
    let good = admin.csrf.take();
    for (csrf, expected) in [
        (None, StatusCode::FORBIDDEN),
        (Some("0".repeat(64)), StatusCode::FORBIDDEN),
        (good, StatusCode::CREATED),
    ] {
        admin.csrf = csrf;
        let reply = admin.post("/admin/cities", metz.clone()).await;
        assert_eq!(reply.status, expected);
    }

    let logout = admin.post("/admin/logout", json!({})).await;
    assert_eq!(logout.status, StatusCode::NO_CONTENT);
    let after = admin.get("/admin/dashboard").await;
    assert_eq!(after.status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn moderators_review_but_do_not_publish(pool: PgPool) {
    let client = Client::admin(&pool, AdminRole::Moderator).await;
    client
        .post("/suggestions", suggestion("À refuser", "Nancy"))
        .await;
    let list = client.get("/admin/suggestions?status=pending").await;
    let id = list.body[0]["id"].as_str().unwrap();
    let path = format!("/admin/suggestions/{id}/reject");
    let first = client.post(&path, json!({"comment": "doublon"})).await;
    assert_eq!(first.status, StatusCode::NO_CONTENT);
    let second = client.post(&path, json!({})).await;
    assert_eq!(second.status, StatusCode::CONFLICT);

    let city = client.post("/admin/cities", json!({"name": "Metz"})).await;
    assert_eq!(city.status, StatusCode::FORBIDDEN);
    let logs = client.get("/admin/audit-logs").await;
    assert_eq!(logs.status, StatusCode::FORBIDDEN);
    let path = format!("/admin/associations/{}", uuid::Uuid::nil());
    assert_eq!(client.delete(&path).await.status, StatusCode::FORBIDDEN);
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn suggestion_becomes_public_only_after_publication(pool: PgPool) {
    let client = Client::admin(&pool, AdminRole::Admin).await;
    client
        .post("/suggestions", suggestion("La Cantine", "Metz"))
        .await;
    let list = client.get("/admin/suggestions").await;
    let id = list.body[0]["id"].as_str().unwrap();
    let approve = format!("/admin/suggestions/{id}/approve");

    // Ville absente de l'annuaire : il faut d'abord l'ajouter.
    let missing = client.post(&approve, json!({})).await;
    assert!(missing.body["fields"]["city_id"].is_string());
    let metz = json!({"name": "Metz", "postal_codes": ["57000"]});
    let city = client.post("/admin/cities", metz).await.body["id"].clone();
    let draft = client.post(&approve, json!({"city_id": city})).await;
    assert_eq!(draft.status, StatusCode::CREATED);
    let again = client.post(&approve, json!({"city_id": city})).await;
    assert_eq!(again.status, StatusCode::CONFLICT);
    let public = "/associations/la-cantine";
    assert_eq!(client.get(public).await.status, StatusCode::NOT_FOUND);

    let path = format!("/admin/associations/{}", draft.body["id"].as_str().unwrap());
    let saved = client.get(&path).await.body;
    let description = saved["description"].as_str().unwrap();
    assert!(description.contains("Jeudi, 18h"));
    let mut input = json!({
        "name": saved["name"], "slug": saved["slug"], "city_id": city,
        "status": "published",
        "distributions": [{"title": "Repas", "kind": "meal"}],
        "opening_hours": [
            {"weekday": 4, "opening_time": "18:00:00", "closing_time": "20:00:00"}
        ]
    });
    assert_eq!(
        client.put(&path, &input).await.status,
        StatusCode::NO_CONTENT
    );
    let published = client.get(public).await;
    assert_eq!(published.status, StatusCode::OK);
    assert!(published.body["verified_at"].is_string());

    input["opening_hours"][0]["closing_time"] = json!("17:00:00");
    let invalid = client.put(&path, &input).await;
    assert_eq!(invalid.status, StatusCode::UNPROCESSABLE_ENTITY);

    assert_eq!(client.delete(&path).await.status, StatusCode::NO_CONTENT);
    assert_eq!(client.get(public).await.status, StatusCode::NOT_FOUND);
    assert_eq!(client.get(&path).await.body["status"], "archived");

    let logs = client.get("/admin/audit-logs").await;
    for action in ["approve", "create", "update", "archive"] {
        let found = logs.body.as_array().unwrap();
        assert!(
            found.iter().any(|entry| entry["action"] == action),
            "{action} non journalisé"
        );
    }
    let dashboard = client.get("/admin/dashboard").await.body;
    assert_eq!(dashboard["archived_associations"], 1);
    assert_eq!(dashboard["cities"], 16);
}
