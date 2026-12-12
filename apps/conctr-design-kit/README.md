# `conctr-design-kit`

Run the gallery to inspect Conctr's Dioxus controls in light and dark themes,
try interactions with sample data, and copy Rust usage examples.

## Gallery preview

The Toast example lets you trigger success, error and warning messages. Hover or focus the stack to inspect each message.

![Design-kit notification stack changing from collapsed to expanded](../../assets/readme/previews/toast-stack.gif)

## Run locally

Install the Dioxus CLI and WebAssembly target listed in the
[workspace requirements](../../README.md#requirements). Run from the
repository root and open the URL printed by DX.

```sh
dx serve --package conctr-design-kit --platform web
```

## Find an example

The overview displays the shared connection flow, links to the data grid,
field mapper and workflow canvas, and shows the current theme's tokens and
controls. On component pages, open **Usage code** directly beneath a preview
to see its Rust example.

- Open `/icons` to browse the color and monochrome artwork.
- Use **Search components** in the header, or press **Ctrl+K** / **Command+K**.
  Search covers Overview, Icons, and the component catalog. Use the arrow keys
  to choose a result, Enter to open it, and Escape to close the palette.
  If an example has moved or been removed, use search or **Back to overview**
  from the missing page.
- The desktop component catalog and example pane scroll independently under
  the header. On narrow screens, open the catalog with the navigation button
  in the header. Open examples at
  `/components/<slug>`. The workflow canvas previews connections as you drag
  from a right handle to a left handle.
- Open `/components/table` for the read-only integration backlog. On `/components/data-table`, combine search, status and issue type filters. On `/components/data-grid`, filter work items by status and edit a summary.
- The advanced example on `/components/data-grid` is an order spreadsheet. Click a cell or use the arrow keys to select it. Double-click or press F2 to edit its value, or type to replace it. Enter and Tab commit, and Escape cancels. Quantities, prices, and discounts feed the calculated totals.
- On the toast example, trigger several notifications. Hover over the stack or
  focus a dismiss button to expand the stack and pause the countdowns. Touch
  layouts show the cards expanded and let you scroll to older notifications.
- Use the [catalog](src/catalog.rs) to find an example's slug and
  [gallery demos](src/demo/) for gallery-specific behavior. Reusable controls
  and compositions belong to the [UI library](../../crates/conctr-ui-dioxus/README.md).
  The [brand assets](assets/reference/README.md) come from the
  [canonical brand kit](../../design/README.md).

## Use the HTML reference for concepts

Open the [HTML component reference](assets/reference/ui-kit/index.html) directly
in a browser. Choose a component, expand **HTML markup**, and copy the example.
The reference groups the gallery catalog, including its variants, and supports
light and dark previews. Use the gallery route shown on each example to try its
live behavior. Examples that use remote sample images retain their gallery URLs.

For a concept, link the reference's `conctr-ui.css`, apply
`cn-body bg-background text-foreground font-sans` and set
`data-theme="light"` or `data-theme="dark"` on the theme scope. If the selected
example lists additional CSS, link those files too. Adjust relative asset URLs
for the concept's location. The `cn-demo-*` and `cn-gallery-*` classes are
gallery presentation helpers from [`src/style.css`](src/style.css). The
exported HTML supplies the component structure
and visual states. Add prototype interactions in page JavaScript, or use the
original Dioxus component for application behavior.

### Refresh the reference

Run the design kit with its full-stack web configuration. Open a tab in a
dedicated Chrome instance with remote debugging enabled, then run the exporter
with Node 22+ from the repository root. Pass the gallery URL printed by DX and
the Chrome DevTools URL.

```sh
node apps/conctr-design-kit/scripts/export-html-reference.mjs \
  http://127.0.0.1:18080 http://127.0.0.1:19222
```

The exporter reads the live catalog, captures its rendered previews, checks it
against the source catalog and collects the generated CSS modules required by
each example. Commit the regenerated HTML and module CSS together when the
gallery's example markup or scoped styles change. The reference base CSS
imports the library's runtime styles from the checkout.

## Verify gallery changes

Use the existing server and one dedicated browser. The [development guide](../../docs/development/setup.md)
gives the Node and Chrome requirements and the general browser check.
The [scripts directory](scripts/) contains focused checks for the sidebar,
component controls, data examples and visual mapping. Use
`check-overlays-browser.mjs` for modal focus, compact layouts, gallery scrolling,
and press-and-hold cancellation on route changes.

## Contributing

See the [contributing guide](../../CONTRIBUTING.md) for the workspace workflow.
