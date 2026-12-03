use conctr_ui_dioxus::ui::{
    badge::{Badge, BadgeVariant},
    drawer::*,
};
use dioxus::prelude::*;

#[component]
pub fn DrawerDemo() -> Element {
    rsx! {
        Drawer {
            DrawerTrigger { "Review delivery" }
            DrawerContent { class: "cn-demo-delivery",
                DrawerHeader {
                    DrawerTitle { "Webhook delivery" }
                    DrawerDescription { "Shipment dispatched · Delivery #5821" }
                }
                DrawerBody {
                    div { class: "cn-overlay-summary",
                        div { class: "cn-overlay-symbol", icons::Check { class: "size-5" } }
                        div { strong { "Delivery accepted" } p { "POST /webhooks/shipments" } }
                        Badge { variant: BadgeVariant::Success, "202 Accepted" }
                    }
                    dl { class: "cn-overlay-details",
                        dt { "Attempt" } dd { "1 of 3" }
                        dt { "Response time" } dd { "184 ms" }
                    }
                }
                DrawerFooter { DrawerClose { "Done" } }
            }
        }
    }
}

#[component]
pub fn SideDrawerDemo() -> Element {
    rsx! {
        Drawer {
            DrawerTrigger { "Review field mapping" }
            DrawerContent { position: DrawerPosition::Right,
                div { class: "cn-drawer-title-row",
                    DrawerHeader {
                        DrawerTitle { "Field mapping" }
                        DrawerDescription { "Customer directory · Data transformation" }
                    }
                    DrawerClose { class: "cn-drawer-icon-close", aria_label: "Close field mapping",
                        icons::X { class: "size-4" }
                    }
                }
                DrawerBody {
                    div { class: "cn-overlay-summary",
                        div { class: "cn-overlay-symbol", icons::Workflow { class: "size-5" } }
                        div { strong { "Customer email" } p { "Copy the source value to the target field." } }
                    }
                    dl { class: "cn-overlay-details",
                        dt { "Source" } dd { code { "customer.email" } }
                        dt { "Target" } dd { code { "account.email" } }
                        dt { "Type" } dd { "String" }
                        dt { "Missing value" } dd { "Skip record" }
                    }
                }
                DrawerFooter { DrawerClose { "Done" } }
            }
        }
    }
}
