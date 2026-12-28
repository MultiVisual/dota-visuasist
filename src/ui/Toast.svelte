<script lang="ts">
  // The whole content of the notification window.
  import { listen } from "@tauri-apps/api/event";
  import { onMount } from "svelte";
  import { fill, t } from "../lib/i18n.svelte";
  import { settings, type Lang } from "../lib/settings.svelte";
  import Fireworks from "./Fireworks.svelte";

  let notes = $state.raw<{ key: string; lead: number }[]>([]);

  // Fireworks and reminders that arrive close together share the window.
  let shownAt = 0;
  let cheeredAt = $state(0);
  const cheering = $derived(notes.find((n) => n.key.startsWith("cheer"))?.key);

  onMount(() => {
    const unlisten = listen<{ key: string; lead: number }[]>("notes", (event) => {
      // The language may have been changed in the other window since this one loaded.
      try {
        const saved = JSON.parse(localStorage.getItem("settings") ?? "{}") as { lang?: Lang };
        if (saved.lang) settings.lang = saved.lang;
      } catch {
        // Keep the current language.
      }
      const cheer = event.payload[0]?.key.startsWith("cheer");
      const now = Date.now();
      const kept = notes.filter((n) => n.key.startsWith("cheer") !== cheer);
      const fresh = now - (cheer ? shownAt : cheeredAt) < 6000;
      if (cheer) cheeredAt = now;
      else shownAt = now;
      notes = !fresh ? event.payload : cheer ? [...event.payload, ...kept] : [...kept, ...event.payload];
    });
    return () => {
      unlisten.then((stop) => stop());
    };
  });
</script>

{#if cheering}
  {#key cheeredAt}<Fireworks count={Number(cheering.slice(5))} />{/key}
{/if}

<ul>
  {#each notes as note (note.key)}
    <li>
      <span>{t(`rm_${note.key}` as Parameters<typeof t>[0])}</span>
      {#if note.lead}<strong>{fill("rm_in", { n: String(note.lead) })}</strong>{/if}
    </li>
  {/each}
</ul>

<style>
  ul {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--s1);
    margin: 0;
    padding: var(--s1);
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--s2);
    max-width: 100%;
    padding: var(--s2) var(--s3);
    border: 0;
    border-radius: var(--pill);
    background: var(--glass-panel);
    box-shadow: var(--rim-card);
    font-size: 14px;
    font-weight: 600;
    text-align: center;
  }

  strong {
    color: var(--gold);
    white-space: nowrap;
  }
</style>
