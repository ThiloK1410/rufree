use dioxus::prelude::*;

use crate::components::Screen;
use crate::Route;

/// Shown after a failed request (`/error/<status>`) and for unknown paths.
/// `code` 0 means the server didn't answer at all.
#[component]
pub fn ErrorPage(code: u16) -> Element {
    let (title, hint) = match code {
        0 => (
            "No connection",
            "The server didn't answer. Check your connection and try again.",
        ),
        400 | 422 => (
            "That didn't work",
            "The server couldn't use what was sent. Try again.",
        ),
        404 => ("Not found", "This page doesn't exist, or not anymore."),
        500..=599 => ("Something broke on our end", "Try again in a moment."),
        _ => ("Something went wrong", "Try again in a moment."),
    };

    rsx! {
        Screen {
            div { class: "m-auto flex max-w-sm flex-col items-center gap-6 text-center",
                span { class: "font-mono text-8xl font-medium tracking-tight text-fg-subtle",
                    if code == 0 { "—" } else { "{code}" }
                }
                div { class: "flex flex-col gap-2",
                    h1 { class: "text-2xl font-bold", "{title}" }
                    p { class: "text-fg-muted", "{hint}" }
                }
                Link { to: Route::Login {}, class: "neu-button rounded-xl px-5 py-3 font-medium", "Back to start" }
            }
        }
    }
}

/// Catch-all route: any unknown path renders the 404 page.
#[component]
pub fn NotFound(segments: Vec<String>) -> Element {
    let _ = segments;
    rsx! { ErrorPage { code: 404 } }
}
