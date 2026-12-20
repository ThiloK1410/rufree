//! Calls to the backend. Paths are relative; `dx serve` proxies `/api` to the
//! axum server (see Dioxus.toml).

use gloo_net::http::{Request, Response};
use serde::Serialize;
use shared::event::NewEvent;
use shared::user::{NewUser, User};

/// Why a request failed. [`ApiError::code`] is what the error route shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ApiError {
    /// The server answered with a non-2xx status.
    Status(u16),
    /// The server answered 2xx, but the body wasn't what we expected.
    BadResponse,
    /// No answer at all (server down, offline, blocked).
    Network,
}

impl ApiError {
    /// HTTP status for the error page. 502 for an unreadable response,
    /// 0 when there was no response.
    pub fn code(self) -> u16 {
        match self {
            Self::Status(code) => code,
            Self::BadResponse => 502,
            Self::Network => 0,
        }
    }
}

async fn post(path: &str, body: &impl Serialize) -> Result<Response, ApiError> {
    let res = Request::post(path)
        .json(body)
        .map_err(|_| ApiError::Network)?
        .send()
        .await
        .map_err(|_| ApiError::Network)?;
    if res.ok() {
        Ok(res)
    } else {
        Err(ApiError::Status(res.status()))
    }
}

/// `POST /api/user`: register a display name, get the user back.
pub async fn create_user(name: String) -> Result<User, ApiError> {
    post("/api/user", &NewUser { name })
        .await?
        .json()
        .await
        .map_err(|_| ApiError::BadResponse)
}

/// `POST /api/event`. The response body isn't used yet.
pub async fn create_event(event: &NewEvent) -> Result<(), ApiError> {
    post("/api/event", event).await.map(|_| ())
}
