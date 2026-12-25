//! Request extensions and the program's own extractors: a layer reads a header and fills an
//! extension or refuses, extractors read the head and the extensions and reject by their own type,
//! and an answer carries an extension back out to a layer.

use std::convert::Infallible;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;

use axum::Router;
use axum::extract::{Extension, FromRequest, FromRequestParts, Path, Request, State};
use axum::http::request::Parts;
use axum::http::{HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};

struct ApiState {
    token: String,
    school: String,
}

#[derive(Clone)]
struct RequestId(Arc<str>);

#[derive(Clone)]
struct Claims {
    sub: String,
    roles: Vec<String>,
}

#[derive(Clone)]
struct AuthClaims(Claims);

#[derive(Clone)]
struct ErrorCode(&'static str);

#[derive(Clone)]
struct Missing(u32);

#[derive(Clone)]
struct Stamp(u32);

struct ApiError(StatusCode, &'static str);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let mut response = (self.0, self.1).into_response();
        response.extensions_mut().insert(ErrorCode(self.1));
        response
    }
}

struct AuthUser(Claims);

impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<AuthClaims>()
            .cloned()
            .map(|claims| AuthUser(claims.0))
            .ok_or_else(|| ApiError(StatusCode::UNAUTHORIZED, "not signed in").into_response())
    }
}

/// The school a request names, which has to be the server's.
struct ActiveSchool(String);

impl FromRequestParts<Arc<ApiState>> for ActiveSchool {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &Arc<ApiState>) -> Result<Self, Self::Rejection> {
        let Some(named) = parts.headers.get("x-school-id").and_then(|value| value.to_str().ok()) else {
            return Err(ApiError(StatusCode::BAD_REQUEST, "no school"));
        };
        if named != state.school {
            return Err(ApiError(StatusCode::FORBIDDEN, "other school"));
        }
        Ok(ActiveSchool(named.to_string()))
    }
}

/// Counts itself into the request's extensions, so that a later one reads what an earlier one left.
struct Counted(u32);

impl<S: Send + Sync> FromRequestParts<S> for Counted {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let before = parts.extensions.get::<Stamp>().map(|stamp| stamp.0).unwrap_or(0);
        parts.extensions.insert(Stamp(before + 1));
        Ok(Counted(before + 1))
    }
}

/// Takes the whole request, so it stands last.
struct Kind(String);

