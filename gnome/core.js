// Phần lõi của tiện ích GNOME Shell: những việc trên GNOME chỉ chính màn hình làm việc làm được, đưa ra cho ứng dụng qua D-Bus.
// Một lõi cho cả hai kiểu nạp mã (GNOME 42–44 và 45 trở lên): `build.sh` ghép nó vào giữa phần đầu và phần đuôi tương ứng, nên ở đây
// không có `import`; `Gio`, `GLib`, `GObject`, `Meta`, `Shell`, `St`, `Clutter`, `Main` là do phần đầu khai.

const BUS_NAME = 'io.github.lam_hung_ai.VoiceBridge.Shell';
const BUS_PATH = '/io/github/lam_hung_ai/VoiceBridge/Shell';
/** Chỉ hai chương trình này được gọi: dịch vụ này gõ được phím và đọc ghi clipboard, không phải thứ để app nào cũng dùng. */
const TRUSTED = ['/usr/bin/voice-bridge', '/usr/bin/vbctl'];
/** Trả clipboard cũ sau chừng này: ứng dụng đích đã kịp đọc. Cùng cách với Windows, macOS (QD-S3-03). */
const RESTORE_AFTER_MS = 2000;
/** Giữ phím lâu hơn thế này thì coi như đã lỡ lần nhả, đừng giữ bàn phím của người dùng mãi. */
const LONGEST_HOLD_MS = 10 * 60 * 1000;
/** Clipboard to hơn thế này thì không giữ lại hộ. */
const LARGEST_KEPT = 16 * 1024 * 1024;

const INTERFACE = `
<node>
  <interface name="${BUS_NAME}">
    <method name="GrabTalkKey"><arg type="s" direction="in" name="accelerator"/><arg type="au" direction="in" name="release_keys"/><arg type="b" direction="out" name="ok"/></method>
    <method name="ReleaseKeys"/>
    <method name="HoldCancel"><arg type="b" direction="in" name="hold"/></method>
    <signal name="Talk"><arg type="b" name="pressed"/><arg type="t" name="monotonic_us"/></signal>
    <signal name="Cancel"><arg type="t" name="monotonic_us"/></signal>
    <method name="FocusedWindow"><arg type="s" direction="out" name="window"/></method>
    <method name="Locked"><arg type="b" direction="out" name="locked"/></method>
    <method name="Paste"><arg type="s" direction="in" name="text"/><arg type="b" direction="out" name="pasted"/></method>
    <method name="Copy"><arg type="s" direction="in" name="text"/></method>
    <method name="Windows"><arg type="a(sssu)" direction="out" name="windows"/></method>
    <method name="ExpectHidden"><arg type="s" direction="in" name="host"/><arg type="b" direction="in" name="keep_drawing"/></method>
    <method name="Hide"><arg type="s" direction="in" name="window"/><arg type="b" direction="in" name="keep_drawing"/><arg type="b" direction="out" name="ok"/></method>
    <method name="Show"><arg type="s" direction="in" name="window"/><arg type="b" direction="out" name="ok"/></method>
    <method name="Close"><arg type="s" direction="in" name="window"/><arg type="b" direction="out" name="ok"/></method>
    <method name="Notify"><arg type="s" direction="in" name="title"/><arg type="s" direction="in" name="body"/><arg type="u" direction="in" name="millis"/></method>
    <method name="Dismiss"/>
  </interface>
</node>`;

/** Từ GNOME 48 mutter báo cả lúc nhả phím tắt. Cũ hơn thì chỉ báo lúc nhấn. */
const tellsRelease = () => GObject.signal_lookup('accelerator-deactivated', Meta.Display) !== 0;

/** Bài thử chạy trình khách ở chỗ khác `/usr/bin`: thêm đường dẫn qua biến môi trường của chính gnome-shell, do chủ phiên đặt. */
const trusted = () => [...TRUSTED, ...(GLib.getenv('VOICE_BRIDGE_TRUSTED')?.split(':') ?? [])];

class VoiceBridge {
    constructor(trusted) {
        this._trusted = trusted;
        this._signals = [];
        this._sources = new Set();
        this._hidden = new Map(); // cửa sổ đang giấu → cách giấu
        this._expected = null;
        this._client = null;
        // Số thứ tự cửa sổ đếm lại từ đầu ở mỗi phiên. Gắn thêm mã của lần chạy này, để mã cửa sổ ứng dụng còn nhớ từ phiên
        // trước không bao giờ trỏ nhầm vào một cửa sổ khác của người dùng.
        this._run = GLib.uuid_string_random().slice(0, 8);
    }

