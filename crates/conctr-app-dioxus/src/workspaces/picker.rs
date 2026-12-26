use super::*;
use conctr_api_dioxus::WorkspaceSummary;
use conctr_ui_dioxus::{
    assets::images,
    ui::{
        input::InputType,
        theme::{Theme, ThemeProvider},
    },
};

#[component]
pub(crate) fn WorkspaceDirectory() -> Element {
    let workspace = use_context::<WorkspaceNavigation>();
    let route = use_route::<Route>();
    let navigator = use_navigator();

    let (hub, wordmark) = if (workspace.dark)() {
        (images::HUB_DARK, images::WORDMARK_COLOR_DARK_SVG)
    } else {
        (images::HUB, images::WORDMARK_COLOR_SVG)
    };

    let create_route = route == Route::NewWorkspace {};
    let mut creating = workspace.creating;
    let dark = workspace.dark;

    rsx! {
      ThemeProvider { theme: if dark() { Theme::Dark } else { Theme::Light },
        div { class: "min-h-svh bg-background text-foreground",
          div { class: "mx-auto grid w-full max-w-2xl gap-8 px-4 py-6 sm:py-12",
            header { class: "grid justify-items-center gap-3 text-center",
                div { class: "mb-2 flex items-center gap-2",
                    img { src: hub, class: "size-8", alt: "" }
                    img { src: wordmark, class: "h-4 w-auto", alt: "Conctr" }
                }
                h1 { class: "text-balance font-heading text-3xl font-semibold", "Choose a workspace" }
                p { class: "text-pretty text-sm text-muted-foreground", "Pick where you want to work. You can switch any time from the top bar." }
            }
            WorkspacePicker { current: (workspace.current)(), directory: true }
            CreateWorkspaceDialog {
                open: creating() || create_route,
                on_cancel: move |_| {
                    creating.set(false);
                    if create_route { navigator.replace(Route::Workspaces {}); }
                },
                on_created: move |id| {
                    creating.set(false);
                    if create_route { navigator.replace(Route::WorkspaceHome { id }); }
                    else { navigator.push(Route::WorkspaceHome { id }); }
                },
            }
        }
        }
      }
    }
}

#[component]
pub(crate) fn WorkspacePicker(
    current: Option<WorkspaceId>,
    #[props(optional)] on_select: Option<EventHandler<WorkspaceId>>,
    #[props(default)] share_target: bool,
    #[props(default)] directory: bool,
) -> Element {
    let search_id = if share_target {
        "search-share-workspaces"
    } else {
        "search-workspaces"
    };
    let mut search = use_signal(String::new);
    let mut cursor = use_signal(|| None::<WorkspaceId>);
    let results = use_resource(move || {
        let filter = search();
        let after = cursor();
        async move { conctr_api_dioxus::workspaces(&filter, after).await }
    });
    let mut navigation = use_context::<WorkspaceNavigation>();
    let show_search = !directory
        || !search().is_empty()
        || cursor().is_some()
        || results.read().as_ref().is_some_and(|result| {
            result
                .as_ref()
                .is_ok_and(|page| page.items.len() > 6 || page.next.is_some())
        });

    rsx! {
        div { class: "grid min-w-0 gap-3",
            if show_search {
                Label { class: "sr-only", html_for: search_id, "Search workspaces" }
                Input { r#type: InputType::Search, id: search_id, placeholder: "Search workspaces",
                    value: search(), oninput: move |event: FormEvent| { cursor.set(None); search.set(event.value()); }
                }
            }
            match &*results.read() {
                None => rsx! { p { role: "status", "Loading workspaces…" } },
                Some(Err(error)) => rsx! { Alert { variant: AlertVariant::Destructive, "{error}" } },
                Some(Ok(page)) => {
                    let visible = page.items.iter().filter(|item| !share_target || Some(item.id) != current);
                    let empty = visible.clone().next().is_none();
                    rsx! {
                        p { role: "status", class: if empty { "text-sm text-muted-foreground" } else { "sr-only" },
                            if empty {
                                if share_target && (page.next.is_some() || cursor().is_some()) { "No eligible workspaces on this page." }
                                else if share_target && search().is_empty() { "There are no other workspaces to share with." }
                                else if directory && search().is_empty() { "No workspaces yet." }
                                else { "No matching workspaces." }
                            }
                        }
                        ul { class: if directory { "grid gap-3 sm:grid-cols-2" } else { "grid max-h-72 gap-2 overflow-auto" },
                            aria_label: "Workspaces",
                            for item in visible {
                                if directory {
                                    WorkspaceCard { key: "{item.id}", item: item.clone(), current: current == Some(item.id) }
                                } else if let Some(on_select) = on_select {
                                    WorkspaceChoice { key: "{item.id}", item: item.clone(), current, selectable: share_target || item.can_open, on_select }
                                }
                            }
                            if directory && search().is_empty() {
                                li {
                                    Button { variant: ButtonVariant::Outline,
                                        class: "h-full min-h-20 w-full justify-start gap-3 whitespace-normal rounded-lg border-dashed px-4 py-3 text-start",
                                        onclick: move |_| navigation.creating.set(true),
                                        span { class: "grid size-10 shrink-0 place-items-center rounded-md bg-muted text-primary", aria_hidden: "true", icons::Plus { class: "size-5" } }
                                        span { class: "grid min-w-0 gap-1",
                                            span { "Create workspace" }
                                            span { class: "text-xs font-normal text-muted-foreground", "Start a new space for your team" }
                                        }
                                    }
                                }
                            }
                        }
                        div { class: "flex flex-wrap gap-2",
                            if cursor().is_some() {
                                Button { button_type: "button", variant: ButtonVariant::Outline, onclick: move |_| cursor.set(None), "First page" }
                            }
                            if let Some(next) = page.next {
                                Button { button_type: "button", variant: ButtonVariant::Outline, onclick: move |_| cursor.set(Some(next)), "Next page" }
                            }
                        }
                    }
                },
            }
        }
    }
}

