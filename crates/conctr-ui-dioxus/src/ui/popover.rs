//! Conctr facade for Rust UI `popover`.
pub use crate::rust_ui::ui::popover::*;

use dioxus::prelude::*;

/// The kit popover trigger with spacing for an optional icon and label.
#[allow(non_snake_case)]
pub fn PopoverTrigger(mut props: PopoverTriggerProps) -> Element {
    props.class = Some(tw_merge::tw_merge!(
        "gap-2",
        props.class.as_deref().unwrap_or("")
    ));
    crate::rust_ui::ui::popover::PopoverTrigger(props)
}

/// Augments the anchored panel with an accessible name and keyboard focus.
#[component]
pub fn Popover(#[props(default)] align: PopoverAlign, children: Element) -> Element {
    rsx! {
        div {
            class: "contents",
            "data-cn-popover": "",
            onmounted: move |_| {
                document::eval(r#"
                    for (const panel of document.querySelectorAll('[data-cn-popover] > [data-name="PopoverContent"]:not([tabindex])')) {
                        const trigger = panel.parentElement.querySelector(':scope > [data-name="PopoverTrigger"]');
                        if (!trigger) continue;
                        panel.tabIndex = -1;
                        trigger.setAttribute('aria-haspopup', 'dialog');
                        trigger.setAttribute('aria-controls', panel.id);
                        const title = panel.querySelector('[data-name="PopoverTitle"]');
                        if (title) {
                            title.id ||= panel.id + '-title';
                            panel.setAttribute('aria-labelledby', title.id);
                        } else {
                            panel.setAttribute('aria-label', trigger.getAttribute('aria-label') || trigger.innerText.trim());
                        }
                        const sync = () => {
                            const open = panel.dataset.state === 'open';
                            const restore = !open && panel.contains(document.activeElement);
                            trigger.setAttribute('aria-expanded', String(open));
                            panel.inert = !open;
                            if (open) setTimeout(() => {
                                if (panel.isConnected && !panel.inert) panel.focus({preventScroll: true});
                            }, 0);
                            if (restore) trigger.focus({preventScroll: true});
                        };
                        new MutationObserver(sync).observe(panel, {attributeFilter: ['data-state']});
                        sync();
                    }
                "#);
            },
            crate::rust_ui::ui::popover::Popover { align, {children} }
        }
    }
}
