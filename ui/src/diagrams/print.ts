// PDF through the system's print dialog, which keeps layout and pictures.

/** Prints a copy of the preview on its own, so that the window round it is left out. */
function print(host: HTMLElement) {
  const page = document.createElement("div");
  page.className = "print-page";
  page.append(host.cloneNode(true));
  document.body.append(page);
  window.addEventListener("afterprint", () => page.remove(), { once: true });
  window.print();
}

export function offerPrint(host: HTMLElement) {
  if (host.querySelector(".print-button")) return;
  const button = Object.assign(document.createElement("button"), { type: "button", className: "print-button", textContent: "Print or save as PDF" });
  button.onclick = () => print(host);
  host.prepend(button);
}
