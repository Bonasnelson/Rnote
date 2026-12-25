// The real engine and shell, behind the same two interfaces as the fakes.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { open, save } from "@tauri-apps/plugin-dialog";
import { openUrl } from "@tauri-apps/plugin-opener";
import type { Engine } from "../engine/engine";
import type { Session, Shell } from "./shell";

export const engine: Engine = {
  call: (command, args) => invoke(command, args),
  on(event, handler) {
    const stop = listen(event, (message) => handler(message.payload as never));
    return () => void stop.then((unlisten) => unlisten());
  },
};

const frame = getCurrentWindow();

export const shell: Shell = {
  frame: {
    minimize: () => frame.minimize(),
    toggleMaximize: () => frame.toggleMaximize(),
    // Not destroy(): only close() lets the app ask about unsaved text.
    close: () => frame.close(),
    onMaximized(handler) {
      const read = () => void frame.isMaximized().then(handler, (error) => console.warn(error));
      const stop = frame.onResized(read);
      read();
      return () => void stop.then((unlisten) => unlisten());
    },
  },
  openUrl: (url) => openUrl(url),
  load: () => invoke<Session>("session_load"),
  saveLook: (look) => invoke("session_save_look", look),
  setTagColor: (name, color) => invoke("session_tag_color", { name, color }),
  openFolder: (path) => invoke("session_open_folder", { path }),
  setTitle: (title) => invoke("session_set_title", { title }),
  forgetFolder: (path) => invoke("session_forget_folder", { path }),
  saveTabs: (path, tabs, active) => invoke("session_save_tabs", { path, tabs, active }),
  pickFolder: () => open({ directory: true }),
  loadDrafts: () => invoke("session_load_drafts"),
  saveDrafts: (drafts) => invoke("session_save_drafts", { drafts }),
  onDrop(handler) {
    const stop = getCurrentWebview().onDragDropEvent((event) => {
      if (event.payload.type === "drop") handler(event.payload.paths);
    });
    return () => void stop.then((unlisten) => unlisten());
  },
  pickSave: (folder) =>
    save({
      defaultPath: folder ? `${folder}\\Untitled.md` : "Untitled.md",
      filters: [{ name: "Markdown", extensions: ["md"] }],
    }),
  onClose(ready) {
    const stop = listen("close_requested", async () => {
      if (await ready()) await invoke("session_close");
    });
    // Only once someone listens may the app hold the window open.
    void stop.then(() => invoke("session_hold_close"));
    return () => void stop.then((unlisten) => unlisten());
  },
};