    _id(window) {
        return `${this._run}.${window.get_stable_sequence()}`;
    }

    enable() {
        this._dbus = Gio.DBusExportedObject.wrapJSObject(INTERFACE, this);
        this._dbus.export(Gio.DBus.session, BUS_PATH);
        this._owner = Gio.bus_own_name_on_connection(Gio.DBus.session, BUS_NAME, Gio.BusNameOwnerFlags.NONE, null, null);
        this._connect(global.display, 'accelerator-activated', (_display, action) => this._activated(action));
        if (tellsRelease())
            this._connect(global.display, 'accelerator-deactivated', (_display, action) => this._deactivated(action));
        this._connect(global.window_manager, 'map', (_wm, actor) => this._mapped(actor));
    }

    disable() {
        this.ReleaseKeys();
        this._forgetClient();
        for (const window of [...this._hidden.keys()])
            this._reveal(window);
        this.Dismiss();
        this._pill?.destroy();
        this._pill = null;
        this._catcher?.destroy();
        this._catcher = null;
        for (const [object, id] of this._signals)
            object.disconnect(id);
        this._signals = [];
        for (const id of this._sources)
            GLib.source_remove(id);
        this._sources.clear();
        if (this._owner)
            Gio.bus_unown_name(this._owner);
        this._owner = 0;
        this._dbus?.unexport();
        this._dbus = null;
        this._keyboard = null;
    }

    _connect(object, signal, handler) {
        this._signals.push([object, object.connect(signal, handler)]);
    }

    _later(millis, run) {
        const id = GLib.timeout_add(GLib.PRIORITY_DEFAULT, millis, () => {
            this._sources.delete(id);
            run();
            return GLib.SOURCE_REMOVE;
        });
        this._sources.add(id);
        return id;
    }

    _cancelLater(id) {
        if (id && this._sources.delete(id))
            GLib.source_remove(id);
    }

    // ---------- ai được gọi ----------

    _allowed(invocation) {
        try {
            const sender = invocation.get_sender();
            const reply = Gio.DBus.session.call_sync('org.freedesktop.DBus', '/org/freedesktop/DBus', 'org.freedesktop.DBus',
                'GetConnectionUnixProcessID', new GLib.Variant('(s)', [sender]), new GLib.VariantType('(u)'),
                Gio.DBusCallFlags.NONE, 1000, null);
            const [pid] = reply.deepUnpack();
            if (this._trusted.includes(GLib.file_read_link(`/proc/${pid}/exe`)))
                return true;
        } catch (error) {
            logError(error, 'voice-bridge: không biết ai đang gọi');
        }
        invocation.return_dbus_error('org.freedesktop.DBus.Error.AccessDenied', 'only Voice bridge may call this');
        return false;
    }

    /** Ứng dụng tắt hay bị giết thì trả phím lại ngay, không để nuốt mất phím của người dùng. */
    _follow(sender) {
        if (this._client?.sender === sender)
            return;
        this._forgetClient();
        const watch = Gio.bus_watch_name_on_connection(Gio.DBus.session, sender, Gio.BusNameWatcherFlags.NONE, null, () => {
            this.ReleaseKeys();
            this._forgetClient();
        });
        this._client = {sender, watch};
    }

    _forgetClient() {
        if (this._client)
            Gio.bus_unwatch_name(this._client.watch);
        this._client = null;
    }

    _emit(signal, parameters) {
        if (this._client)
            Gio.DBus.session.emit_signal(this._client.sender, BUS_PATH, BUS_NAME, signal, parameters);
    }

    // ---------- phím ----------

    _grab(accelerator) {
        let flags = Meta.KeyBindingFlags.IGNORE_AUTOREPEAT ?? Meta.KeyBindingFlags.NONE;
        if (tellsRelease())
            flags |= Meta.KeyBindingFlags.TRIGGER_RELEASE;
        const action = global.display.grab_accelerator(accelerator, flags);
        if (action === Meta.KeyBindingAction.NONE)
            return null;
        const name = Meta.external_binding_name_for_action(action);
        Main.wm.allowKeybinding(name, Shell.ActionMode.NORMAL | Shell.ActionMode.OVERVIEW | Shell.ActionMode.POPUP);
        return action;
    }

