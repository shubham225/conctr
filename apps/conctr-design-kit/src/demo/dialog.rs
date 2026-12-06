use conctr_ui_dioxus::ui::{
    badge::{Badge, BadgeVariant},
    button::{Button, ButtonVariant},
    dialog::*,
};
use dioxus::prelude::*;

#[component]
pub fn DialogDemo() -> Element {
    let mut reviewing = use_signal(|| false);
    rsx! {
        div { class: "flex flex-wrap gap-2",
            for (label, size) in [("Small", DialogSize::Sm), ("Medium", DialogSize::Md), ("Large", DialogSize::Lg), ("Extra large", DialogSize::Xl)] {
                Dialog {
                    DialogTrigger { "{label}" }
                    DialogContent { size,
                        DialogHeader { class: "text-start",
                            DialogTitle { "Connection details" }
                            DialogDescription { "Production configuration and recent activity." }
                        }
                        DialogBody {
                            div { class: "cn-overlay-summary",
                                div { class: "cn-overlay-symbol", icons::Workflow { class: "size-5" } }
                                div { strong { "Orders to ERP" } p { "Salesforce → SAP S/4HANA" } }
                                Badge { variant: BadgeVariant::Success, "Healthy" }
                            }
                            dl { class: "cn-overlay-details",
                                dt { "Protocol" } dd { "REST" }
                                dt { "Schedule" } dd { "Every 30 minutes" }
                                dt { "Last delivery" } dd { "Today, 09:30 UTC" }
                            }
                        }
                        DialogFooter { DialogClose { "Close" } }
                    }
                }
            }
            Button { variant: ButtonVariant::Outline, onclick: move |_| reviewing.set(true), "Controlled dialog" }
            ModalDialog {
                id: "gallery-controlled-dialog",
                label: "Review connection",
                class: "border-t-4 border-t-primary",
                open: reviewing(),
                on_cancel: move |_| reviewing.set(false),
                DialogBody {
                    DialogHeader { class: "text-start",
                        DialogTitle { "Review connection" }
                        DialogDescription { "Confirm the selected settings for Orders to ERP." }
                    }
                    DialogFooter {
                        Button { variant: ButtonVariant::Outline, onclick: move |_| reviewing.set(false), "Cancel" }
                        Button { onclick: move |_| reviewing.set(false), "Confirm" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn ScrollableDialogDemo() -> Element {
    rsx! {
        Dialog {
            DialogTrigger { "Review delivery policy" }
            DialogContent { class: "cn-scrollable-demo",
                DialogBody {
                    DialogHeader { class: "text-start",
                        DialogTitle { "Webhook delivery policy" }
                        DialogDescription { "Production · Orders to ERP" }
                    }
                    section { class: "cn-dialog-reading", tabindex: "0", aria_label: "Delivery policy",
                        for (title, description) in [
                            ("Delivery window", "New order events are delivered as soon as the ERP endpoint is available. Each delivery has a unique identifier for tracing."),
                            ("Response deadline", "The destination has 30 seconds to acknowledge the event. A successful response completes the delivery."),
                            ("Retry schedule", "Transient errors are retried after one minute, five minutes, and thirty minutes. Retries use the original delivery identifier."),
                            ("Duplicate events", "Use the delivery identifier as an idempotency key to avoid processing the same order twice."),
                            ("Failed deliveries", "After the last retry, the delivery appears in the failed queue with its response code and attempt history."),
                            ("Manual replay", "Review the cause of failure before replaying an event. Replay sends the original payload with a new attempt identifier."),
                        ] {
                            article {
                                h3 { "{title}" }
                                p { "{description}" }
                            }
                        }
                    }
                    DialogFooter { DialogClose { "Done" } }
                }
            }
        }
    }
}
