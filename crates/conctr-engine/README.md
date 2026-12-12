# `conctr-engine`

This workspace crate is a scaffold.

## Proposed scope

Coordination of integration runs. A future use case is invoking a translation step, dispatching its output and recording the delivery outcome.

See the [workspace and crate map](../../docs/architecture/crate-map.md)
for the current integration runtime design.

## Proposed order flow

```mermaid
flowchart LR
    Order[Incoming order] --> Coordinate[Coordinate run] --> Delivery[Record outcome]
```

## Verify changes

Run from the repository root.

```sh
cargo test -p conctr-engine
```

## Contributing

See the [contributing guide](../../CONTRIBUTING.md) for the workspace workflow.
