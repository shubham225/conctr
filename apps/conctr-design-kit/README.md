# Conctr design kit

Run the gallery to inspect Conctr's Dioxus controls in light and dark themes,
try interactions with sample data, and copy Rust usage examples.

## Run locally

Install the Dioxus CLI and WebAssembly target listed in the
[workspace requirements](../../README.md#requirements). Run from the
repository root and open the URL printed by DX.

```sh
dx serve --package conctr-design-kit --platform web
```

## Find an example

- Open `/icons` to browse the color and monochrome artwork.
- On narrow screens, open the explorer with **Browse**. Filter the explorer by component name or open an example at
  `/components/<slug>`. Open `visual-field-mapping` for the visual mapper with sample import and transform selection. Find standalone progress indicators under `conctr-loader` and range selection under `calendar`. Workflow examples
  exercise canvas layout and connections.
- Open `/components/table` for the read-only integration backlog. On `/components/data-table`, combine search, status and issue type filters. On `/components/data-grid`, filter work items by status and edit a summary.
- The advanced example on `/components/data-grid` is an order spreadsheet. Click a cell or use the arrow keys to select it. Double-click or press F2 to edit its value, or type to replace it. Enter and Tab commit, and Escape cancels. Quantities, prices, and discounts feed the calculated totals.
- On the toast example, trigger several notifications. Hover over the stack or
  focus a dismiss button to expand the stack and pause the countdowns. Touch
  layouts show the cards expanded and let you scroll to older notifications.
- Use the [catalog](src/catalog.rs) to find an example's slug and
  [gallery demos](src/demo/) for gallery-specific behavior. Reusable controls
  and compositions belong to the [UI library](../../crates/conctr-ui-dioxus/README.md).
  The [reference snapshot](assets/reference/README.md) comes from the
  [canonical brand kit](../../design/README.md).

## Verify gallery changes

Use the existing server and one dedicated browser. The [development guide](../../docs/development/setup.md)
gives the Node and Chrome requirements and the general browser check.
The [scripts directory](scripts/) contains focused checks for the sidebar,
component controls, data examples and visual mapping.

## Contributing

See the [contributing guide](../../CONTRIBUTING.md) for the workspace workflow.
