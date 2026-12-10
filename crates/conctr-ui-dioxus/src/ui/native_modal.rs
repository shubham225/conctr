use dioxus::prelude::*;

// Read IDs from the mounted DOM so deep links also work when the server and
// browser generated different IDs during hydration. The listeners live on
// these nodes and the browser handles focus trapping and Escape.
pub(super) fn bind() {
    document::eval(
        r#"
        for (const panel of document.querySelectorAll('dialog[data-cn-modal]:not([data-cn-modal-bound])')) {
            const { id } = panel;
            const family = panel.dataset.cnModal;
            const trigger = panel.parentElement.querySelector(`[data-${family}-trigger="${id}"]`);
            if (!trigger) continue;
            panel.dataset.cnModalBound = '';
            const title = panel.querySelector('h2, h3');
            if (title) {
                title.id ||= id + '-title';
                panel.setAttribute('aria-labelledby', title.id);
            }
            if (family === 'dialog') {
                const description = title?.nextElementSibling;
                if (description?.matches('p')) {
                    description.id ||= id + '-description';
                    panel.setAttribute('aria-describedby', description.id);
                }
                panel.querySelectorAll('[data-dialog-close][aria-label="Close dialog"]').forEach(button => {
                    if (button.textContent.trim()) button.removeAttribute('aria-label');
                });
            }
            trigger.type = 'button';
            trigger.setAttribute('aria-haspopup', 'dialog');
            trigger.setAttribute('aria-controls', id);
            trigger.setAttribute('aria-expanded', 'false');
            const setOpen = open => {
                panel.dataset.state = open ? 'open' : 'closed';
                trigger.setAttribute('aria-expanded', String(open));
            };
            trigger.addEventListener('click', () => {
                if (panel.open) return;
                panel.showModal();
                setOpen(true);
            });
            panel.addEventListener('close', () => setOpen(panel.open));
            panel.addEventListener('click', event => {
                if (event.target.closest(`[data-${family}-close]`)) panel.close();
                if (panel.dataset.cnBackdrop === 'true' && event.target === panel) {
                    const r = panel.getBoundingClientRect();
                    if (event.clientX < r.left || event.clientX > r.right ||
                        event.clientY < r.top || event.clientY > r.bottom) panel.close();
                }
            });
        }
        "#,
    );
}
