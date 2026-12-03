use crate::composed::RangeCalendar;
use dioxus::prelude::*;
#[component]
pub fn RangeCalendarDemo() -> Element {
    let mut range = use_signal(|| None);
    rsx! { RangeCalendar { on_change: move |dates| range.set(Some(dates)) } }
}
