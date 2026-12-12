# `conctr-connectors`

This workspace crate is a scaffold.

## Proposed scope

Adapters for external systems and protocols. A future use case is sending a translated order to a partner API and interpreting its response.

See the [workspace and crate map](../../docs/architecture/crate-map.md)
for the current integration runtime design.

## Proposed order flow

```mermaid
flowchart LR
    Order[Translated order] --> Adapter[Partner adapter] --> Partner[External API]
```

## Verify changes

Run from the repository root.

```sh
cargo test -p conctr-connectors
```

## Contributing

See the [contributing guide](../../CONTRIBUTING.md) for the workspace workflow.
