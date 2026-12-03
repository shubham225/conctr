use conctr_ui_dioxus::composed::table_view::{TableFilter, TablePanel, TableSearch, TableToolbar};
use conctr_ui_dioxus::ui::{
    badge::{Badge, BadgeVariant},
    button::{Button, ButtonVariant},
    checkbox::Checkbox,
    data_grid::{Grid, GridCell, GridHeaderCell},
    data_table::DataTable,
    select::SelectOption,
    table::{
        Table, TableBody, TableCell, TableHead, TableHeader, TableRow, TableSortHead, TableWrapper,
    },
};
use dioxus::prelude::*;

struct WorkItem {
    key: &'static str,
    summary: &'static str,
    kind: &'static str,
    status: &'static str,
    assignee: &'static str,
    priority: &'static str,
}

const WORK: &[WorkItem] = &[
    WorkItem {
        key: "INT-218",
        summary: "Map incoming order fields",
        kind: "Story",
        status: "In progress",
        assignee: "Maya Chen",
        priority: "High",
    },
    WorkItem {
        key: "INT-217",
        summary: "Review webhook retry policy",
        kind: "Task",
        status: "In review",
        assignee: "Priya Nair",
        priority: "Medium",
    },
    WorkItem {
        key: "INT-216",
        summary: "Fix duplicate delivery receipts",
        kind: "Bug",
        status: "In progress",
        assignee: "Liam Walker",
        priority: "High",
    },
    WorkItem {
        key: "INT-215",
        summary: "Rotate sandbox credentials",
        kind: "Task",
        status: "Done",
        assignee: "Aarav Shah",
        priority: "Low",
    },
    WorkItem {
        key: "INT-214",
        summary: "Trace failed inventory syncs",
        kind: "Task",
        status: "To do",
        assignee: "Liam Walker",
        priority: "Medium",
    },
    WorkItem {
        key: "INT-213",
        summary: "Add cursor pagination",
        kind: "Task",
        status: "In progress",
        assignee: "Priya Nair",
        priority: "Medium",
    },
    WorkItem {
        key: "INT-212",
        summary: "Reconcile invoice totals",
        kind: "Story",
        status: "In review",
        assignee: "Maya Chen",
        priority: "High",
    },
    WorkItem {
        key: "INT-211",
        summary: "Document rate limits",
        kind: "Task",
        status: "Done",
        assignee: "Aarav Shah",
        priority: "Low",
    },
];
const STATUSES: [&str; 4] = ["To do", "In progress", "In review", "Done"];

#[component]
fn IssueKey(index: usize) -> Element {
    let item = &WORK[index];
    rsx! {
        span { class: "cn-issue-key",
            span { class: "cn-issue-type", "data-kind": item.kind, title: item.kind,
                span { class: "sr-only", "{item.kind}" }
                match item.kind {
                    "Bug" => rsx! { icons::Bug { class: "size-3" } },
                    "Story" => rsx! { icons::Bookmark { class: "size-3" } },
                    _ => rsx! { icons::Check { class: "size-3" } },
                }
            }
            code { class: "cn-data-key", "{item.key}" }
        }
    }
}

#[component]
fn Assignee(name: &'static str) -> Element {
    let initials: String = name
        .split_whitespace()
        .filter_map(|word| word.chars().next())
        .collect();
    rsx! { span { class: "cn-assignee",
        span { class: "cn-initials", aria_hidden: "true", "data-initials": "{initials}", "{initials}" }
        "{name}"
    } }
}

#[component]
fn IssueStatus(status: &'static str) -> Element {
    let variant = match status {
        "In progress" => BadgeVariant::Info,
        "In review" => BadgeVariant::Warning,
        "Done" => BadgeVariant::Success,
        _ => BadgeVariant::Muted,
    };
    rsx! { Badge { variant, class: "cn-issue-status", "{status}" } }
}

#[component]
fn Priority(priority: &'static str) -> Element {
    let marker = match priority {
        "High" => "↑",
        "Low" => "↓",
        _ => "=",
    };
    rsx! { span { class: "cn-priority", "data-priority": priority,
        b { aria_hidden: "true", "{marker}" } "{priority}"
    } }
}

/// A read-only table with a clear primary column and contextual metadata.
#[component]
pub fn TableDemo() -> Element {
    rsx! {
        BacklogTable { interactive: false }
    }
}

/// Filtering, sorting and selection are local demo state.
#[component]
pub fn DataTableDemo() -> Element {
    rsx! {
        BacklogTable { interactive: true }
    }
}

