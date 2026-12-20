use chrono::{Duration, Local};
use dioxus::prelude::*;
use shared::event::{NewEvent as NewEventBody, TimeFrame};

use crate::components::{DateRange, DateRangePicker, Screen, Section, Tag, Toggle};
use crate::{api, duration, Route};

/// Length of the default timeframe, starting today.
const DEFAULT_MONTHS: u32 = 1;
const DURATION_PRESETS: [&str; 4] = ["1h", "2h", "4h", "1d"];

/// Create an event: name, estimated duration and the days it may happen on.
#[component]
pub fn NewEvent() -> Element {
    let today = use_hook(|| Local::now().date_naive());
    let default_window = DateRange::default_window(today, DEFAULT_MONTHS);

    let mut name = use_signal(String::new);
    let mut duration_text = use_signal(String::new);
    let mut duration_touched = use_signal(|| false);
    let use_default = use_signal(|| true);
    let range = use_signal(|| default_window);
    let mut submitted = use_signal(|| false);
    let mut pending = use_signal(|| false);
    let mut created = use_signal(|| None::<String>);
    let nav = navigator();

    // Validation, recomputed on every render.
    let name_value = name.read().trim().to_string();
    let window = if use_default() {
        default_window
    } else {
        range()
    };
    let time_frame = window
        .start
        .zip(window.end)
        .map(|(start, end)| TimeFrame { start, end });
    let parsed = duration::parse(&duration_text.read());
    let duration_error = match (parsed, time_frame) {
        (Err(err), _) => Some(err.message()),
        (Ok(d), Some(f)) => {
            let days = (f.end - f.start).num_days() + 1;
            (d > Duration::days(days)).then(|| format!("Longer than the timeframe ({days} days)"))
        }
        _ => None,
    };
    let body = match (&parsed, time_frame) {
        (Ok(d), Some(f)) if !name_value.is_empty() && duration_error.is_none() => {
            Some(NewEventBody {
                name: name_value.clone(),
                duration: *d,
                time_frame: f,
            })
        }
        _ => None,
    };

    let show_duration_error = submitted() || duration_touched();
    let window_label = default_window
        .end
        .map(|end| format!("Today until {}.", end.format("%a, %b %-d")))
        .unwrap_or_default();

    let submit = move |_| {
        submitted.set(true);
        let Some(body) = body.clone() else { return };
        if pending() {
            return;
        }
        pending.set(true);
        spawn(async move {
            match api::create_event(&body).await {
                Ok(()) => {
                    pending.set(false);
                    created.set(Some(body.name));
                }
                Err(err) => {
                    nav.replace(Route::ErrorPage { code: err.code() });
                }
            }
        });
    };

    if let Some(event_name) = created() {
        return rsx! {
            Screen {
                div { class: "neu m-auto flex w-full max-w-md flex-col gap-3 rounded-3xl p-8 text-center",
                    Tag { name: "event created" }
                    h1 { class: "text-3xl font-bold tracking-tight", "{event_name} is set up" }
                    p { class: "text-fg-muted", "Inviting friends comes next." }
                }
            }
        };
    }

    rsx! {
        Screen {
            div { class: "mx-auto flex min-h-0 w-full max-w-5xl flex-1 flex-col gap-6",
                header { class: "flex flex-col gap-1",
                    Tag { name: "new event" }
                    h1 { class: "text-3xl font-bold tracking-tight", "What are we planning?" }
                    p { class: "text-fg-muted", "Set a rough frame. Your friends fill in when they're free." }
                }

                div { class: "grid min-h-0 items-start gap-6 md:grid-cols-2",
                    div { class: "flex flex-col gap-6",
                        Section { title: "Name",
                            input {
                                class: "neu-inset rounded-xl px-4 py-3 text-lg outline-none placeholder:text-fg-subtle",
                                placeholder: "Board game night",
                                maxlength: 80,
                                value: "{name}",
                                oninput: move |e| name.set(e.value()),
                            }
                            if submitted() && name_value.is_empty() {
                                span { class: "-mt-2 text-sm text-fg-muted", "Give it a name." }
                            }
                        }

                        Section { title: "Duration",
                            div { class: "flex flex-col gap-3",
                                input {
                                    class: if show_duration_error && duration_error.is_some() {
                                        "neu-inset rounded-xl px-4 py-3 font-mono outline-none ring-1 ring-line-strong placeholder:text-fg-subtle"
                                    } else {
                                        "neu-inset rounded-xl px-4 py-3 font-mono outline-none placeholder:text-fg-subtle"
                                    },
                                    placeholder: "e.g. 2h, 1h 30m, 1:30, 2d",
                                    value: "{duration_text}",
                                    oninput: move |e| duration_text.set(e.value()),
                                    onblur: move |_| duration_touched.set(true),
                                }
                                div { class: "flex items-center justify-between gap-4",
                                    div { class: "flex gap-2",
                                        for preset in DURATION_PRESETS {
                                            button {
                                                r#type: "button",
                                                class: "neu-button rounded-full px-3 py-1 font-mono text-sm",
                                                onclick: move |_| {
                                                    duration_text.set(preset.to_string());
                                                    duration_touched.set(true);
                                                },
                                                "{preset}"
                                            }
                                        }
                                    }
                                    match (&parsed, &duration_error) {
                                        (Ok(d), None) => rsx! {
                                            span { class: "font-mono text-sm text-fg-subtle", "= {duration::format(*d)}" }
                                        },
                                        (_, Some(msg)) if show_duration_error => rsx! {
                                            span { class: "text-right text-sm text-fg-muted", "{msg}" }
                                        },
                                        _ => rsx! {},
                                    }
                                }
                            }
                        }

                        div { class: "flex justify-end",
                            button {
                                r#type: "button",
                                disabled: pending(),
                                class: "rounded-xl bg-inverse px-6 py-3 font-medium text-on-inverse shadow-e2 disabled:opacity-60",
                                onclick: submit,
                                if pending() { "Creating…" } else { "Create event" }
                            }
                        }
                    }

                    Section { title: "Timeframe",
                        div { class: "flex flex-col gap-1",
                            Toggle { on: use_default, label: format!("Any day in the next {DEFAULT_MONTHS} months") }
                            p { class: "text-sm text-fg-muted",
                                if use_default() {
                                    "{window_label} Turn off to pick the days yourself."
                                } else {
                                    "Pick the first and last possible day."
                                }
                            }
                        }
                        if !use_default() {
                            DateRangePicker { range }
                            if submitted() && time_frame.is_none() {
                                span { class: "-mt-2 text-sm text-fg-muted", "Pick an end date." }
                            }
                        }
                    }
                }
            }
        }
    }
}
