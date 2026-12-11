// Run against a freshly built design kit and a dedicated Chrome DevTools target.
import { createHash } from 'node:crypto';
import { mkdir, readdir, readFile, unlink, writeFile } from 'node:fs/promises';
import { basename, dirname, extname, join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';

const gallery = new URL(process.argv[2] ?? 'http://127.0.0.1:18080');
const debug = new URL(process.argv[3] ?? 'http://127.0.0.1:19222');
const app = fileURLToPath(new URL('../', import.meta.url));
const root = join(app, '../..');
const library = join(root, 'crates/conctr-ui-dioxus');
const output = join(app, 'assets/reference/ui-kit');
const modules = join(output, 'modules');
const moduleFiles = new Map();
const categories = {
  'index': { title: 'Components', entries: [] },
  forms: { title: 'Forms and controls', entries: [] },
  navigation: { title: 'Navigation and layout', entries: [] },
  overlays: { title: 'Overlays and feedback', entries: [] },
  data: { title: 'Data and integrations', entries: [] }
};
function category(slug) {
  if (/^(accordion|aspect-ratio|bottom-nav|breadcrumb|collapsible|dock|menubar|navigation-menu|pagination|resizable|scroll-area|separator|sidebar|stepper|tabs|toolbar)$/.test(slug)) return 'navigation';
  if (/^(alert|command|dialog|drawer|dropdown-menu|feedback|hover-card|popover|sheet|toast|tooltip|message|input-prompt)(-|$)/.test(slug)) return 'overlays';
  if (/^(button|calendar|checkbox|combobox|composed-date-picker|date-picker|date-time-picker|field|form|input|label|multi-select|pressable|radio-button|select|slider|switch|tag|textarea|theme-toggle|toggle)(-|$)/.test(slug)) return 'forms';
  if (/^(data-|table$|.*workflow|.*mapping|connection-flow)/.test(slug)) return 'data';
  return 'index';
}

const response = await fetch(new URL('/json/list', debug));
if (!response.ok) throw new Error('Chrome DevTools is unavailable.');
const [target] = (await response.json()).filter(item => item.type === 'page');
if (!target) throw new Error('Open a tab in the dedicated Chrome instance.');
const socket = new WebSocket(target.webSocketDebuggerUrl);
await new Promise((resolve, reject) => {
  socket.addEventListener('open', resolve, { once: true });
  socket.addEventListener('error', reject, { once: true });
});
let sequence = 0;
const pending = new Map();
socket.addEventListener('message', ({ data }) => {
  const message = JSON.parse(data);
  pending.get(message.id)?.(message);
});
async function call(method, params = {}) {
  const id = ++sequence;
  try {
    const result = await new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error('Timed out: ' + method)), 30000);
      pending.set(id, message => { clearTimeout(timer); resolve(message); });
      socket.send(JSON.stringify({ id, method, params }));
    });
    if (result.error) throw new Error(result.error.message);
    return result.result;
  } finally {
    pending.delete(id);
  }
}
async function evaluate(expression) {
  const result = await call('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true });
  if (result.exceptionDetails) throw new Error(result.exceptionDetails.exception?.description ?? result.exceptionDetails.text);
  return result.result.value;
}
async function waitFor(expression) {
  for (let attempt = 0; attempt < 240; attempt++) {
    if (await evaluate(expression)) return;
    await new Promise(resolve => setTimeout(resolve, 250));
  }
  throw new Error('Gallery did not render: ' + expression);
}

const filesByKey = new Map();
const checksum = bytes => createHash('sha256').update(bytes).digest('hex');
async function indexAssets(directory) {
  for (const entry of await readdir(directory, { withFileTypes: true })) {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) await indexAssets(path);
    else if (/\.(css|svg|png|jpg|jpeg|webp|gif|ico)$/.test(path)) {
      const key = extname(path) + ':' + checksum(await readFile(path));
      if (!filesByKey.has(key)) filesByKey.set(key, path);
    }
  }
}
await indexAssets(join(library, 'assets'));
await indexAssets(join(library, 'src'));
await indexAssets(join(app, 'src'));

