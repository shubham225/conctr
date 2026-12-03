use crate::ui::button::{Button, ButtonVariant};
use dioxus::prelude::*;
use time::{Date, Month};
/// Single-date calendar with separate month/year selectors and kit day sizing.
#[component]
pub fn Calendar(
    #[props(default)] year: Option<i32>,
    #[props(default)] month: Option<u8>,
    #[props(default)] selected: Option<Date>,
    #[props(default)] range: Option<(Date, Date)>,
    /// Dates that are visible but cannot be selected.
    #[props(default)]
    unavailable: Vec<Date>,
    #[props(default)] on_change: Option<EventHandler<Date>>,
) -> Element {
    // Resolve the renderer's civil date after mount so hydration is deterministic.
    let today = use_resource(|| async {
        let parts = document::eval(
            "const d = new Date(); return [d.getFullYear(), d.getMonth()+1, d.getDate()];",
        )
        .join::<(i32, u8, u8)>()
        .await
        .ok()?;
        Date::from_calendar_date(parts.0, Month::try_from(parts.1).ok()?, parts.2).ok()
    });
    let mut view = use_signal(|| None);
    let mut local = use_signal(|| selected);
    let today = today.read().as_ref().copied().flatten();
    let initial = selected.or(today);
    let Some((y, m)) = view().or_else(|| {
        Some((
            year.or(initial.map(|d| d.year()))?,
            month.or(initial.map(|d| u8::from(d.month())))?,
        ))
    }) else {
        return rsx! { span { role: "status", "Loading calendar…" } };
    };
    let Ok(month) = Month::try_from(m) else {
        return rsx! {
            p { "Invalid month" }
        };
    };
    let Ok(first) = Date::from_calendar_date(y, month, 1) else {
        return rsx! {
            p { "Invalid year" }
        };
    };
    let offset = first.weekday().number_days_from_monday() as i64;
    let chosen = selected.or(local());
    rsx! {
        section {
            class: "cn-composed-calendar inline-grid w-fit gap-3 rounded-lg border border-border bg-popover p-4 text-popover-foreground shadow-sm",
            "aria-label": "Calendar",
            div { class: "flex items-center justify-between gap-4",
                Button {
                    variant: ButtonVariant::Ghost,
                    class: "size-8 p-0",
                    aria_label: "Previous month",
                    onclick: move |_| {
                        let next = if m == 1 { (y - 1, 12) } else { (y, m - 1) };
                        if (-9998..=9998).contains(&next.0) {
                            view.set(Some(next));
                        }
                    },
                    icons::ChevronLeft { class: "size-4" }
                }
                div { class: "flex min-w-0 items-center gap-1 font-heading text-sm",
                    select {
                        "aria-label": "Select month",
                        class: "min-w-0 rounded-sm border border-border bg-popover px-1 py-1 text-sm text-foreground",
                        value: m.to_string(),
                        onchange: move |event| {
                            if let Some(next) = event
                                .value()
                                .parse::<u8>()
                                .ok()
                                .filter(|next| (1..=12).contains(next))
                            {
                                view.set(Some((y, next)));
                            }
                        },
                        for number in 1..=12_u8 {
                            if let Ok(name) = Month::try_from(number) {
                                option { selected: number == m, value: number.to_string(), "{name}" }
                            }
                        }
                    }
                    select {
                        "aria-label": "Select year",
                        class: "min-w-0 rounded-sm border border-border bg-popover px-1 py-1 text-sm text-foreground",
                        value: y.to_string(),
                        onchange: move |event| {
                            if let Some(next) = event
                                .value()
                                .parse::<i32>()
                                .ok()
                                .filter(|next| (-9998..=9998).contains(next))
                            {
                                view.set(Some((next, m)));
                            }
                        },
                        for number in y.min(1900)..=y.max(2100) {
                            option { selected: number == y, value: number.to_string(), "{number}" }
                        }
                    }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    class: "size-8 p-0",
                    aria_label: "Next month",
                    onclick: move |_| {
                        let next = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
                        if (-9998..=9998).contains(&next.0) {
                            view.set(Some(next));
                        }
                    },
                    icons::ChevronRight { class: "size-4" }
                }
            }
            div { class: "grid grid-cols-7 gap-[2px]",
                for day in ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"] {
                    span { class: "w-9 text-center text-xs leading-7 text-muted-foreground",
                        "{day}"
                    }
                }
                for cell in 0..42_i64 {
                    if let Some(date) = first.checked_add(time::Duration::days(cell - offset)) {
                        {
                            let booked = unavailable.contains(&date);
                            rsx! {
                                button {
                                    key: "{date}",
                                    disabled: booked,
                                    r#type: "button",
                                    class: "cn-calendar-day",
                                    aria_pressed: (!booked && (chosen == Some(date) || range.is_some_and(|(a,b)| a <= date && date <= b))).to_string(),
                                    "data-selected": !booked && (chosen == Some(date) || range.is_some_and(|(a,b)| date == a || date == b)),
                                    "data-in-range": !booked && range.is_some_and(|(a,b)| a < date && date < b),
                                    "data-outside": date.month() != month,
                                    aria_current: (today == Some(date)).then_some("date"),
                                    aria_label: if booked { format!("{date}, booked") } else { date.to_string() },
                                    onclick: move |_| {
                                        view.set(Some((date.year(), u8::from(date.month()))));
                                        local.set(Some(date));
                                        if let Some(cb) = on_change {
                                            cb.call(date);
                                        }
                                    },
                                    "{date.day()}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Select an inclusive date range with two clicks. A third click starts a new range.
#[component]
pub fn RangeCalendar(on_change: EventHandler<(Date, Date)>) -> Element {
    let mut start = use_signal(|| None::<Date>);
    let mut end = use_signal(|| None::<Date>);
    rsx! {
        div { class: "grid gap-3",
            Calendar {
                selected: start(),
                range: start().zip(end()),
                on_change: move |day: Date| {
                    if let Some(first) = start().filter(|_| end().is_none()) {
                        let bounds = (first.min(day), first.max(day));
                        start.set(Some(bounds.0));
                        end.set(Some(bounds.1));
                        on_change.call(bounds);
                    } else {
                        start.set(Some(day));
                        end.set(None);
                    }
                }
            }
            p { role: "status", match (start(), end()) {
                (Some(a), Some(b)) => format!("{a} – {b}"),
                (Some(a), None) => format!("Start: {a}. Choose the end date."),
                _ => "Choose the start date.".to_string(),
            } }
        }
    }
}