    _ungrab(action) {
        if (action !== null && action !== undefined)
            global.display.ungrab_accelerator(action);
    }

    /** `releaseKeys`: mã phím (keysym) của phím chính và các phím bổ trợ; nhả bất kỳ phím nào trong đó là nhả phím nói. */
    GrabTalkKeyAsync([accelerator, releaseKeys], invocation) {
        if (!this._allowed(invocation))
            return;
        this._follow(invocation.get_sender());
        this._ungrab(this._talk);
        this._talk = this._grab(accelerator);
        this._releaseKeys = releaseKeys;
        invocation.return_value(new GLib.Variant('(b)', [this._talk !== null]));
    }

    ReleaseKeysAsync(_parameters, invocation) {
        if (!this._allowed(invocation))
            return;
        this.ReleaseKeys();
        invocation.return_value(null);
    }

    ReleaseKeys() {
        this._release();
        this._ungrab(this._talk);
        this._ungrab(this._cancel);
        this._talk = null;
        this._cancel = null;
    }

    HoldCancelAsync([hold], invocation) {
        if (!this._allowed(invocation))
            return;
        if (hold && (this._cancel === null || this._cancel === undefined))
            this._cancel = this._grab('Escape');
        else if (!hold) {
            this._ungrab(this._cancel);
            this._cancel = null;
        }
        invocation.return_value(null);
    }

    _activated(action) {
        if (action === this._cancel) {
            this._emit('Cancel', new GLib.Variant('(t)', [GLib.get_monotonic_time()]));
        } else if (action === this._talk && !this._held) {
            this._held = true;
            this._emit('Talk', new GLib.Variant('(bt)', [true, GLib.get_monotonic_time()]));
            this._watchdog = this._later(LONGEST_HOLD_MS, () => this._release());
            if (!tellsRelease())
                this._catchRelease();
        }
    }

    _deactivated(action) {
        if (action === this._talk)
            this._release();
    }

    _release() {
        if (!this._held)
            return;
        this._held = false;
        this._cancelLater(this._watchdog);
        if (this._modal) {
            Main.popModal(this._modal);
            this._modal = null;
        }
        this._emit('Talk', new GLib.Variant('(bt)', [false, GLib.get_monotonic_time()]));
    }

    /** GNOME trước 48: giữ bàn phím trong lúc người dùng giữ phím nói, để thấy được lúc họ nhả. */
    _catchRelease() {
        if (!this._catcher) {
            this._catcher = new St.Widget({reactive: true, can_focus: true, width: 1, height: 1, x: -10, y: -10});
            Main.uiGroup.add_child(this._catcher);
            this._connectCatcher();
        }
        const grab = Main.pushModal(this._catcher, {actionMode: Shell.ActionMode.NORMAL});
        // GNOME 42 trở lên trả về đối tượng giữ; không giữ được thì coi như bấm một cái là xong.
        if (!grab || grab.get_seat_state?.() === Clutter.GrabState.NONE) {
            if (grab)
                Main.popModal(grab);
            this._release();
            return;
        }
        this._modal = grab;
        this._catcher.grab_key_focus();
    }

    _connectCatcher() {
        this._catcher.connect('key-release-event', (_actor, event) => {
            if (this._releaseKeys.includes(event.get_key_symbol()))
                this._release();
            return Clutter.EVENT_STOP;
        });
        this._catcher.connect('key-press-event', (_actor, event) => {
            if (event.get_key_symbol() === Clutter.KEY_Escape)
                this._emit('Cancel', new GLib.Variant('(t)', [GLib.get_monotonic_time()]));
            return Clutter.EVENT_STOP;
        });
    }

    // ---------- cửa sổ ----------

    _windows() {
        return global.get_window_actors()
            .map(actor => actor.meta_window)
            .filter(window => window && window.get_window_type() === Meta.WindowType.NORMAL);
    }

    _find(id) {
        return this._windows().find(window => this._id(window) === id);
    }

