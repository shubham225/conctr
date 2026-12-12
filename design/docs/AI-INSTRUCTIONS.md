# Conctr brand instructions for AI assistants

Use this file as system or project context whenever you create anything for Conctr: UI, copy, slides, docs, emails, diagrams, code. Machine-readable data is in `brand.json`. Detail is in `BRAND-GUIDELINES.md`, `DESIGN-TOKENS.md` (typography, spacing, radius, shadow, motion, sizing) and `COMPONENTS.md` (every component spec) and `COMPONENT-COVERAGE.md` (Conctr control families and integration authoring components).

## Who Conctr is
Conctr is an integration platform. It connects systems that use different protocols (REST, SOAP, OData and more) and different authentication methods. Tagline: **Where systems meet.** Audience: developers, integration engineers and IT teams. Personality: clear, precise, calm, engineer to engineer.

## Hard rules (always)
1. Name: write **Conctr** in text. **CONCTR** only as the logo wordmark. Never "ConCTR", "Conctr.io" or any variant you invent.
2. Logo: **use the provided SVG files. Never redraw, recreate or generate the logo**, and never describe it as something else. Pick the file by background:
   - light background: `logo/svg/*-color.svg`
   - dark background: `logo/svg/*-color-on-dark.svg`
   - single-color needs: `*-black.svg` (on light) or `*-white.svg` (on dark or photos)
3. Colors: use tokens, not raw hex. Support both themes. Never use raw teal, coral or amber for small text on light backgrounds, use the `-text` tokens.
4. Shapes carry meaning: circle = REST, square = SOAP, triangle = OData, diamond = GraphQL, hexagon = gRPC or Conctr, ring = webhooks. Do not reassign them.
5. Fonts: Sora (headings), Inter (UI and body), JetBrains Mono (code), bundled in `fonts/`. Sentence case. No all-caps labels. Use the workspace type scale for product screens and the brand scale for other materials.
6. Accessibility: AA contrast, visible focus ring, never color alone (pair with shape or label), respect reduced motion.
7. Do not invent features, customers, numbers, certifications or integrations. If a fact is not provided, leave a clearly marked placeholder.

## Tokens (CSS custom properties, light | dark)
| Token | Light | Dark |
|---|---|---|
| `--cn-bg` | #F7F8FC | #0B1020 |
| `--cn-surface` | #FFFFFF | #121933 |
| `--cn-raised` | #FFFFFF | #1A2244 |
| `--cn-border` | #E0E3EE | #2A3459 |
| `--cn-text` | #121933 | #EEF0F7 |
| `--cn-text-muted` | #4B5578 | #AEB4CC |
| `--cn-primary` | #4F46E5 | #818CF8 |
| `--cn-on-primary` | #FFFFFF | #0B1020 |
| `--cn-teal` / `--cn-teal-text` | #14B8A6 / #0F766E | #2DD4BF / #2DD4BF |
| `--cn-coral` / `--cn-coral-text` | #F2603C / #C2410C | #FF8A6B / #FF8A6B |
| `--cn-amber` / `--cn-amber-text` | #F5A524 / #B45309 | #FBBF24 / #FBBF24 |
| `--cn-danger` | #DC2626 | #F87171 |

Full list: `colors/tokens.css`. Load `fonts/fonts.css`, then `colors/tokens.css`, then `ui-kit/conctr-ui.css`. Set `data-theme="light|dark"` on `<html>`.

## Product workspace sizing and spacing

Use redesign references for element placement, alignment, sizing and responsive behavior. Choose colors, typefaces, icons and interaction states from the Conctr design kit. Use semantic surface, text, border, selected, focus and status tokens in both themes.

