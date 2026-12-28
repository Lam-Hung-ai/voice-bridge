
function init() {
    let bridge = null;
    return {
        enable() {
            bridge = new VoiceBridge(trusted());
            bridge.enable();
        },
        disable() {
            bridge.disable();
            bridge = null;
        },
    };
}
