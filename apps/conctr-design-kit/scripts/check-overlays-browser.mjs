// Run against a served design kit with Node 22+ and a dedicated Chrome instance.
const base = process.argv[2] || 'http://127.0.0.1:18083';
const debug = process.argv[3] || 'http://127.0.0.1:19224';
const targets = await (await fetch(`${debug}/json`)).json();
const ws = new WebSocket(targets.find(t => t.type === 'page').webSocketDebuggerUrl);
await new Promise(resolve => { ws.onopen = resolve; });
let sequence = 0;
const pending = new Map();
const errors = [];
ws.onmessage = ({data}) => {
 const message = JSON.parse(data);
 if (message.method === 'Runtime.consoleAPICalled' && message.params.type === 'warning') {
  const warning = message.params.args.map(arg => arg.value).join(' ');
  if (warning.includes('Ignoring "keydown"')) errors.push(warning);
 }
 if (message.method === 'Runtime.consoleAPICalled' && message.params.type === 'error') {
  const error = message.params.args.map(arg => arg.value ?? arg.description).join(' ');
  if (error.includes('panicked at') || error.includes('ValueDroppedError')) errors.push(error);
 }
 if (message.method === 'Runtime.exceptionThrown') {
  const { exception, text } = message.params.exceptionDetails;
  errors.push(exception?.description ?? text);
 }
 if (message.id) { pending.get(message.id)?.(message); pending.delete(message.id); }
};
async function call(method, params = {}) {
 const id = ++sequence;
 const result = new Promise(resolve => pending.set(id, resolve));
 ws.send(JSON.stringify({id, method, params}));
 const message = await result;
 if (message.error) throw Error(JSON.stringify(message.error));
 return message.result;
}
async function evaluate(expression) {
 const result = await call('Runtime.evaluate', {expression, returnByValue: true, awaitPromise: true});
 if (result.exceptionDetails) throw Error(JSON.stringify(result.exceptionDetails));
 return result.result.value;
}
const delay = ms => new Promise(resolve => setTimeout(resolve, ms));
async function ready(selector, attempts = 120) {
 for (let i = 0; i < attempts; i++) {
  await delay(500);
  if (await evaluate(`!!document.querySelector(${JSON.stringify(selector)})`)) return;
 }
 throw Error(`Timed out waiting for ${selector}: ${errors.join("\n")}`);
}
const checks = [];
async function check(name, expression) {
 if (!await evaluate(expression)) throw Error(`Failed: ${name}`);
 checks.push(name); console.log(`PASS ${name}`);
}
async function navigate(path, selector) {
 if (errors.length) throw Error(JSON.stringify(errors));
 await call('Page.navigate', {url: base + path});
 await ready(selector);
 await ready('.cn-sidebar-provider[data-ready]', 20);
 await delay(500);
}
await call('Page.enable'); await call('Runtime.enable');
await call('Emulation.setFocusEmulationEnabled',{enabled:true});
await call('Emulation.setDeviceMetricsOverride',{width:1280,height:1000,deviceScaleFactor:1,mobile:false});
const sheetKey = async (key, code) => {
 await call('Input.dispatchKeyEvent',{type:'keyDown',key,windowsVirtualKeyCode:code});
 await call('Input.dispatchKeyEvent',{type:'keyUp',key,windowsVirtualKeyCode:code});
 await delay(100);
};
await navigate('/components/visual-field-mapping','[data-read-only="true"]');
await evaluate(`window.galleryBefore = document.querySelector('.cn-component-explorer').getBoundingClientRect().toJSON();
 document.querySelector('[data-read-only="true"]').scrollIntoView({block:'start'});`);
await check('the example pane scrolls while navigation fills the viewport', `(() => {
 const main = document.querySelector('.cn-gallery-main');
 const sidebar = document.querySelector('.cn-component-explorer').getBoundingClientRect();
 return main.scrollTop > 0 && window.scrollY === 0 &&
  Math.abs(sidebar.top - window.galleryBefore.top) < 1 &&
  Math.abs(sidebar.bottom - innerHeight) < 1;
})()`);
await check('read-only mapping has a mode label and no editing handles', `(() => {
 const mapper = document.querySelector('[data-read-only="true"]');
 return mapper.textContent.includes('Read only') && !mapper.querySelector('[data-drag-handle], [data-link-port]');
})()`);
await evaluate(`document.querySelector('.cn-sidebar-desktop a[href="/components/button-action"]').click()`);
await ready('[data-component="button-action"]', 12);
await check('a new example starts at the top', `document.querySelector('.cn-gallery-main').scrollTop === 0`);