    FocusedWindowAsync(_parameters, invocation) {
        if (!this._allowed(invocation))
            return;
        const window = global.display.focus_window;
        invocation.return_value(new GLib.Variant('(s)', [window ? this._id(window) : '']));
    }

    LockedAsync(_parameters, invocation) {
        if (!this._allowed(invocation))
            return;
        invocation.return_value(new GLib.Variant('(b)', [Main.sessionMode.isLocked]));
    }

    WindowsAsync(_parameters, invocation) {
        if (!this._allowed(invocation))
            return;
        const list = this._windows().map(window => [
            this._id(window),
            window.get_wm_class() ?? '',
            window.get_title() ?? '',
            Math.max(window.get_pid(), 0),
        ]);
        invocation.return_value(new GLib.Variant('(a(sssu))', [list]));
    }

    ExpectHiddenAsync([host, keepDrawing], invocation) {
        if (!this._allowed(invocation))
            return;
        // Cửa sổ ứng dụng của trình duyệt nhân Chromium mang tên `<trình duyệt>-<tên miền>__<đường dẫn>-<profile>`.
        this._cancelLater(this._expected?.timeout);
        this._expected = host ? {mark: `-${host}__`, keepDrawing, previous: global.display.focus_window} : null;
        if (this._expected)
            this._expected.timeout = this._later(15000, () => (this._expected = null));
        invocation.return_value(null);
    }

    _mapped(actor) {
        const window = actor.meta_window;
        const expected = this._expected;
        if (!expected || !window?.get_wm_class()?.includes(expected.mark))
            return;
        this._expected = null;
        this._cancelLater(expected.timeout);
        this._conceal(window, expected.keepDrawing);
        if (expected.previous && expected.previous !== window)
            expected.previous.activate(global.get_current_time());
    }

    /** `keepDrawing`: trang chỉ chạy khi được vẽ, nên không thu nhỏ mà làm trong suốt và đẩy xuống đáy. */
    _conceal(window, keepDrawing) {
        if (!this._hidden.has(window)) {
            Object.defineProperty(window, 'skip_taskbar', {configurable: true, get: () => true});
            const gone = window.connect('unmanaged', () => this._hidden.delete(window));
            this._hidden.set(window, {gone, keepDrawing});
        }
        this._hidden.get(window).keepDrawing = keepDrawing;
        const actor = window.get_compositor_private();
        if (keepDrawing) {
            actor?.set_opacity(0);
            window.lower();
        } else {
            window.minimize();
        }
    }

    _reveal(window) {
        const state = this._hidden.get(window);
        if (!state)
            return;
        this._hidden.delete(window);
        window.disconnect(state.gone);
        delete window.skip_taskbar;
        window.get_compositor_private()?.set_opacity(255);
    }

    HideAsync([id, keepDrawing], invocation) {
        if (!this._allowed(invocation))
            return;
        const window = this._find(id);
        if (window)
            this._conceal(window, keepDrawing);
        invocation.return_value(new GLib.Variant('(b)', [Boolean(window)]));
    }

    ShowAsync([id], invocation) {
        if (!this._allowed(invocation))
            return;
        const window = this._find(id);
        if (window) {
            this._reveal(window);
            window.unminimize();
            Main.activateWindow(window);
        }
        invocation.return_value(new GLib.Variant('(b)', [Boolean(window)]));
    }

    CloseAsync([id], invocation) {
        if (!this._allowed(invocation))
            return;
        const window = this._find(id);
        window?.delete(global.get_current_time());
        invocation.return_value(new GLib.Variant('(b)', [Boolean(window)]));
    }

    // ---------- clipboard và dán ----------

    PasteAsync([text], invocation) {
        if (!this._allowed(invocation))
            return;
        const window = global.display.focus_window;
        const clipboard = St.Clipboard.get_default();
        const done = pasted => invocation.return_value(new GLib.Variant('(b)', [pasted]));
        if (!window || Main.sessionMode.isLocked) {
            this._setText(text);
            done(false);
            return;
        }
        this._saveClipboard(clipboard, saved => {
            this._setText(text);
            // Đợi một nhịp cho clipboard đổi chủ xong rồi mới gõ phím dán.
            this._later(30, () => {
                this._shiftInsert();
                done(true);
                this._cancelLater(this._restore);
                this._restore = this._later(RESTORE_AFTER_MS, () => this._restoreClipboard(clipboard, saved));
            });
        });
    }