const assetPaths = new Map();
async function localAsset(url) {
  if (!assetPaths.has(url)) {
    const asset = new URL(url, gallery);
    if (asset.origin !== gallery.origin || !asset.pathname.startsWith('/assets/')) {
      throw new Error('Unexpected gallery asset: ' + url);
    }
    const result = await fetch(asset);
    if (!result.ok) throw new Error('Could not read gallery asset: ' + asset.pathname);
    const key = extname(asset.pathname) + ':' + checksum(Buffer.from(await result.arrayBuffer()));
    const file = filesByKey.get(key);
    if (!file) throw new Error('No matching source asset. Rebuild the gallery: ' + asset.pathname);
    assetPaths.set(url, file);
  }
  return assetPaths.get(url);
}

const escape = text => text.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;').replaceAll('"', '&quot;');
const pathFromKit = path => relative(output, path);
const displayName = slug => slug.replaceAll('-', ' ');
function page(name, group) {
  const tabs = Object.entries(categories).map(([file, { title }]) =>
    '<a href="' + file + '.html"' + (file === name ? ' aria-current="page"' : '') + '>' + title + '</a>').join('\n      ');
  const list = group.entries.map(entry => '<li><a href="#' + entry.slug + '">' + displayName(entry.slug) + '</a></li>').join('\n        ');
  const specimens = group.entries.map(entry => {
    const styles = entry.styles.map(pathFromKit).join(' ');
    return '<template id="' + entry.slug + '" data-styles="' + escape(styles) + '">\n' +
      entry.specimens.map(({ title, html, className }) => '<section class="reference-specimen">\n' +
        '<h2>' + escape(title) + '</h2>\n' +
        '<div class="' + escape(className) + '" inert data-preview>' + html + '</div>\n</section>').join('\n') +
      '\n</template>';
  }).join('\n');
  return `<!doctype html>
<!-- Generated from the live Dioxus gallery by scripts/export-html-reference.mjs. -->
<html lang="en" data-theme="light">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${group.title} · Conctr HTML reference</title>
<link rel="stylesheet" href="conctr-ui.css">
<link rel="stylesheet" href="showcase.css">
<script src="showcase.js" defer></script>
</head>
<body class="cn-body bg-background text-foreground font-sans">
<header class="reference-header">
  <p><strong>Conctr</strong> HTML reference</p>
  <button type="button" class="reference-theme" aria-pressed="false">Dark appearance</button>
</header>
<nav class="reference-tabs" aria-label="Component groups">
      ${tabs}
</nav>
<main class="reference-main">
  <h1>${group.title}</h1>
  <p>Choose a component to preview its design and copy the HTML. For interactive examples, open the same component in the Dioxus gallery.</p>
  <div class="reference-layout">
    <nav aria-label="${group.title} examples">
      <label for="component-filter">Find a component</label>
      <input id="component-filter" type="search" placeholder="Search this group">
      <ul class="reference-list">
        ${list}
      </ul>
      <p id="no-match" hidden>No matching components.</p>
    </nav>
    <article id="specimen" aria-labelledby="component-title">
      <h2 id="component-title" tabindex="-1">${displayName(group.entries[0].slug)}</h2>
      <p id="gallery-route"></p>
      <p id="styles-note" hidden></p>
      <div id="examples"></div>
      <noscript>Enable JavaScript to preview the captured markup.</noscript>
    </article>
  </div>
  <p role="status" id="copy-status"></p>
</main>
${specimens}
</body>
</html>
`;
}

