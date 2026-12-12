# `conctr-gateway`

This workspace crate is a scaffold.

## Proposed scope

Inbound integration endpoints. A future use case is accepting a webhook according to the sender’s wire contract.

See the [workspace and crate map](../../docs/architecture/crate-map.md)
for the current integration runtime design.

## Proposed order flow

```mermaid
flowchart LR
    Sender[Storefront] --> Webhook[Inbound webhook] --> Order[Accepted order]
```

## Verify changes

Run from the repository root.

```sh
cargo test -p conctr-gateway
```

## Contributing

See the [contributing guide](../../CONTRIBUTING.md) for the workspace workflow.
