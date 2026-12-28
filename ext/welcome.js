// Trang giới thiệu và xin đồng ý. background.js đọc lựa chọn này trước khi cho bất cứ thứ gì đi qua.
const CONSENT = 1; // giống trong background.js
const $ = id => document.getElementById(id), t = chrome.i18n.getMessage;
document.documentElement.lang = chrome.i18n.getUILanguage().startsWith('vi') ? 'vi' : 'en';
for (const el of document.querySelectorAll('[data-text]')) el.textContent = t(el.dataset.text);
async function show() {
  const byHand = (await chrome.management.getSelf()).installType === 'development'; // background.js không đòi đồng ý với bản này
  const on = (await chrome.storage.local.get('consent')).consent === CONSENT;
  $('state').textContent = t(byHand ? 'state_dev' : on ? 'state_on' : 'state_off');
  $('status').dataset.state = byHand || on ? 'on' : 'off';
  $('agree').hidden = byHand || on; $('withdraw').hidden = byHand || !on;
}
$('agree').onclick = () => chrome.storage.local.set({ consent: CONSENT });
$('withdraw').onclick = () => chrome.storage.local.remove('consent');
chrome.storage.onChanged.addListener(show);
show().catch(console.error);
