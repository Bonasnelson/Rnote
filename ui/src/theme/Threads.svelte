<!-- The light behind the panels: threads, as between linked notes. It carries no information. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { still } from "./motion";
  import { drawn, flow, fragment, STEPS, THREADS, typing, vertex } from "./threads";

  let canvas: HTMLCanvasElement;

  onMount(() => {
    // The page is complete without the threads, so a computer without WebGL just shows the plain canvas.
    const gl = canvas.getContext("webgl2", { antialias: false, powerPreference: "low-power" });
    if (!gl) return;
    let place: (name: string) => WebGLUniformLocation | null;
    let now = { push: 0, speed: 0, clock: 0 };
    /** When the threads began to draw in; null once they are complete. */
    let begun: number | null = still() || document.hidden ? null : performance.now();
    let frame = 0;
    let last = 0;

    function build() {
      const program = gl!.createProgram();
      for (const [kind, source] of [[gl!.VERTEX_SHADER, vertex], [gl!.FRAGMENT_SHADER, fragment]] as const) {
        const shader = gl!.createShader(kind)!;
        gl!.shaderSource(shader, source);
        gl!.compileShader(shader);
        gl!.attachShader(program, shader);
      }
      gl!.linkProgram(program);
      if (!gl!.getProgramParameter(program, gl!.LINK_STATUS) && !gl!.isContextLost()) console.warn("The threads cannot be drawn");
      gl!.useProgram(program);
      place = (name) => gl!.getUniformLocation(program, name);
      gl!.enable(gl!.BLEND);
      // Drawing over, never adding light: words on the panels keep their contrast.
      gl!.blendFunc(gl!.ONE, gl!.ONE_MINUS_SRC_ALPHA);
    }
    /** The page turns each token into a colour, and one pixel of it gives the numbers. */
    function paint() {
      const pixel = new OffscreenCanvas(4, 1).getContext("2d", { willReadFrequently: true })!;
      for (let i = 0; i < 4; i++) {
        canvas.style.color = `var(--thread-${i + 1})`;
        pixel.fillStyle = getComputedStyle(canvas).color;
        pixel.fillRect(i, 0, 1, 1);
      }
      const rgba = pixel.getImageData(0, 0, 4, 1).data;
      gl!.uniform3fv(place("colors"), [...rgba].filter((_, i) => i % 4 < 3).map((c) => c / 255));
    }
    /**
     * One pixel of light for one CSS pixel, also on a sharper screen: light this soft looks the same there, and at 150%
     * scaling it is under half the work. So a change of screen scale needs nothing new either.
     */
    function measure() {
      canvas.width = canvas.clientWidth;
      canvas.height = canvas.clientHeight;
      gl!.viewport(0, 0, canvas.width, canvas.height);
      gl!.uniform2f(place("size"), canvas.width, canvas.height);
    }
    function draw() {
      gl!.uniform1f(place("clock"), now.clock);
      gl!.uniform1f(place("shown"), begun === null ? 1 : drawn(performance.now() - begun));
      gl!.clear(gl!.COLOR_BUFFER_BIT);
      gl!.drawArraysInstanced(gl!.TRIANGLE_STRIP, 0, (STEPS + 1) * 2, THREADS);
    }

    function run(time: number) {
      now = flow(now, Math.max(0, time - last) / 1000);
      last = time;
      if (begun !== null && performance.now() - begun >= 800) begun = null;
      draw();
      frame = now.speed || now.push || begun !== null ? requestAnimationFrame(run) : 0;
    }
    function wake() {
      if (still() || document.hidden || !canvas.width) return;
      now.push = 1;
      if (frame) return;
      last = performance.now();
      frame = requestAnimationFrame(run);
    }
    /** Stops at once, with the threads complete. */
    function rest() {
      if (!frame) return;
      cancelAnimationFrame(frame);
      frame = 0;
      now = { ...now, push: 0, speed: 0 };
      begun = null;
      draw();
    }
    function press(event: KeyboardEvent) {
      const to = event.target as HTMLElement;
      const { key, ctrlKey, altKey, metaKey } = event;
      if (typing({ key, ctrlKey, altKey, metaKey, writes: to.isContentEditable || /^(INPUT|TEXTAREA)$/.test(to.tagName) })) rest();
    }
    const hide = () => document.hidden && rest();
    const recolor = () => (paint(), draw());
    const lost = (event: Event) => (event.preventDefault(), rest());
    function restore() {
      build();
      paint();
      measure();
      draw();
    }

    build();
    paint();
    // Also called once at the start.
    const resized = new ResizeObserver(() => (measure(), draw()));
    resized.observe(canvas);
    const theme = new MutationObserver(recolor);
    theme.observe(document.documentElement, { attributeFilter: ["data-theme"] });
    const dark = matchMedia("(prefers-color-scheme: dark)");
    const reduced = matchMedia("(prefers-reduced-motion: reduce)");
    dark.addEventListener("change", recolor);
    reduced.addEventListener("change", rest);
    canvas.addEventListener("webglcontextlost", lost);
    canvas.addEventListener("webglcontextrestored", restore);
    document.addEventListener("visibilitychange", hide);
    addEventListener("keydown", press, true);
    addEventListener("ripple", wake);
    measure();
    wake();
    return () => {
      cancelAnimationFrame(frame);
      resized.disconnect();
      theme.disconnect();
      dark.removeEventListener("change", recolor);
      reduced.removeEventListener("change", rest);
      document.removeEventListener("visibilitychange", hide);
      removeEventListener("keydown", press, true);
      removeEventListener("ripple", wake);
    };
  });
</script>

<canvas bind:this={canvas} aria-hidden="true"></canvas>

<style>
  canvas { position: fixed; z-index: -1; inset: 0; width: 100%; height: 100%; pointer-events: none; }
  @media (forced-colors: active) { canvas { display: none; } }
</style>
