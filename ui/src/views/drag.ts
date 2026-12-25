// Dragging by pointer events: the app window keeps HTML drag and drop for files.

/** Calls `dropped` with how far it was dragged and the `data-drop` it was left on. */
export function draggable(dropped: (dx: number, under: string | undefined) => void) {
  return (node: HTMLElement) => {
    function down(start: PointerEvent) {
      if (start.button !== 0 || (start.target as Element).closest("select, input")) return;
      let moved = false;
      const move = (event: PointerEvent) => {
        const dx = event.clientX - start.clientX;
        const dy = event.clientY - start.clientY;
        if (!moved && Math.hypot(dx, dy) < 6) return;
        moved = true;
        node.style.transform = `translate(${dx}px, ${dy}px)`;
        node.style.zIndex = "2";
        node.style.pointerEvents = "none";
      };
      const end = (event: PointerEvent) => {
        window.removeEventListener("pointermove", move);
        window.removeEventListener("pointerup", end);
        window.removeEventListener("pointercancel", end);
        if (!moved) return;
        const under = document.elementFromPoint(event.clientX, event.clientY)?.closest<HTMLElement>("[data-drop]")?.dataset.drop;
        node.style.transform = node.style.zIndex = node.style.pointerEvents = "";
        // Letting go after a drag is not a click.
        const swallow = (click: Event) => (click.stopPropagation(), click.preventDefault());
        window.addEventListener("click", swallow, { capture: true, once: true });
        setTimeout(() => window.removeEventListener("click", swallow, { capture: true }));
        if (event.type === "pointerup") dropped(event.clientX - start.clientX, under);
      };
      window.addEventListener("pointermove", move);
      window.addEventListener("pointerup", end);
      window.addEventListener("pointercancel", end);
    }
    node.addEventListener("pointerdown", down);
    return () => node.removeEventListener("pointerdown", down);
  };
}
