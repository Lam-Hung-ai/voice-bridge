
export default class VoiceBridgeExtension {
    enable() {
        this._bridge = new VoiceBridge(trusted());
        this._bridge.enable();
    }

    disable() {
        this._bridge.disable();
        this._bridge = null;
    }
}
