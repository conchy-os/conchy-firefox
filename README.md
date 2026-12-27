# Conchy for Firefox

Bring your desktop colors and wallpaper to Firefox. Your homepage and new tabs share a local clock and greeting. Search stays in the address bar.

[Conchy OS](https://github.com/conchy-os/conchy-os) · [Shell](https://github.com/conchy-os/conchy-shell) · [Wallpaper](https://github.com/conchy-os/conchy-wallpaper)

![English new tab preview with a clock on the left and the Beacon lighthouse on the right](docs/media/tab.jpg)

*Preview rendered in Firefox with the bundled tab page, sample settings and the [Beacon wallpaper](https://github.com/conchy-os/conchy-wallpaper/blob/main/backgrounds/Beacon.png).*

## Personalize a new tab

The bottom-right control opens preferences for Russian or English, time of day greetings, an optional name, seconds, wallpaper visibility and clock position. Preferences are stored in the local Firefox profile. There is no weather service, IP lookup, browsing history access or external data collection.

## Build and test

Use Linux with a recent stable Rust toolchain, Node, jq and zip.

```sh
make check
make xpi
npx web-ext lint --source-dir extension
make install-user
```

The user installation puts the binary in `~/.local/bin` and registers `os.conchy.firefox` in `~/.mozilla/native-messaging-hosts`. System packages can run `make install` with `DESTDIR` set to a staging directory. The native host accepts only the Firefox extension ID firefox@conchy.os.

For local testing use a separate Firefox profile. In `about:debugging`, select This Firefox, Load Temporary Add-on and choose `extension/manifest.json`. Open a new tab. Temporary installs end on restart. Preserve the existing new-tab provider until the replacement has been tested.

## Release

Submit `dist/conchy-unsigned.xpi` to Mozilla for [unlisted signing](https://extensionworkshop.com/documentation/publish/signing-and-distribution-overview/). Use a new date-based manifest version for each submission. Distribute the resulting signed XPI. The signed artifact is separate from the native host. Firefox release requires signing.

In the destination profile select the built-in system theme, disable Tabliss, then install the signed XPI and accept its homepage and new tab changes. Verify a cold start, a new window and a new tab separately. Firefox can restore previous windows on startup if the user has chosen session restore. Keep that preference intact.

The Conchy Shell fallback stylesheet should be scoped to `:root:not([theme-effective-id="firefox@conchy.os"])`. On older manually themed profiles, back up chrome/userChrome.css and remove only the imports of conchy-userChrome.css and firefox-controls.css if those styles force static colors. Restart Firefox once after editing chrome files. Disable the extension and restore the imports and Tabliss to roll back.

## Data flow

The Rust host watches the parent directories with inotify to cover both atomic replacements and ordinary writes. It reads five colors from the Shell-generated $XDG_CONFIG_HOME/zed/themes/conchy-wallpaper.json. Zed does not need to be running. It reads the current wallpaper path from $XDG_STATE_HOME/conchy/wallpaper, falling back to /usr/share/backgrounds/conchy/Vigil.png. Standard XDG defaults apply.

The browser receives RGB strings and a locally re-encoded JPEG preview. Source paths and original metadata stay outside Firefox. PNG, JPEG and WebP files up to 64 MiB with dimensions at most 10000 by 10000 and within the decoder allocation budget are supported. A missing or unreadable image leaves a solid background. The extension cannot request arbitrary paths or run commands. It uses the Firefox theme, nativeMessaging and storage permissions. Native disconnects trigger a bounded reconnect delay. The clock stops while the tab is hidden.

To verify a release, change wallpaper twice while the new tab is open. Check the browser chrome and the tab independently, then open a second tab and check preference synchronization. Run `make check` to exercise native framing, image delivery and atomic file replacement.
