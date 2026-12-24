// How the threads behind the panels move, and how they look. Threads.svelte runs them.

/** `push` is how many seconds an action still drives them; `clock` is where they are. */
export type Flow = { push: number; speed: number; clock: number };

/** One step of the movement: quick to start, slow to settle, then exactly zero. */
export function flow({ push, speed, clock }: Flow, seconds: number): Flow {
  const goal = push > 0 ? 1 : 0;
  const next = goal + (speed - goal) * Math.exp(-seconds / (goal ? 0.22 : 0.7));
  return {
    push: Math.max(0, push - seconds),
    speed: goal || next > 0.01 ? next : 0,
    // Missed frames slow the threads down; they never leap to catch up.
    clock: clock + next * Math.min(seconds, 0.05),
  };
}

/** How much of the threads shows, 0 to 1, this many ms after the start. */
export const drawn = (ms: number) => 1 - (1 - Math.min(1, ms / 800)) ** 3;

type Press = { key: string; ctrlKey: boolean; altKey: boolean; metaKey: boolean; writes: boolean };
/** Whether a key press writes. `writes`: it went to a text field. Ctrl and Alt together are AltGr. */
export const typing = ({ ctrlKey, altKey, metaKey, writes }: Press) => writes && !metaKey && ctrlKey === altKey;

const RIBBONS = 4;
const EACH = 48;
export const THREADS = RIBBONS * EACH;
/** Each thread is a strip of this many pieces across the window. */
export const STEPS = 128;

/**
 * Threads of one ribbon follow the same path, each a little out of step. So the ribbon folds like silk, and where it
 * folds the threads run together into a bright edge. Every sixth thread is wide and faint: the glow.
 */
export const vertex = `#version 300 es
precision highp float;
uniform vec2 size;
uniform float clock;
uniform float shown;
uniform vec3 colors[4];
// Height of the middle, rise from left to right, half width (all in window heights), and where it starts to wave.
const vec4 path[${RIBBONS}] = vec4[](
  vec4(0.22, 0.42, 0.18, 0.4), vec4(0.60, -0.16, 0.15, 2.9), vec4(0.83, -0.30, 0.16, 4.4), vec4(0.90, 0.10, 0.10, 1.2));
const float pace[${RIBBONS}] = float[](0.5, -0.42, 0.36, -0.3);
const ivec2 ink[${RIBBONS}] = ivec2[](ivec2(0, 1), ivec2(2, 1), ivec2(3, 2), ivec2(2, 3));
out vec3 color;
out float strength;
out float away;
flat out float half_width;
flat out float soft;
float some(float n) { return fract(sin(n * 91.7 + 3.1) * 4375.5); }
float height(float u, float s, vec4 p, float t) {
  float middle = p.x + p.y * (u - 0.5) + 0.09 * sin(u * 4.0 + p.w * 2.0 + t);
  float open = 0.25 + 0.75 * pow(sin(u * 2.7 + p.w + t * 0.5), 2.0);
  return (middle + p.z * (s * open + 0.5 * sin(u * 5.2 + p.w * 3.0 + s * 2.3 + t * 1.4))) * size.y;
}
void main() {
  int ribbon = gl_InstanceID / ${EACH};
  int n = gl_InstanceID % ${EACH};
  vec4 p = path[ribbon];
  float t = clock * pace[ribbon];
  float id = float(gl_InstanceID);
  float s = float(n) / ${EACH - 1}.0 * 2.0 - 1.0;
  float u = float(gl_VertexID / 2) / ${STEPS}.0 * 1.1 - 0.05; // Past both edges, so no end shows.
  float y = height(u, s, p, t);
  soft = n % 6 == 3 ? 1.0 : 0.0;
  half_width = soft > 0.0 ? 46.0 : 0.4 + 0.45 * some(id);
  // Widen at a right angle to the thread, with half a pixel for its smooth edge.
  vec2 way = normalize(vec2(size.x * 0.004, height(u + 0.004, s, p, t) - y));
  away = (float(gl_VertexID % 2) * 2.0 - 1.0) * (half_width + 1.0);
  vec2 at = vec2(u * size.x, y) + vec2(-way.y, way.x) * away;
  gl_Position = vec4(at.x / size.x * 2.0 - 1.0, 1.0 - at.y / size.y * 2.0, 0.0, 1.0);

  color = mix(colors[ink[ribbon].x], colors[ink[ribbon].y], smoothstep(0.1, 0.9, u + 0.15 * s));
  // Light runs along each thread at its own pace, and the outer threads are fainter.
  float run = 0.5 + 0.5 * sin(u * (4.0 + 5.0 * some(id + 40.0)) + some(id + 80.0) * 6.3 - clock * 2.2);
  strength = (soft > 0.0 ? 0.13 : 0.22 + 0.78 * run * run) * (1.0 - 0.75 * s * s);
  // Drawing in: every thread has its own head, and the ribbons come from both sides.
  float from = ribbon % 2 == 0 ? u : 1.0 - u;
  strength *= smoothstep(0.0, 0.12, shown * 1.45 - 0.3 * some(id + 9.0) - from);
}`;

export const fragment = `#version 300 es
precision highp float;
in vec3 color;
in float strength;
in float away;
flat in float half_width;
flat in float soft;
out vec4 light;
void main() {
  float off = abs(away) / half_width;
  float alpha = strength * (soft > 0.0 ? pow(max(0.0, 1.0 - off * off), 2.0) : clamp(half_width - abs(away) + 0.5, 0.0, 1.0));
  // A grain below what the eye sees keeps the glow free of bands.
  if (soft > 0.0) alpha += (fract(52.98 * fract(dot(gl_FragCoord.xy, vec2(0.0671, 0.00584)))) - 0.5) / 160.0 * min(1.0, alpha * 40.0);
  light = vec4(color * alpha, alpha);
}`;
