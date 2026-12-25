// pdf.js, loaded only when a PDF is opened for marks.
import * as pdfjs from "pdfjs-dist";
import worker from "pdfjs-dist/build/pdf.worker.mjs?url";
import "pdfjs-dist/web/pdf_viewer.css";

pdfjs.GlobalWorkerOptions.workerSrc = worker;
// The viewer parts read the library from here, so it is set before they load.
(globalThis as { pdfjsLib?: unknown }).pdfjsLib = pdfjs;

const modes = {
  select: pdfjs.AnnotationEditorType.NONE,
  highlight: pdfjs.AnnotationEditorType.HIGHLIGHT,
  draw: pdfjs.AnnotationEditorType.INK,
  text: pdfjs.AnnotationEditorType.FREETEXT,
};
export type Tool = keyof typeof modes;

/**
 * Shows the PDF in `container` for marking. The file is not trusted: no XFA, no scripts,
 * no WebAssembly (the security policy forbids it) and no links out of the window.
 */
export async function openPdf(
  data: ArrayBuffer,
  container: HTMLDivElement,
  /** The pages are there; `markable` is false when the file forbids marks. */
  ready: (markable: boolean) => void,
  marked: () => void,
) {
  const { EventBus, PDFLinkService, PDFViewer } = await import("pdfjs-dist/web/pdf_viewer.mjs");
  const loading = pdfjs.getDocument({ data, enableXfa: false, useWasm: false });
  const file = await loading.promise;
  const events = new EventBus();
  const links = new PDFLinkService({ eventBus: events });
  links.externalLinkEnabled = false;
  const viewer = new PDFViewer({
    container,
    eventBus: events,
    linkService: links,
    annotationEditorHighlightColors: "yellow=#FFFF98,green=#53FFBC,blue=#80EBFF,pink=#FFCBE6,red=#FF4F5F",
  });
  links.setViewer(viewer);
  let manager: { commitOrRemove(): void } | undefined;
  events.on("annotationeditoruimanager", ({ uiManager }: { uiManager: typeof manager }) => (manager = uiManager));
  events.on("pagesinit", () => {
    viewer.currentScaleValue = "page-width";
    ready(!!manager);
  });
  // Its type says null only.
  (file.annotationStorage as { onSetModified: (() => void) | null }).onSetModified = marked;
  viewer.setDocument(file);
  links.setDocument(file);
  // Until the person zooms, the page keeps to the window's width.
  const watch = new ResizeObserver(() => {
    if (viewer.currentScaleValue === "page-width") viewer.currentScaleValue = "page-width";
  });
  watch.observe(container);

  return {
    use(tool: Tool) {
      viewer.annotationEditorMode = { mode: modes[tool] };
    },
    bigger: () => viewer.increaseScale(),
    smaller: () => viewer.decreaseScale(),
    /** A box still being typed in becomes a mark. */
    commit: () => manager?.commitOrRemove(),
    /** The PDF with its marks. */
    async bytes() {
      manager?.commitOrRemove();
      const found = await file.saveDocument();
      // The next mark is reported again.
      file.annotationStorage.resetModified();
      return found;
    },
    close() {
      watch.disconnect();
      viewer.setDocument(null as never);
      void loading.destroy();
    },
  };
}
