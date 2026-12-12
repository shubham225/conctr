# `conctr-core`

This workspace crate defines outbound credential IDs, authentication material,
and validation rules. Management clients use the summary type. Endpoint
execution can resolve the stable ID through the storage repository.

## How it fits

```mermaid
flowchart LR
    Domain[Workspace and credential types] --> Contracts[Management contracts]
    Domain --> Storage[Storage repositories]
```

## Proposed scope

Domain values and business rules that can run without I/O. A future use case is checking that a field mapping refers to a defined target field.

See the [workspace and crate map](../../docs/architecture/crate-map.md)
for the current integration runtime design.

## Verify changes

Run from the repository root.

```sh
cargo test -p conctr-core
```

## Contributing

See the [contributing guide](../../CONTRIBUTING.md) for the workspace workflow.
