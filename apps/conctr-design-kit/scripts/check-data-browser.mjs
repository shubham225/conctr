// Run with Node 22+ and a Chrome instance using --remote-debugging-port=19222.
import fs from 'node:fs';
const base = process.argv[2] || 'http://127.0.0.1:18082';
const debug = process.argv[3] || 'http://127.0.0.1:19223';
const targets = await (await fetch(`${debug}/json`)).json();
const ws = new WebSocket(targets.find(t => t.type === 'page').webSocketDebuggerUrl);
await new Promise(resolve => { ws.onopen = resolve; });
let sequence = 0;
const pending = new Map();
const errors = [];
let heldFontRequests = 0;
ws.onmessage = ({data}) => {
 const message = JSON.parse(data);
 // Hold the old CLI template's external font request to reproduce offline startup.
 if (message.method === 'Fetch.requestPaused') heldFontRequests++;
 if (message.method === 'Runtime.exceptionThrown') errors.push(message.params.exceptionDetails.text);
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
 throw Error(`Timed out waiting for ${selector}`);
}
const checks = [];
const upstreamIssues = [];
async function check(name, expression) {
 if (!await evaluate(expression)) throw Error(`Failed: ${name}`);
 checks.push(name); console.log(`PASS ${name}`);
}
async function navigate(path, selector) {
 errors.length = 0;
 await call('Page.navigate', {url: base + path});
 await ready(selector);
 await ready('nav a[data-dioxus-id]');
 await delay(500);
}
await call('Page.enable'); await call('Runtime.enable');
await call('Emulation.setFocusEmulationEnabled',{enabled:true});
await call('Emulation.setDeviceMetricsOverride',{width:1280,height:1000,deviceScaleFactor:1,mobile:false});
await navigate('/components/table','.cn-data-panel table');
await check('table has work item identity and status hierarchy', `document.querySelectorAll('.cn-data-panel tbody tr').length===8 && document.querySelectorAll('.cn-issue-key').length===8`);
await check('table has a single integrated frame', `!document.querySelector('.cn-data-panel').parentElement.classList.contains('border') && getComputedStyle(document.querySelector('.cn-data-panel')).borderRadius==='14px'`);
await navigate('/components/data-table','.cn-data-panel table');
async function chooseFacet(label, option) {
 const trigger = `[...document.querySelectorAll('.cn-data-filter')].find(b=>b.textContent.startsWith(${JSON.stringify(label)}))`;
 await evaluate(`(${trigger}).click()`);
 await ready('[data-name="SelectContent"][data-state="open"]');
 await evaluate(`[...document.querySelectorAll('[data-state="open"] [data-name="SelectOption"]')].find(o=>o.firstChild.textContent.trim()===${JSON.stringify(option)}).click()`);
 await delay(150);
}
await chooseFacet('Filter by status', 'In progress');
await check('status filter narrows rows', `document.querySelectorAll('.cn-data-panel tbody tr').length===3 && document.querySelector('.cn-data-filter').textContent.includes('In progress')`);
await chooseFacet('Filter by type', 'Bug');
await check('status and type facets intersect', `document.querySelectorAll('.cn-data-panel tbody tr').length===1 && document.querySelector('.cn-issue-summary').textContent==='Fix duplicate delivery receipts'`);
await chooseFacet('Filter by type', 'All types');
await evaluate(`document.querySelector('button[aria-label="Select all visible work items"]').click()`);await delay(150);
await check('select all applies to visible rows', `document.querySelectorAll('.cn-data-panel tr[data-state="selected"]').length===3 && document.querySelector('.cn-data-footer').textContent.includes('3 selected')`);
await evaluate(`document.querySelector('.cn-data-sort').click()`);await delay(150);
await check('summary sort changes order', `document.querySelector('.cn-data-panel tbody .cn-issue-summary').textContent==='Map incoming order fields'`);
await evaluate(`var input=document.querySelector('#backlog-search');input.value='no matching issue';input.dispatchEvent(new Event('input',{bubbles:true}))`);await delay(150);
await check('search has useful empty state', `document.querySelectorAll('.cn-data-panel tbody tr').length===0 && document.querySelector('.cn-data-empty').textContent.includes('No work items found')`);
await evaluate(`[...document.querySelectorAll('.cn-data-toolbar button')].find(b=>b.textContent==='Clear filters').click()`);await delay(150);
await check('clearing filters restores the first page', `document.querySelectorAll('.cn-data-panel tbody tr').length===5 && document.querySelector('.cn-data-pager').textContent.includes('Page 1 of 2')`);
await evaluate(`[...document.querySelectorAll('.cn-data-pager button')].find(b=>b.textContent==='Next').click()`);await delay(150);
await check('second page contains the remaining work items', `document.querySelectorAll('.cn-data-panel tbody tr').length===3`);
await chooseFacet('Filter by status', 'Done');
await check('status dropdown reopens after clearing filters', `document.querySelectorAll('.cn-data-panel tbody tr').length===2`);
await evaluate(`document.querySelector('button[aria-label="Switch to dark theme"]').click()`);await delay(300);
await check('table and facet use dark surfaces', `getComputedStyle(document.querySelector('.cn-data-panel')).backgroundColor==='rgb(18, 25, 51)' && getComputedStyle(document.querySelector('.cn-data-filter')).backgroundColor==='rgb(11, 16, 32)'`);
await evaluate(`document.querySelector('button[aria-label="Switch to light theme"]').click()`);await delay(150);
await call('Page.captureScreenshot',{format:'png'}).then(shot=>fs.writeFileSync('/tmp/conctr-premium-table.png',Buffer.from(shot.data,'base64')));
await navigate('/components/data-grid','[data-name="DataGrid"]');
await check('backlog grid has semantic rows and readable spacing', `document.querySelectorAll('.cn-backlog-row').length===9 && document.querySelector('[role="gridcell"]').getBoundingClientRect().height===40`);
await evaluate(`document.querySelector('button[aria-label="Edit summary for INT-218"]').click()`);await delay(100);
await check('summary enters focused edit mode', `document.activeElement.getAttribute('aria-label')==='Summary for INT-218'`);
await check('summary edits inside the existing padded cell', `(()=>{const editor=document.activeElement,cell=editor.closest('[role="gridcell"]'),style=getComputedStyle(editor);return editor.isContentEditable && !cell.querySelector('input') && style.borderLeftWidth==='0px' && style.boxShadow==='none' && parseFloat(style.paddingInlineStart)>=8})()`);
await evaluate(`getSelection().selectAllChildren(document.activeElement)`);
await call('Input.insertText',{text:'Update order field mappings'});
await call('Input.dispatchKeyEvent',{type:'keyDown',key:'Enter',windowsVirtualKeyCode:13});
await call('Input.dispatchKeyEvent',{type:'keyUp',key:'Enter',windowsVirtualKeyCode:13});await delay(150);
await check('grid retains edited summary and reports change', `document.querySelector('.cn-data-panel').textContent.includes('Update order field mappings') && document.querySelector('.cn-data-footer').textContent.includes('1 edited')`);
await evaluate(`[...document.querySelectorAll('.cn-data-panel button')].find(b=>b.textContent.includes('Reset changes')).click()`);await delay(150);
await check('reset restores original summary', `document.querySelector('.cn-data-footer').textContent.includes('No changes') && document.querySelector('.cn-data-panel').textContent.includes('Map incoming order fields')`);
await chooseFacet('Filter by status', 'Done');
await check('completed items retain row semantics', `document.querySelector('[data-name="DataGrid"]').getAttribute('aria-rowcount')==='3' && document.querySelectorAll('.cn-backlog-row').length===3 && document.querySelector('.cn-summary-trigger > span').textContent==='Rotate sandbox credentials'`);
await call('Page.captureScreenshot',{format:'png'}).then(shot=>fs.writeFileSync('/tmp/conctr-premium-grid.png',Buffer.from(shot.data,'base64')));
await call('Emulation.setDeviceMetricsOverride',{width:390,height:844,deviceScaleFactor:1,mobile:false});await delay(100);
await check('backlog grid scrolls inside mobile frame', `document.documentElement.scrollWidth<=390 && document.querySelector('[data-name="DataGrid"]').scrollWidth>document.querySelector('[data-name="DataGrid"]').clientWidth`);
await call('Emulation.setDeviceMetricsOverride',{width:1280,height:1000,deviceScaleFactor:1,mobile:false});
await navigate('/components/toast','.cn-toast-demo');
await check('toast controls and previews have distinct sections', `!!document.querySelector('section[aria-label="Notification controls"]') && document.querySelectorAll('section[aria-label="Message previews"] .cn-toast-message').length===3`);
await evaluate(`[...document.querySelectorAll('.cn-toast-buttons button')].find(b=>b.textContent.includes('Show success feedback')).click()`);await delay(150);
await check('live toast keeps copy and dismissal inside one card', `!!document.querySelector('.cn-toast-region .cn-toast-message .cn-toast-close') && document.querySelector('.cn-toast-region').textContent.includes('Connection created')`);
await check('toast copy has no nested colored card', `getComputedStyle(document.querySelector('.cn-toast-region [role="alert"]')).backgroundColor==='rgba(0, 0, 0, 0)' && getComputedStyle(document.querySelector('.cn-toast-region [role="alert"]')).padding==='0px'`);
await call('Page.captureScreenshot',{format:'png'}).then(shot=>fs.writeFileSync('/tmp/conctr-premium-toast.png',Buffer.from(shot.data,'base64')));
await evaluate(`document.querySelector('.cn-toast-close').click()`);await delay(100);
await check('live toast dismisses', `!document.querySelector('.cn-toast-region')`);
await evaluate(`document.querySelector('button[aria-label="Switch to dark theme"]').click()`);await delay(100);
await check('toast and preview follow dark palette', `getComputedStyle(document.querySelector('.cn-body')).getPropertyValue('--cn-surface').trim().toUpperCase()==='#121933' && getComputedStyle(document.querySelector('.cn-toast-message')).backgroundColor!=='rgb(255, 255, 255)'`);
await call('Page.captureScreenshot',{format:'png'}).then(shot=>fs.writeFileSync('/tmp/conctr-premium-toast-dark.png',Buffer.from(shot.data,'base64')));
await call('Emulation.setDeviceMetricsOverride',{width:390,height:844,deviceScaleFactor:1,mobile:false});await delay(100);
await check('toast demo fits mobile viewport', `document.documentElement.scrollWidth<=390`);
if(errors.length)throw Error(JSON.stringify(errors));
console.log(JSON.stringify({checks:checks.length,errors}));ws.close();
