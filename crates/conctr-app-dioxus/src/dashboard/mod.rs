//! Dashboard with sample workflow data and live server details.

use conctr_api_dioxus::system_details;
use conctr_ui_dioxus::ui::{
    badge::{Badge, BadgeVariant},
    button::{Button, ButtonVariant},
    card::Card,
    table::{
        Table, TableBody, TableCaption, TableCell, TableHead, TableHeader, TableRow, TableWrapper,
    },
};
use dioxus::prelude::*;

const METRICS: [(&str, &str, &str); 3] = [
    ("Workflow runs", "24", "3 failed"),
    ("Success rate", "87.5%", "21 of 24 delivered"),
    ("P95 response time", "726.6 ms", "Target request latency"),
];

const ACTIVITY: [(&str, u8, u8); 8] = [
    ("00h", 1, 0),
    ("02h", 3, 0),
    ("04h", 3, 1),
    ("06h", 3, 0),
    ("08h", 2, 1),
    ("10h", 3, 0),
    ("12h", 4, 0),
    ("14h", 2, 1),
];

const RECENT_RUNS: [(&str, &str, bool, &str, &str); 3] = [
    ("1048", "14:32:08", true, "350.5 ms", "426 ms"),
    ("1047", "14:28:41", false, "728.2 ms", "804 ms"),
    ("1046", "14:16:02", true, "315.9 ms", "392 ms"),
];

#[component]
pub(crate) fn Dashboard() -> Element {
    rsx! {
        div { class: "grid min-w-0 gap-4",
            header { class: "flex flex-wrap items-end justify-between gap-3",
                div { class: "grid gap-1",
                    h1 { "Dashboard" }
                    p { class: "text-[13px] text-muted-foreground",
                        "Sample data · 11 December 2026, through 14:32 UTC"
                    }
                }
                Button { variant: ButtonVariant::Outline, disabled: true,
                    "Today" icons::ChevronDown { class: "size-4" }
                }
            }
            dl { class: "grid grid-cols-[repeat(auto-fit,minmax(min(100%,13.75rem),1fr))] gap-px overflow-hidden rounded-[10px] border border-border bg-border",
                for (label, value, detail) in METRICS {
                    div { key: "{label}", class: "grid gap-1 bg-card px-5 py-3.5",
                        dt { class: "text-xs text-muted-foreground", "{label}" }
                        dd { class: "font-heading text-2xl font-semibold tabular-nums", "{value}" }
                        dd { class: "text-xs text-muted-foreground", "{detail}" }
                    }
                }
            }
            div { class: "flex flex-wrap gap-4",
                WorkflowActivity {}
                LatestDeliveryFailure {}
            }
            RecentRuns {}
            SystemDetails {}
        }
    }
}

