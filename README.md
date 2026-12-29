# Voice bridge

*[Tiếng Việt](README.vi.md)*

Hold `F9`, speak, let go: the text appears at your cursor, in any application.

Voice bridge uses the dictation button of a web chat you are already signed in to: Claude, Grok, ChatGPT or Gemini. No API key and no API fees. With Claude and Grok the text usually arrives 0.6 to 0.9 seconds after you let go.

<img src="docs/images/overlay.png" alt="The small pill shown while you speak: a sound wave and a timer" width="150">

<img src="docs/images/window.en.png" alt="The Voice bridge window: ready, three chat pages, the talk key and the microphone" width="420">

*Screenshots show sample data.*

## Before you install

- **Your voice goes to the chat page you choose**, under your own account and that provider's privacy policy. Do not dictate confidential material. Nothing is sent to us: [privacy policy](PRIVACY.md).
- **Chat providers did not design their pages for this.** They could limit an account that is used this way.
- Voice bridge only presses the dictation button. It never sends a chat message.

## What it runs on

| | Tested with |
|---|---|
| System | [Omarchy](https://omarchy.org) 4.6, with Hyprland 0.57. **Other Linux desktops are not supported yet**, except Ubuntu below |
| Ubuntu 22.04 and newer (GNOME) | **Test build.** It works on clean test machines; nobody has used it on a real computer yet |
| Browser | Chrome and Chromium 159, Brave 1.101 |
| Windows (x64, ARM64) | Used on a real Windows 11 x64 computer; ARM64 has only run on CI machines. The installer is not signed |
| macOS (Apple silicon, Intel) | **Test build.** It works on CI machines; nobody has used it on a real computer yet |

## Install

On Omarchy:

1. Download `voice-bridge-…-x86_64.pkg.tar.zst` from the [latest release](https://github.com/Lam-Hung-ai/voice-bridge/releases/latest), then install it:
   ```bash
   sudo pacman -U ~/Downloads/voice-bridge-*.pkg.tar.zst
   ```
2. Open **Voice bridge** from the app launcher. Read the first screen, pick the browser and account where you use the chat, and agree.
3. Add the extension to that same browser and account. It is not in the Chrome Web Store yet, so load it by hand:
   1. Open `chrome://extensions` and turn on **Developer mode**. Leave it on, or the browser disables the extension.
   2. Choose **Load unpacked** and pick `/usr/share/voice-bridge/extension`.
4. Go back to Voice bridge. When a chat page says **Sign in to use this page**, press **Sign in**. The extension allows the microphone for these pages; if you had blocked one, unblock it in the browser.
5. Click the **Try it** box on the main screen, hold `F9` and speak.

The first few sentences on each page are slower, because the app is learning how long that page takes.

### Ubuntu (test build)

1. From the [latest release](https://github.com/Lam-Hung-ai/voice-bridge/releases/latest), download `voice-bridge-…-ubuntu-amd64.deb`, then:
   ```bash
   sudo apt install ~/Downloads/voice-bridge-*-ubuntu-amd64.deb
   ```
2. **Log out and back in once**, so that GNOME picks up the Voice bridge helper. Then open **Voice bridge**.
3. Continue with steps 2 to 5 above. Use Google Chrome from its `.deb`; the Chromium snap cannot load the extension.

### Windows and macOS

1. From the [latest release](https://github.com/Lam-Hung-ai/voice-bridge/releases/latest), download the installer for your computer (`…-windows-x64-setup.exe`, `…-windows-arm64-setup.exe` or `…-macos-universal.dmg`) **and** `voice-bridge-extension-….zip`.
2. Install and open the app. The builds are not signed: on Windows choose **More info → Run anyway**; on macOS use **System Settings → Privacy & Security → Open Anyway**, and allow **Microphone** and **Accessibility**.
3. Unzip the extension into a folder you will keep, then load that folder as in step 3 above.
4. Continue with steps 4 and 5.

## Use

| Do this | To |
|---|---|
| Hold `F9`, speak, let go | Insert what you said at the cursor |
| Tap `F9` twice | Speak hands-free; tap again to finish |
| `Esc` while speaking | Cancel. **Undo** is offered for a few seconds |
| Open Voice bridge | Find earlier sentences, try a failed one again, change the key, microphone or language |

Closing the window keeps Voice bridge running. To stop it, use **Quit** in the settings or the tray.

## When something goes wrong

| What you see | What to do |
|---|---|
| Nothing happens when you hold the key | Open Voice bridge. If another program uses the key, it says which one; change the key in the settings |
| "This browser does not have the Voice bridge extension yet" | Do step 3 in the browser **and account** shown on that line |
| "No dictation button" | Press **Show page** and close any message on it. If the page is not in English, Vietnamese or Chinese, switch it to English |
| The text did not appear | The window changed while you waited. The text is in your clipboard and in the history |
| Something else | Use **Report a problem** at the bottom of the **Settings** tab. You can read everything before you send it |

## Update and remove

The app tells you when there is a new version. Install it like the first time, then quit Voice bridge, open it again, and restart the browser so that it picks up the new extension.

To remove it: `sudo pacman -R voice-bridge` on Omarchy, `sudo apt remove voice-bridge` on Ubuntu, **Settings → Apps** on Windows, or move the app to the Trash on macOS; then remove the extension in the browser. Your history and settings are kept; pacman prints how to delete them.

## More

Building from source and how it works: [developer notes](docs/13-cho-nguoi-phat-trien.md), in Vietnamese. License: [MIT](LICENSE). Voice bridge is not affiliated with Anthropic, xAI, OpenAI or Google.
