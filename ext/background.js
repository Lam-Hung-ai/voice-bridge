// Định tuyến giữa daemon (WebSocket nội bộ) và tab. Công thức lưu theo hostname.
const PORT = 8766, version = chrome.runtime.getManifest().version;
const tabs = new Map();    // host -> port
const infos = new Map();   // host -> tình trạng trang gần nhất, gửi lại khi daemon khởi động lại
const recipes = chrome.storage.local.get(null); // nạp một lần: tra kho lúc bắt đầu lượt vừa chậm vừa làm lệnh sau vượt lên trước
let ws, wait = 500;
const send = o => ws?.readyState === 1 && ws.send(JSON.stringify(o));

// Cài từ Store thì phải bấm đồng ý ở welcome.html rồi mới có gì đi qua đây. Nạp tay để phát triển thì không hỏi.
const CONSENT = 1; // tăng khi đổi cách dùng dữ liệu, để hỏi lại. Giống trong welcome.js
let consent = false;
const consentKnown = Promise.all([chrome.management.getSelf(), recipes]).then(([self, saved]) => { consent = self.installType === 'development' || saved.consent === CONSENT; }).catch(console.error); // không biết chắc thì coi như chưa đồng ý
chrome.storage.onChanged.addListener(async changed => { if (!changed.consent) return; await consentKnown; consent = changed.consent.newValue === CONSENT; await hello(); });
chrome.runtime.onInstalled.addListener(async ({ reason }) => { await consentKnown; if (!consent && reason !== 'chrome_update') await chrome.runtime.openOptionsPage(); });

const hello = async () => { await consentKnown; send({ type: 'tabs', hosts: [...tabs.keys()], version, protocol: 1, consent }); if (consent) infos.forEach(send); };

function connect() {
  if (ws && ws.readyState < 2) return;
  ws = new WebSocket(`ws://127.0.0.1:${PORT}`);
  ws.onopen = () => { wait = 500; hello().catch(console.error); };
  ws.onclose = () => { setTimeout(connect, wait); wait = Math.min(wait * 1.5, 5000); };
  ws.onmessage = async e => {
    const m = JSON.parse(e.data);
    if (m.type === 'ping') return send({ type: 'pong' });
    if (m.type === 'reload') return chrome.runtime.reload(); // tệp trên đĩa đã đổi
    const known = await recipes, port = tabs.get(m.host);
    await consentKnown; // ứng dụng bản cũ không biết hỏi trước, nên phải chặn cả ở đây
    if (!consent) { if (m.id && m.type !== 'tick' && m.type !== 'pcm') { send({ type: 'error', id: m.id, code: 'CONSENT_NEEDED', error: 'chưa đồng ý ở trang giới thiệu của tiện ích' }); send({ type: 'clean', id: m.id, clean: true }); } return; }
    if (m.type === 'forget') { delete known[m.host]; await chrome.storage.local.remove(m.host); return send({ type: 'result', id: m.id, text: 'đã quên' }); }
    if (m.type === 'begin') m.recipe = known[m.host];
    try { port.postMessage(m); } catch { if (m.type !== 'tick' && m.type !== 'pcm') { send({ type: 'error', id: m.id, code: 'PAGE_DISCONNECTED', error: `mất kết nối tab ${m.host}`, retry: true }); send({ type: 'clean', id: m.id, clean: true }); } }
  };
}
chrome.runtime.onConnect.addListener(port => {
  if (port.sender.frameId !== 0) return;
  const host = new URL(port.sender.url).hostname;
  tabs.set(host, port); connect(); hello().catch(console.error);
  setTimeout(hello, 1100); // trang vừa tự tải lại thì server bỏ qua tên nó trong 1 giây, để khỏi nhầm với tab cũ. Không báo lại thì lượt nói phải đợi hết 12 giây
  port.onDisconnect.addListener(() => {
    if (tabs.get(host) !== port) return;
    tabs.delete(host); infos.delete(host); send({ type: 'gone', host });
  });
  port.onMessage.addListener(async m => {
    if (m.type === 'alive') return connect();
    if (m.type === 'recipe') { (await recipes)[host] = m.recipe; return chrome.storage.local.set({ [host]: m.recipe }); }
    if (tabs.get(host) !== port) return; // tab cũ của cùng trang
    if (m.type === 'info') infos.set(host, { ...m, host });
    if (consent) send({ ...m, host });
  });
});
chrome.alarms.create('reconnect', { periodInMinutes: 0.5 });
chrome.alarms.onAlarm.addListener(connect);
connect();
