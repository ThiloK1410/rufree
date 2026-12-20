use dioxus::prelude::*;

/// Viewport-sized page on `bg-base`. Never scrolls: children must fit, or
/// scroll inside their own `overflow-y-auto` box.
#[component]
pub fn Screen(children: Element) -> Element {
    rsx! {
        main { class: "flex h-full flex-col overflow-hidden bg-base p-6 font-sans text-fg md:p-8", {children} }
    }
}

/// Titled panel on `bg-surface`.
#[component]
pub fn Section(title: &'static str, children: Element) -> Element {
    rsx! {
        section { class: "rounded-3xl bg-surface p-6 flex flex-col gap-5",
            h2 { class: "font-mono text-xs uppercase tracking-widest text-fg-subtle", "{title}" }
            {children}
        }
    }
}

/// Small monospace label.
#[component]
pub fn Tag(name: &'static str) -> Element {
    rsx! {
        code { class: "font-mono text-xs text-fg-subtle", "{name}" }
    }
}
