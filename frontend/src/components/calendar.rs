use chrono::{Datelike, Duration, Local, Months, NaiveDate};
use dioxus::prelude::*;

/// A date range where either end may still be missing while the user picks.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct DateRange {
    pub start: Option<NaiveDate>,
    pub end: Option<NaiveDate>,
}

impl DateRange {
    /// Today until the same day `months` months later (clamped to the month's last day).
    pub fn default_window(today: NaiveDate, months: u32) -> Self {
        Self {
            start: Some(today),
            end: today.checked_add_months(Months::new(months)),
        }
    }

    /// Booking-site click logic: with only a start set, a later (or the same) day
    /// becomes the end. Every other click starts a new range on that day.
    fn pick(self, day: NaiveDate) -> Self {
        match (self.start, self.end) {
            (Some(start), None) if day >= start => Self {
                start: Some(start),
                end: Some(day),
            },
            _ => Self {
                start: Some(day),
                end: None,
            },
        }
    }
}

fn first_of_month(day: NaiveDate) -> NaiveDate {
    day.with_day(1).expect("day 1 exists in every month")
}

/// Range picker showing `months` months side by side (only the first on small
/// screens). Past days are disabled; while only a start is picked, hovering
/// previews the range.
#[component]
pub fn DateRangePicker(range: Signal<DateRange>, #[props(default = 1)] months: u32) -> Element {
    let today = use_hook(|| Local::now().date_naive());
    let mut view = use_signal(|| first_of_month(today));
    let hover = use_signal(|| None::<NaiveDate>);

    let can_go_back = view() > first_of_month(today);
    let r = range();
    let summary = match (r.start, r.end) {
        (Some(s), Some(e)) => format!(
            "{} → {} · {} days",
            s.format("%a, %b %-d"),
            e.format("%a, %b %-d"),
            (e - s).num_days() + 1
        ),
        (Some(s), None) => format!("{} → pick an end date", s.format("%a, %b %-d")),
        _ => "Pick a start date".to_string(),
    };

    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: if months > 1 { "relative grid gap-8 md:grid-cols-2" } else { "relative grid" },
                NavButton {
                    disabled: !can_go_back,
                    left: true,
                    onclick: move |_| view.set(view() - Months::new(1)),
                }
                NavButton {
                    disabled: false,
                    left: false,
                    onclick: move |_| view.set(view() + Months::new(1)),
                }
                for i in 0..months {
                    div { class: if i > 0 { "hidden md:block" } else { "" },
                        MonthGrid { month: view() + Months::new(i), range, hover, today }
                    }
                }
            }
            div { class: "flex items-center justify-between gap-4 rounded-2xl neu-inset px-4 py-3",
                span { class: "font-mono text-sm", "{summary}" }
                button {
                    r#type: "button",
                    class: "text-sm font-medium text-fg-muted underline underline-offset-4 hover:text-fg",
                    onclick: move |_| range.set(DateRange::default()),
                    "Clear"
                }
            }
        }
    }
}

#[component]
fn NavButton(disabled: bool, left: bool, onclick: EventHandler<MouseEvent>) -> Element {
    let (side, path, label) = if left {
        ("left-0", "M15 18l-6-6 6-6", "Previous month")
    } else {
        ("right-0", "M9 18l6-6-6-6", "Next month")
    };
    rsx! {
        button {
            r#type: "button",
            aria_label: label,
            disabled,
            class: "neu-button absolute top-0 z-10 grid size-8 place-items-center rounded-full disabled:opacity-30 disabled:shadow-none {side}",
            onclick: move |e| onclick.call(e),
            svg {
                class: "size-4",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                path { d: path }
            }
        }
    }
}

