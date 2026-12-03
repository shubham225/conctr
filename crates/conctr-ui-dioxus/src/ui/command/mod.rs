//! Kit palette framing around the immutable command/filtering primitives.
pub use crate::rust_ui::ui::command::*;
use dioxus::prelude::*;
/// Applies the rounded, elevated Conctr palette surface to inline and dialog commands.
#[allow(non_snake_case)]
pub fn Command(mut props: CommandProps) -> Element {
    props.class = Some(tw_merge::tw_merge!(
        "cn-command",
        props.class.as_deref().unwrap_or("")
    ));
    crate::rust_ui::ui::command::Command(props)
}

#[derive(Clone)]
struct LayerId(String);

/// Registers the scroll lock used when opening a command dialog in the browser.
#[allow(non_snake_case)]
pub fn CommandDialogProvider(props: CommandDialogProviderProps) -> Element {
    provide_context(LayerId(format!("{}-layer", props.id)));
    use_hook(crate::hooks::use_scroll_lock::init);
    crate::rust_ui::ui::command::CommandDialogProvider(props)
}

/// Place the command panel and its backdrop together in the browser's top layer.
#[allow(non_snake_case)]
pub fn CommandDialog(props: CommandDialogProps) -> Element {
    let LayerId(id) = use_context();
    rsx! {
        div { id: "{id}", popover: "manual", class: "cn-command-layer",
            onmounted: move |_| {
                document::eval(&format!(r#"
                    const layer = document.getElementById({});
                    const panel = layer.querySelector('[data-name="CommandDialog"]');
                    const sync = () => panel.dataset.state === 'open' ? layer.showPopover() : layer.hidePopover();
                    new MutationObserver(sync).observe(panel, {{attributes:true, attributeFilter:['data-state']}});
                    sync();
                "#, serde_json::json!(id)));
            },
            {crate::rust_ui::ui::command::CommandDialog(props)}
        }
    }
}