| Element | Workspace specification |
| --- | --- |
| Header and sidebar logo area | Both 56 px tall, with bottom borders aligned |
| Brand lockup | Supplied 32 px mark, 15 px wordmark, 10 px gap and 11 px mono version |
| Main navigation | 12 px sidebar padding. Items are 36 px tall with 10 px horizontal padding, a 16 px icon and a 10 px gap |
| Folder panel | 248 px wide |
| Buttons and single-line inputs | 36 px tall. Use targets of at least 44 px on touch screens, including navigation items |
| Tables | 40 px headers and 52 px rows. Allow rows to grow for wrapped content. Use tabular numerals |
| Page content | Fluid padding from 16 to 32 px using `clamp(1rem, 2.5vw, 2rem)`. Center tables up to 1600 px and forms up to 720 px. Keep the title and toolbar in the same wrapper |
| Corners | 6 px for badges, 8 px for controls, 10 px for tables and cards, 12 px for dialogs |
| Settings navigation | On desktop, extend the panel divider from the header through the full content height, including on short pages. On mobile, place the divider below the section links |

Use Sora 600 for page titles and the supplied brand artwork for the wordmark. Use Inter 400/500/600 for body text and controls, including section and dialog headings. Use JetBrains Mono 400 for hosts, header names, IDs and code. Set secondary text and technical values at 12 px, navigation, tables and buttons at 13 px, body and inputs at 14 px, and section and dialog titles at 16 px. Page titles scale from 20 to 24 px with `clamp(1.25rem, 1.1rem + 0.4vw, 1.5rem)`, line height 1.3 and tracking −0.015em. Use 1.5 line height for body text.

| Viewport width | Navigation and content |
| --- | --- |
| 1280 px and wider | Start with the 240 px expanded sidebar. Show the full table and folder panel |
| 768–1279 px | Use a 64 px icon rail with accessible names and tooltips. Hide secondary columns as space tightens. Below 1100 px, move folder selection to a dropdown |
| Below 768 px | Use a 280 px slide-in drawer, stacked record cards and a folder dropdown. Set input, select and textarea text to at least 16 px to avoid focus zoom on iOS |

Check keyboard access, both themes and reduced motion. Inspect the layout at 1366 × 768 and again at 125% display scaling, especially the title, toolbar and row actions.

## Standalone brand kit defaults

The following scale describes the standalone kit. Use the workspace measurements above for product screens.
**Type scale** (size / line height px, weight, font): display 48/56 600 Sora | h1 36/44 600 Sora | h2 28/36 600 Sora | h3 22/30 600 Sora | h4 18/26 600 Sora | body-lg 18/28 400 Inter | **body 16/26 400 Inter** | small 14/22 (labels 500) Inter | caption 12/18 Inter | code 13/20 JetBrains Mono. Classes: `cn-display cn-h1..cn-h4 cn-body-lg cn-small cn-caption cn-mono`. Display, h1, h2 shrink below 640 px.

**Spacing** (4 px base, token number x 4): space-1 4, 2 8, 3 12, 4 16, 5 20, 6 24, 8 32, 10 40, 12 48, 16 64, 20 80, 24 96. Inside components 1 to 4, between components 4 to 8, between sections 12+. Use `gap`. No off-scale values.

**Radius:** xs 4 (keys, inline code), sm 6 (tags, tooltips), md 10 (buttons, inputs, menus, alerts), lg 14 (cards, table wrapper), xl 20 (modals), pill (badges), full 50% (avatars). Nested radius = outer minus padding.

**Elevation:** flat + 1 px border by default. shadow-1 cards, shadow-2 sticky bars and hovered cards, shadow-3 menus, popovers, toasts, tooltips, shadow-4 modals. Layers: sticky 100, dropdown 200, overlay 300, modal 400, toast 500, tooltip 600.

**Sizes:** controls 32 / 40 (default) / 48 px, touch targets 44 px minimum. Icons 16, 20, 24, 32, 48. Containers: prose 720, content 1200, wide 1440. Breakpoints (min-width): 640, 768, 1024, 1280, 1536.

**Motion:** 120 ms (hover), 200 ms (open, close), easing `var(--cn-ease)`. Animate opacity and transform only. One signature animation: the amber packet on `.cn-link`.

**States:** hover = one step on the surface scale; focus = 2 px `--cn-focus` outline, 2 px offset; disabled = opacity .45; selected = `--cn-primary-soft` bg + `--cn-primary` text; error = `--cn-danger` + message.