#[component]
fn MonthGrid(
    month: NaiveDate,
    range: Signal<DateRange>,
    hover: Signal<Option<NaiveDate>>,
    today: NaiveDate,
) -> Element {
    let r = range();
    // With only a start picked, the hovered day stands in as the end.
    let end = r
        .end
        .or_else(|| hover().filter(|h| r.start.is_some_and(|s| *h >= s)));
    let band = r.start.zip(end).filter(|(s, e)| s < e);

    let offset = month.weekday().num_days_from_monday() as usize;
    let len = ((month + Months::new(1)) - month).num_days();
    let days = (0..len).map(|i| month + Duration::days(i));

    rsx! {
        div { class: "flex flex-col gap-3",
            h3 { class: "h-8 text-center font-medium leading-8", "{month.format(\"%B %Y\")}" }
            div {
                class: "grid grid-cols-7 text-center",
                onmouseleave: move |_| hover.set(None),
                for wd in ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"] {
                    span { class: "pb-2 font-mono text-xs text-fg-subtle", "{wd}" }
                }
                for _ in 0..offset {
                    span {}
                }
                for day in days {
                    {
                        let past = day < today;
                        let is_start = Some(day) == r.start;
                        let is_end = Some(day) == end;
                        let col = day.weekday().num_days_from_monday();
                        let last = day.day() as i64 == len;

                        // Light band between the two ends, rounded at row and month edges.
                        let band_class = match band {
                            Some((s, e)) if day > s && day < e => {
                                match (col == 0 || day.day() == 1, col == 6 || last) {
                                    (true, true) => "bg-sunken rounded-full",
                                    (true, false) => "bg-sunken rounded-l-full",
                                    (false, true) => "bg-sunken rounded-r-full",
                                    (false, false) => "bg-sunken",
                                }
                            }
                            Some(_) if is_start && col != 6 && !last => {
                                "bg-linear-to-r from-transparent from-50% to-sunken to-50%"
                            }
                            Some(_) if is_end && col != 0 && day.day() != 1 => {
                                "bg-linear-to-l from-transparent from-50% to-sunken to-50%"
                            }
                            _ => "",
                        };
                        let day_class = if is_start || is_end {
                            "bg-inverse text-on-inverse font-medium shadow-e2"
                        } else if past {
                            "text-fg-disabled cursor-default"
                        } else {
                            "text-fg hover:ring-1 hover:ring-fg"
                        };
                        let today_class = if day == today { "underline decoration-2 underline-offset-4" } else { "" };

                        rsx! {
                            div { class: "py-0.5 {band_class}",
                                button {
                                    r#type: "button",
                                    disabled: past,
                                    class: "mx-auto grid aspect-square w-full max-w-10 place-items-center rounded-full text-sm transition-shadow {day_class} {today_class}",
                                    onclick: move |_| range.set(range().pick(day)),
                                    onmouseenter: move |_| hover.set(Some(day)),
                                    "{day.day()}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
    }

    #[test]
    fn pick_follows_booking_logic() {
        let empty = DateRange::default();
        let started = empty.pick(d(10));
        assert_eq!(
            started,
            DateRange {
                start: Some(d(10)),
                end: None
            }
        );
        // Later day completes the range.
        assert_eq!(started.pick(d(15)).end, Some(d(15)));
        // Same day gives a one-day range.
        assert_eq!(started.pick(d(10)).end, Some(d(10)));
        // Earlier day restarts from there.
        assert_eq!(
            started.pick(d(5)),
            DateRange {
                start: Some(d(5)),
                end: None
            }
        );
        // A complete range restarts on the next click.
        assert_eq!(
            started.pick(d(15)).pick(d(20)),
            DateRange {
                start: Some(d(20)),
                end: None
            }
        );
    }

    #[test]
    fn default_window_adds_months() {
        let r = DateRange::default_window(NaiveDate::from_ymd_opt(2027, 1, 31).unwrap(), 1);
        assert_eq!(r.end, NaiveDate::from_ymd_opt(2027, 2, 28));
        let r = DateRange::default_window(NaiveDate::from_ymd_opt(2026, 12, 20).unwrap(), 4);
        assert_eq!(r.end, NaiveDate::from_ymd_opt(2027, 4, 20));
    }
}
