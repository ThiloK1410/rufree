use dioxus::prelude::*;

use crate::components::{Screen, Section, Tag, Toggle};

/// Every design token and shortcut class on one page.
#[component]
pub fn Showcase() -> Element {
    rsx! {
        Screen {
            // Dev page taller than the viewport: scrolls in its own box, not the page.
            div { class: "-m-6 min-h-0 flex-1 overflow-y-auto p-6 md:-m-8 md:p-8",
            div { class: "mx-auto max-w-5xl flex flex-col gap-6",
                header { class: "flex items-baseline justify-between gap-4",
                    h1 { class: "text-3xl font-bold", "r u free?" }
                    Tag { name: "ui toolbox" }
                }
                div { class: "grid gap-6 md:grid-cols-2",
                    Layers {}
                    Typography {}
                }
                Shadows {}
                Controls {}
            }
            }
        }
    }
}

/// Background layers nested lowest → highest.
#[component]
fn Layers() -> Element {
    rsx! {
        Section { title: "Layers",
            div { class: "rounded-2xl bg-sunken p-3 flex flex-col gap-2",
                Tag { name: "bg-sunken" }
                div { class: "rounded-xl bg-base p-3 flex flex-col gap-2",
                    Tag { name: "bg-base" }
                    div { class: "rounded-xl bg-surface p-3 flex flex-col gap-2",
                        Tag { name: "bg-surface" }
                        div { class: "rounded-lg bg-raised p-3 flex flex-col gap-2 shadow-e1",
                            Tag { name: "bg-raised" }
                            div { class: "rounded-lg bg-overlay p-3 shadow-e2",
                                Tag { name: "bg-overlay" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Text colors, fonts and lines.
#[component]
fn Typography() -> Element {
    rsx! {
        Section { title: "Type",
            div { class: "flex flex-col gap-1",
                for c in ["text-fg", "text-fg-muted", "text-fg-subtle", "text-fg-disabled"] {
                    div { class: "flex items-baseline justify-between gap-4",
                        span { class: "text-lg {c}", "Are you free tonight?" }
                        Tag { name: c }
                    }
                }
            }
            div { class: "border-t border-line" }
            div { class: "flex flex-col gap-1",
                p { class: "text-2xl",
                    span { class: "font-normal", "Google " }
                    span { class: "font-medium", "Sans " }
                    span { class: "font-bold", "Bold" }
                }
                p { class: "font-mono",
                    span { class: "font-light", "DM Mono 300 · " }
                    span { class: "font-normal", "400 · " }
                    span { class: "font-medium italic", "500 italic" }
                }
            }
            div { class: "border-t-2 border-line-strong" }
            div { class: "flex justify-between",
                Tag { name: "border-line" }
                Tag { name: "border-line-strong" }
            }
        }
    }
}

/// Neumorphic and material elevation shadows.
#[component]
fn Shadows() -> Element {
    rsx! {
        Section { title: "Shadows",
            div { class: "grid grid-cols-2 md:grid-cols-4 gap-6",
                for s in ["shadow-neu-sm", "shadow-neu", "shadow-neu-lg", "shadow-neu-inset"] {
                    div { class: "h-24 rounded-2xl bg-surface p-3 flex items-end {s}",
                        Tag { name: s }
                    }
                }
                for s in ["shadow-e1", "shadow-e2", "shadow-e3", "shadow-e4"] {
                    div { class: "h-24 rounded-2xl bg-raised p-3 flex items-end {s}",
                        Tag { name: s }
                    }
                }
            }
        }
    }
}

/// Shortcut utilities and buttons in use.
#[component]
fn Controls() -> Element {
    let notify = use_signal(|| true);

    rsx! {
        Section { title: "Controls",
            div { class: "neu rounded-2xl p-5 flex flex-col md:flex-row gap-4 md:items-center",
                input {
                    class: "neu-inset flex-1 rounded-xl px-4 py-2.5 outline-none placeholder:text-fg-subtle",
                    placeholder: "neu-inset",
                }
                div { class: "flex flex-wrap gap-3",
                    button { class: "neu-button rounded-xl px-4 py-2.5 font-medium", "neu-button" }
                    button { class: "rounded-xl bg-inverse text-on-inverse px-4 py-2.5 font-medium shadow-e2",
                        "bg-inverse"
                    }
                    button {
                        class: "rounded-xl border border-line text-fg-disabled px-4 py-2.5",
                        disabled: true,
                        "disabled"
                    }
                }
            }
            Tag { name: "neu" }
            div { class: "grid gap-6 md:grid-cols-2 md:items-center",
                div { class: "flex flex-wrap items-center gap-6",
                    for (checked, name) in [("false", "off"), ("true", "on")] {
                        div { class: "flex items-center gap-3",
                            button { r#type: "button", role: "switch", class: "switch", aria_checked: checked }
                            Tag { name }
                        }
                    }
                    div { class: "flex items-center gap-3",
                        button { r#type: "button", role: "switch", class: "switch", aria_checked: "true", disabled: true }
                        Tag { name: "disabled" }
                    }
                }
                div { class: "neu-inset rounded-2xl px-5 py-4",
                    Toggle { on: notify, label: "Toggle component" }
                }
            }
            Tag { name: "switch" }
        }
    }
}