## Component recipes
Use the kit classes, do not restyle them. Full specs in `COMPONENTS.md`.
- Button: `cn-btn cn-btn--primary|secondary|ghost|danger` (+ `--sm`, `--lg`, `--icon`). One primary per view. Label = verb + object.
- Field: `div.cn-field > label.cn-label + input.cn-input|select.cn-select|textarea.cn-textarea + .cn-hint|.cn-error`. Error: `aria-invalid="true"`.
- Choices: `label.cn-option > input.cn-check|cn-radio|cn-switch`.
- Protocol badge: `span.cn-badge > i.cn-shape[data-s=circle|square|triangle|diamond|hex|ring][style="--c:var(--cn-teal)"] + name`. Status badge: `cn-badge--success|warning|danger|info` with text (Healthy, Degraded, Failing, Draft).
- Card: `cn-card` (`--compact`, `--raised`, `--interactive`). No cards in cards.
- Messages: `cn-alert--info|success|warning|danger` (what happened + what to do); `cn-toast` for past-tense confirmations.
- Navigation: `cn-tabs`, `cn-breadcrumb`, `cn-pagination`, `cn-nav`.
- Data: `div.cn-table-wrap > table.cn-table`, `cn-stat`, `cn-code`, `cn-avatar`.
- Feedback: `cn-progress`, `cn-spinner` (with text), `cn-skeleton`.
- Overlays: `cn-menu`, `cn-tip[data-tip]`, `cn-scrim > cn-modal` (title = question, destructive button repeats the verb).
- Connection summary: `cn-flow` with `cn-node`, `cn-link`, `cn-hub`.

## Additional component recipes (more in `COMPONENTS.md`)
- Button group: `div.cn-btn-group > button.cn-btn`. Toggle: `button.cn-toggle[aria-pressed]`. Segmented: `div.cn-segmented[role=radiogroup] > label > input[type=radio] + span`.
- Input group: `div.cn-input-group > span.cn-input-group__icon|__addon + input.cn-input + button.cn-btn`. Search = icon + input. Endpoint = `select.cn-select.cn-select--bare` + input + button.
- Slider: `input.cn-slider[type=range]` (set `--p` for the fill). OTP: `div.cn-otp > input*N`. Calendar: `div.cn-calendar` with `button.cn-calendar__day`.
- Combobox: `input[role=combobox]` + `ul.cn-listbox > li.cn-listbox__option[aria-selected]`. Tags: `span.cn-tag` (+ `.cn-tag__remove`), `div.cn-tag-group`, `div.cn-taginput`.
- Choice cards: `div.cn-choice-group > label.cn-choice > input[type=radio] + b + span`.
- Forms: `form.cn-form > div.cn-form-section (title + fields)`, `div.cn-form-row`, `div.cn-form-actions`. Key-value: `div.cn-kv > div.cn-kv__row`. Mapping: `div.cn-mapping`. Upload: `label.cn-dropzone`, `div.cn-file`.
- Identity: `cn-count`, `cn-dot`, `cn-date-label`, `cn-tile`, `cn-avatar-group`, `div.cn-item-group > div.cn-item`, `dl.cn-dl`.
- Layout: `div.cn-accordion > details > summary`, `details.cn-collapsible`, `cn-grid`, `cn-aspect`, `cn-scroll`, `cn-with-panel > aside.cn-panel`, `cn-split`.
- Navigation: `nav.cn-navbar`, `cn-menubar`, `cn-anchor`, `cn-tabs--vertical`, `ol.cn-stepper > li.cn-stepper__step[data-state=complete|current|upcoming|error]`, `ul.cn-tree`.
- Messaging and overlays: `cn-banner`, `cn-inline-message`, `cn-popover`, `cn-hover`, `cn-spotlight`, `cn-modal--alert`, `cn-command`, `cn-scrim--end > aside.cn-drawer`.
- Data: `th[aria-sort]`, `tr[aria-selected]`, `cn-toolbar`, `cn-bulkbar`, `cn-table-footer`, `cn-timeline`, `cn-metric` + `cn-delta`, `cn-bars`, `cn-hbar`, `cn-sparkline`, `cn-legend`.
- Developer views: `div.cn-log > div.cn-log__line[data-level]`, `div.cn-json`, `div.cn-diff`, `div.cn-trace`, `div.cn-results`.
- Status shown with a shape plus a word, never color alone. Keep one primary action per view.