const holdButton = '[data-component="button-action"] button';
const hold = await evaluate(`(() => {
 const b = document.querySelector('${holdButton}');
 const r = b.getBoundingClientRect();
 return { x: r.left + r.width / 2, y: r.top + r.height / 2 };
})()`);
await call('Input.dispatchMouseEvent',{type:'mousePressed',button:'left',buttons:1,clickCount:1,...hold});
await delay(250);
await check('holding advances confirmation progress', `parseFloat(document.querySelector('${holdButton} span[style]').style.width) > 0`);
await call('Input.dispatchMouseEvent',{type:'mouseReleased',button:'left',buttons:0,clickCount:1,...hold});
await delay(400);
await check('releasing early resets confirmation progress', `parseFloat(document.querySelector('${holdButton} span[style]').style.width) === 0`);
await call('Input.dispatchMouseEvent',{type:'mousePressed',button:'left',buttons:1,clickCount:1,...hold});
await delay(250);

await evaluate(`document.querySelector('.cn-sidebar-desktop a[href="/components/alert-dialog"]').click()`);
await ready('.cn-demo-alert');
await call('Input.dispatchMouseEvent',{type:'mouseReleased',button:'left',buttons:0,clickCount:1,...hold});
await delay(2200);
await check('navigation cancels an active press-and-hold timer', `!!document.querySelector('.cn-demo-alert')`);

await evaluate(`document.querySelector('main [data-dialog-trigger]').focus();
 document.activeElement.click();`);
await ready('dialog.cn-demo-alert[open]');
await check('alert opens a labelled native modal focused on Cancel', `(() => {
 const alert = document.querySelector('dialog.cn-demo-alert[open]');
 return alert.matches(':modal') && alert.getAttribute('role') === 'alertdialog' &&
  !!alert.getAttribute('aria-labelledby') && document.activeElement.textContent.trim() === 'Cancel';
})()`);
await sheetKey('Escape',27);
await check('Escape restores alert trigger focus', `document.activeElement.hasAttribute('data-dialog-trigger')`);

await navigate('/components/sheet','[data-sheet-trigger][aria-controls]');
await evaluate(`document.querySelector('[data-sheet-trigger]').focus();document.activeElement.click()`);
await ready('dialog.cn-demo-sheet[open]');
await check('sheet contains focus and has a title association', `(() => {
 const panel = document.querySelector('dialog.cn-demo-sheet[open]');
 return panel.matches(':modal') && panel.contains(document.activeElement) && !!panel.getAttribute('aria-labelledby');
})()`);
await sheetKey('Escape',27);
await check('Escape restores sheet trigger focus', `document.activeElement.hasAttribute('data-sheet-trigger')`);

await navigate('/components/drawer','[data-name="DrawerTrigger"]');
await evaluate(`document.querySelector('main [data-name="DrawerTrigger"]').focus();document.activeElement.click()`);
await ready('main dialog.cn-demo-delivery[open]');
await check('delivery drawer is a named native modal', `document.querySelector('main dialog.cn-demo-delivery[open]').getAttribute('aria-label') === 'Webhook delivery'`);
await sheetKey('Escape',27);
await check('Escape restores drawer trigger focus', `document.activeElement.dataset.name === 'DrawerTrigger'`);
await navigate('/components/popover','[data-name="PopoverTrigger"]');
for (const viewport of [{width:1280,height:900,mobile:false},{width:320,height:600,mobile:true}]) {
 await call('Emulation.setDeviceMetricsOverride',{...viewport,deviceScaleFactor:1});
 await call('Emulation.setEmulatedMedia',{features:[{name:'prefers-reduced-motion',value:'reduce'}]});
 await evaluate(`document.querySelector('main [data-name="PopoverTrigger"]').focus();document.activeElement.click()`);
 await ready('.cn-schedule-popover[data-state="open"]:focus', 12);
 await check('schedule popover stays in bounds and has a name at '+viewport.width, `(() => {
  const panel = document.querySelector('.cn-schedule-popover');
  const r = panel.getBoundingClientRect();
  return r.width > 0 && r.top >= 0 && r.left >= 0 && r.right <= innerWidth &&
   r.bottom <= innerHeight && !!panel.getAttribute('aria-labelledby') && panel.contains(document.activeElement);
 })()`);
 await sheetKey('Escape',27);
 await check('Escape restores schedule trigger focus', `document.activeElement.dataset.name === 'PopoverTrigger'`);
}

await navigate('/components/sheet','[data-sheet-trigger][aria-controls]');
await evaluate(`document.querySelector('[aria-label="Switch to dark theme"]').click();
 document.querySelector('main [data-sheet-trigger]').click();`);
await ready('dialog.cn-demo-sheet[open]', 12);
await check('run details sheet fits a 320 px viewport in dark mode', `(() => {
 const sheet = document.querySelector('dialog.cn-demo-sheet');
 const r = sheet.getBoundingClientRect();
 return r.width > 0 && r.height > 0 && r.left >= 0 && r.right <= innerWidth &&
  r.bottom <= innerHeight && getComputedStyle(sheet).color === 'rgb(238, 240, 247)' &&
  sheet.querySelectorAll('.cn-overlay-timeline li').length === 3;
})()`);
if(errors.length)throw Error(JSON.stringify(errors));
console.log(JSON.stringify({checks:checks.length,errors}));ws.close();