#[component]
fn WorkspaceChoice(
    item: WorkspaceSummary,
    current: Option<WorkspaceId>,
    selectable: bool,
    on_select: EventHandler<WorkspaceId>,
) -> Element {
    let id = item.id;
    let active = current == Some(id);
    let initial = item.name.chars().next();
    rsx! {
        li {
            class: "flex items-start gap-3 rounded-md border border-border bg-card p-3 data-[active=true]:border-primary/30 data-[active=true]:bg-primary/10",
            "data-active": active,
            span { aria_hidden: "true", class: "grid size-8 shrink-0 place-items-center rounded-sm bg-primary/10 text-sm font-semibold text-primary",
                if let Some(initial) = initial { "{initial}" }
            }
            div { class: "grid min-w-0 flex-1 gap-1",
                div { class: "flex flex-wrap items-center justify-between gap-2",
                    span { class: "font-medium wrap-anywhere", "{item.name}" }
                    if active {
                        span { class: "inline-flex items-center gap-1 text-sm text-primary",
                            span { aria_hidden: "true", icons::Check { class: "size-4" } }
                            "Current"
                        }
                    } else if selectable {
                        Button { button_type: "button", variant: ButtonVariant::Outline,
                            aria_label: "Select {item.name}",
                            onclick: move |_| on_select.call(id),
                            "Select"
                        }
                    } else {
                        span { class: "text-pretty text-sm text-muted-foreground", "Public · access required" }
                    }
                }
                if !item.description.is_empty() {
                    p { class: "text-sm text-muted-foreground wrap-anywhere", "{item.description}" }
                }
            }
        }
    }
}

#[component]
fn WorkspaceCard(item: WorkspaceSummary, current: bool) -> Element {
    let class =
        "flex min-h-20 min-w-0 items-center gap-3 rounded-lg border border-border bg-card p-4";
    rsx! {
        li {
            if item.can_open {
                Link { to: Route::WorkspaceHome { id: item.id },
                    class: "{class} h-full hover:border-primary/40 hover:bg-muted/50 aria-[current=true]:border-primary/50 aria-[current=true]:bg-primary/10",
                    "aria-current": current.then_some("true"),
                    WorkspaceMark { name: item.name.clone(), color: item.color }
                    WorkspaceCardInfo { name: item.name, description: item.description, current }
                    span { class: "shrink-0 text-muted-foreground", aria_hidden: "true", icons::ArrowRight { class: "size-4" } }
                }
            } else {
                div { class: "{class} h-full",
                    WorkspaceMark { name: item.name.clone(), color: item.color }
                    div { class: "grid min-w-0 gap-1",
                        strong { class: "wrap-anywhere text-sm font-medium", "{item.name}" }
                        span { class: "text-xs text-muted-foreground", "Public · access required" }
                        if !item.description.is_empty() {
                            span { class: "wrap-anywhere text-xs text-muted-foreground", "{item.description}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn WorkspaceCardInfo(name: String, description: String, current: bool) -> Element {
    rsx! {
        span { class: "grid min-w-0 flex-1 gap-1",
            strong { class: "wrap-anywhere text-sm font-medium", "{name}" }
            if !description.is_empty() {
                span { class: "wrap-anywhere text-xs text-muted-foreground", "{description}" }
            }
            if current {
                span { class: "text-xs text-primary", "Current workspace" }
            }
        }
    }
}
