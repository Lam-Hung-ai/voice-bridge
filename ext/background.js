// Định tuyến giữa daemon (WebSocket nội bộ) và tab. Công thức lưu theo hostname.
const PORT = 8766, version = chrome.runtime.getManifest().version;
const tabs = new Map();    // host -> port
const infos = new Map();   // host -> tình trạng trang gần nhất, gửi lại khi daemon khởi động lại
const recipes = chrome.storage.local.get(null); // nạp một lần: tra kho lúc bắt đầu lượt vừa chậm vừa làm lệnh sau vượt lên trước
let ws, wait = 500;
const send = o => ws?.readyState === 1 && ws.send(JSON.stringify(o));
const hello = () => { send({ type: 'tabs', hosts: [...tabs.keys()], version, protocol: 1 }); infos.forEach(send); };

function connect() {
  if (ws && ws.readyState < 2) return;
  ws = new WebSocket(`ws://127.0.0.1:${PORT}`);
  ws.onopen = () => { wait = 500; hello(); };
  ws.onclose = () => { setTimeout(connect, wait); wait = Math.min(wait * 1.5, 5000); };
  ws.onmessage = async e => {
    const m = JSON.parse(e.data);
    if (m.type === 'ping') return send({ type: 'pong' });
    if (m.type === 'reload') return chrome.runtime.reload(); // tệp trên đĩa đã đổi
    const known = await recipes, port = tabs.get(m.host);
    if (m.type === 'forget') { delete known[m.host]; await chrome.storage.local.remove(m.host); return send({ type: 'result', id: m.id, text: 'đã quên' }); }
    if (m.type === 'begin') m.recipe = known[m.host];
    try { port.postMessage(m); } catch { if (m.type !== 'tick' && m.type !== 'pcm') { send({ type: 'error', id: m.id, error: `mất kết nối tab ${m.host}`, retry: true }); send({ type: 'clean', id: m.id, clean: true }); } }
  };
}
chrome.runtime.onConnect.addListener(port => {
  if (port.sender.frameId !== 0) return;
  const host = new URL(port.sender.url).hostname;
  tabs.set(host, port); connect(); hello();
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
    send({ ...m, host });
  });
});
chrome.alarms.create('reconnect', { periodInMinutes: 0.5 });
chrome.alarms.onAlarm.addListener(connect);
connect();
