// Chạy trong trang, trước mã của trang. Không có dòng nào riêng cho từng trang.
(() => {
  if (!location.hash.includes('voice-bridge') && !sessionStorage.voiceBridge) return; // tab thường: không đụng gì
  sessionStorage.voiceBridge ||= '1'; // bridge.js ghi mã ghép cặp vào đây, đừng đè lên
  const out = m => postMessage({ voiceBridge: 'out', m }, location.origin);
  const now = () => performance.now(), ms = (a, b) => (a && b ? Math.round(b - a) : null);
  let job = null, lastPress = null;

  // ================= khung hình =================
  // Cửa sổ ở workspace ẩn không được vẽ: requestAnimationFrame không bao giờ chạy, và phần nào của trang chờ nó thì đứng im.
  // Không có khung hình thật thì tự cấp nhịp: nhanh khi đang có lượt nói, thưa khi rảnh.
  const realRAF = window.requestAnimationFrame.bind(window), realCAF = window.cancelAnimationFrame.bind(window), frames = new Map();
  window.requestAnimationFrame = cb => {
    const go = t => { if (!frames.has(id)) return; clearTimeout(frames.get(id)); frames.delete(id); realCAF(id); cb(t); };
    const id = realRAF(go); frames.set(id, setTimeout(() => go(now()), job ? 32 : 250)); return id;
  };
  window.cancelAnimationFrame = id => { clearTimeout(frames.get(id)); frames.delete(id); realCAF(id); };

  // Việc không ai chờ. Lỗi phải về nhật ký của server: để lọt thì nó mất tăm, hoặc rơi vào bộ gom lỗi của trang.
  const detach = (p, id) => { p.catch(e => { const error = String(e?.message || e); out(id ? { type: 'error', id, error, retry: true } : { type: 'state', state: 'lỗi ngầm trong trang: ' + error }); }); };

  // ================= chờ =================
  // Nhịp do daemon gửi, vì setTimeout bị làm chậm khi cửa sổ ẩn. Trang đổi nội dung cũng đánh thức ngay.
  let waiters = [];
  const tick = () => new Promise(r => { waiters.push(r); setTimeout(r, 100); });
  const pulse = () => { const w = waiters; waiters = []; w.forEach(f => f()); };
  const CANCEL = Error('đã hủy');
  // code: mã giao diện dùng để chọn câu, danh sách ở crates/core/src/error_code.rs. msg: chi tiết cho nhật ký.
  const fail = (code, msg, retry = false) => Object.assign(Error(msg), { code, retry });
  async function until(fn, time, err) {
    for (const t0 = now(); ;) {
      const v = fn(); if (v) return v;
      if (now() - t0 >= time) { if (err) throw err; return; }
      await tick();
    }
  }
  // Như until, nhưng dừng ngay khi bị hủy, trang lỗi, hoặc daemon chết. Nhờ vậy micro không bao giờ bị bỏ mở.
  const during = (j, fn, time, err) => until(() => {
    if (j.want === 'cancel') throw CANCEL;
    if (j.fatal) throw j.fatal;
    if (now() - j.beat > 5000) throw fail('PAGE_DISCONNECTED', 'mất liên lạc với daemon', true);
    return fn();
  }, time, err);

  // ================= phần tử =================
  function* deep(root = document) {
    for (const el of root.querySelectorAll('*')) { yield el; if (el.shadowRoot) yield* deep(el.shadowRoot); }
  }
  const up = el => el.parentElement || el.getRootNode().host || null;
  const visible = el => { const r = el.getBoundingClientRect(); return r.width > 4 && r.height > 4 && getComputedStyle(el).visibility !== 'hidden'; };
  const off = el => el.disabled || el.getAttribute('aria-disabled') === 'true';
  const ATTRS = ['id', 'data-testid', 'aria-label', 'name', 'title', 'class'], STRONG = ATTRS.slice(0, 5);
  const icon = el => el.querySelector('svg use')?.getAttribute('href') || el.querySelector('svg path')?.getAttribute('d')
    || el.querySelector('mat-icon')?.getAttribute('fonticon') || el.querySelector('mat-icon')?.getAttribute('data-mat-icon-name') || null;
  const describe = el => ({ tag: el.tagName, icon: icon(el), attrs: Object.fromEntries(ATTRS.map(a => [a, el.getAttribute(a)]).filter(x => x[1])) });
  const isBtn = e => e.matches?.('button,[role=button]');
  const label = el => [el.getAttribute('aria-label'), el.getAttribute('data-testid'), el.title, el.getAttribute('mattooltip'), el.innerText].filter(Boolean).join(' ').trim();

  const DICT = /dictat|microphone|micrô|\bmic\b|voice input|speech|transcri|chính tả|ghi âm|nhập bằng giọng nói|听写|聽寫/i;
  const VOICE = /voice mode|use voice|start voice|conversation|\blive\b|speak with|chế độ (thoại|giọng nói)|trò chuyện/i;
  // Hai mẫu dưới là chốt chặn, nên có sẵn nhiều ngôn ngữ hơn các mẫu khác và không phụ thuộc vào từ khóa của ứng dụng.
  const CANCELS = /cancel|hủy|huỷ|discard|delete|xóa|xoá|close|đóng|取消|abbrechen|verwerfen|annul|supprimer|descartar|отмен|キャンセル|취소|batal/i;
  const SENDS = /send|gửi|发送|傳送|submit|envoyer|enviar|invia|отправ|送信|보내기|kirim/i;       // "Submit" trơn là nút gửi ở một số trang
  const DONE = /submit|done|finish|accept|confirm|complete|gửi|xong|hoàn tất|提交/i;
  const STOPS = /stop|dừng|停止/i;
  // Từ khóa ứng dụng gửi thêm (crates/core/src/words.rs): trang đổi nhãn nút thì không phải đợi Store duyệt bản mới. Chỉ là chữ, so nguyên văn.
  // Từ sai chỉ được làm mất nút, không được làm bấm nhầm: từ thêm để bấm (dictate, stop, done) không bao giờ thắng các mẫu viết sẵn ở trên,
  // còn từ thêm để tránh (cancel, send, voiceChat) thì chỉ làm chặt hơn.
  const more = { dictate: [], stop: [], done: [], cancel: [], send: [], voiceChat: [] };
  const says = (kind, l) => more[kind].some(w => l.toLowerCase().includes(w));
  const mayPress = (kind, l) => says(kind, l) && !SENDS.test(l) && !CANCELS.test(l);
  const isDict = l => DICT.test(l) || mayPress('dictate', l), isStop = l => STOPS.test(l) || mayPress('stop', l), isDone = l => DONE.test(l) || mayPress('done', l);
  const isCancel = l => CANCELS.test(l) || says('cancel', l), isVoice = l => VOICE.test(l) || says('voiceChat', l);
  function takeWords(words) {
    const usable = w => typeof w === 'string' && w.length < 40 && w.trim().length >= (/^[\x00-\x7f]*$/.test(w) ? 4 : 2); // ngắn quá thì khớp với gần như mọi nút
    for (const kind in more) more[kind] = [words?.[kind]].flat().filter(usable).slice(0, 60).map(w => w.trim().toLowerCase());
    autoEl = null;
  }
  const danger = el => { const l = label(el); return isCancel(l) || ((SENDS.test(l) || says('send', l)) && !DICT.test(l)); };

  // Khớp với mô tả đã lưu. Phải trùng ít nhất một dấu hiệu mạnh: chỉ trùng class thì có thể là bất kỳ nút nào.
  function score(el, p) {
    let s = 0;
    for (const a of STRONG) if (p.attrs[a] && el.getAttribute(a) === p.attrs[a]) s += 3;
    if (p.icon && icon(el) === p.icon) s += 3;
    return s && s + (p.attrs.class && el.getAttribute('class') === p.attrs.class ? 1 : 0);
  }
  const memo = new WeakMap();
  function find(p) {
    if (!p?.attrs) return null;
    const c = memo.get(p);
    if (c && c.el.isConnected && visible(c.el) && score(c.el, p) >= c.s) return c.el; // khỏi quét lại cả trang mỗi nhịp
    let best = null, top = 0, tie = false;
    for (const el of deep()) {
      if (el.tagName !== p.tag) continue;
      const s = score(el, p); if (!s || s < top || !visible(el)) continue;
      tie = s === top; top = s; best = el;
    }
    if (!best || tie) return null; // hai ứng viên ngang điểm thì thà không bấm
    memo.set(p, { el: best, s: top });
    return best;
  }
  const editable = e => e.tagName === 'TEXTAREA' || (e.isContentEditable && !e.parentElement?.isContentEditable);
  let boxEl = null, leftover = '', dropped = false; // dropped: vừa hủy một câu, chữ hiện ra từ lúc này là của câu đó chứ không phải người dùng gõ
  function composer() {
    if (boxEl?.isConnected && visible(boxEl) && onTop(boxEl)) return boxEl;
    const w = e => e.getBoundingClientRect().width, all = [...deep()].filter(e => editable(e) && visible(e));
    return boxEl = all.sort((a, b) => onTop(b) - onTop(a) || w(b) - w(a))[0] || null;
  }
  // Có trang đặt một ô nhập tĩnh nằm dưới ô thật. Ô nào người dùng bấm trúng thì mới là ô thật.
  function onTop(el) {
    const r = el.getBoundingClientRect(), root = el.getRootNode();
    return [.5, .25, .75].some(k => { const t = root.elementFromPoint(r.left + r.width * k, r.top + r.height / 2); return !!t && (el === t || el.contains(t)); });
  }
  const chomp = s => { let n = s.length; while (s[n - 1] === '\n') n--; return s.slice(0, n); }; // không dùng /\n+$/: thời gian tăng theo bình phương số dòng trống
  function raw(el) {
    if ('value' in el) return el.value;
    const kids = [...el.children].filter(k => /^(P|DIV|LI|UL|OL|BLOCKQUOTE)$/.test(k.tagName));
    return kids.length ? kids.map(k => chomp(k.innerText)).join('\n') : el.innerText;
  }
  const textOf = el => (el ? raw(el) ?? '' : '').replace(/[\u200b\ufeff\ufffc]/g, '').replace(/\u00a0/g, ' ').trim().normalize('NFC');
  // Các ô nhập chồng lên nhau là một ô đối với người dùng (Claude phủ một ô tạm lên ô thật). Đọc ô nào có nhiều chữ nhất, dọn thì dọn hết.
  let lay = [], layAt = -1e9;
  function layers(fresh) {
    if (!fresh && now() - layAt < 250 && lay.every(e => e.isConnected)) return lay;
    const c = composer(); layAt = now(); if (!c) return lay = [];
    const a = c.getBoundingClientRect();
    return lay = [...deep()].filter(e => { if (e === c) return true; if (!editable(e) || !visible(e)) return false; const b = e.getBoundingClientRect();
      return Math.min(a.right, b.right) - Math.max(a.left, b.left) > a.width / 2 && Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top) > Math.min(a.height, b.height) / 2; });
  }
  const text = () => layers().map(textOf).reduce((a, b) => (b.length > a.length ? b : a), '');

  function near(from, test) { // đi dần ra ngoài từ ô nhập, dừng ở tầng đầu tiên có ứng viên
    for (let box = from, i = 0; box && i < 14; box = up(box), i++) {
      const c = [...deep(box)].filter(e => isBtn(e) && test(e) && visible(e));
      if (c.length) return c;
    }
    return [];
  }
  const one = c => (c.length === 1 ? c[0] : null);
  let autoEl = null;
  function autoStart() {
    const ok = e => { const l = label(e); return isDict(l) && !isVoice(l) && !isStop(l) && !isDone(l) && !isCancel(l); };
    if (autoEl?.isConnected && visible(autoEl) && ok(autoEl)) return autoEl;
    const b = composer(); return autoEl = b && one(near(b, ok));
  }
  const startBtn = j => (j?.recipe?.start && find(j.recipe.start)) || autoStart();

  // Trang đã nghỉ hẳn: nút bắt đầu hiện lại đúng như trước khi bấm. Nút còn khóa hoặc còn mang nhãn khác nghĩa là trang vẫn đang xử lý. Không so id: nhiều trang sinh id mới mỗi lần vẽ lại nút.
  const resting = j => { const b = startBtn(j); return !!b && !off(b) && (!j.startDesc || autoStart() === b || ['data-testid', 'aria-label', 'title'].every(a => (b.getAttribute(a) || null) === (j.startDesc.attrs[a] || null))); };

  // Nút dừng, theo độ chắc chắn giảm dần. Không bao giờ trả về nút có thể là nút gửi.
  function stopBtn(j) {
    const known = find(j.recipe?.stop); if (known && !(danger(known) && known !== j.startEl)) return known;
    const from = composer() || j.anchors.find(a => a.isConnected);
    const pick = test => one(near(from, e => test(label(e), e) && !isCancel(label(e)) && !isVoice(label(e))));
    return pick(l => isDict(l) && isDone(l)) || pick(l => isDict(l) && isStop(l))
      || (j.startEl.isConnected && visible(j.startEl) ? j.startEl : null)              // nút bật/tắt
      || pick((l, e) => isStop(l) && !j.before.has(e))
      || (!text() && pick((l, e) => isDone(l) && !/send|gửi/i.test(l) && !says('send', l) && !j.before.has(e))) || null; // chỉ khi ô nhập trống: không có gì để gửi nhầm
  }
  function dump(from) { // thông tin nút quanh ô nhập, để soạn công thức
    let box = from || document.body;
    for (let i = 0; from && i < 14 && up(box); i++) { if ([...deep(box)].filter(isBtn).length >= 4) break; box = up(box); }
    return [...deep(box)].filter(e => isBtn(e) && visible(e)).slice(0, 25)
      .map(e => ({ label: label(e).slice(0, 80), testid: e.getAttribute('data-testid'), icon: icon(e)?.slice(0, 40), off: off(e) }));
  }
  // Cửa sổ ẩn không có focus thật: focus() chỉ đổi activeElement mà không phát sự kiện, nên phải phát bù cho trang.
  function focus(el) {
    const had = el.getRootNode().activeElement === el; el.focus({ preventScroll: true });
    if (!document.hasFocus() && !had) { el.dispatchEvent(new FocusEvent('focus', { composed: true })); el.dispatchEvent(new FocusEvent('focusin', { bubbles: true, composed: true })); }
  }
  function press(el, phase = 'full') {
    const o = { bubbles: true, composed: true, cancelable: true, button: 0 };
    const pe = t => el.dispatchEvent(new PointerEvent(t, { ...o, pointerId: 1, pointerType: 'mouse', isPrimary: true, buttons: t === 'pointerdown' ? 1 : 0 }));
    const me = t => el.dispatchEvent(new MouseEvent(t, { ...o, buttons: t === 'mousedown' ? 1 : 0 }));
    if (phase !== 'up') { pe('pointerdown'); me('mousedown'); }
    if (phase !== 'down') { pe('pointerup'); me('mouseup'); el.click(); }
  }
  addEventListener('submit', e => { if (job) { e.preventDefault(); e.stopImmediatePropagation(); } }, true); // lưới an toàn cuối: không gửi tin nhắn
  // Không bao giờ gán thẳng innerHTML/value: màn hình trống nhưng dữ liệu bên trong có thể còn nguyên.
  async function clear() {
    for (const f of [() => document.execCommand('delete'),
      el => el.dispatchEvent(new InputEvent('beforeinput', { inputType: 'deleteContentBackward', bubbles: true, cancelable: true })),
      () => document.execCommand('delete')]) {
      const full = layers(true).filter(textOf); if (!full.length) return true;
      for (const el of full) if (textOf(el)) {
        focus(el); if ('value' in el) el.select(); else getSelection().selectAllChildren(el);
        f(el); await until(() => !textOf(el), 200);
      }
      if (!layers(true).some(textOf) && !(await until(text, 60))) return true; // React có thể viết lại ngay sau đó
    }
    return !layers(true).some(textOf);
  }

  // ================= micro =================
  addEventListener('pointerdown', e => {
    const p = e.composedPath(), el = p.find(isBtn) || p[0];
    if (el instanceof Element) lastPress = { what: describe(el) };
  }, true);

  const MD = MediaDevices.prototype, realGUM = MD.getUserMedia;
  const gum = c => realGUM.call(navigator.mediaDevices, c);
  let micId = null;
  async function virtualMic() {
    const look = async () => (await navigator.mediaDevices.enumerateDevices()).find(d => d.kind === 'audioinput' && d.label === 'voice-bridge')?.deviceId;
    if (micId = await look()) return micId;
    (await gum({ audio: true })).getTracks().forEach(t => t.stop()); // chưa có quyền thì tên thiết bị bị giấu
    for (const t0 = now(); now() - t0 < 2000; await new Promise(r => setTimeout(r, 100))) if (micId = await look()) return micId;
    throw Error('Chrome không thấy micro ảo "voice-bridge"');
  }
  // Quyền micro của trang, luôn đúng lúc này. Đổi lúc trang đang mở (người dùng chặn, đặt lại, quyền "chỉ lần này" hết hạn) thì báo ngay:
  // đợi tới lúc nói mới biết thì ứng dụng vẫn ghi "Sẵn sàng".
  let permission = null;
  detach(navigator.permissions.query({ name: 'microphone' }).then(p => { permission = p; p.addEventListener('change', () => { pulse(); detach(tell()); }); }));
  const refuseBlocked = () => { if (permission?.state === 'denied') throw fail('PAGE_MICROPHONE_BLOCKED', 'trình duyệt đang chặn micro của trang'); };
  // Còn ở "hỏi" thì tiện ích đang cấp, xem background.js: đợi nó. Mở micro ngay là bật một hộp thoại không ai thấy, và bỏ qua vài hộp thoại thì Chrome tự chặn trang.
  async function mayListen(j) {
    if (j.input === 'page' && permission?.state === 'prompt') await during(j, () => permission.state !== 'prompt', 1000);
    refuseBlocked(); j.began = true;
  }
  // Trang nhận micro ảo thay cho micro mặc định. Vẫn là track thật của Chrome.
  // Tắt khử vọng và lọc ồn: chúng cần vài trăm ms để thích nghi, làm méo đúng những từ đầu.
  async function open(c) {
    if (job?.input === 'page') { await feed.real; return pageMic(); }
    const want = id => ({ ...c, audio: { ...(typeof c.audio === 'object' ? c.audio : {}), deviceId: { exact: id }, echoCancellation: false, noiseSuppression: false } });
    if (micId) try { return await gum(want(micId)); } catch (e) { micId = null; }
    return gum(want(await virtualMic()));
  }
  // Thay cho micro ảo: daemon gửi từng khung, ta ghi thẳng vào một track (MediaStreamTrackGenerator).
  // Trang đọc track bằng WebAudio thì Chromium có một bộ đệm ở giữa, lúc đầu TRỐNG: khối kế tới muộn dù 0,01 ms là nó chèn 10–20 ms câm, đứt đôi một từ (docs/11).
  // Nên phải nạp trước im lặng vào đúng bộ đệm đó. Bơm qua một AudioContext riêng thì không nạp được: nó chỉ phát đúng nhịp, không bao giờ phát dồn.
  // Và phải nạp đúng lúc: Chromium vứt mọi khối tới trước lần đọc đầu tiên của trang, mà lần đọc đó chỉ tính sau khi đã có một khối cho biết định dạng. Xem prime().
  // Chrome khóa AudioContext của trang tới khi có người bấm vào trang, TRỪ khi trang đang thu micro thật. Nên mở kèm một micro trong lúc nói, rồi bỏ hết tiếng của nó: trang không bao giờ nhận được track này.
  const openReal = () => gum({ audio: { echoCancellation: false, noiseSuppression: false, autoGainControl: false } }).catch(() => null); // không có micro thì vẫn chạy được nếu trang đã được bấm
  const closeReal = () => { feed.real?.then(s => s?.getTracks().forEach(t => t.stop())); feed.real = null; };
  // Bộ đệm đó chứa đúng 6 khối, đầy thì vứt khối mới. Khối 20 ms thì chỉ chứa 120 ms, trang đứng 90 ms là hụt; nên gom 3 khung thành khối 60 ms để chứa được 360 ms.
  // Cỡ khối không được đổi giữa chừng: đổi là Chromium dựng lại bộ đệm, trống như lúc đầu. ROOM: 240 + khối đang ghi 60 + im lặng còn sót 60 = 360.
  const FRAME = 960, BLOCK = 3 * FRAME, ROOM = 240 * 48; let feed = null;
  const clampLead = v => Math.round(Math.min(240, Math.max(80, v))), leadFor = late => late + 70; // 40 ms chờ gom đủ khối + 30 ms dự phòng
  function warm(j) {
    feed ||= {}; Object.assign(feed, { mics: new Set(), queue: [], at: 0, on: false, gaps: 0, late: 0, peak: 0, want: j.recipe?.lead ?? 140 }); // want: phát trước bao nhiêu ms, tự học theo độ bận của trang
    feed.real ||= openReal();
  }
  const clock = () => Math.round(now() * 48);
  function write(at, data) { // at: vị trí trên đồng hồ, tính bằng mẫu
    return Promise.all([...feed.mics].map(mic => mic.write(new AudioData({ format: 's16', sampleRate: 48000, numberOfFrames: data.length, numberOfChannels: 1, timestamp: Math.round(at / 0.048), data }))
      .catch(() => feed.mics.delete(mic)))); // trang đã dừng track này
  }
  // Trang bị đứng rồi nhận dồn nhiều khung: giữ phần dư lại, nhịp sau ghi tiếp.
  function flush() {
    while (feed?.queue.length >= BLOCK / FRAME && feed.at - feed.queue.length * FRAME <= clock() + ROOM) {
      const at = feed.at - feed.queue.length * FRAME, data = new Int16Array(BLOCK); feed.queue.splice(0, BLOCK / FRAME).forEach((x, k) => data.set(x, k * FRAME)); detach(write(at, data));
    }
  }
  // Như micro thật: chưa nói thì im lặng vẫn chảy đều. Trang đã qua prime() thì khỏi: im lặng đó nằm lại trong bộ đệm, làm tiếng tới trang muộn thêm tới 60 ms.
  // Lúc dừng thì đưa im lặng tới ngay, không đợi đúng nhịp: có trang (Claude) phải nhận thêm vài khối nữa mới chịu đóng micro, không có thì nó đợi 100 ms.
  function idle() {
    const stopping = job.want === 'end' || job.want === 'cancel';
    if (!feed || (!stopping && (feed.on || job.pulled || feed.at > clock()))) return;
    feed.at = Math.max(feed.at, clock()); for (let k = 0; k < BLOCK / FRAME; k++) put(new Int16Array(FRAME));
  }
  function put(data) { feed.queue.push(data); feed.at += FRAME; flush(); }
  function pageMic() {
    const t = new MediaStreamTrackGenerator({ kind: 'audio' });
    feed.mics.add(t.writable.getWriter()); return new MediaStream([likeMic(t)]);
  }
  // Trang vừa nối track vào WebAudio: gửi một khối im lặng để Chromium biết định dạng, rồi đếm xem trang đã đọc chưa. Ba nhịp là chắc chắn có một nhịp trọn vẹn sau khối đó.
  function prime(j, ctx) {
    let from = Infinity; j.pulled = () => ctx.currentTime - from >= 3 * Math.max(.01, ctx.baseLatency);
    detach((feed.on ? Promise.resolve() : write(clock(), new Int16Array(BLOCK))).then(() => { from = ctx.currentTime; }));
  }
  // Track tự tạo từ chối applyConstraints, còn micro thật thì nhận. Gemini gọi nó ngay sau khi mở và bỏ cuộc nếu bị từ chối.
  function likeMic(t) {
    let set = {}; const settings = t.getSettings.bind(t), clone = t.clone.bind(t);
    t.applyConstraints = async c => { set = c || {}; }; t.getConstraints = () => set; t.clone = () => likeMic(clone());
    t.getSettings = () => ({ ...settings(), deviceId: 'default', sampleRate: 48000, channelCount: 1 }); return t;
  }
  function play(m) {
    const cur = clock(), b = atob(m.d), n = b.length / 2, x = new Int16Array(n);
    for (let i = 0; i < n; i++) x[i] = b.charCodeAt(2 * i) | b.charCodeAt(2 * i + 1) << 8;
    // t: đồng hồ của ứng dụng lúc gửi khung này. Nó tới chậm hơn khung nhanh nhất bao nhiêu thì ngay sau nó đang dồn chừng ấy tiếng. Bản Python không gửi t.
    const took = now() - (m.t ?? now()); feed.fast = m.first ? took : Math.min(feed.fast, took); const behind = took - feed.fast;
    if (!m.first) { const l = (feed.at - cur) / 48; feed.peak = Math.max(feed.peak, l); feed.late = Math.max(feed.late, feed.peak - l); } // tin tới muộn nhất bao nhiêu
    if (m.first || feed.at < cur) {
      if (!m.first) { feed.gaps++; feed.want = Math.max(feed.want, leadFor(feed.late)); }
      feed.want = clampLead(feed.want);
      // Tiếng đang chờ ngay sau khung này cũng là đệm, nên chỉ chèn phần còn thiếu: chèn thừa là kéo dài chỗ hở giữa một từ.
      const ms = m.first ? Math.max(60, feed.want - (m.waiting || 0)) : Math.max(0, feed.want - behind), blocks = Math.ceil(ms / 20);
      const rest = m.first ? [] : feed.queue; feed.at = cur; feed.queue = []; feed.on = true; feed.peak = 0;
      for (let k = 0; k < blocks; k++) put(new Int16Array(FRAME));
      rest.forEach(put);
    }
    const lead = (feed.at - cur) / 48; put(x);
    out({ type: 'pos', id: m.id, i: m.n, n: m.n + 1 - Math.ceil((feed.at - cur) / n), gaps: feed.gaps, lead, want: feed.want });
  }
  function opened(j, s, api) {
    j.tracks.push(...s.getAudioTracks()); j.api = api; j.press ||= lastPress; j.isOpen = true; pulse();
    s.getAudioTracks().forEach(t => t.addEventListener('ended', pulse));
  }
  const closed = () => { if (job?.isOpen) { job.stopPress ||= lastPress; job.tStop ||= now(); } pulse(); };
  MD.getUserMedia = async function (c) {
    if (!c?.audio) return gum(c);
    const j = job; if (j) j.asked = true; // tab này chỉ dùng cho Voice bridge nên không lúc nào được chạm micro thật
    let s; try { s = await open(c); } catch (e) { if (j) j.fatal = fail('PAGE_MICROPHONE_FAILED', `không mở được micro cho trang: ${e.message || e.name}`, true); throw e; }
    if (j && j === job && !j.over) opened(j, s, 'getUserMedia'); else s.getTracks().forEach(t => t.stop());
    return s;
  };
  const hook = (proto, name, f) => { const real = proto?.[name]; if (real) proto[name] = function (...a) { const r = real.apply(this, a); try { f.call(this, r, a); } catch {} return r; }; };
  hook(MediaStreamTrack.prototype, 'stop', function () { if (job?.tracks.includes(this)) closed(); });
  hook(MediaStreamTrack.prototype, 'clone', function (r) { if (job?.tracks.includes(this)) job.tracks.push(r); });
  const use = (what, ready) => { if (job) { job.uses.add(what); job.ready ||= ready; pulse(); } };
  hook(MediaRecorder.prototype, 'start', () => use('MediaRecorder', true));
  hook(MediaRecorder.prototype, 'stop', closed);
  hook(RTCPeerConnection.prototype, 'addTrack', function () { use('WebRTC', false); if (job) job.rtc = true; const f = () => { if (this.connectionState === 'connected') setTimeout(() => { if (job) job.rtc = false; use('WebRTC', true); }, 200); }; f(); this.addEventListener('connectionstatechange', f); });
  hook(AudioContext.prototype, 'createMediaStreamSource', function () { use('WebAudio', false); if (job) { job.ctx = this; if (job.input === 'page') prime(job, this); } });
  // Đường truyền đang chở âm thanh. Nhiều máy chủ gửi một tin riêng để báo "hết chữ": thấy tin đó thì khỏi chờ mò. Tin nào thì tự học, xem doJob.
  const heard = new WeakSet();
  hook(WebSocket.prototype, 'send', function (_, [d]) {
    if (!job?.isOpen || (typeof d === 'string' && d.length <= 400)) return;
    if (!job.ready) use('WebSocket', true); // gói âm thanh đầu tiên đã lên đường
    job.wire = this; if (heard.has(this)) return; heard.add(this);
    this.addEventListener('message', e => {
      const j = job; if (!j?.shapes || j.wire !== this) return;
      const s = j.lastShape = shape(e.data), n = (j.shapes.get(s) || 0) + 1; j.shapes.set(s, n);
      j.endAt = n === 1 && s === j.recipe?.end?.shape ? now() : 0; pulse(); // còn tin khác đến sau thì đó chưa phải là hết
    });
  });
  const SR = window.SpeechRecognition || window.webkitSpeechRecognition;
  if (SR) {
    const real = SR.prototype.start;
    SR.prototype.start = function (...a) {
      const j = job; if (!j) return real.apply(this, a);
      j.asked = true; j.ready = true; j.uses.add('SpeechRecognition'); this.addEventListener('end', () => { j.tracks.forEach(t => t.stop()); closed(); });
      open({ audio: true }).then(s => { real.call(this, s.getAudioTracks()[0]); opened(j, s, 'SpeechRecognition'); }).catch(e => { j.fatal = fail('PAGE_MICROPHONE_FAILED', e.message || String(e), true); });
    };
    hook(SR.prototype, 'stop', closed); hook(SR.prototype, 'abort', closed);
  }
  // Hình dạng của một tin từ máy chủ: tên trường, loại tin, đúng/sai. Không bao giờ chứa nội dung nói.
  function shape(d) {
    if (typeof d !== 'string') return 'nhị phân';
    const f = (v, k) => (Array.isArray(v) ? '[' + (v.length ? f(v[0]) : '') + ']' : v && typeof v === 'object' ? '{' + Object.keys(v).map(k => k + f(v[k], k)).join() + '}'
      : typeof v === 'boolean' ? '=' + v : typeof v === 'string' && /^(type|event|kind|status|state)$/.test(k) ? '=' + v.slice(0, 40) : '');
    try { return f(JSON.parse(d)); } catch { return 'chữ'; }
  }
  const live = j => j.tracks.some(t => t.readyState === 'live');

  // ================= một lượt =================
  // Phím cách thật từ hệ điều hành, qua daemon, vào đúng nút đang được focus. Dùng khi trang bỏ qua cú bấm do mã tạo.
  // Chỉ trả về true khi thấy cú bấm thật đã tới nút: phím có thể không gửi được, hoặc cửa sổ không nhận.
  async function pressReal(j, el) {
    focus(el); if (el.getRootNode().activeElement !== el) return false;
    let hit = false; const f = e => { if (e.isTrusted) hit = true; };
    el.addEventListener('click', f, true); out({ type: 'need', id: j.id, key: 'space' });
    await until(() => hit, 400); el.removeEventListener('click', f, true); return hit;
  }
  async function startMic(j) {
    const R = j.recipe, T = j.T;
    if (signedOut()) throw fail('SIGN_IN_NEEDED', 'trang chat đang đòi đăng nhập'); // chưa đăng nhập thì không bấm nút, không đưa tiếng vào
    refuseBlocked(); // có thể bị chặn giữa lượt, lúc mở lại micro
    await during(j, composer, 5000, fail('PAGE_NOT_READY', 'không thấy ô nhập (hết đăng nhập, hoặc có hộp thoại che?)', true));
    if (layers(true).length > 1) { // còn ô tạm phủ lên ô thật: bấm vào như người dùng để trang dựng ô thật
      const first = composer(); press(first); focus(first); await during(j, () => (boxEl = null, composer() !== first), 250);
    }
    if (text() && text() !== leftover && !dropped) out({ type: 'draft', text: text() }); // chữ không phải do Voice bridge để lại: sao lưu trước khi dọn
    if (text() && !(await clear())) throw fail('PAGE_FAILED', 'không dọn được ô nhập trước khi bắt đầu', true);
    const btn = await during(j, () => { const b = startBtn(j); return b && !off(b) && b; }, 3000);
    if (!btn) { // thấy nút "dừng đọc chính tả" nghĩa là trang còn kẹt ở một lượt trước: tải lại trang là hết, nên đáng thử lại
      const stuck = near(composer(), e => isDict(label(e)) && isStop(label(e))).length > 0;
      throw fail(startBtn(j) ? 'PAGE_NOT_READY' : 'PAGE_BUTTON_UNKNOWN', (startBtn(j) ? 'nút mic đang bị khóa' : 'không chắc nút mic nào') + '. Các nút: ' + JSON.stringify(dump(composer())), stuck);
    }
    Object.assign(j, { startEl: btn, startDesc: describe(btn), anchors: [], base: new Map([...deep()].filter(editable).map(e => [e, textOf(e)])), before: new Set([...deep()].filter(isBtn)), tracks: [], isOpen: false, asked: false, ready: false, ctx: null, wire: null, shapes: new Map(), lastShape: null, endAt: 0 });
    for (let e = up(btn); e; e = up(e)) j.anchors.push(e);
    j.trusted = !!R?.trusted && await pressReal(j, btn);
    if (!j.trusted) press(btn, R?.hold ? 'down' : 'full');
    T.press ||= now(); const t0 = now();
    if (!(await during(j, () => j.asked || j.isOpen, 1500)) && !R?.hold && btn.isConnected && startBtn(j) === btn) {
      if (!j.trusted && await pressReal(j, btn)) j.trusted = !!(await during(j, () => j.asked || j.isOpen, 800));
      else { j.trusted = false; if (startBtn(j) === btn) press(btn); } // không gửi được phím thật: bấm lại một lần
      j.warn = 'trang không nhận cú bấm đầu';
    }
    const dead = fail('PAGE_MICROPHONE_FAILED', 'đã bấm nhưng trang không mở micro', true);
    if (!R?.hold) await during(j, () => j.asked || j.isOpen, 1500, dead); // trang không hề xin micro thì đừng chờ lâu
    await during(j, () => j.isOpen, 6000, dead);
    T.mic ||= now(); T.micOpen ||= now() - t0;
  }
  // Micro mở chưa có nghĩa là trang đã nghe: nhiều trang còn phải nối máy chủ và bỏ phần tiếng trước đó.
  async function untilHearing(j) {
    const locked = () => [j.ctx].filter(c => c && c.state === 'suspended');
    if (locked().length) {
      j.unlock = 'resume'; locked().forEach(c => c.resume());
      if (!(await during(j, () => !locked().length, 80))) { j.unlock = 'F24'; out({ type: 'need', id: j.id, key: 'F24' }); await during(j, () => { locked().forEach(c => c.resume()); return !locked().length; }, 1000); }
    }
    const t = now(); const ok = () => j.ready && !j.rtc; await during(j, ok, j.recipe?.silentReady ? 120 : j.rtc ? 3000 : 700);
    j.silentReady = !ok(); // trang không cho dấu hiệu nào thì lần sau khỏi đợi lâu
    if (j.input === 'page' && (j.ctx || j.recipe?.uses?.includes('WebAudio'))) await during(j, () => j.pulled?.(), 300); // chưa đọc mà đã gửi thì mất tiếng đầu câu
    j.T.listening ||= now() - t;
  }
  async function stopMic(j) {
    const R = j.recipe;
    if (!live(j)) return; // trang tự đóng rồi: bấm nữa là bật lại
    const b = R?.hold ? j.startEl : await until(() => stopBtn(j), 1500);
    if (b) {
      j.stopDesc = describe(b);
      if (!(j.trusted && await pressReal(j, b))) press(b, R?.hold ? 'up' : 'full');
      for (let k = 0; k < 3; k++) idle();
      if (!R?.hold && !(await until(() => !live(j), 1200)) && b.isConnected && stopBtn(j) === b && await pressReal(j, b)) j.trusted = !!(await until(() => !live(j), 800));
    }
    else if (!j.over) throw fail('PAGE_BUTTON_UNKNOWN', 'không chắc nút dừng nào. Các nút: ' + JSON.stringify(dump(composer())), true);
    if (!(await until(() => !live(j), 2500))) { j.warn = 'trang không tự đóng micro, đã đóng hộ'; j.tracks.forEach(t => t.stop()); }
  }

  // Chờ bản chữ cuối. Trang có tin báo hết chữ đã học được: thấy tin là xong, chưa thấy thì chờ thêm (mạng chậm).
  // Không có tin đó: chờ chữ đứng yên. Trang đã sửa chữ sau khi dừng thì chờ ngắn; chưa sửa gì thì bản cuối có thể chưa về, chờ lâu hơn.
  async function harvest(j, quick) {
    const R = j.recipe, settle = R?.settle ?? 700, tail = Math.max(settle, R?.tail ?? 900), t0 = now(), from = text();
    const sure = R?.end?.n >= 3; let last = from, t = t0, changed = 0, gap = 0, idle = 0, busy = false;
    const mo = new MutationObserver(pulse); mo.observe(document, { subtree: true, childList: true, characterData: true });
    try {
      await during(j, () => {
        const v = text(); if (!live(j) && resting(j)) idle ||= now(); else { idle = 0; busy ||= !live(j); }
        if (v !== last) { if (changed) gap = Math.max(gap, now() - t); last = v; t = changed = now(); }
        if (v && idle && sure && j.endAt) return now() - Math.max(t, idle, j.endAt) >= 90; // vài khung hình để trang vẽ nốt chữ cuối
        if (v && idle) return now() - Math.max(t, idle) >= (sure ? Math.max(1500, tail) : changed ? settle : tail);
        if (v) return now() - t >= 4000;                          // không thấy tín hiệu nghỉ
        return idle && now() - idle > (sure && j.endAt ? 600 : quick ? 1500 : 3500);      // trang xong mà không ra chữ
      }, 30000, fail('PAGE_NOT_RESPONDING', 'hết giờ chờ chữ từ trang', true));
    } finally { mo.disconnect(); }
    if (!last && j.base) { // chữ có thể đã vào một ô nhập khác
      const el = [...deep()].find(e => editable(e) && visible(e) && textOf(e) && textOf(e) !== (j.base.get(e) ?? ''));
      if (el) { boxEl = el; last = textOf(el); changed = now(); }
    }
    return { text: last, changed, gap, busy, after: changed ? changed - t0 : 0 };
  }

  async function doJob(j) {
    const T = j.T, parts = []; let r, empty = 0;
    for (;;) {
      await startMic(j); await untilHearing(j);
      out({ type: 'mic', id: j.id, open: true }); // daemon bắt đầu xả bộ đệm
      await during(j, () => j.want === 'end' || !live(j), 1e7);
      if (live(j)) {
        T.end = now(); j.endAt = 0; await stopMic(j); T.closed = now(); r = await harvest(j);
        break;
      }
      // Trang tự ngắt, thường vì nghe thấy khoảng nghỉ. Giữ phần đã có, mở lại nếu còn tiếng nói.
      j.want = 'run'; if (feed) { feed.on = false; feed.queue = []; } out({ type: 'mic', id: j.id, open: false });
      r = await harvest(j, true); j.wantAt = 0;
      await during(j, () => j.wantAt && (j.want === 'more' || j.want === 'end'), 1e7);
      if (j.want === 'end') break;
      if (r.text) { parts.push(r.text); empty = 0; } else if (++empty === 3) throw fail('PAGE_MICROPHONE_FAILED', 'trang cứ tự đóng micro mà không ra chữ', true); // không có chặn này thì lặp mãi và giữ chỗ của lượt sau
      if (parts.length > 40) throw fail('PAGE_MICROPHONE_FAILED', 'trang liên tục tự đóng micro');
    }
    const all = [...parts, r.text].filter(Boolean).join(' ');
    if (!all && signedOut()) throw fail('SIGN_IN_NEEDED', 'trang chat đang đòi đăng nhập'); // hộp đăng nhập bật lên sau khi nghe xong
    out({ type: 'result', id: j.id, text: all, warn: j.warn, api: j.api, uses: [...j.uses], audioContext: j.ctx?.state, unlockedBy: j.unlock, settledBy: j.endAt && j.recipe?.end?.n >= 3 ? 'endSignal' : 'stillText',
      ms: { pageMicOpen: ms(0.01, T.micOpen), pageListening: Math.round(T.listening), micClose: ms(T.end, T.closed),
        pageProcessing: r.changed ? ms(T.end || 0, r.changed) : 0, settle: ms(r.changed || T.closed, now()) } });
    if (!all) return;
    // Người dùng đã nhận chữ. Theo dõi thêm để biết có cắt mất đuôi không, rồi chỉnh thời gian chờ cho lượt sau.
    await until(() => j.next || j.want === 'cancel' || text() !== r.text, 900);
    const late = text(), R = j.recipe || {}, isLate = late && late !== r.text;
    if (isLate) out({ type: 'late', id: j.id, text: [...parts, late].join(' ') });
    // Trang có báo "đang xử lý" thì tín hiệu nghỉ đáng tin, chờ thêm rất ít. Không báo thì giữ mức sàn cao hơn.
    const s = R.settle ?? 700, goal = Math.min(1500, Math.max(r.busy ? 180 : 300, r.gap * 2.5 + 100));
    const tail = R.tail ?? 900, tGoal = Math.min(2000, r.busy ? 250 : Math.max(600, r.after * 1.5 + 250));
    // Tin báo hết chữ: loại tin chỉ đến đúng một lần, sau cùng, và khác loại tin chở chữ. Ba lượt liền như nhau mới tin; sai một lần là học lại từ đầu.
    const once = !isLate && j.shapes.size > 1 && j.shapes.get(j.lastShape) === 1;
    const end = once ? { shape: j.lastShape, n: R.end?.shape === j.lastShape ? Math.min(9, R.end.n + 1) : 1 } : undefined;
    out({ type: 'recipe', recipe: { ...R, end, api: j.api, uses: [...j.uses], start: j.startDesc, stop: j.stopDesc || R.stop, hold: !!R.hold, output: describe(composer()), silentReady: j.silentReady, trusted: j.trusted, lead: j.input !== 'page' ? R.lead : leadFor(feed.late) > feed.want ? clampLead(leadFor(feed.late)) : Math.round((feed.want * 3 + clampLead(leadFor(feed.late))) / 4),
      settle: Math.round(isLate ? Math.min(1500, s * 2) : goal > s ? goal : (s * 2 + goal) / 3),
      tail: Math.round(isLate ? Math.min(2000, tail * 1.5) : tGoal > tail ? tGoal : (tail * 2 + tGoal) / 3) } });
  }

  // Người dùng tự bấm một lượt để dạy nút.
  async function doLearn(j) {
    out({ type: 'state', id: j.id, state: 'hãy bấm nút mic trên trang, đợi nghe xong rồi bấm dừng' });
    await during(j, () => j.isOpen, 60000, fail('PAGE_MICROPHONE_FAILED', 'trang không mở micro'));
    await untilHearing(j); out({ type: 'mic', id: j.id, open: true });
    await during(j, () => j.stopPress, 90000, fail('PAGE_NOT_RESPONDING', 'không thấy trang đóng micro'));
    await until(() => !live(j), 2500);
    j.recipe = { settle: 1200, tail: 1500, start: j.press.what };
    const r = await harvest(j); if (!r.text) throw fail('PAGE_RETURNED_NOTHING', 'trang không trả chữ nào');
    const recipe = { api: j.api, uses: [...j.uses], start: j.press.what, stop: j.stopPress.what, hold: j.press === j.stopPress, output: describe(composer()),
      settle: Math.round(Math.min(1500, Math.max(400, r.gap * 2.5))), tail: 900, silentReady: j.silentReady };
    out({ type: 'recipe', recipe }); out({ type: 'learned', id: j.id, text: r.text, recipe });
  }

  // Chẩn đoán: ghi mỗi lần ô nhập, nút hay micro đổi trạng thái. Chỉ khi gọi lệnh trace.
  function snap(j) {
    const s = JSON.stringify({ mic: live(j), nghi: !!j.startDesc && resting(j), bd: (b => b && [label(b), icon(b)?.slice(0, 14), b.className?.slice?.(0, 20), off(b)].join('~'))(j.startDesc && startBtn(j)), xin: j.asked, noi: [...deep()].filter(e => /dialog|alert|status/.test(e.getAttribute('role') || '') || /overlay-container|snack|toast/i.test(e.getAttribute('class') || '')).map(e => (e.innerText || '').trim().slice(0, 160)).filter(Boolean).slice(0, 3), sk: j.ev, o: [...deep()].filter(e => editable(e)).map(e => `${e.id || e.getAttribute('aria-label') || e.tagName}${e === boxEl ? '*' : ''}${visible(e) ? '' : '(ẩn)'}${e.closest('[inert]') ? '(inert)' : ''}${onTop(e) ? '^' : ''}: ${textOf(e).length} ${textOf(e).slice(-24)}`),
      nut: [...deep((composer() || document.body).closest('form,fieldset') || up(up(up(up(composer() || document.body) || document.body) || document.body) || document.body) || document.body)].filter(e => isBtn(e) && visible(e)).map(e => label(e).slice(0, 26) + (off(e) ? '(khóa)' : '')) });
    if (s !== j.snap) { j.snap = s; j.trace.push([Math.round(now() - j.t0), s]); }
  }
  async function run(j) {
    job = j; let bad = false, cancelled = false;
    try { await mayListen(j); if (j.input === 'page') warm(j); await (j.learn ? doLearn(j) : doJob(j)); }
    catch (e) {
      cancelled = e === CANCEL;
      // Hỏng lúc trang đang đòi đăng nhập thì lý do thật là chưa đăng nhập. `retry` tắt để không tải lại: mở cửa sổ ra là đăng nhập được ngay.
      if (!cancelled && signedOut()) e = fail('SIGN_IN_NEEDED', 'trang chat đang đòi đăng nhập');
      bad = !cancelled && e.retry; out({ type: 'error', id: j.id, code: e.code, error: String(e.message || e), retry: !!e.retry, audioContext: j.ctx?.state });
    }
    if (j.trace) out({ type: 'trace', id: j.id, trace: j.trace });
    // Dù lỗi gì cũng đưa trang về trạng thái nghỉ: micro đóng, ô nhập trống.
    // Đã bấm nút mà trang chưa kịp mở micro: đợi nó mở xong rồi mới bấm dừng. Bỏ đi ngay thì trang kẹt ở "đang ghi" và mọi lượt sau hỏng theo.
    if (j.T.press && !j.isOpen) await until(() => j.isOpen || j.fatal || (!j.asked && now() - j.T.press > 1500), 3000);
    j.over = true; let clean = false;
    try {
      const stuck = live(j) || (j.isOpen && !startBtn(j));
      if (live(j)) await stopMic(j).catch(() => {});
      j.tracks.forEach(t => t.stop());
      if (stuck && !j.learn) { if (!(await until(() => startBtn(j), 4000))) bad = true; else await until(text, 1200); }
      clean = !j.began || await clear(); // chưa đụng gì vào trang thì đừng xóa chữ người dùng gõ dở
      // Bấm dừng rồi trang vẫn trả nốt chữ. Câu đã hủy thì phải dọn cả phần đó: lượt sau mà thấy thì tưởng là chữ người dùng gõ dở, đem lưu.
      dropped = cancelled && j.isOpen;
      if (dropped) for (const end = now() + 1500; clean && now() < end && await until(text, 400);) clean = await clear();
      if (j.began) leftover = text();
    } catch {}
    const again = (bad || !clean) && !j.learn && now() + performance.timeOrigin - (+sessionStorage.voiceBridgeReload || 0) > 20000;
    if (feed) { closeReal(); feed.on = false; feed.mics.forEach(mic => mic.close().catch(() => {})); }
    job = null; out({ type: 'clean', id: j.id, clean, reload: again }); // báo trước là sẽ tải lại, để daemon không giao lượt mới đúng lúc đó
    if (again) {
      sessionStorage.voiceBridgeReload = performance.timeOrigin + now(); out({ type: 'state', state: 'trang kẹt, tải lại: ' + location.hostname }); location.reload();
    } else { detach(info()); if (dropped) detach(sweep()); }
  }
  // Trang chậm thì chữ của câu đã hủy còn tới sau cả lúc dọn. Người dùng đụng vào trang là thôi ngay.
  async function sweep() { if (await until(() => job || !dropped || text(), 10000) && !job && dropped) await clear(); }
  for (const t of ['keydown', 'pointerdown', 'paste', 'drop']) addEventListener(t, e => { if (e.isTrusted && !job) dropped = false; }, true);

  // Lời mời đăng nhập viết kiểu nào cũng nhận. Chỉ xét khi trang chưa dùng được, nên khớp rộng không sao.
  const SIGN_IN = /\b(log|sign) ?in\b|đăng nhập|登录|登入|登錄/i, SIGN_IN_PATH = /\/(log-?in|sign-?in|auth)(\/|$)/i;
  const asksToSignIn = () => SIGN_IN_PATH.test(location.pathname) || [...deep()].some(e => { if (!e.matches('button,[role=button],a[href]')) return false; const l = label(e); return l.length < 60 && SIGN_IN.test(l) && visible(e); });

  // Hộp thoại chặn cả trang mà đòi đăng nhập: hết lượt dùng thử, phiên hết hạn. Ô nhập và nút nằm sau nó vẫn còn, nhưng không dùng được.
  const isWall = e => e.matches('dialog:modal,[aria-modal=true]') && visible(e) && SIGN_IN.test(e.innerText);
  const walled = () => [...deep()].some(isWall);
  // Phải đăng nhập mới được dùng, kể cả trang cho đọc thử khi chưa đăng nhập (Gemini, ChatGPT). Dấu hiệu: một nút mang đúng tên "đăng nhập".
  // Khớp cả nhãn, không khớp một phần: "Sign in to another account" trong một menu không được làm trang đang đăng nhập bị chặn.
  const SIGN_IN_ONLY = /^(log ?in|sign ?in|đăng nhập|登录|登入|登錄)$/i;
  const isSignInButton = e => e.matches('button,[role=button],a[href]') && [e.getAttribute('aria-label'), e.innerText].some(t => SIGN_IN_ONLY.test((t || '').trim())) && visible(e);
  const offersSignIn = () => [...deep()].some(isSignInButton);
  // Cho `inspect`: vì sao trang bị coi là chưa đăng nhập. Quy tắc này là suy đoán, nên chặn nhầm thì phải xem được ngay phần tử nào gây ra.
  const whySignedOut = () => ({ path: SIGN_IN_PATH.test(location.pathname), buttons: [...deep()].filter(isSignInButton).slice(0, 3).map(e => [e.tagName, label(e).slice(0, 40), e.getAttribute('href')?.slice(0, 80)].filter(Boolean).join(' ')), walls: [...deep()].filter(isWall).slice(0, 2).map(e => e.innerText.slice(0, 120)) });
  const signedOut = () => SIGN_IN_PATH.test(location.pathname) || offersSignIn() || walled();

  // Báo tình trạng trước khi người dùng cần tới.
  async function info() {
    const usable = () => composer() && autoStart();
    if (!(await until(usable, 4000)) && asksToSignIn()) await tell(); // đừng để người dùng đợi đủ 15 giây mới biết là phải đăng nhập
    await until(usable, 11000);
    if (signedOut()) await until(() => !signedOut(), 3000); // trang vừa tải có thể hiện nút đăng nhập chốc lát trước khi nhận ra tài khoản
    await tell();
    // Nút đăng nhập cũng có thể hiện sau nút mic (Gemini lúc tải chậm): xem lại hai lần, thấy thì báo lại.
    if (!signedOut()) for (const wait of [2000, 6000]) setTimeout(() => signedOut() && detach(tell()), wait);
  }
  async function tell() {
    const mic = (await navigator.permissions.query({ name: 'microphone' }).catch(() => null))?.state;
    const s = job ? job.startEl : autoStart();
    const guest = signedOut(); // không báo nút thì engine chọn trang khác, hiện "Đăng nhập", và chỉ ẩn lại cửa sổ khi đã đăng nhập
    out({ type: 'info', ready: !!composer(), start: guest ? undefined : s && label(s).slice(0, 60), signIn: guest || (!(composer() && s) && asksToSignIn()), mic, active: navigator.userActivation.hasBeenActive, visible: document.visibilityState });
  }
  for (const t of ['click', 'keydown', 'pointerdown']) addEventListener(t, e => { if (job?.trace) (job.ev ||= []).push(`${t}${e.isTrusted ? '' : '(giả)'}>${(e.composedPath().find(isBtn) ? label(e.composedPath().find(isBtn)) : e.target.tagName + '.' + (e.target.className || '')).slice(0, 24)}${e.key ? ':' + e.key : ''}`); }, true);
  const note = s => { if (job?.trace) (job.ev ||= []).push(s); };
  for (const [o, k] of [[MediaDevices.prototype, 'enumerateDevices'], [Permissions.prototype, 'query'], [window, 'fetch'], [XMLHttpRequest.prototype, 'open'], [HTMLElement.prototype, 'showPopover'], [HTMLDialogElement.prototype, 'showModal'], [Element.prototype, 'animate'], [console, 'error'], [console, 'warn']]) {
    const real = o[k]; if (!real) continue;
    o[k] = function (...a) {
      const s = a.map(x => String(x?.url || x?.name || x)).join(',').replace(/\?[^,]*/g, '').slice(-70); note(`${k}(${s})`);
      const r = real.apply(this, a);
      if (job?.trace && k === 'fetch') r.then(() => note(`fetch về(${s})`), () => {});
      if (job?.trace && k === 'open') this.addEventListener('loadend', () => note(`xhr xong(${s})`));
      return r;
    };
  }
  const seen = new WeakSet(); hook(WebSocket.prototype, 'send', function (_, [d]) { // chỉ ghi độ dài, không ghi nội dung
    if (!job?.trace) return; if (typeof d === 'string' && d.length < 400) note(`ws gửi ${d.length}`); if (seen.has(this)) return; seen.add(this);
    this.addEventListener('message', e => note(`ws nhận ${shape(e.data)}`)); this.addEventListener('close', () => note('ws đóng'));
  });
  const keys = []; addEventListener('keydown', e => { if (e.isTrusted) keys.push(e.key + '>' + e.target.tagName); }, true);
  for (const t of ['error', 'unhandledrejection']) addEventListener(t, e => { if (job?.trace) (job.ev ||= []).push('LỖI ' + String(e.message || e.reason?.stack || e.reason).slice(0, 200)); });
  addEventListener('keydown', e => { if (e.key === 'F24' && e.isTrusted) { e.stopImmediatePropagation(); detach(info()); } }, true); // phím mở khóa của daemon: trang không cần thấy
  addEventListener('message', e => {
    if (e.source !== window || e.data?.voiceBridge !== 'in') return;
    const m = e.data.m;
    if (m.type === 'probe') { const go = () => detach(info()); if (document.body) go(); else addEventListener('DOMContentLoaded', go); }
    else if (m.type === 'words') { takeWords(m.words); detach(info()); }
    else if (m.type === 'refresh') { if (!job && !text()) location.reload(); } // đang có chữ người dùng gõ dở thì thôi, lần sau
    else if (m.type === 'focus') { const b = composer(); if (b) focus(b); }
    else if (m.type === 'inspect') detach((async () => {
      let frames = 0; const f = () => { frames++; requestAnimationFrame(f); }; requestAnimationFrame(f); await new Promise(r => setTimeout(r, 1000));
      const b = composer(), s = autoStart();
      out({ type: 'result', id: m.id, text: JSON.stringify({ url: location.origin + location.pathname, signedOut: whySignedOut(), visibility: document.visibilityState, framesPerSecond: frames, recentKeys: keys.slice(-5), hasFocus: document.hasFocus(), activation: navigator.userActivation.hasBeenActive, composer: b && describe(b), start: s && label(s),
        inputs: [...deep()].filter(editable).map(e => { const r = e.getBoundingClientRect(), c = getComputedStyle(e); let o = 1, hid = ''; for (let p = e; p; p = up(p)) { o *= +getComputedStyle(p).opacity; if (p.inert || p.getAttribute('aria-hidden') === 'true') hid = 'aria-hidden'; }
          return [e.tagName, e.id, e.getAttribute('data-testid'), (e.getAttribute('class') || '').slice(0, 60), [r.x, r.y, r.width, r.height].map(Math.round).join(), 'onTop=' + onTop(e), 'opacity=' + o, hid, c.pointerEvents, 'readOnly=' + (e.readOnly || e.disabled || ''), textOf(e).length].join(' | '); }), buttons: dump(b) }, null, 1) });
    })(), m.id); else if (m.type === 'begin') {
      const j = { id: m.id, recipe: m.learn ? null : m.recipe, learn: m.learn, input: m.input, tracks: [], uses: new Set(), T: {}, want: 'run', beat: now(), trace: m.trace && [], t0: now() };
      const old = job; if (old) old.want = 'cancel'; // lượt cũ còn kẹt: hủy nó rồi mới chạy
      detach(until(() => !job, 9000).then(() => (job ? out({ type: 'error', id: j.id, code: 'BUSY', error: 'trang đang bận lượt trước', retry: true }) : run(j))), j.id);
    } else if (m.type === 'pcm') { if (job?.id === m.id && feed) play(m); }
    else if (job?.id === m.id) {
      Object.assign(job, { want: m.want, next: m.next, beat: now(), wantAt: now() }); idle(); flush(); if (job.trace) snap(job); pulse();
    }
  });
})();
