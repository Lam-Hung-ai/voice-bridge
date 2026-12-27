// Cầu nối service worker <-> trang. Chỉ chạy trên tab do ứng dụng mở: địa chỉ có #webstt=<mã ghép cặp>.
// Mã đó cho ứng dụng biết đúng là cửa sổ nó vừa mở. Giữ trong sessionStorage vì trang tự tải lại thì địa chỉ không còn mã.
// Nhưng trang có thể xóa sạch sessionStorage (Claude làm vậy khi hết đăng nhập). background.js nhớ tab nào là của ta và trao lại mã; page.js phải có mặt
// trước mã của trang, nên nhận xong thì tải lại.
chrome.runtime.onMessage.addListener(m => {
  if (m.type !== 'pair' || sessionStorage.webstt) return;
  sessionStorage.webstt = m.token; location.reload();
});
const opened = location.hash.match(/webstt(?:=([\w-]{1,64}))?/);
if (opened || sessionStorage.webstt) {
  if (opened) {
    sessionStorage.webstt = opened[1] || '1'; // '1': bản Python dự phòng, hoặc người dùng tự mở
    history.replaceState(history.state, '', location.pathname + location.search); // trang không cần thấy
  }
  let port;
  const connect = () => {
    if (!chrome.runtime?.id) return setTimeout(() => location.reload(), 2500); // tiện ích vừa được nạp lại: tab cần mã mới, nhưng phải đợi Chrome bật xong
    try { port = chrome.runtime.connect({ name: sessionStorage.webstt }); } catch { return setTimeout(connect, 500); }
    port.onMessage.addListener(m => postMessage({ webstt: 'in', m }, location.origin));
    port.onDisconnect.addListener(() => setTimeout(connect, 300));
    postMessage({ webstt: 'in', m: { type: 'probe' } }, location.origin);
  };
  addEventListener('message', e => {
    if (e.source !== window || e.data?.webstt !== 'out') return;
    try { port.postMessage(e.data.m); } catch {}
  });
  setInterval(() => { try { port.postMessage({ type: 'alive' }); } catch {} }, 20000);
  connect();
}
