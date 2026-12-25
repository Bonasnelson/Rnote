import { afterEach, expect, test, vi } from "vitest";
import { offerPrint } from "./print";

afterEach(() => vi.unstubAllGlobals());

/** Just enough of a page: printing only makes, adds and removes elements. */
function element(): any {
  const node: any = {
    className: "",
    children: [] as any[],
    querySelector: () => node.children.find((child: any) => child.className === "print-button") ?? null,
    append: (child: any) => (node.children.push(child), (child.parent = node)),
    prepend: (child: any) => (node.children.unshift(child), (child.parent = node)),
    remove: () => node.parent.children.splice(node.parent.children.indexOf(node), 1),
    cloneNode: () => ({ copyOf: node }),
  };
  return node;
}

test("prints a copy of the preview on its own, and takes it away afterwards", () => {
  const body = element();
  let after = () => {};
  const print = vi.fn(() => expect(body.children[0].children[0].copyOf).toBe(host));
  vi.stubGlobal("document", { createElement: element, body });
  vi.stubGlobal("window", { print, addEventListener: (_: string, run: () => void) => (after = run) });
  const host = element();

  offerPrint(host);
  offerPrint(host);
  expect(host.children).toHaveLength(1);
  host.children[0].onclick();

  expect(print).toHaveBeenCalledOnce();
  expect(body.children.map((child: any) => child.className)).toEqual(["print-page"]);
  after();
  expect(body.children).toEqual([]);
});