    CopyAsync([text], invocation) {
        if (!this._allowed(invocation))
            return;
        this._cancelLater(this._restore); // chữ này phải nằm lại, đừng trả clipboard cũ đè lên
        this._saved = null;
        this._setText(text);
        invocation.return_value(null);
    }

    _setText(text) {
        const clipboard = St.Clipboard.get_default();
        // Cả hai: ứng dụng thường dán CLIPBOARD, terminal dán PRIMARY khi bấm Shift+Insert.
        clipboard.set_text(St.ClipboardType.CLIPBOARD, text);
        clipboard.set_text(St.ClipboardType.PRIMARY, text);
    }

    /** Giữ lại thứ người dùng đang có trên clipboard. Đang có một lần dán chưa trả thì giữ bản cũ nhất. */
    _saveClipboard(clipboard, then) {
        if (this._saved) {
            then(this._saved);
            return;
        }
        const types = clipboard.get_mimetypes(St.ClipboardType.CLIPBOARD);
        const wanted = ['text/plain;charset=utf-8', 'UTF8_STRING', 'text/plain', 'image/png', 'text/uri-list']
            .find(type => types.includes(type));
        if (!wanted) {
            then(null);
            return;
        }
        clipboard.get_content(St.ClipboardType.CLIPBOARD, wanted, (_clipboard, bytes) => {
            // Chép ra bản của mình ngay: vùng nhớ kia chỉ sống trong lúc gọi lại, giữ nó rồi đưa lại là GNOME Shell sập.
            const fits = bytes && bytes.get_size() <= LARGEST_KEPT;
            this._saved = fits ? {type: wanted, bytes: new GLib.Bytes(bytes.toArray())} : null;
            then(this._saved);
        });
    }

    _restoreClipboard(clipboard, saved) {
        this._saved = null;
        if (saved)
            clipboard.set_content(St.ClipboardType.CLIPBOARD, saved.type, saved.bytes);
        else
            clipboard.set_text(St.ClipboardType.CLIPBOARD, '');
    }

    _shiftInsert() {
        this._keyboard ??= Clutter.get_default_backend().get_default_seat()
            .create_virtual_device(Clutter.InputDeviceType.KEYBOARD_DEVICE);
        const press = (key, state) => this._keyboard.notify_keyval(GLib.get_monotonic_time(), key, state);
        press(Clutter.KEY_Shift_L, Clutter.KeyState.PRESSED);
        press(Clutter.KEY_Insert, Clutter.KeyState.PRESSED);
        press(Clutter.KEY_Insert, Clutter.KeyState.RELEASED);
        press(Clutter.KEY_Shift_L, Clutter.KeyState.RELEASED);
    }

    // ---------- khung báo ----------

    NotifyAsync([title, body, millis], invocation) {
        if (!this._allowed(invocation))
            return;
        this._notify(title, body, millis);
        invocation.return_value(null);
    }

    _notify(title, body, millis) {
        if (!this._pill) {
            this._pill = new St.Label({
                style: 'background-color: rgba(30, 30, 30, 0.94); color: #ffffff; border-radius: 22px;'
                    + ' padding: 10px 20px; font-size: 11pt; text-align: center;',
            });
            // Không khai là "chrome", để nó không chặn cú bấm nào của người dùng.
            Main.uiGroup.add_child(this._pill);
        }
        this._pill.text = body ? `${title}\n${body}` : title;
        const index = global.display.get_current_monitor();
        const monitor = Main.layoutManager.monitors[index] ?? Main.layoutManager.primaryMonitor;
        const [, width] = this._pill.get_preferred_width(-1);
        const [, height] = this._pill.get_preferred_height(width);
        this._pill.set_position(Math.round(monitor.x + (monitor.width - width) / 2), monitor.y + monitor.height - height - 72);
        Main.uiGroup.set_child_above_sibling(this._pill, null);
        this._pill.show();
        this._cancelLater(this._fade);
        this._fade = millis ? this._later(millis, () => this._pill?.hide()) : 0;
    }

    DismissAsync(_parameters, invocation) {
        if (!this._allowed(invocation))
            return;
        this.Dismiss();
        invocation.return_value(null);
    }

    Dismiss() {
        this._cancelLater(this._fade);
        this._pill?.hide();
    }
}
