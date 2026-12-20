use dioxus::prelude::*;

/// Labelled on/off switch. Looks come from the `switch` class in tailwind.css,
/// which keys off `aria-checked`; this component owns state and markup.
/// The `<label>` forwards clicks on the text to the switch.
#[component]
pub fn Toggle(on: Signal<bool>, #[props(into)] label: String) -> Element {
    rsx! {
        label { class: "flex w-full cursor-pointer items-center justify-between gap-4",
            span { class: "font-medium", "{label}" }
            button {
                r#type: "button",
                role: "switch",
                class: "switch",
                aria_checked: "{on}",
                onclick: move |_| on.set(!on()),
            }
        }
    }
}