#[component]
fn WorkflowActivity() -> Element {
    rsx! {
        Card { class: "min-w-0 flex-[2_1_30rem] gap-3 rounded-[10px] border-border px-4 py-4 shadow-none sm:px-5",
            div { class: "flex flex-wrap items-center justify-between gap-2",
                h2 { id: "workflow-activity", class: "font-semibold", "Workflow activity" }
                div { class: "flex gap-4 text-xs text-muted-foreground",
                    span { class: "flex items-center gap-1.5",
                        span { class: "size-2 rounded-xs bg-primary", aria_hidden: "true" }
                        "Succeeded"
                    }
                    span { class: "flex items-center gap-1.5",
                        span { class: "size-2 rounded-xs bg-destructive", aria_hidden: "true" }
                        "Failed"
                    }
                }
            }
            figure { aria_labelledby: "workflow-activity",
                ul { class: "sr-only",
                    for (hour, succeeded, failed) in ACTIVITY {
                        li { "{hour} UTC: {succeeded} succeeded, {failed} failed" }
                    }
                }
                div { class: "grid grid-cols-[auto_minmax(0,1fr)] gap-x-2 text-[11px] text-muted-foreground", aria_hidden: "true",
                    div { class: "relative h-32 w-3 text-end tabular-nums",
                        span { class: "absolute end-0 top-0 -translate-y-1/2", "4" }
                        span { class: "absolute end-0 top-1/2 -translate-y-1/2", "2" }
                        span { class: "absolute end-0 bottom-0 translate-y-1/2", "0" }
                    }
                    div { class: "relative grid h-32 grid-cols-8 items-end border-y border-border",
                        div { class: "absolute inset-x-0 top-1/2 border-t border-border", }
                        for (hour, succeeded, failed) in ACTIVITY {
                            div { key: "{hour}", class: "relative z-0 mx-auto flex h-full w-2/5 max-w-6 flex-col justify-end",
                                if failed > 0 {
                                    div { class: "h-1/4 rounded-t-sm border-b-2 border-card bg-destructive" }
                                }
                                div {
                                    class: if failed == 0 { "rounded-t-sm bg-primary" } else { "bg-primary" },
                                    style: "height: {succeeded * 25}%",
                                }
                            }
                        }
                    }
                    div { class: "col-start-2 grid grid-cols-8 pt-1 text-center tabular-nums",
                        for (hour, _, _) in ACTIVITY {
                            span { "{hour}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn LatestDeliveryFailure() -> Element {
    rsx! {
        Card { class: "min-w-0 flex-[1_1_17.5rem] gap-3 rounded-[10px] border-border px-4 py-4 text-[13px] shadow-none sm:px-5",
            h2 { class: "font-semibold", "Latest delivery failure" }
            div {
                p { class: "font-medium", "ERP gateway" }
                p { class: "text-xs text-muted-foreground", "Order fulfilment · Run #1047 · 14:28 UTC" }
            }
            p { class: "rounded-lg bg-destructive-light px-3 py-2 font-mono text-xs text-destructive-dark",
                "HTTP 503 · Service unavailable"
            }
            p { class: "text-muted-foreground", "The exception branch received the order." }
            Button { variant: ButtonVariant::Outline, class: "mt-auto w-full", disabled: true, "Inspect response" }
        }
    }
}

#[component]
fn RecentRuns() -> Element {
    rsx! {
        section { class: "grid min-w-0 gap-2", aria_labelledby: "recent-runs",
            div { class: "flex items-center justify-between gap-2",
                h2 { id: "recent-runs", class: "font-semibold", "Recent runs" }
                Button { variant: ButtonVariant::Link, class: "h-auto p-0", disabled: true,
                    "View history" icons::ArrowRight { class: "size-4" }
                }
            }
            TableWrapper { class: "max-h-none rounded-[10px] border-border",
                Table { class: "min-w-[45rem] max-w-none text-[13px] tabular-nums [&_td]:h-11! [&_tr>:first-child]:ps-5! [&_tr>:last-child]:pe-5!",
                    TableCaption { class: "sr-only", "Recent sample workflow runs" }
                    TableHeader { class: "text-xs",
                        TableRow {
                            TableHead { class: "w-[12%]", "Run" }
                            TableHead { class: "w-[30%]", "Workflow route" }
                            TableHead { "Started (UTC)" }
                            TableHead { "Status" }
                            TableHead { class: "text-end!", "Target response" }
                            TableHead { class: "text-end!", "Duration" }
                        }
                    }
                    TableBody {
                        for (id, started, succeeded, response, duration) in RECENT_RUNS {
                            TableRow { key: "{id}",
                                TableCell { class: "font-medium text-primary", "#{id}" }
                                TableCell { "Order fulfilment" }
                                TableCell { "{started}" }
                                TableCell {
                                    if succeeded {
                                        span { class: "inline-flex items-center gap-1.5 text-muted-foreground",
                                            icons::Check { class: "size-4" } "Succeeded"
                                        }
                                    } else {
                                        Badge { variant: BadgeVariant::Destructive, class: "rounded-md",
                                            icons::CircleAlert { class: "size-3" } "Failed"
                                        }
                                    }
                                }
                                TableCell { class: "text-end", "{response}" }
                                TableCell { class: "text-end", "{duration}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn SystemDetails() -> Element {
    let mut details = use_resource(system_details);

    rsx! {
        section { aria_labelledby: "system-details-heading",
            Card { class: "gap-3 rounded-[10px] border-border px-4 py-4 shadow-none sm:px-5",
                div { class: "flex items-center gap-2",
                    span { class: "text-muted-foreground", aria_hidden: "true", icons::Server { class: "size-4" } }
                    h2 { id: "system-details-heading", class: "font-semibold", "System details" }
                }
                match &*details.read() {
                    Some(Ok(system)) => rsx! {
                        dl { class: "grid gap-x-6 gap-y-3 md:grid-cols-3",
                            for (label, value) in [
                                ("Server version", system.version.as_str()),
                                ("Operating system", system.os.as_str()),
                                ("Architecture", system.architecture.as_str()),
                            ] {
                                div { key: "{label}", class: "grid min-w-0 gap-1",
                                    dt { class: "text-xs text-muted-foreground", "{label}" }
                                    dd { class: "wrap-anywhere font-mono text-xs", "{value}" }
                                }
                            }
                        }
                    },
                    Some(Err(_)) => rsx! {
                        div { class: "flex flex-wrap items-center gap-3",
                            p { class: "text-sm text-destructive", role: "alert", "Could not load system details." }
                            Button { variant: ButtonVariant::Outline,
                                onclick: move |_| { details.clear(); details.restart(); },
                                "Reload system details"
                            }
                        }
                    },
                    None => rsx! { p { class: "text-sm text-muted-foreground", role: "status", "Loading system details…" } },
                }
            }
        }
    }
}
