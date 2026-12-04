use conctr_ui_dioxus::ui::workflow::*;
use dioxus::prelude::*;

#[component]
pub fn ConctrWorkflow() -> Element {
    let nodes = vec![
        WorkflowNode {
            id: "source".into(),
            initial_x: 32.0,
            initial_y: 160.0,
            width: 192.0,
            has_target: false,
            has_source: true,
            label: "REST source".into(),
            description: "Illustrative source".into(),
            kind: WorkflowNodeKind::Trigger,
        },
        WorkflowNode {
            id: "mapping".into(),
            initial_x: 304.0,
            initial_y: 160.0,
            width: 192.0,
            has_target: true,
            has_source: true,
            label: "Conctr mapping".into(),
            description: "Illustrative mapping".into(),
            kind: WorkflowNodeKind::Data,
        },
        WorkflowNode {
            id: "target".into(),
            initial_x: 576.0,
            initial_y: 160.0,
            width: 192.0,
            has_target: true,
            has_source: false,
            label: "SOAP target".into(),
            description: "Illustrative target".into(),
            kind: WorkflowNodeKind::Output,
        },
    ];
    let edges = vec![
        WorkflowEdge {
            from: "source".into(),
            to: "mapping".into(),
            ..Default::default()
        },
        WorkflowEdge {
            from: "mapping".into(),
            to: "target".into(),
            ..Default::default()
        },
    ];
    let state = use_workflow(nodes, edges);
    rsx! {
        div { class: "grid gap-4",
            p { class: "text-sm text-muted-foreground",
                "Drag from a right handle to a left handle to preview and create a connection. Drag nodes, pan, zoom, or undo canvas edits. This example does not run a connection."
            }
            section { aria_label: "Workflow builder", class: "min-w-0",
                WorkflowCanvas {
                    state,
                    overlay: rsx! {
                        WorkflowControls { state }
                        WorkflowMinimap { state }
                    },
                    for (idx, node) in state.nodes.read().iter().cloned().enumerate() {
                        WorkflowNodeWrapper { key: "{node.id}", state, idx,
                            WorkflowDefaultNode { node }
                        }
                    }
                }
            }
        }
    }
}
