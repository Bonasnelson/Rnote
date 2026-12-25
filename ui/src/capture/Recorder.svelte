<!-- A sound recording. Nothing is kept until Stop, and the microphone is off once this closes. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { reason } from "../files/problems";
  import Floating from "../theme/Floating.svelte";
  import { icons } from "../theme/icons";
  import { clock, mediaProblem, recordAs } from "./logic";

  let { onsave, onclose }: { onsave: (sound: Blob) => Promise<void>; onclose: () => void } = $props();

  /** The most the engine takes. */
  const most = 100 * 1024 * 1024;

  let phase = $state<"idle" | "starting" | "recording" | "saving">("idle");
  let elapsed = $state(0);
  let problem = $state("");
  /** A finished recording that could not be saved, to try again. */
  let unsaved = $state.raw<Blob>();
  let recorder: MediaRecorder | undefined;
  let timer: ReturnType<typeof setInterval> | undefined;
  let gone = false;

  function release() {
    clearInterval(timer);
    recorder?.stream.getTracks().forEach((track) => track.stop());
  }
  onMount(() => () => {
    gone = true;
    if (recorder) recorder.onstop = null;
    release();
  });

  async function start(close: () => void) {
    phase = "starting";
    problem = "";
    unsaved = undefined;
    try {
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      if (gone) return stream.getTracks().forEach((track) => track.stop());
      recorder = new MediaRecorder(stream, recordAs((type) => MediaRecorder.isTypeSupported(type)));
      const parts: Blob[] = [];
      recorder.ondataavailable = (event) => parts.push(event.data);
      recorder.onstop = () => {
        release();
        void save(new Blob(parts, { type: recorder!.mimeType }), close);
      };
      recorder.start();
      const from = Date.now();
      elapsed = 0;
      timer = setInterval(() => (elapsed = Date.now() - from), 200);
      phase = "recording";
    } catch (error) {
      console.warn(error);
      release();
      problem = mediaProblem(error, "microphone");
      phase = "idle";
    }
  }

  async function save(sound: Blob, close: () => void) {
    phase = "saving";
    problem = "";
    try {
      if (sound.size > most) throw new Error("The recording is over 100 MB.");
      await onsave(sound);
      close();
    } catch (error) {
      unsaved = sound.size > most ? undefined : sound;
      problem = `Recording not saved. ${reason(error)}`;
    }
    phase = "idle";
  }
</script>

<Floating heading="Record audio" {onclose}>
  {#snippet children(close)}
    <p class="time" role="timer">{clock(elapsed)}</p>
    <p class="note" role="status">{phase === "recording" ? "Recording. Closing this box throws it away." : phase === "saving" ? "Saving…" : phase === "starting" ? "Starting the microphone…" : "Press Start to record."}</p>
    {#if problem}<p class="problem" role="alert">{@html icons.warning}<span>{problem}</span></p>{/if}
    <div class="actions">
      <button class="action" onclick={close}>Cancel</button>
      {#if phase === "recording"}
        <button class="action primary" onclick={() => recorder?.stop()}>Stop and save</button>
      {:else}
        {#if unsaved}<button class="action" onclick={() => void save(unsaved!, close)}>Save again</button>{/if}
        <button class="action primary" disabled={phase !== "idle"} onclick={() => void start(close)}>Start</button>
      {/if}
    </div>
  {/snippet}
</Floating>

<style>
  .time { margin: var(--md) 0 var(--xs); font-size: 32px; font-variant-numeric: tabular-nums; text-align: center; }
  .note { margin: var(--sm) 0; color: var(--muted); text-align: center; }
  .actions { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: var(--sm); padding-top: var(--md); }
  @media (pointer: coarse) {
    button { min-height: 44px; }
  }
</style>