#[component]
fn BacklogTable(interactive: bool) -> Element {
    let mut query = use_signal(String::new);
    let mut status = use_signal(String::new);
    let mut kind = use_signal(String::new);
    let mut descending = use_signal(|| false);
    let mut selected = use_signal(Vec::<usize>::new);
    let query_value = query().to_lowercase();
    let mut rows: Vec<_> = WORK
        .iter()
        .enumerate()
        .filter(|(_, row)| {
            (status.read().is_empty() || row.status == status.read().as_str())
                && (kind.read().is_empty() || row.kind == kind.read().as_str())
                && format!("{} {}", row.key, row.summary)
                    .to_lowercase()
                    .contains(&query_value)
        })
        .map(|(index, _)| index)
        .collect();
    rows.sort_by_key(|index| WORK[*index].summary);
    if descending() {
        rows.reverse();
    }
    let mut requested_page = use_signal(|| 0_usize);
    let count = rows.len();
    const PAGE_SIZE: usize = 5;
    let pages = count.div_ceil(PAGE_SIZE).max(1);
    let page = requested_page().min(pages - 1);
    if interactive {
        rows = rows
            .into_iter()
            .skip(page * PAGE_SIZE)
            .take(PAGE_SIZE)
            .collect();
    }
    let all_selected = count > 0 && rows.iter().all(|index| selected.read().contains(index));
    let rows_for_selection = rows.clone();
    let content = rsx! {
        TableHeader {
            TableRow {
                if interactive {
                    TableHead { class: "cn-data-check",
                        Checkbox {
                            aria_label: "Select all visible work items",
                            checked: all_selected,
                            on_checked_change: move |checked| {
                                selected
                                    .with_mut(|items| {
                                        for index in &rows_for_selection {
                                            if checked && !items.contains(index) {
                                                items.push(*index);
                                            } else if !checked {
                                                items.retain(|item| item != index);
                                            }
                                        }
                                    })
                            },
                        }
                    }
                }
                TableHead { "Key" }
                if interactive {
                    TableSortHead { descending: descending(), on_sort: move |_| descending.toggle(), "Summary" }
                } else {
                    TableHead { "Summary" }
                }
                TableHead { "Status" }
                TableHead { "Assignee" }
                TableHead { class: "cn-data-last", "Priority" }
            }
        }
        TableBody {
            for index in rows {
                TableRow {
                    key: "{index}",
                    data_state: if selected.read().contains(&index) { "selected" } else { "idle" },
                    if interactive {
                        TableCell { class: "cn-data-check",
                            Checkbox {
                                aria_label: format!("Select {}", WORK[index].summary),
                                checked: selected.read().contains(&index),
                                on_checked_change: move |checked| {
                                    selected
                                        .with_mut(|items| {
                                            if checked && !items.contains(&index) {
                                                items.push(index);
                                            } else if !checked {
                                                items.retain(|item| *item != index);
                                            }
                                        })
                                },
                            }
                        }
                    }
                    TableCell { IssueKey { index } }
                    TableCell { strong { class: "cn-issue-summary", "{WORK[index].summary}" } }
                    TableCell { IssueStatus { status: WORK[index].status } }
                    TableCell { Assignee { name: WORK[index].assignee } }
                    TableCell { Priority { priority: WORK[index].priority } }
                }
            }
        }
    };
    rsx! {
        TablePanel { title: "Integration backlog", description: if interactive { "Search, filter and select work items" } else { "Read-only snapshot" },
            if interactive {
                TableToolbar { label: "Backlog filters",
                    TableSearch { id: "backlog-search", label: "Search by key or summary", value: query(),
                        on_change: move |value| { requested_page.set(0); query.set(value); } }
                    TableFilter { label: "Filter by status", placeholder: "All statuses", value: status(), on_change: move |value| { requested_page.set(0); status.set(value); },
                        for item in STATUSES {
                            SelectOption { value: item, "{item}" }
                        }
                    }
                    TableFilter { label: "Filter by type", placeholder: "All types", value: kind(), on_change: move |value| { requested_page.set(0); kind.set(value); },
                        for item in ["Story", "Task", "Bug"] {
                            SelectOption { value: item, "{item}" }
                        }
                    }
                    if !query.read().is_empty() || !status.read().is_empty() || !kind.read().is_empty() {
                        Button { variant: ButtonVariant::Ghost, onclick: move |_| {
                            requested_page.set(0);
                            query.set(String::new());
                            status.set(String::new());
                            kind.set(String::new());
                        }, "Clear filters" }
                    }
                }
            }
            TableWrapper {
                if interactive {
                    DataTable { {content} }
                } else {
                    Table { {content} }
                }
            }
            if count == 0 {
                div { class: "cn-data-empty",
                    icons::Search { class: "size-5" }
                    strong { "No work items found" }
                    p { "Clear filters to see all work items." }
                }
            }
            footer { class: "cn-data-footer", aria_live: "polite",
                span {
                    if interactive && !selected.read().is_empty() {
                        "{selected.read().len()} selected · "
                    }
                    "{count} of {WORK.len()} work items"
                }

                if interactive && pages > 1 {
                    nav { class: "cn-data-pager", aria_label: "Backlog pages",
                        Button { variant: ButtonVariant::Ghost, disabled: page == 0,
                            onclick: move |_| requested_page.set(page.saturating_sub(1)), "Previous" }
                        span { "Page {page + 1} of {pages}" }
                        Button { variant: ButtonVariant::Ghost, disabled: page + 1 == pages,
                            onclick: move |_| requested_page.set(page + 1), "Next" }
                    }
                }
            }
        }
    }
}