impl<S: Send + Sync> FromRequest<S> for Kind {
    type Rejection = (StatusCode, &'static str);

    async fn from_request(request: Request, _state: &S) -> Result<Self, Self::Rejection> {
        match request.headers().get("x-kind").and_then(|value| value.to_str().ok()) {
            Some(kind) => Ok(Kind(format!("{} {kind}", request.method()))),
            None => Err((StatusCode::UNSUPPORTED_MEDIA_TYPE, "no kind")),
        }
    }
}

async fn request_id(mut request: Request, next: Next) -> Response {
    let id: Arc<str> = Arc::from(request.headers().get("x-request-id").and_then(|value| value.to_str().ok()).unwrap_or("none"));
    request.extensions_mut().insert(RequestId(id.clone()));
    let mut response = next.run(request).await;
    let code = response.extensions().get::<ErrorCode>().map(|code| code.0).unwrap_or("fine");
    response.headers_mut().insert("x-code", HeaderValue::from_static(code));
    response.headers_mut().insert("x-request-id", HeaderValue::from_str(&id).unwrap());
    response
}

async fn authenticate(State(state): State<Arc<ApiState>>, mut request: Request, next: Next) -> Response {
    let id = request.extensions().get::<RequestId>().map(|id| id.0.to_string()).unwrap_or_else(|| "unknown".to_string());
    let Some(token) = request.headers().get("authorization").and_then(|value| value.to_str().ok()).and_then(|value| value.strip_prefix("Bearer ")) else {
        return (StatusCode::UNAUTHORIZED, format!("no token for {id}")).into_response();
    };
    if token != state.token {
        return ApiError(StatusCode::UNAUTHORIZED, "bad token").into_response();
    }
    let claims = Claims { sub: format!("user of {id}"), roles: vec!["reader".to_string(), "writer".to_string()] };
    request.extensions_mut().insert(AuthClaims(claims));
    next.run(request).await
}

async fn mine(user: AuthUser, State(state): State<Arc<ApiState>>, Path(number): Path<u64>, school: ActiveSchool) -> String {
    format!("{} {} {number} at {} of {}", user.0.sub, user.0.roles.join("+"), school.0, state.school)
}

async fn whoami(user: AuthUser) -> String {
    user.0.sub.clone()
}

async fn id_of(Extension(id): Extension<RequestId>, Extension(claims): Extension<AuthClaims>) -> String {
    format!("{} {}", id.0, claims.0.sub)
}

async fn lost(Extension(missing): Extension<Missing>) -> String {
    format!("{}", missing.0)
}

async fn twice(first: Counted, second: Counted) -> String {
    format!("{} {}", first.0, second.0)
}

async fn whole(school: ActiveSchool, kind: Kind) -> String {
    format!("{} {}", school.0, kind.0)
}

async fn raw(request: Request) -> String {
    let id = request.extensions().get::<RequestId>().cloned();
    let signed = request.extensions().get::<AuthClaims>().is_some();
    format!("{} {} {signed}", request.uri(), id.map(|id| id.0.to_string()).unwrap_or_default())
}

/// The answer to a request, without its date.
fn ask(address: &SocketAddr, method: &str, target: &str, header: &str) -> String {
    let mut stream = TcpStream::connect(address).unwrap();
    let request = format!("{method} {target} HTTP/1.1\r\nhost: x\r\n{header}connection: close\r\n\r\n");
    stream.write_all(request.as_bytes()).unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    answer.split("\r\n").filter(|line| !line.starts_with("date: ")).collect::<Vec<_>>().join("|")
}

#[tokio::main]
async fn main() {
    let state = Arc::new(ApiState { token: "secret".to_string(), school: "s1".to_string() });
    let signed = Router::new()
        .route("/mine/{number}", get(mine))
        .route("/whoami", get(whoami))
        .route("/id", get(id_of))
        .route("/lost", get(lost))
        .route("/raw", get(raw))
        .layer(middleware::from_fn_with_state(state.clone(), authenticate));
    let app = Router::new()
        .merge(signed)
        // Outside the layer: the extractor is what refuses.
        .route("/open/whoami", get(whoami))
        .route("/open/mine/{number}", get(mine))
        .route("/open/id", get(id_of))
        .route("/open/raw", get(raw))
        .route("/twice", get(twice))
        .route("/whole", post(whole))
        .layer(middleware::from_fn(request_id))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

    let token = "authorization: Bearer secret\r\n";
    let wrong = "authorization: Bearer guess\r\n";
    let basic = "authorization: Basic secret\r\n";
    let id = "x-request-id: r7\r\n";
    let school = "x-school-id: s1\r\n";
    let other = "x-school-id: s2\r\n";
    let kind = "x-kind: k\r\n";
    let targets = ["/mine/4", "/mine/x", "/whoami", "/id", "/lost", "/raw", "/open/whoami", "/open/mine/4", "/open/id", "/open/raw"];
    let mut heads: Vec<String> = Vec::new();
    for credentials in ["", token, wrong, basic] {
        for named in ["", school, other] {
            heads.push(format!("{credentials}{named}"));
        }
    }
    heads.push(format!("{token}{school}{id}"));
    for target in targets {
        for head in &heads {
            println!("GET {target} {head:?}: {}", ask(&address, "GET", target, head));
        }
    }
    println!("{}", ask(&address, "GET", "/twice", id));
    for head in ["".to_string(), school.to_string(), kind.to_string(), format!("{school}{kind}"), format!("{other}{kind}")] {
        println!("POST /whole {head:?}: {}", ask(&address, "POST", "/whole", &head));
    }
}
