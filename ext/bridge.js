// Cầu nối service worker <-> trang. Chỉ chạy trên tab do webstt mở (URL có #webstt).
if (location.hash.includes('webstt') || sessionStorage.webstt) {
  let port;
  const connect = () => {
    if (!chrome.runtime?.id) return setTimeout(() => location.reload(), 2500); // tiện ích vừa được nạp lại: tab cần mã mới, nhưng phải đợi Chrome bật xong
    try { port = chrome.runtime.connect({ name: 'page' }); } catch { return setTimeout(connect, 500); }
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
