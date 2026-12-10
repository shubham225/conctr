use conctr_ui_dioxus::ui::{
    alert_dialog::*,
    badge::{Badge, BadgeVariant},
    popover::*,
    sheet::*,
};
use dioxus::prelude::*;

#[component]
pub fn SheetDemo() -> Element {
    rsx! {
        Sheet {
            SheetTrigger { "View run details" }
            SheetContent { class: "cn-demo-sheet",
                SheetHeader {
                    SheetTitle { "Order sync" }
                    SheetDescription { "Production run #1042" }
                }
                SheetBody {
                    div { class: "cn-overlay-summary",
                        div { class: "cn-overlay-symbol", aria_hidden: "true", icons::Check { class: "size-5" } }
                        div { strong { "Delivery complete" } p { "128 orders delivered to the ERP" } }
                        Badge { variant: BadgeVariant::Success, "Succeeded" }
                    }
                    h3 { class: "cn-overlay-heading", "Execution timeline" }
                    ol { class: "cn-overlay-timeline",
                        for (time, event) in [
                            ("09:30:00", "Received order batch"),
                            ("09:30:01", "Mapped 128 orders"),
                            ("09:30:03", "ERP acknowledged delivery"),
                        ] {
                            li { time { "{time}" } span { "{event}" } }
                        }
                    }
                }
                SheetFooter { SheetClose { "Close" } }
            }
        }
    }
}

#[component]
pub fn PopoverDemo() -> Element {
    rsx! {
        Popover {
            PopoverTrigger { aria_label: "View sync schedule", icons::Clock { class: "size-4" } "View sync schedule" }
            PopoverContent { class: "cn-schedule-popover",
                div { class: "cn-overlay-summary",
                    div { class: "cn-overlay-symbol", aria_hidden: "true", icons::Calendar { class: "size-5" } }
                    div {
                        PopoverTitle { class: "mb-1", "Order sync" }
                        PopoverDescription { "Production schedule" }
                    }
                }
                dl { class: "cn-overlay-details",
                    dt { "Cadence" } dd { "Every 30 minutes" }
                    dt { "Next run" } dd { "Today, 10:30" }
                    dt { "Time zone" } dd { "UTC" }
                }
            }
        }
    }
}

#[component]
pub fn AlertDialogDemo() -> Element {
    let mut paused = use_signal(|| false);
    rsx! {
        div { class: "flex flex-wrap items-center gap-3",
            AlertDialog {
                AlertDialogTrigger { "Pause order sync" }
                AlertDialogContent { class: "cn-demo-alert",
                    AlertDialogBody {
                        AlertDialogHeader { class: "text-start",
                            div { class: "cn-overlay-symbol cn-overlay-warning", aria_hidden: "true", icons::Pause { class: "size-5" } }
                            AlertDialogTitle { "Pause order sync?" }
                            AlertDialogDescription {
                                "Scheduled runs will stop. Any run already in progress will finish."
                            }
                        }
                        div { class: "cn-overlay-summary",
                            div { class: "cn-overlay-symbol", aria_hidden: "true", icons::Workflow { class: "size-5" } }
                            div { strong { "Orders to ERP" } p { "Runs every 30 minutes in production" } }
                        }
                        AlertDialogFooter { class: "cn-overlay-actions",
                            AlertDialogClose { class: "h-10", "Cancel" }
                            div { class: "contents", onclick: move |_| paused.set(true),
                                AlertDialogAction { class: "h-10", "Pause sync" }
                            }
                        }
                    }
                }
            }
            if paused() {
                span { role: "status", Badge { variant: BadgeVariant::Warning, "Sync paused" } }
                conctr_ui_dioxus::ui::button::Button {
                    variant: conctr_ui_dioxus::ui::button::ButtonVariant::Ghost,
                    onclick: move |_| paused.set(false),
                    "Resume sync"
                }
            }
        }
    }
}

