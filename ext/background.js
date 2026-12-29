// Định tuyến giữa ứng dụng (WebSocket nội bộ) và tab. Công thức lưu theo hostname.
const PORT = 8766, version = chrome.runtime.getManifest().version;
// Mã ghép cặp của tab -> { host, port, info }. Cùng một trang có thể mở ở hai cửa sổ, nên không dùng tên miền làm khóa.
// info: tình trạng trang gần nhất, gửi lại khi ứng dụng khởi động lại.
const tabs = new Map();
const NO_TOKEN = '1';      // tab do bản Python dự phòng mở, xem bridge.js
const tabOf = m => (m.tab ? tabs.get(m.tab) : [...tabs.values()].findLast(t => t.host === m.host)); // bản Python chỉ gửi tên miền. Có mã mà không thấy thì thôi: đừng gửi giọng nói sang cửa sổ khác
// Tab nào là của ứng dụng: mã tab của Chrome -> mã ghép cặp. Nằm trong storage.session vì service worker hay bị tắt rồi bật lại.
const paired = chrome.storage.session.get('paired').then(saved => new Map(saved.paired));
async function pair(id, token) { const known = await paired; if (token ? known.get(id) === token : !known.delete(id)) return; if (token) known.set(id, token); await chrome.storage.session.set({ paired: [...known] }); }
const recipes = chrome.storage.local.get(null); // nạp một lần: tra kho lúc bắt đầu lượt vừa chậm vừa làm lệnh sau vượt lên trước
let ws, wait = 500, words = null; // words: từ khóa nhận nút mà ứng dụng gửi, xem page.js
const send = o => ws?.readyState === 1 && ws.send(JSON.stringify(o));

// Cài từ Store thì phải bấm đồng ý ở welcome.html rồi mới có gì đi qua đây. Nạp tay để phát triển thì không hỏi.
const CONSENT = 1; // tăng khi đổi cách dùng dữ liệu, để hỏi lại. Giống trong welcome.js
let consent = false;
const consentKnown = Promise.all([chrome.management.getSelf(), recipes]).then(([self, saved]) => { consent = self.installType === 'development' || saved.consent === CONSENT; }).catch(console.error); // không biết chắc thì coi như chưa đồng ý
chrome.storage.onChanged.addListener(async changed => { if (!changed.consent) return; await consentKnown; consent = changed.consent.newValue === CONSENT; await hello(); });
chrome.runtime.onInstalled.addListener(async ({ reason }) => { await consentKnown; if (!consent && reason !== 'chrome_update') await chrome.runtime.openOptionsPage(); });

const hello = async () => {
  await consentKnown; const all = [...tabs].map(([token, t]) => ({ ...t, token }));
  send({ type: 'tabs', tabs: all.map(({ host, token }) => ({ host, token })), hosts: all.map(t => t.host), version, protocol: 3, consent }); // hosts: cho bản Python
  if (consent) all.forEach(t => t.info && send(t.info));
};