// Runs in the gallery tab. Keep the component DOM and remove renderer-only metadata.
function captureSpecimens(slug, openState = false) {
  const page = document.querySelector('[data-component="' + slug + '"]');
  return [...page.querySelectorAll('.cn-gallery-specimen')].map((specimen, index) => {
    const preview = specimen.firstElementChild;
    const copy = preview.cloneNode(true);
    const controls = 'input,textarea,select';
    const originalControls = [...preview.querySelectorAll(controls)];
    copy.querySelectorAll(controls).forEach((control, i) => {
      const original = originalControls[i];
      if (original instanceof HTMLTextAreaElement) control.textContent = original.value;
      else if (original instanceof HTMLSelectElement) {
        [...control.options].forEach((option, j) => option.toggleAttribute('selected', original.options[j].selected));
      } else if (original.type !== 'file' && original.type !== 'password') {
        if (original.value !== '' || original.hasAttribute('value')) control.setAttribute('value', original.value);
        if (['checkbox', 'radio'].includes(original.type)) control.toggleAttribute('checked', original.checked);
      }
    });
    for (const node of copy.querySelectorAll('*')) {
      for (const { name } of [...node.attributes]) {
        if (/^data-(?:dioxus|dx-)/.test(name) || /^on/i.test(name) ||
            ['autofocus', 'data-node-hydration', 'data-cn-modal-bound'].includes(name)) {
          node.removeAttribute(name);
        }
      }
    }
    const comments = document.createTreeWalker(copy, NodeFilter.SHOW_COMMENT);
    const stale = [];
    while (comments.nextNode()) stale.push(comments.currentNode);
    stale.forEach(node => node.remove());
    return {
      title: openState ? 'Open example' : index === 0 ? 'Default example' : (specimen.parentElement.querySelector('h2')?.textContent ?? 'Variant ' + index),
      className: preview.className,
      html: copy.innerHTML,
    };
  }).slice(0, openState ? 1 : undefined);
}

const overlays = {
  'alert-dialog': ['[data-dialog-trigger]', 'dialog[open]'],
  dialog: ['[data-dialog-trigger]', 'dialog[open], [data-name=DialogContent][data-state=open]'],
  drawer: ['[data-name=DrawerTrigger]', 'dialog[open]'],
  sheet: ['[data-sheet-trigger]', 'dialog[open]'],
  popover: ['[data-name=PopoverTrigger]', '[data-name=PopoverContent][data-state=open]'],
};

