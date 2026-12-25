// Everything added to the editor for long, technical and academic writing.
import type { Extension } from "@codemirror/state";
import { codeSupport } from "./code";
import { outline } from "./outline";
import "./write.css";

export const writing: Extension = [codeSupport, outline];
