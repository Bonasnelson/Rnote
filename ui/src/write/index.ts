// Everything added to the editor for long, technical and academic writing.
import type { Extension } from "@codemirror/state";
import { blockEditing } from "./blocks";
import { codeSupport } from "./code";
import { comparing } from "./compare";
import { formulaPopup } from "./math";
import { outline } from "./outline";
import { splitEditing } from "./split";
import "./write.css";

export const writing: Extension = [codeSupport, outline, blockEditing, formulaPopup, splitEditing, comparing];