## Building UI

For Dioxus screens, mount `ThemeProvider` and use the Rust facade and compositions in the [component guide](COMPONENTS.md#dioxus-application-components). For new Conctr application concepts in HTML, use the [current gallery export](../../apps/conctr-design-kit/assets/reference/ui-kit/index.html) and its runtime CSS. The class recipes below describe the standalone brand kit.
- Reuse classes from `ui-kit/conctr-ui.css`: `cn-btn cn-btn--primary|secondary|ghost|danger`, `cn-input`, `cn-select`, `cn-switch`, `cn-badge`, `cn-shape[data-s=circle|square|triangle|diamond|hex|ring]`, `cn-card`, `cn-alert`, `cn-tabs`, `cn-table`, `cn-code`, `cn-flow` with `cn-node`, `cn-link`, `cn-hub`.
- One primary button per view. Use the spacing and radii for the target surface.
- Summarise a connection with the source, hub, target flow component.
- Icons: `icons/color/` for marketing, `icons/mono/` (currentColor) for UI. Do not draw new protocol icons unless asked, and follow the icon rules in the guidelines if you must.
- Dark mode is a real theme, not an inversion. Use the dark token values, and `*-color-on-dark` logos.

## Writing copy
- Plain verbs, active voice, sentence case, no exclamation marks, no emoji in product UI.
- Say what happened and what to do next. Errors do not apologise.
- Keep names consistent: connection, source, target, mapping, run, protocol, credentials.
- Buttons name the action ("Create connection", "Test connection"). Confirmations reuse the same verb ("Connection created").
- Avoid: seamless, unlock, leverage, supercharge, revolutionary, next-gen, "AI-powered" (unless true and specific).

Approved lines:
- Tagline: Where systems meet.
- Short: Conctr connects systems that speak different protocols.
- Boilerplate: Conctr is an integration platform that connects systems using different protocols (REST, SOAP, OData and more) and authentication methods, without custom glue code.

## Diagrams and slides
- Show flows as source, hub, target. Use the hex hub in indigo, with nodes in the protocol shapes and colors.
- Light slides on `--cn-bg`, dark slides on `#0B1020`. Titles in Sora 600, body in Inter.
- Logo bottom-left or top-left, horizontal lockup, with clear space of 2x the circle-node diameter.
- Max one accent color per chart series beyond the order: indigo, teal, coral, amber.

## Image generation
Do not ask an image model to draw the logo or the protocol shapes. Place the supplied SVG or PNG files. If you need atmosphere, request abstract dark navy backgrounds with faint hexagon outlines and no text.

## Pre-flight checklist
- [ ] Correct logo file for the background, unmodified, with clear space
- [ ] Tokens used (color, type, space, radius, shadow), both themes work
- [ ] Type, spacing and breakpoints follow the scale for the target surface
- [ ] Components taken from the kit, states covered (hover, focus, disabled, error)
- [ ] Shape plus color for any protocol or status meaning
- [ ] Text contrast at AA, `-text` tokens for colored text on light
- [ ] Sentence case, no hype words, consistent vocabulary
- [ ] No invented facts

## Prompt snippet (paste into other tools)
> You are helping with Conctr, an integration platform that connects systems using different protocols and auth methods. Tagline: "Where systems meet." Voice: clear, precise, calm, engineer to engineer. Use the name "Conctr" in text. Use only the provided logo files. Brand colors: indigo #4F46E5 (dark mode #818CF8), teal #14B8A6, coral #F2603C, amber #F5A524, ink #121933. Shapes: circle = REST, square = SOAP, triangle = OData. Use the bundled Sora, Inter and JetBrains Mono families. For product screens follow Product workspace sizing and spacing, including 36 px controls, 44 px touch targets and responsive sidebar widths. Sentence case. Support light and dark mode. Never invent facts.
