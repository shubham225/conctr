use crate::composed::Calendar;
use dioxus::prelude::*;
#[component]
pub fn CalendarDemo() -> Element {
    let mut selected = use_signal(|| None);
    rsx! {
        div { class: "grid gap-4",
            Calendar {
                selected: selected(),
                on_change: move |date| selected.set(Some(date)),
            }
            p {
                {
                    selected()
                        .map(|date| format!("Selected: {date}"))
                        .unwrap_or_else(|| "Choose a day.".into())
                }
            }
        }
    }
}

/// Shows unavailable dates in a sample booking calendar.
#[component]
pub fn BookedCalendarDemo() -> Element {
    let unavailable = (12..=26)
        .filter_map(|day| time::Date::from_calendar_date(2026, time::Month::February, day).ok())
        .collect();
    rsx! {
        div { class: "grid gap-2",
            Calendar { year: 2026, month: 2, unavailable }
            p { class: "text-sm text-muted-foreground", "Crossed-out dates are booked." }
        }
    }
}

/// Jump directly to a month and year using the calendar's dropdowns.
#[component]
pub fn DropdownCalendarDemo() -> Element {
    rsx! { Calendar {} }
}
