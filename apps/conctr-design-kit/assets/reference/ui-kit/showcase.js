'use strict';

const examples = document.getElementById('examples');
const items = [...document.querySelectorAll('.reference-list a')];
const filter = document.getElementById('component-filter');
const theme = document.querySelector('.reference-theme');
const darkPreference = matchMedia('(prefers-color-scheme: dark)');
let selectedTheme;
let componentStyles = [];

function applyTheme(dark) {
  document.documentElement.dataset.theme = dark ? 'dark' : 'light';
  theme.setAttribute('aria-pressed', String(dark));
}

function showComponent() {
  const current = items.find(item => item.hash === location.hash) ?? items[0];
  const template = document.getElementById(current.hash.slice(1));
  examples.dataset.component = template.id;
  for (const item of items) {
    if (item === current) item.setAttribute('aria-current', 'true');
    else item.removeAttribute('aria-current');
  }
  document.getElementById('component-title').textContent = current.textContent;
  document.getElementById('gallery-route').textContent = 'Gallery route ' + '/components/' + template.id;

  const styles = template.dataset.styles.split(' ').filter(Boolean);
  const stylesNote = document.getElementById('styles-note');
  stylesNote.hidden = styles.length === 0;
  stylesNote.textContent = styles.length > 0 ? 'Additional component CSS: ' + styles.join(', ') : '';
  componentStyles.forEach(link => link.remove());
  componentStyles = styles.map(path => {
    const link = document.createElement('link');
    link.rel = 'stylesheet';
    link.href = path;
    document.head.append(link);
    return link;
  });

  const content = template.content.cloneNode(true);
  content.querySelectorAll('[data-preview]').forEach(preview => {
    const markup = preview.innerHTML.trim();
    const disclosure = document.createElement('details');
    const summary = document.createElement('summary');
    summary.textContent = 'HTML markup';
    const pre = document.createElement('pre');
    const code = document.createElement('code');
    code.textContent = markup;
    pre.append(code);
    pre.tabIndex = 0;
    const copy = document.createElement('button');
    copy.type = 'button';
    copy.className = 'reference-copy';
    copy.textContent = 'Copy HTML';
    const status = document.createElement('span');
    status.className = 'reference-status';
    status.setAttribute('role', 'status');
    copy.addEventListener('click', async () => {
      try {
        await navigator.clipboard.writeText(markup);
        status.textContent = 'HTML copied';
      } catch {
        const selection = getSelection();
        const range = document.createRange();
        range.selectNodeContents(code);
        selection.removeAllRanges();
        selection.addRange(range);
        status.textContent = 'HTML selected. Use your copy shortcut.';
      }
    });
    disclosure.append(summary, copy, status, pre);
    preview.after(disclosure);
  });
  examples.replaceChildren(content);
}

filter.addEventListener('input', () => {
  const query = filter.value.trim().toLowerCase();
  for (const item of items) item.parentElement.hidden = !item.textContent.includes(query);
  document.getElementById('no-match').hidden = items.some(item => !item.parentElement.hidden);
});
theme.addEventListener('click', () => {
  selectedTheme = theme.getAttribute('aria-pressed') !== 'true';
  applyTheme(selectedTheme);
});
darkPreference.addEventListener('change', event => {
  if (selectedTheme === undefined) applyTheme(event.matches);
});
for (const item of items) {
  item.addEventListener('click', () => {
    if (!matchMedia('(max-width: 48rem)').matches) return;
    requestAnimationFrame(() => document.getElementById('component-title').focus());
  });
}
addEventListener('hashchange', showComponent);
applyTheme(darkPreference.matches);
showComponent();
