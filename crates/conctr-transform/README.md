# `conctr-transform`

This workspace crate is a scaffold.

## Proposed scope

Conversion between message structures or formats. A future use case is translating JSON order lines into a partner’s XML format.

See the [workspace and crate map](../../docs/architecture/crate-map.md)
for the current integration runtime design.

## Proposed order flow

```mermaid
flowchart LR
    Input[Storefront order in JSON] --> Translate[Translate order lines] --> Output[Supplier order in XML]
```

## Verify changes

Run from the repository root.

```sh
cargo test -p conctr-transform
```

## Contributing

See the [contributing guide](../../CONTRIBUTING.md) for the workspace workflow.
