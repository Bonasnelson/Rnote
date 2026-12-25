import { isTauri } from "@tauri-apps/api/core";
import { mount } from "svelte";
import App from "./App.svelte";
import "./theme/theme.css";
import { drawing } from "./diagrams/diagrams";
import { connect } from "./write/link";

// The fake and its sample notes are only loaded outside the desktop app.
(isTauri() ? import("./start/tauri") : import("./demo")).then(({ engine: plain, shell }) => {
  const engine = drawing(plain);
  connect(engine);
  mount(App, { target: document.getElementById("app")!, props: { engine, shell } });
});