#[component]
pub fn SheetDirectionsDemo() -> Element {
    rsx! {
        div { class: "flex flex-wrap gap-2",
            for (label, direction) in [
                ("Top", SheetDirection::Top), ("Left", SheetDirection::Left),
                ("Right", SheetDirection::Right), ("Bottom", SheetDirection::Bottom),
            ] {
                Sheet {
                    SheetTrigger { "{label}" }
                    SheetContent {
                        direction,
                        class: if matches!(direction, SheetDirection::Left | SheetDirection::Right) {
                            "cn-direction-sheet cn-direction-sheet--side"
                        } else {
                            "cn-direction-sheet"
                        },
                        div { class: "cn-direction-sheet-inner",
                            SheetHeader { class: "p-0",
                                SheetTitle { "Connection health" }
                                SheetDescription { "Orders to ERP in production" }
                            }
                            SheetBody { class: "gap-0",
                                div { class: "cn-overlay-summary",
                                    div { class: "cn-overlay-symbol", aria_hidden: "true", icons::Check { class: "size-5" } }
                                    div { strong { "ERP endpoint reachable" } p { "Last checked at 09:30 UTC" } }
                                    Badge { variant: BadgeVariant::Success, "Healthy" }
                                }
                                dl { class: "cn-overlay-details",
                                    dt { "Check" } dd { code { "GET /health" } }
                                    dt { "Response" } dd { "200 OK in 184 ms" }
                                }
                            }
                            SheetFooter { class: "p-0 pt-4 items-end", SheetClose { "Close" } }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn ExperimentalSheetDemo() -> Element {
    rsx! {
        button {
            r#type: "button", class: "cn-drawer-trigger",
            popovertarget: "workspace-overview-sheet",
            icons::PanelLeft { class: "size-4" }
            "Open workspace overview"
        }
        aside {
            id: "workspace-overview-sheet", popover: "auto",
            class: "cn-experimental-sheet", aria_label: "Workspace overview",
            div { class: "cn-drawer-title-row",
                div { h2 { "Integration workspace" } p { "Production overview" } }
                button {
                    r#type: "button", class: "cn-drawer-trigger cn-drawer-icon-close",
                    popovertarget: "workspace-overview-sheet", popovertargetaction: "hide",
                    aria_label: "Close workspace overview",
                    icons::X { class: "size-4" }
                }
            }
            div { class: "cn-overlay-summary",
                div { class: "cn-overlay-symbol", aria_hidden: "true", icons::Workflow { class: "size-5" } }
                div { strong { "Orders to ERP" } p { "Salesforce → SAP S/4HANA" } }
                Badge { variant: BadgeVariant::Success, "Healthy" }
            }
            dl { class: "cn-overlay-details",
                dt { "Active connections" } dd { "3" }
                dt { "Runs today" } dd { "24" }
                dt { "Pending retries" } dd { "0" }
            }
        }
    }
}

#[component]
pub fn ShareAlertDemo() -> Element {
    let mut shared = use_signal(|| false);
    rsx! {
        div { class: "flex flex-wrap items-center gap-3",
            AlertDialog {
                AlertDialogTrigger { "Share project" }
                AlertDialogContent { class: "cn-demo-alert",
                    AlertDialogBody {
                        AlertDialogHeader { class: "text-start",
                            span { class: "cn-overlay-symbol", aria_hidden: "true",
                                icons::Share2 { class: "size-5" }
                            }
                            AlertDialogTitle { "Share this project?" }
                            AlertDialogDescription { "Anyone with the link will be able to view and edit this project." }
                        }
                        AlertDialogFooter { class: "cn-overlay-actions",
                            AlertDialogClose { "Cancel" }
                            div { class: "contents", onclick: move |_| shared.set(true),
                                AlertDialogAction { "Share project" }
                            }
                        }
                    }
                }
            }
            span { role: "status", if shared() { "Project shared" } }
        }
    }
}

#[component]
pub fn RtlAlertDemo() -> Element {
    let mut deleted = use_signal(|| false);
    rsx! {
        div { dir: "rtl", lang: "ar", class: "flex flex-wrap items-center gap-3",
            AlertDialog {
                AlertDialogTrigger { "حذف المشروع" }
                AlertDialogContent { class: "cn-demo-alert",
                    AlertDialogBody {
                        AlertDialogHeader { class: "text-start",
                            AlertDialogTitle { "هل تريد حذف المشروع؟" }
                            AlertDialogDescription { "سيُحذف المشروع نهائيًا. لا يمكن التراجع عن هذا الإجراء." }
                        }
                        AlertDialogFooter { class: "cn-overlay-actions",
                            AlertDialogClose { "إلغاء" }
                            div { class: "contents", onclick: move |_| deleted.set(true),
                                AlertDialogAction { class: "bg-destructive! text-destructive-foreground!", "حذف المشروع" }
                            }
                        }
                    }
                }
            }
            span { role: "status", if deleted() { "تم حذف المشروع" } }
        }
    }
}
