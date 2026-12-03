// Run with Node 22+ and a Chrome instance using --remote-debugging-port=19222.
import fs from 'node:fs';
const base = process.argv[2] || 'http://127.0.0.1:18083';
const debug = process.argv[3] || 'http://127.0.0.1:19224';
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
 if (message.method === 'Runtime.consoleAPICalled' && message.params.type === 'warning') {
  const warning = message.params.args.map(arg => arg.value).join(' ');
  if (warning.includes('Ignoring "keydown"')) errors.push(warning);
 }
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
for (const slug of ['conctr-loader','calendar','composed-date-picker','composed-input-group','badges-and-shapes','feedback','empty-state','connection-flow','tags','tag-input','time-picker','date-time-picker']) {
 await navigate('/components/'+slug,'main pre');
 await check(slug+' shows consumer usage, collapsed initially', `(()=>{const d=document.querySelector('main details');return !d.open && d.textContent.includes('use conctr_ui_dioxus') && d.textContent.includes('Demo')})()`);
}
await evaluate(`document.querySelector('main button[aria-label="Choose date"]').click()`);await ready('.cn-composed-calendar');
const localDay = await evaluate(`document.querySelector('.cn-composed-calendar [aria-current="date"]').getAttribute('aria-label')`);
await evaluate(`document.querySelector('.cn-composed-calendar button[aria-label="${localDay}"]').click()`);await delay(150);
await evaluate(`var timeInput=document.querySelector('main input[type="time"]');timeInput.value='14:35';timeInput.dispatchEvent(new Event('input',{bubbles:true}))`);await delay(150);
await check('date and time combine into caller value', `document.querySelector('main').textContent.includes('${localDay}') && document.querySelector('main').textContent.includes('14:35') && document.querySelector('main').textContent.includes('(local time)')`);
await navigate('/components/tags','.cn-tag');
await check('kit-sized tags expose six semantic variants', `new Set([...document.querySelectorAll('main .cn-tag')].map(e=>e.dataset.variant)).size===6 && getComputedStyle(document.querySelector('main .cn-tag')).height==='24px' && getComputedStyle(document.querySelector('main .cn-tag')).borderRadius==='6px'`);
await evaluate(`document.querySelector('main button[aria-label="Remove Production"]').click()`);await delay(150);
await check('removable tags update caller state', `!document.querySelector('main button[aria-label="Remove Production"]')`);
await navigate('/components/tag-input','.cn-taginput');
await evaluate(`var tagInput=document.querySelector('.cn-taginput input:not(:disabled)');tagInput.focus();tagInput.value='Finance';tagInput.dispatchEvent(new Event('input',{bubbles:true}))`);await delay(100);
await evaluate(`document.querySelector('.cn-taginput input:not(:disabled)').dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true}))`);await delay(150);
await check('tag input adds with Enter', `document.querySelector('.cn-taginput').textContent.includes('Finance')`);
await check('disabled tag input also disables removal', `[...document.querySelectorAll('.cn-taginput[data-disabled="true"] button')].every(b=>b.disabled)`);
await check('showcase uses a simple scrollable component explorer', `!document.querySelector('.cn-gallery-sidebar') && !document.querySelector('.cn-sidebar-provider') && !!document.querySelector('.cn-component-explorer') && getComputedStyle(document.querySelector('.cn-component-explorer')).overflowY==='auto'`);
await check('showcase has its new name', `document.title==='Conctr Design Kit' && document.querySelector('header').textContent.includes('Conctr Design Kit')`);
await navigate('/components/sidebar','main .cn-sidebar-provider[data-ready]');
await check('desktop trigger straddles the sidebar border', `Math.abs(document.querySelector('main .cn-sidebar-border-trigger').getBoundingClientRect().x + document.querySelector('main .cn-sidebar-border-trigger').offsetWidth / 2 - document.querySelector('main .cn-sidebar-desktop').getBoundingClientRect().right) <= 1`);
await evaluate(`document.querySelector('main .cn-sidebar-border-trigger').click()`);await delay(150);
await check('collapsed rail shows the compact Conctr logo and expand chevron', `document.querySelector('main .cn-sidebar-head > img[alt="Conctr"]').getBoundingClientRect().width===32 && !!document.querySelector('main .cn-sidebar-border-trigger [data-name="ChevronRight"]')`);
await check('border trigger collapses sidebar to icon rail', `document.querySelector('main .cn-sidebar-desktop').getBoundingClientRect().width===56`);
await evaluate(`document.querySelector('main .cn-sidebar-border-trigger').click()`);await delay(150);
await check('expanded sidebar shows the collapse chevron', `!!document.querySelector('main .cn-sidebar-border-trigger [data-name="ChevronLeft"]')`);
await check('border trigger expands sidebar labels', `document.querySelector('main .cn-sidebar-desktop').getBoundingClientRect().width===240`);
await call('Emulation.setDeviceMetricsOverride',{width:390,height:844,deviceScaleFactor:1,mobile:true});
await evaluate(`document.querySelector('main [data-sidebar-trigger]').focus();document.querySelector('main [data-sidebar-trigger]').click()`);await delay(100);
await check('mobile sidebar contains focus', `document.querySelector('main .cn-sidebar-drawer').matches(':modal') && document.querySelector('main .cn-sidebar-drawer').contains(document.activeElement)`);
await call('Input.dispatchKeyEvent',{type:'keyDown',key:'Escape',code:'Escape',windowsVirtualKeyCode:27});await call('Input.dispatchKeyEvent',{type:'keyUp',key:'Escape',code:'Escape',windowsVirtualKeyCode:27});await delay(100);
await check('mobile sidebar Escape restores main trigger focus', `!document.querySelector('main .cn-sidebar-drawer').open && document.activeElement.matches('section [data-sidebar-trigger]')`);
await call('Emulation.setDeviceMetricsOverride',{width:1280,height:1000,deviceScaleFactor:1,mobile:false});
await navigate('/components/button','main pre');
await check('button demo includes ghost and icon usage without ButtonAction', `!!document.querySelector('main button[aria-label="More options"]') && document.querySelector('main pre').textContent.includes('ButtonVariant::Ghost') && !document.querySelector('main').textContent.includes('ButtonAction') && document.querySelector('main button[aria-label="Add connection"]').getBoundingClientRect().width===40`);
await navigate('/components/command','.cn-command');
await check('command palette matches kit frame and keyboard hints', `(()=>{const e=document.querySelector('.cn-command');const s=getComputedStyle(e);return s.borderRadius==='20px' && s.boxShadow!=='none' && e.querySelectorAll('kbd').length>=5 && e.querySelector('input').placeholder==='Search or run a command'})()`);
await evaluate(`var commandInput=document.querySelector('.cn-command input');commandInput.value='Warehouse';commandInput.dispatchEvent(new Event('input',{bubbles:true}))`);await delay(200);
await check('command filters connection results', `[...document.querySelector('.cn-command').querySelectorAll('[data-name="CommandItemLink"]')].filter(e=>getComputedStyle(e).display!=='none').length===1`);
await call('Page.captureScreenshot',{format:'png'}).then(r=>fs.writeFileSync('/tmp/conctr-command-fixed.png',Buffer.from(r.data,'base64')));
await navigate('/components/drawer','.cn-drawer-root');
await check('drawer examples contain no separate Dialog demo', `document.querySelectorAll('main .cn-drawer-root').length===2 && !document.querySelector('main [data-name="Dialog"]') && !document.querySelector('main').textContent.includes('DemoDrawerDialog')`);
await evaluate(`document.querySelector('main [data-name="DrawerTrigger"]').click()`);await delay(100);
await check('primary drawer opens as modal', `!!document.querySelector('main .cn-drawer-surface:modal')`);
await evaluate(`document.querySelector('main .cn-drawer-surface[open] [data-name="DrawerClose"]').click()`);await delay(100);
await check('primary close button dismisses drawer', `!document.querySelector('main .cn-drawer-surface[open]')`);
await evaluate(`document.querySelectorAll('main [data-name="DrawerTrigger"]')[1].click()`);await delay(100);
await evaluate(`document.querySelector('main .cn-drawer-surface[open] .cn-drawer-icon-close').click()`);await delay(100);
await check('last drawer close icon dismisses drawer', `!document.querySelector('main .cn-drawer-surface[open]')`);
await navigate('/components/toast','.cn-toast-buttons');
await call('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 1, y: 1});
await evaluate(`var successButton=[...document.querySelectorAll('.cn-toast-buttons button')].find(b=>b.textContent.includes('Show success'));successButton.click();successButton.click();successButton.click()`);await delay(200);
await check('repeated toast clicks stack three notifications', `document.querySelectorAll('.cn-toast-stack-item').length===3 && document.querySelectorAll('.cn-toast-stack').length===1`);
await evaluate(`[...document.querySelectorAll('.cn-toast-buttons button')].find(b=>b.textContent.includes('Show error')).click()`);await delay(100);
await check('different triggers share the notification stack', `document.querySelectorAll('.cn-toast-stack-item').length===4`);
await evaluate(`document.querySelector('.cn-toast-stack-item .cn-toast-close').click()`);await delay(100);
await check('closing one toast preserves other notifications', `document.querySelectorAll('.cn-toast-stack-item').length===3 && !document.querySelector('.cn-toast-stack').textContent.includes('Stock sync failed')`);
await check('toasts overlap inside a single-card viewport', `(() => {
  const stack = document.querySelector('.cn-toast-stack');
  const [front, middle, back] = [...stack.children].map(item => item.getBoundingClientRect());
  return stack.offsetHeight === Math.round(front.height) && back.top < middle.top &&
    middle.top < front.top && back.bottom > front.top;
})()`);
await call('Page.captureScreenshot',{format:'png'}).then(r=>fs.writeFileSync('/tmp/conctr-toasts-stacked.png',Buffer.from(r.data,'base64')));
const toastCenter = await evaluate(`(() => {
  const rect = document.querySelector('.cn-toast-stack-item').getBoundingClientRect();
  return {x: rect.x + rect.width / 2, y: rect.y + rect.height / 2};
})()`);
await call('Input.dispatchMouseEvent', {type: 'mouseMoved', ...toastCenter});
await check('hover expands the stack and pauses every countdown', `(() => {
  const cards = [...document.querySelectorAll('.cn-toast-stack-item')];
  return cards.every((card, i) => getComputedStyle(card.lastElementChild).animationPlayState === 'paused' &&
    (i === 0 || card.getBoundingClientRect().bottom < cards[i - 1].getBoundingClientRect().top));
})()`);
await check('expanded toasts have transparent gaps and scrollbar track', `(() => {
  const stack = document.querySelector('.cn-toast-stack');
  const viewport = getComputedStyle(stack);
  return viewport.backgroundColor === 'rgba(0, 0, 0, 0)' &&
    viewport.scrollbarColor.endsWith('rgba(0, 0, 0, 0)') &&
    [...stack.children].every(card => getComputedStyle(card).boxShadow === 'none');
})()`);
const olderClose = await evaluate(`(() => {
  const rect = document.querySelector('.cn-toast-stack-item:nth-child(2) .cn-toast-close').getBoundingClientRect();
  return {x: rect.x + rect.width / 2, y: rect.y + rect.height / 2};
})()`);
await call('Input.dispatchMouseEvent', {type: 'mouseMoved', ...olderClose});
await call('Input.dispatchMouseEvent', {type: 'mousePressed', button: 'left', clickCount: 1, ...olderClose});
await call('Input.dispatchMouseEvent', {type: 'mouseReleased', button: 'left', clickCount: 1, ...olderClose});
await delay(100);
await check('an older toast can be dismissed with its close button', `document.querySelectorAll('.cn-toast-stack-item').length === 2`);
await call('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 1, y: 1});
await evaluate(`document.querySelector('[aria-label="Switch to dark theme"]').click()`);await delay(100);
await check('sidebar and notifications support dark palette', `getComputedStyle(document.querySelector('.cn-body')).getPropertyValue('--cn-bg').trim().toUpperCase()==='#0B1020' && getComputedStyle(document.querySelector('.cn-toast-message')).backgroundColor!=='rgb(255, 255, 255)'`);
await call('Emulation.setDeviceMetricsOverride',{width:390,height:844,deviceScaleFactor:1,mobile:false});await delay(100);
await check('toast stack stays inside mobile viewport', `document.documentElement.scrollWidth<=390 && document.querySelector('.cn-toast-stack').getBoundingClientRect().right<=390`);
await call('Emulation.setDeviceMetricsOverride',{width:1440,height:1100,deviceScaleFactor:1,mobile:false});
await navigate('/components/calendar','.cn-calendar-day[aria-current="date"]');
await check('calendar opens on the local month and marks today', `(()=>{const d=new Date(), c=document.querySelector('.cn-composed-calendar');return +c.querySelector('[aria-label="Select month"]').value===d.getMonth()+1 && +c.querySelector('[aria-label="Select year"]').value===d.getFullYear() && +c.querySelector('[aria-current="date"]').textContent===d.getDate()})()`);
await evaluate(`var days=document.querySelectorAll('.cn-composed-calendar')[1].querySelectorAll('.cn-calendar-day[data-outside="false"]');days[5].click()`);await delay(150);
await evaluate(`days[1].click()`);await delay(150);
await check('range selection includes dates between reversed endpoints', `document.querySelectorAll('.cn-calendar-day[data-in-range="true"]').length===3`);
await navigate('/components/command','#command__trigger__documentation-search');
await evaluate(`document.querySelector('#command__trigger__documentation-search').click()`);
await ready('#documentation-search[data-state="open"]');
await evaluate(`var search=document.querySelector('#documentation-search input');search.value='calendar';search.dispatchEvent(new Event('input',{bubbles:true}))`);
await check('documentation search filters to the calendar page', `[...document.querySelectorAll('#documentation-results a')].filter(a=>a.offsetWidth).map(a=>a.pathname).join()==='/components/calendar'`);
await navigate('/components/dialog','.cn-dialog-md');
await check('dialog widths increase with the selected size', `['sm','md','lg','xl'].map(s=>document.querySelector('.cn-dialog-'+s).offsetWidth).every((w,i,a)=>w<innerWidth && (!i||w>a[i-1]))`);
await navigate('/components/input-prompt','.cn-input-prompt textarea');
await check('prompt uses available width and multiline height', `(()=>{const t=document.querySelector('.cn-input-prompt textarea');return t.offsetHeight>=100 && t.offsetWidth>=t.parentElement.clientWidth-4})()`);
await navigate('/components/command','#command__trigger__documentation-search');
await evaluate(`document.querySelector('#command__trigger__documentation-search').click()`);
await ready('.cn-command-layer:popover-open');
await check('command dialog is topmost with one frame', `(()=>{const p=document.querySelector('#documentation-search'),inner=p.querySelector('.cn-command'),r=p.getBoundingClientRect();return p.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2)) && getComputedStyle(inner).borderTopWidth==='0px' && getComputedStyle(inner).boxShadow==='none'})()`);
await call('Input.dispatchKeyEvent',{type:'keyDown',key:'Escape',windowsVirtualKeyCode:27});
await navigate('/components/sheet','[data-name="SheetTrigger"]');
await evaluate(`document.querySelector('[data-name="SheetTrigger"]').click()`);
await ready('.cn-demo-sheet[data-state="open"]');
await check('sheet shows sample execution details', `document.querySelectorAll('.cn-demo-sheet .cn-overlay-timeline li').length===3`);
await navigate('/components/popover','[data-name="PopoverTrigger"]');
await evaluate(`document.querySelector('[data-name="PopoverTrigger"]').click()`);
await ready('.cn-schedule-popover[data-state="open"]');
await check('popover shows the sample schedule', `document.querySelector('.cn-schedule-popover .cn-overlay-details').textContent.includes('Every 30 minutes')`);
await navigate('/components/alert-dialog','.cn-demo-alert');
await evaluate(`document.querySelector('main [data-dialog-trigger]').click()`);
await ready('.cn-demo-alert[data-state="open"]');
await delay(250);
await check('alert actions have matching dimensions', `(()=>{const [a,b]=document.querySelectorAll('.cn-overlay-actions button');const x=a.getBoundingClientRect(),y=b.getBoundingClientRect();return x.height>=40 && x.height===y.height && Math.abs(x.width-y.width)<1})()`);
await evaluate(`[...document.querySelectorAll('.cn-overlay-actions button')].find(b=>b.textContent==='Pause sync').click()`);
await delay(250);
await check('confirming the alert updates the sample status', `!document.querySelector('.cn-demo-alert[data-state="open"]') && document.querySelector('main [role=status]').textContent.includes('Sync paused')`);
await navigate('/components/data-grid','.cn-sheet-scroll[role="grid"]');
const summaryCenter = await evaluate(`(()=>{const button=document.querySelector('.cn-summary-trigger');button.scrollIntoView({block:'center'});const r=button.getBoundingClientRect();return {x:r.left+r.width/2,y:r.top+r.height/2}})()`);
await call('Input.dispatchMouseEvent',{type:'mouseMoved',...summaryCenter});
await check('summary button shares the row hover fill', `(()=>{const button=document.querySelector('.cn-summary-trigger'),cell=button.closest('[role="gridcell"]'),row=cell.parentElement;return button.matches(':hover') && getComputedStyle(button).backgroundColor==='rgba(0, 0, 0, 0)' && getComputedStyle(cell).backgroundColor===getComputedStyle(row.firstElementChild).backgroundColor})()`);
await check('spreadsheet heading leaves row 1 fully visible', `(()=>{const first=document.querySelector('.cn-sheet-group');const headers=document.querySelectorAll('.cn-sheet-heading [role="columnheader"]');const bounds=first.getBoundingClientRect();return first.firstElementChild.textContent==='1' && [...headers].every(h=>h.getBoundingClientRect().bottom<=bounds.top+0.5)})()`);
const sheetKey = async (key, code) => {
 await call('Input.dispatchKeyEvent',{type:'keyDown',key,windowsVirtualKeyCode:code});
 await call('Input.dispatchKeyEvent',{type:'keyUp',key,windowsVirtualKeyCode:code});
 await delay(80);
};
await evaluate(`document.getElementById('order-cell-0-2').focus()`);
await sheetKey('F2',113);
await check('edit uses a single compact cell frame', `(()=>{const input=document.activeElement,style=getComputedStyle(input),cell=input.closest('[role="gridcell"]');return !input.readOnly && style.borderLeftWidth==='0px' && style.boxShadow==='none' && style.outlineStyle==='none' && cell.offsetHeight===28 && getComputedStyle(cell).outlineWidth==='2px'})()`);
await evaluate(`const input=document.activeElement;input.select()`);
await call('Input.insertText',{text:'13'});
await sheetKey('Enter',13);
await check('Enter commits and moves down', `document.activeElement.id==='order-cell-1-2' && document.querySelector('.cn-sheet-total span:last-child').textContent==='12979.00'`);
await sheetKey('ArrowRight',39);
await check('arrow navigation updates the formula bar', `document.querySelector('.cn-sheet-formula code').textContent==='D3'`);
await sheetKey('7',55);
await check('typing begins replacement', `!document.activeElement.readOnly && document.activeElement.value==='7'`);
await sheetKey('Escape',27);
await check('Escape restores the original price', `document.activeElement.readOnly && document.activeElement.value==='120.00'`);
await sheetKey('F2',113);
const spreadsheetFrame = await evaluate(`(()=>{const cell=document.activeElement.closest('[role="gridcell"]'),style=getComputedStyle(cell);return [style.outlineWidth,style.outlineColor,style.outlineOffset,style.backgroundColor]})()`);
await sheetKey('Escape',27);
const readSummaryLeft = await evaluate(`document.querySelector('.cn-summary-trigger > span').getBoundingClientRect().left`);
await evaluate(`document.querySelector('.cn-summary-trigger').click()`);await ready('.cn-summary-edit');
await check('backlog edit matches the spreadsheet cell frame', `(()=>{const editor=document.querySelector('.cn-summary-edit'),cell=editor.closest('[role="gridcell"]'),style=getComputedStyle(editor),frame=getComputedStyle(cell);return editor.isContentEditable && cell.offsetHeight===40 && style.outlineStyle==='none' && style.boxShadow==='none' && style.borderLeftWidth==='0px' && style.backgroundColor==='rgba(0, 0, 0, 0)' && parseFloat(style.paddingInlineStart)>=8 && Math.abs(editor.getBoundingClientRect().left + parseFloat(style.paddingLeft) - ${readSummaryLeft})<1 && JSON.stringify([frame.outlineWidth,frame.outlineColor,frame.outlineOffset,frame.backgroundColor])===JSON.stringify(${JSON.stringify(spreadsheetFrame)})})()`);
await evaluate(`getSelection().selectAllChildren(document.querySelector('.cn-summary-edit'))`);
await call('Input.insertText',{text:'Discard this draft'});
await sheetKey('Escape',27);
await check('Escape restores the backlog summary', `!document.querySelector('.cn-summary-edit') && document.querySelector('.cn-summary-trigger > span').textContent==='Map incoming order fields'`);
await call('Emulation.setDeviceMetricsOverride',{width:390,height:844,deviceScaleFactor:1,mobile:false});
await evaluate(`document.querySelector('.cn-sheet-scroll').scrollLeft=300`);await delay(100);
await check('sheet scrolls locally with aligned headings and frozen item names', `(()=>{const s=document.querySelector('.cn-sheet-scroll'),h=s.querySelector('.cn-sheet-heading').children,r=s.querySelector('.cn-sheet-group + [role=row]').children;return s.scrollLeft>0 && document.documentElement.scrollWidth<=innerWidth && h[1].getBoundingClientRect().left>=s.getBoundingClientRect().left && [...h].every((e,i)=>Math.abs(e.getBoundingClientRect().left-r[i].getBoundingClientRect().left)<1 && e.scrollWidth<=e.clientWidth+1)})()`);
await call('Emulation.setDeviceMetricsOverride',{width:1280,height:1000,deviceScaleFactor:1,mobile:false});
await evaluate(`document.querySelector('a[href="/components/direction-provider"]').click()`);await ready('[data-slot="direction-provider"]');
await evaluate(`document.querySelector('main select').focus()`);
await call('Input.dispatchKeyEvent',{type:'keyDown',key:'ArrowDown',windowsVirtualKeyCode:40});
await check('direction changes with a real keyboard event', `document.querySelector('[data-slot="direction-provider"]').dir==='rtl'`);
if(errors.length)throw Error(JSON.stringify(errors));
console.log(JSON.stringify({checks:checks.length,errors}));ws.close();
