"use strict";

const clients = new Set();
const state = {connected: false};
let retry = 1000;

function blend(a, b, weight) {
  return "#" + [1,3,5].map(i => {
    const channel = color => parseInt(color.slice(i, i + 2), 16);
    return Math.round(channel(a) * weight + channel(b) * (1 - weight))
      .toString(16).padStart(2, "0");
  }).join("");
}

function theme({bg, fg, panel, accent, edge}) {
  const selected = blend(accent, panel, .18);
  const dark = parseInt(bg.slice(3,5), 16) < 128;
  return {
    colors: {
      frame: bg, frame_inactive: bg, tab_background_text: fg,
      tab_selected: panel, tab_text: accent, tab_line: accent, tab_loading: accent,
      toolbar: panel, toolbar_text: fg, toolbar_field: bg,
      toolbar_field_text: fg, toolbar_field_border: edge,
      toolbar_field_focus: panel, toolbar_field_text_focus: fg,
      toolbar_field_border_focus: accent, toolbar_field_highlight: accent,
      toolbar_field_highlight_text: bg, toolbar_top_separator: bg,
      toolbar_bottom_separator: edge, toolbar_vertical_separator: edge,
      popup: panel, popup_text: fg, popup_border: edge,
      popup_highlight: selected, popup_highlight_text: fg,
      sidebar: bg, sidebar_text: fg, sidebar_border: edge,
      sidebar_highlight: selected, sidebar_highlight_text: fg,
      icons: fg, icons_attention: accent, button_background_hover: selected,
      button_background_active: blend(accent, panel, .30),
      ntp_background: bg, ntp_text: fg
    },
    properties: {color_scheme: dark ? "dark" : "light"}
  };
}

function publish(patch) {
  Object.assign(state, patch);
  for (const port of clients) port.postMessage(patch);
}

browser.runtime.onConnect.addListener(port => {
  if (port.name !== "newtab" || port.sender.url !== browser.runtime.getURL("tab.html")) return;
  clients.add(port);
  port.onDisconnect.addListener(() => clients.delete(port));
  port.postMessage(state);
});

function connect() {
  const native = browser.runtime.connectNative("os.conchy.firefox");
  native.onMessage.addListener(message => {
    retry = 1000;
    if (message.colors) {
      browser.theme.update(theme(message.colors)).catch(error => console.error(error));
    }
    publish({...message, connected:true});
  });
  native.onDisconnect.addListener(() => {
    publish({connected:false});
    setTimeout(connect, retry);
    retry = Math.min(60000, retry * 2);
  });
}
connect();
