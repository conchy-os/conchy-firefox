.PHONY: all host xpi install check
all: host xpi
host:
	cargo build --locked --release
xpi:
	mkdir -p dist
	cd extension && zip -Xq ../dist/conchy-unsigned.xpi manifest.json background.js tab.html tab.css tab.js
install: host
	install -Dm755 "$${CARGO_TARGET_DIR:-target}/release/conchy-firefox" "$(DESTDIR)/usr/bin/conchy-firefox"
	install -Dm644 packaging/os.conchy.firefox.json "$(DESTDIR)/usr/lib/mozilla/native-messaging-hosts/os.conchy.firefox.json"
check:
	cargo fmt --check
	cargo clippy --locked --all-targets -- -D warnings
	cargo test --locked
	node --check extension/background.js
	node --check extension/tab.js
	jq -e '.chrome_url_overrides.newtab == "tab.html" and .chrome_settings_overrides.homepage == .chrome_url_overrides.newtab' extension/manifest.json

.PHONY: install-user
install-user: host
	install -Dm755 "$${CARGO_TARGET_DIR:-target}/release/conchy-firefox" "$(HOME)/.local/bin/conchy-firefox"
	mkdir -p "$(HOME)/.mozilla/native-messaging-hosts"
	jq --arg path "$(HOME)/.local/bin/conchy-firefox" '.path=$$path' packaging/os.conchy.firefox.json >"$(HOME)/.mozilla/native-messaging-hosts/os.conchy.firefox.json"
