import { isTauri } from "@tauri-apps/api/core";
import { mount } from "svelte";
import App from "./App.svelte";
import "./theme/theme.css";
import { drawWith } from "./write/draw";

// The fake and its sample notes are only loaded outside the desktop app.
(isTauri() ? import("./start/tauri") : import("./demo")).then(({ engine, shell }) => {
  drawWith((text) => engine.call("render", { path: "formula.md", text }));
  mount(App, { target: document.getElementById("app")!, props: { engine, shell } });
});
