const root = document.getElementById('breadcrumb-workspace-switcher');
const trigger = root.querySelector('[data-name="DropdownMenuTrigger"]');
const panel = root.querySelector('[data-name="DropdownMenuContent"]');
const isOpen = () => panel.dataset.state === 'open';
const items = () => [...panel.querySelectorAll('a[href], [data-workspace-create] button')];
const close = () => trigger.click();
const closeAndRefocus = () => { close(); trigger.focus(); };

trigger.setAttribute('aria-controls', panel.id);
trigger.setAttribute('aria-expanded', 'false');

new MutationObserver(() => {
    trigger.setAttribute('aria-expanded', String(isOpen()));
    if (!isOpen() && panel.contains(document.activeElement)) trigger.focus();
}).observe(panel, { attributeFilter: ['data-state'] });

root.addEventListener('keydown', event => {
    if (!isOpen()) return;
    const { key } = event;

    if (key === 'Escape') {
        event.preventDefault();
        event.stopPropagation();
        closeAndRefocus();
        return;
    }
    const list = items();
    const index = list.indexOf(document.activeElement);
    const next = {
        ArrowDown: () => (index + 1) % list.length,
        ArrowUp: () => (index <= 0 ? list.length : index) - 1,
        Home: () => 0,
        End: () => list.length - 1,
    }[key];
    if (next) {
        event.preventDefault();
        list[next()]?.focus();
    }
});

root.addEventListener('focusout', event => {
    if (isOpen() && event.relatedTarget && !root.contains(event.relatedTarget)) close();
});

panel.addEventListener('click', event => {
    if (!isOpen()) return;
    if (event.target.closest('[data-workspace-create]')) closeAndRefocus();
    else if (event.target.closest('a[href]')) close();
});