function connect() {
  if (ws && ws.readyState < 2) return;
  ws = new WebSocket(`ws://127.0.0.1:${PORT}`);
  ws.onopen = () => { wait = 500; hello().catch(console.error); };
  ws.onclose = () => { setTimeout(connect, wait); wait = Math.min(wait * 1.5, 5000); };
  ws.onmessage = async e => {
    const m = JSON.parse(e.data);
    if (m.type === 'ping') return send({ type: 'pong' });
    if (m.type === 'words') { words = m; return tabs.forEach(t => { try { t.port.postMessage(m); } catch {} }); }
    if (m.type === 'reload') return chrome.runtime.reload(); // tệp trên đĩa đã đổi
    if (m.type === 'microphoneSites') return keepMicrophoneOnly(m.hosts).catch(console.error);
    if (m.type === 'allowMicrophone') { // cấp xong thì hỏi lại trang, để ứng dụng thấy quyền mới
      await consentKnown; const asking = consent && tabOf(m);
      if (asking && await allowMicrophone(asking.port.sender.url, m.byUser).catch(console.error)) try { asking.port.postMessage({ type: 'probe' }); } catch {}
      return;
    }
    const known = await recipes, tab = tabOf(m), reply = o => send({ id: m.id, host: m.host, tab: m.tab, ...o });
    await consentKnown; // ứng dụng bản cũ không biết hỏi trước, nên phải chặn cả ở đây
    if (!consent) { if (m.id && m.type !== 'tick' && m.type !== 'pcm') { reply({ type: 'error', code: 'CONSENT_NEEDED', error: 'chưa đồng ý ở trang giới thiệu của tiện ích' }); reply({ type: 'clean', clean: true }); } return; }
    if (m.type === 'forget') { delete known[m.host]; await chrome.storage.local.remove(m.host); return reply({ type: 'result', text: 'đã quên' }); }
    if (m.type === 'begin') m.recipe = known[m.host];
    try { tab.port.postMessage(m); } catch { if (m.id && m.type !== 'tick' && m.type !== 'pcm') { reply({ type: 'error', code: 'PAGE_DISCONNECTED', error: `mất kết nối tab ${m.host}`, retry: true }); reply({ type: 'clean', clean: true }); } }
  };
}
// Cửa sổ chat ẩn nên không ai thấy hộp thoại xin quyền micro của trang: cho phép sẵn, khi ứng dụng xác nhận đó là cửa sổ của nó.
// Chỉ khi người dùng chưa chọn gì ('ask'). Họ đã chặn thì để yên, trừ khi chính họ bấm "Cho phép micro" trong ứng dụng (byUser). Nhớ trang nào đã cấp (kho 'microphone'), để trả lại khi ứng dụng thôi dùng.
const microphone = () => chrome.contentSettings.microphone;
const allowAt = origin => microphone().set({ primaryPattern: `${origin}*`, setting: 'allow' });
let changing = Promise.resolve(); // cấp và trả lại chạy lần lượt, kẻo ghi đè nhau
const oneByOne = job => (changing = changing.then(job, job));
const granted = async () => (await chrome.storage.local.get('microphone')).microphone || [];
const allowMicrophone = (url, byUser) => oneByOne(async () => {
  const origin = `${new URL(url).origin}/`, { setting } = await microphone().get({ primaryUrl: origin });
  if (setting !== 'ask' && !(byUser && setting === 'block')) return false;
  await allowAt(origin); await chrome.storage.local.set({ microphone: [...new Set([...await granted(), origin])] });
  return true;
});
// Chrome không cho xóa quyền của riêng một trang: xóa hết những gì tiện ích đã đặt rồi cấp lại cho các trang còn dùng.
const keepMicrophoneOnly = hosts => oneByOne(async () => {
  const before = await granted(), after = before.filter(origin => hosts.includes(new URL(origin).hostname));
  if (after.length === before.length) return;
  await microphone().clear({}); for (const origin of after) await allowAt(origin);
  await chrome.storage.local.set({ microphone: after });
});
chrome.runtime.onConnect.addListener(port => {
  if (port.sender.frameId !== 0) return;
  const host = new URL(port.sender.url).hostname, token = port.name === NO_TOKEN ? host : port.name;
  const mine = { host, port, info: null }, ours = m => ({ ...m, host, tab: token });
  if (port.name !== NO_TOKEN) pair(port.sender.tab.id, token).catch(console.error);
  if (words) port.postMessage(words);
  tabs.delete(token); tabs.set(token, mine); connect(); hello().catch(console.error); // xóa trước để cái mới nằm cuối, xem tabOf
  setTimeout(hello, 1100); // trang vừa tự tải lại thì server bỏ qua tên nó trong 1 giây, để khỏi nhầm với tab cũ. Không báo lại thì lượt nói phải đợi hết 12 giây
  port.onDisconnect.addListener(() => {
    if (tabs.get(token) !== mine) return;
    tabs.delete(token); send(ours({ type: 'gone' }));
  });
  port.onMessage.addListener(async m => {
    if (m.type === 'alive') return connect();
    if (m.type === 'recipe') { (await recipes)[host] = m.recipe; return chrome.storage.local.set({ [host]: m.recipe }); }
    if (tabs.get(token) !== mine) return; // kết nối cũ của cùng tab
    if (m.type === 'info') mine.info = ours(m);
    if (consent) send(ours(m));
  });
});
// Tab của ta vừa sang trang mới mà không nối lại: trang đã xóa mã, xem bridge.js. Trang đó không thuộc quyền của ta (ví dụ trang đăng nhập Google) thì không ai nhận tin này, đợi lần sau.
chrome.tabs.onUpdated.addListener(async (id, change) => {
  if (change.status !== 'complete') return;
  const token = (await paired).get(id);
  if (token && !tabs.has(token)) await chrome.tabs.sendMessage(id, { type: 'pair', token }).catch(() => {});
});
chrome.tabs.onRemoved.addListener(id => { pair(id, null).catch(console.error); });
chrome.alarms.create('reconnect', { periodInMinutes: 0.5 });
chrome.alarms.onAlarm.addListener(connect);
connect();