/// An editable grid using the facade's Grid, GridHeaderCell and GridCell primitives.
#[component]
pub fn DataGridDemo() -> Element {
    let mut status = use_signal(String::new);
    let mut rowcount = use_signal(|| (WORK.len() + 1) as i32);
    let visible = WORK
        .iter()
        .enumerate()
        .filter(|(_, item)| status.read().is_empty() || item.status == status.read().as_str());
    let mut summaries = use_signal(|| {
        WORK.iter()
            .map(|item| item.summary.to_string())
            .collect::<Vec<_>>()
    });
    let changed = summaries
        .read()
        .iter()
        .zip(WORK)
        .filter(|(summary, item)| summary.as_str() != item.summary)
        .count();
    rsx! {
        TablePanel { title: "Integration backlog", description: "Select a summary to edit. Enter saves and Escape cancels.",
            TableToolbar { label: "Backlog controls",
                TableFilter { label: "Filter by status", placeholder: "All statuses", value: status(), on_change: move |value: String| {
                    rowcount.set(1 + WORK.iter().filter(|item| value.is_empty() || item.status == value).count() as i32);
                    status.set(value);
                },
                    for item in STATUSES { SelectOption { value: item, "{item}" } }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    disabled: changed == 0,
                    onclick: move |_| {
                        summaries.set(WORK.iter().map(|item| item.summary.to_string()).collect());
                    },
                    icons::RotateCcw { class: "size-4" }
                    "Reset changes"
                }
            }
            Grid {
                rowcount,
                colcount: 5,
                style: "--header-key-size:104;--header-summary-size:256;--header-status-size:124;--header-assignee-size:168;--header-priority-size:96;--col-key-size:104;--col-summary-size:256;--col-status-size:124;--col-assignee-size:168;--col-priority-size:96",
                div { role: "rowgroup",
                    div {
                        role: "row",
                        class: "cn-backlog-row",
                        "aria-rowindex": "1",
                        for (index, column, label) in [
                            (1,"key","Key"), (2,"summary","Summary"), (3,"status","Status"), (4,"assignee","Assignee"), (5,"priority","Priority"),
                        ]
                        {
                            GridHeaderCell { colindex: index, column, "{label}" }
                        }
                    }
                }
                div { role: "rowgroup",
                    for (position, (index, item)) in visible.enumerate() {
                        div {
                            key: "{index}",
                            role: "row",
                            class: "cn-backlog-row",
                            "data-name": "GridRow",
                            "aria-rowindex": (position + 2).to_string(),
                            GridCell { colindex: 1, column: "key", IssueKey { index } }
                            EditableSummary { index, summaries }
                            GridCell { colindex: 3, column: "status", IssueStatus { status: item.status } }
                            GridCell { colindex: 4, column: "assignee", Assignee { name: item.assignee } }
                            GridCell { colindex: 5, column: "priority", Priority { priority: item.priority } }
                        }
                    }
                }
            }
            footer { class: "cn-data-footer", aria_live: "polite",
                span { "{rowcount() - 1} of {WORK.len()} work items" }
                span {
                    if changed == 0 {
                        icons::Check { class: "size-4" }
                        "No changes"
                    } else {
                        "{changed} edited"
                    }
                }
            }
        }
    }
}

#[component]
fn EditableSummary(index: usize, mut summaries: Signal<Vec<String>>) -> Element {
    let mut editing = use_signal(|| false);
    let mut draft = use_signal(String::new);
    let key = WORK[index].key;
    let mut commit = move || {
        if editing() {
            summaries.with_mut(|items| items[index] = draft());
            editing.set(false);
        }
    };
    rsx! {
        GridCell { colindex: 2, column: "summary", active: editing(),
            if editing() {
                div {
                    class: "cn-summary-edit",
                    contenteditable: "plaintext-only",
                    role: "textbox",
                    "aria-label": format!("Summary for {key}"),
                    onmounted: move |event| {
                        spawn(async move {
                            let _ = event.set_focus(true).await;
                        });
                    },
                    oninput: move |event| draft.set(event.value()),
                    onfocusout: move |_| commit(),
                    onkeydown: move |event| match event.key() {
                        Key::Enter => { event.prevent_default(); commit(); },
                        Key::Escape => { event.prevent_default(); editing.set(false); },
                        _ => {}
                    },
                    "{summaries.read()[index]}"
                }
            } else {
                button {
                    class: "cn-summary-trigger",
                    "aria-label": format!("Edit summary for {key}"),
                    onclick: move |_| {
                        draft.set(summaries.read()[index].clone());
                        editing.set(true);
                    },
                    span { "{summaries.read()[index]}" }
                    icons::Pencil { class: "size-3" }
                }
            }
        }
    }
}
