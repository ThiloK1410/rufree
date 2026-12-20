use dioxus::prelude::*;

use crate::components::Screen;
use crate::{api, Route, Session};

/// First visit: ask for a display name, register it, continue to event creation.
#[component]
pub fn Login() -> Element {
    let mut name = use_signal(String::new);
    let mut tried = use_signal(|| false);
    let mut pending = use_signal(|| false);
    let mut session = use_context::<Session>();
    let nav = navigator();

    let missing = name.read().trim().is_empty();

    let submit = move |e: FormEvent| {
        e.prevent_default();
        tried.set(true);
        let trimmed = name.read().trim().to_string();
        if trimmed.is_empty() || pending() {
            return;
        }
        pending.set(true);
        spawn(async move {
            match api::create_user(trimmed).await {
                Ok(user) => {
                    session.set(Some(user));
                    nav.push(Route::NewEvent {});
                }
                Err(err) => {
                    nav.replace(Route::ErrorPage { code: err.code() });
                }
            }
        });
    };

    rsx! {
        Screen {
            div { class: "m-auto flex w-full max-w-sm flex-col gap-10",
                div { class: "flex flex-col gap-2 text-center",
                    h1 { class: "text-5xl font-bold tracking-tight", "r u free?" }
                    p { class: "text-fg-muted", "Find a time that works for everyone." }
                }
                form { class: "neu flex flex-col gap-5 rounded-3xl p-6", onsubmit: submit,
                    label { class: "flex flex-col gap-3",
                        span { class: "text-lg font-medium", "What should your friends call you?" }
                        input {
                            class: "neu-inset rounded-xl px-4 py-3 outline-none placeholder:text-fg-subtle",
                            placeholder: "Your name",
                            autocomplete: "nickname",
                            maxlength: 40,
                            autofocus: true,
                            value: "{name}",
                            oninput: move |e| name.set(e.value()),
                        }
                        if tried() && missing {
                            span { class: "text-sm text-fg-muted", "Your friends need something to call you." }
                        }
                    }
                    button {
                        r#type: "submit",
                        disabled: pending(),
                        class: "rounded-xl bg-inverse px-4 py-3 font-medium text-on-inverse shadow-e2 disabled:opacity-60",
                        if pending() { "One sec…" } else { "Continue" }
                    }
                }
                p { class: "text-center font-mono text-xs text-fg-subtle",
                    "No account, no password. We'll remember you on this device."
                }
            }
        }
    }
}
