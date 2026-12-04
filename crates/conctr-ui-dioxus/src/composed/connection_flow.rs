use super::{ConnectionNode, Protocol};
use crate::{
    assets::images,
    ui::button::{Button, ButtonSize, ButtonVariant},
};
use dioxus::prelude::*;

const CSS: Asset = asset!("/src/composed/connection_flow.css");

/// Illustrate a request and response between two systems through Conctr.
#[component]
pub fn ConnectionFlow(
    source: String,
    target: String,
    source_protocol: Protocol,
    target_protocol: Protocol,
) -> Element {
    let mut playback = use_signal(|| 0_u64);

    rsx! {
        document::Stylesheet { href: CSS }
        section { class: "cn-connection-flow", aria_label: "Connection summary",
            header { class: "cn-connection-flow-header",
                div {
                    strong { "Request and response" }
                    p { "The request travels to the target. The response returns to the source." }
                }
                Button {
                    class: "cn-connection-flow-replay",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: move |_| playback += 1,
                    icons::RotateCcw {}
                    "Replay"
                }
            }
            // Each replay replaces the animated track without moving focus from the button.
            for run in [playback()] {
                div { class: "cn-connection-flow-track", key: "{run}",
                    div { class: "cn-connection-flow-endpoint",
                        span { class: "cn-connection-flow-label", "Source" }
                        ConnectionNode { name: source.clone(), protocol: source_protocol }
                    }
                    ExchangeLink { near_source: true }
                    div { class: "cn-connection-flow-hub",
                        img {
                            src: images::HUB,
                            alt: "",
                            width: 48,
                            height: 48,
                            class: "cn-connection-flow-logo-light",
                        }
                        img {
                            src: images::HUB_DARK,
                            alt: "",
                            width: 48,
                            height: 48,
                            class: "cn-connection-flow-logo-dark",
                        }
                        strong { "Conctr" }
                    }
                    ExchangeLink { near_source: false }
                    div { class: "cn-connection-flow-endpoint",
                        span { class: "cn-connection-flow-label", "Target" }
                        ConnectionNode { name: target.clone(), protocol: target_protocol }
                    }
                }
            }
            div { class: "cn-connection-flow-legend", aria_hidden: "true",
                span { class: "cn-connection-flow-request", icons::ArrowRight {} "Request" }
                span { class: "cn-connection-flow-response", icons::ArrowLeft {} "Response" }
            }
        }
    }
}

#[component]
fn ExchangeLink(near_source: bool) -> Element {
    rsx! {
        div { class: "cn-connection-flow-link", "data-near-source": near_source.to_string(), aria_hidden: "true",
            span { class: "cn-connection-flow-lane cn-connection-flow-request",
                span { class: "cn-connection-flow-packet" }
            }
            span { class: "cn-connection-flow-lane cn-connection-flow-response",
                span { class: "cn-connection-flow-packet" }
            }
        }
    }
}
