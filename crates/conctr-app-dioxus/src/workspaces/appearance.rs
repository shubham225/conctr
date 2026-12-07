use conctr_api_dioxus::WorkspaceColor;
use conctr_ui_dioxus::ui::{
    avatar::{Avatar, AvatarFallback},
    label::Label,
    radio_button::{RadioGroup, RadioGroupItem},
};
use dioxus::prelude::*;

fn color_class(color: WorkspaceColor) -> &'static str {
    match color {
        WorkspaceColor::Indigo => "bg-indigo-700",
        WorkspaceColor::Teal => "bg-teal-700",
        WorkspaceColor::Coral => "bg-orange-700",
        WorkspaceColor::Pink => "bg-pink-700",
        WorkspaceColor::Blue => "bg-blue-700",
        WorkspaceColor::Violet => "bg-violet-700",
    }
}

#[component]
pub(crate) fn WorkspaceMark(
    #[props(optional)] name: Option<String>,
    #[props(default)] color: WorkspaceColor,
    #[props(default)] compact: bool,
) -> Element {
    let initial = name.as_deref().and_then(|name| name.chars().next());
    let palette = color_class(color);
    rsx! {
        div { class: "shrink-0", aria_hidden: "true",
            Avatar { class: if compact { "size-6 rounded-sm" } else { "size-10 rounded-md" },
                if let Some(initial) = initial {
                    AvatarFallback { class: "{palette} rounded-none font-semibold text-white",
                        "{initial.to_uppercase()}"
                    }
                } else {
                    AvatarFallback { class: "rounded-none bg-muted text-muted-foreground", icons::Layers { class: "size-4" } }
                }
            }
        }
    }
}

#[component]
pub(super) fn WorkspaceColorOptions(
    prefix: &'static str,
    selection: Signal<String>,
    disabled: bool,
) -> Element {
    rsx! {
        fieldset { class: "grid gap-2", disabled,
            legend { class: "mb-2 text-sm font-medium", "Color" }
            RadioGroup { value: selection, class: "flex-row flex-wrap gap-2",
                for choice in WorkspaceColor::ALL {
                    div { key: "{choice.key()}", class: "grid",
                        Label { html_for: "{prefix}-color-{choice.key()}", class: "sr-only", "{choice.key()}" }
                        RadioGroupItem { id: "{prefix}-color-{choice.key()}", value: choice.key(), disabled,
                            class: "size-8 rounded-sm border-transparent data-[state=checked]:border-foreground pointer-coarse:size-11 [&>span>span]:bg-white {color_class(choice)}",
                        }
                    }
                }
            }
        }
    }
}
