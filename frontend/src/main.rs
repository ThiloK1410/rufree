use dioxus::prelude::*;
use shared::user::User;

mod api;
mod components;
mod duration;
mod views;

use views::{ErrorPage, Login, NewEvent, NotFound, Showcase};

/// Adaptive SVG: recolours itself with the browser's theme. The ICOs are the
/// fallback for browsers without SVG favicons (dark icon for light themes).
const FAVICON_SVG: Asset = asset!("/assets/favicon-adaptive.svg");
const FAVICON_DARK: Asset = asset!("/assets/favicon-dark.ico");
const FAVICON_LIGHT: Asset = asset!("/assets/favicon-light.ico");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

#[derive(Routable, Clone, PartialEq)]
enum Route {
    #[route("/")]
    Login {},
    #[route("/new")]
    NewEvent {},
    #[route("/ui")]
    Showcase {},
    /// `code` is the HTTP status of a failed request, 0 if the server didn't answer.
    #[route("/error/:code")]
    ErrorPage { code: u16 },
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}

/// The signed-in user, set by the login screen. Not persisted yet (see docs/ROADMAP.md).
pub type Session = Signal<Option<User>>;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    use_context_provider::<Session>(|| Signal::new(None));

    rsx! {
        document::Title { "r u free?" }
        document::Link { rel: "icon", href: FAVICON_DARK, sizes: "32x32", media: "(prefers-color-scheme: light)" }
        document::Link { rel: "icon", href: FAVICON_LIGHT, sizes: "32x32", media: "(prefers-color-scheme: dark)" }
        document::Link { rel: "icon", href: FAVICON_SVG, r#type: "image/svg+xml" }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        Router::<Route> {}
    }
}
