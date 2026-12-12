use super::*;
use conctr_api_dioxus::{DirectoryEntry, GrantChange, RecipientKind};

#[component]
pub(super) fn GrantEditor(
    id: WorkspaceId,
    recipient: DirectoryEntry,
    kind: RecipientKind,
    grants: Vec<GrantChange>,
    on_cancel: EventHandler<()>,
    on_changed: EventHandler<()>,
    mut busy: Signal<bool>,
) -> Element {
    let mut failure = use_signal(|| None::<String>);
    let recipient_id = recipient.id.clone();
    let admin = kind == RecipientKind::User && recipient.installation_admin;
    let change = use_callback(move |(permission, enabled)| {
        if admin || busy() {
            return;
        }
        let grant = GrantChange {
            recipient: kind,
            recipient_id: recipient_id.clone(),
            permission,
            enabled,
        };
        busy.set(true);
        failure.set(None);
        spawn(async move {
            match conctr_api_dioxus::set_workspace_grant(id, grant).await {
                Ok(()) => on_changed.call(()),
                Err(error) => failure.set(Some(error.to_string())),
            }
            busy.set(false);
        });
    });
    rsx! {
            div { class: "grid gap-4",
                h2 { class: "font-heading text-xl font-semibold", "Permissions for {recipient.name}" }
                p { class: "text-sm text-muted-foreground",
                    if admin { "Installation administrators have all workspace permissions." }
                    else { "Grant Open workspace along with the actions this user or team needs." }
                }
                div { class: "grid gap-2 sm:grid-cols-2",
                    for permission in Permission::ALL.iter().copied().filter(|permission| admin || !permission.administrator_only()) {
                        {
                            let checked = admin || grants.iter().any(|grant| grant.recipient == kind && grant.recipient_id == recipient.id && grant.permission == permission);
                            let label = permission.label();
                            rsx! {
                                label { class: "flex items-center gap-2 has-[:enabled]:cursor-pointer",
                                    Checkbox { checked, disabled: admin || busy(), aria_label: "{label} for {recipient.name}",
                                        on_change: move |enabled| change.call((permission, enabled))
                                    }
                                    span { class: "text-sm", "{label}" }
                                }
                            }
                        }
                    }
                }
                if let Some(error) = failure() { Alert { variant: AlertVariant::Destructive, "{error}" } }
                Button { variant: ButtonVariant::Outline, class: "justify-self-end", disabled: busy(), onclick: move |_| on_cancel.call(()), "Done" }
            }
    }
}