try {
  await call('Page.enable');
  await call('Emulation.setFocusEmulationEnabled', { enabled: true });
  await call('Emulation.setDeviceMetricsOverride', { width: 1280, height: 900, deviceScaleFactor: 1, mobile: false });
  await call('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-reduced-motion', value: 'reduce' }] });
  await call('Page.navigate', { url: new URL('/', gallery).href });
  await waitFor("Boolean(document.querySelector('.cn-sidebar-desktop a[href^=\"/components/\"]'))");
  const slugs = await evaluate(`[...new Set([...document.querySelectorAll('.cn-sidebar-desktop a[href^="/components/"]')].map(a => a.getAttribute('href').split('/').at(-1)))]`);
  if (!slugs.length || slugs.some(slug => !/^[a-z0-9-]+$/.test(slug))) throw new Error('Invalid gallery catalog.');
  const catalog = await readFile(join(app, 'src/catalog.rs'), 'utf8');
  const expected = [...catalog.split('pub fn variants(')[0].matchAll(/slug: "([a-z0-9-]+)"/g)].map(match => match[1]);
  if (slugs.length !== expected.length || expected.some(slug => !slugs.includes(slug))) throw new Error('Gallery catalog differs from source. Rebuild the gallery.');
  const galleryStyle = await evaluate(`document.querySelector('link[rel="stylesheet"][href^="/assets/style-dxh"]').getAttribute('href')`);
  for (const slug of slugs.sort()) {
    if (overlays[slug]) await call('Page.navigate', { url: new URL('/components/' + slug, gallery).href });
    else await evaluate(`document.querySelector('.cn-sidebar-desktop a[href="/components/${slug}"]').click()`);
    await waitFor(`Boolean(document.querySelector('[data-component="${slug}"] .cn-gallery-specimen'))`);
    if (overlays[slug]) {
      await waitFor("Boolean(document.querySelector('.cn-sidebar-provider[data-ready]'))");
      await new Promise(resolve => setTimeout(resolve, 500));
    }
    await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
    const specimens = await evaluate(`(${captureSpecimens.toString()})(${JSON.stringify(slug)})`);
    if (overlays[slug]) {
      const [trigger, surface] = overlays[slug].map(selector => '[data-component="' + slug + '"] :is(' + selector + ')');
      if (await evaluate(`Boolean(document.querySelector(${JSON.stringify(trigger)}))`)) {
        await evaluate(`(() => { const trigger = document.querySelector(${JSON.stringify(trigger)}); trigger.focus(); trigger.click(); })()`);
        await waitFor(`Boolean(document.querySelector(${JSON.stringify(surface)}))`);
        specimens.push(...await evaluate(`(${captureSpecimens.toString()})(${JSON.stringify(slug)}, true)`));
        for (const type of ['keyDown', 'keyUp']) {
          await call('Input.dispatchKeyEvent', { type, key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
        }
        await waitFor(`!document.querySelector(${JSON.stringify(surface)})`);
      }
    }
    for (const specimen of specimens) {
      // Dioxus asset paths are content-addressed. Resolve them to original source files.
      const assets = [...new Set(specimen.html.match(/\/assets\/[\w./-]+\.(?:svg|png|jpg|jpeg|webp|gif|ico)\b/g) ?? [])];
      for (const url of assets) specimen.html = specimen.html.replaceAll(url, pathFromKit(await localAsset(url)));
    }
    // Read the route's initial head so SPA navigation cannot carry a previous demo's CSS into this one.
    const route = await fetch(new URL('/components/' + slug, gallery));
    if (!route.ok) throw new Error('Could not read server-rendered route: ' + slug);
    const head = (await route.text()).split('</head>', 1)[0];
    const links = [...new Set([...head.matchAll(/<link\b[^>]*href="([^"]+\.css)"[^>]*>/g)].map(match => match[1]))];
    if (!links.length) throw new Error('No stylesheet links on ' + slug + '. Start the full-stack gallery.');
    const styles = [];
    for (const url of links) {
      if (url === galleryStyle || /\/(?:fonts\.css|(?:tokens|main|tailwind)-dxh[^/]+\.css)$/.test(url)) continue;
      const asset = new URL(url, gallery);
      if (asset.origin !== gallery.origin || !/^\/assets\/[a-z0-9_-]+-dxh[a-f0-9]+\.css$/.test(asset.pathname)) {
        throw new Error('Unexpected module stylesheet: ' + url);
      }
      const name = basename(asset.pathname);
      if (!moduleFiles.has(name)) {
        const response = await fetch(asset);
        if (!response.ok) throw new Error('Could not read stylesheet: ' + url);
        const css = await response.text();
        if (/url\(/i.test(css)) throw new Error('Module contains a URL that needs rebasing: ' + url);
        moduleFiles.set(name, css);
      }
      styles.push(join(modules, name));
    }
    categories[category(slug)].entries.push({ slug, specimens, styles });
    console.log('Captured', slug, '(' + specimens.length + ')');
  }

  await mkdir(modules, { recursive: true });
  for (const [name, css] of moduleFiles) await writeFile(join(modules, name), css);
  for (const [name, group] of Object.entries(categories)) {
    await writeFile(join(output, name + '.html'), page(name, group));
  }
  for (const name of await readdir(modules)) {
    if (/-dxh[a-f0-9]+\.css$/.test(name) && !moduleFiles.has(name)) await unlink(join(modules, name));
  }
  console.log('Exported', slugs.length, 'components to', output);
} finally {
  socket.close();
}
