<!-- One picture from the camera. The camera runs only while this is open. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { reason } from "../files/problems";
  import Floating from "../theme/Floating.svelte";
  import { icons } from "../theme/icons";
  import { hasPicture, mediaProblem } from "./logic";

  let { onshot, onclose }: { onshot: (picture: Blob) => Promise<void>; onclose: () => void } = $props();

  let video: HTMLVideoElement;
  let ready = $state(false);
  let stuck = $state(false);
  let busy = $state(false);
  let problem = $state("");

  onMount(() => {
    let stream: MediaStream | undefined;
    let gone = false;
    const stop = () => stream?.getTracks().forEach((track) => track.stop());
    // A stream can stay at the 2 by 2 placeholder for good; opening the camera again gets out of it.
    const late = setTimeout(() => (stuck = true), 4000);
    void (async () => {
      try {
        stream = await navigator.mediaDevices.getUserMedia({ video: true });
        // Closed while Windows was asking.
        if (gone) stop();
        else video.srcObject = stream;
      } catch (error) {
        console.warn(error);
        problem = mediaProblem(error, "camera");
      }
    })();
    return () => {
      gone = true;
      clearTimeout(late);
      stop();
    };
  });

  const look = () => (ready = hasPicture(video.videoWidth));

  async function shoot(close: () => void) {
    const canvas = document.createElement("canvas");
    canvas.width = video.videoWidth;
    canvas.height = video.videoHeight;
    canvas.getContext("2d")!.drawImage(video, 0, 0);
    busy = true;
    problem = "";
    try {
      const picture = await new Promise<Blob | null>((done) => canvas.toBlob(done, "image/jpeg", 0.9));
      if (!picture) throw new Error("The camera gave no picture.");
      await onshot(picture);
      close();
    } catch (error) {
      problem = `Photo not saved. ${reason(error)}`;
    }
    busy = false;
  }
</script>

<Floating heading="Take a photo" large {onclose}>
  {#snippet children(close)}
    <!-- svelte-ignore a11y_media_has_caption (a live view of the camera, with no sound) -->
    <video bind:this={video} autoplay playsinline muted aria-label="Camera" onloadeddata={look} onresize={look}></video>
    {#if problem}<p class="problem" role="alert">{@html icons.warning}<span>{problem}</span></p>
    {:else if !ready}<p class="note" role="status">{stuck ? "The camera gives no picture. Close this and try again." : "Starting the camera…"}</p>{/if}
    <div class="actions">
      <button class="action" onclick={close}>Cancel</button>
      <button class="action primary" disabled={!ready || busy} onclick={() => void shoot(close)}>Take photo</button>
    </div>
  {/snippet}
</Floating>

<style>
  video { flex: 1; width: 100%; min-height: 0; border-radius: var(--radius); background: var(--panel); object-fit: contain; }
  .note { margin: var(--sm) 0; color: var(--muted); }
  .actions { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: var(--sm); padding-top: var(--md); }
  @media (pointer: coarse) {
    button { min-height: 44px; }
  }
</style>
