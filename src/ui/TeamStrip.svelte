<script lang="ts">
  import { LIMITS, removeHero } from "../lib/draft";
  import { t } from "../lib/i18n.svelte";
  import { cm, draft, heroById, scan } from "../lib/store.svelte";
  import type { Side } from "../lib/types";
  import Portrait from "./Portrait.svelte";

  let { side }: { side: Side } = $props();

  const ids = $derived(draft.teams[side]);
  // Bans have no fixed number of slots on screen: the taken ones plus one free.
  const slots = $derived(
    side === "bans" ? Math.min(ids.length + 1, LIMITS.bans) : Math.max(LIMITS[side], ids.length),
  );
  const active = $derived(draft.target === side);
</script>

<div class={["strip", { active }]} data-side={side}>
  <button type="button" class="btn label" aria-pressed={active} onclick={() => (draft.target = side)}>
    {t(`side_${side}`)}
  </button>
  <div class="slots">
    {#each { length: slots }, i (i)}
      {const hero = $derived(ids[i] === undefined ? undefined : heroById(ids[i]))}
      <button
        type="button"
        class="slot"
        title={hero?.name ?? t(`side_${side}`)}
        aria-label={hero?.name ?? t(`side_${side}`)}
        onclick={() => {
          if ((cm.active && !scan.on)) return;
          if (hero) {
            draft.teams = removeHero(draft.teams, side, hero.id);
            if (scan.on) scan.ignored = [...scan.ignored, hero.id];
          }
          draft.target = side;
        }}
      >
        {#if hero}<Portrait {hero} />{:else}<span aria-hidden="true">+</span>{/if}
      </button>
    {/each}
  </div>
</div>

<style>
  .strip {
    display: flex;
    align-items: center;
    gap: var(--s2);
    min-width: 0;
  }

  .label {
    width: 92px;
  }

  .slots {
    display: flex;
    gap: var(--s1);
    min-width: 0;
    overflow-x: auto;
  }

  .slot {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: center;
    width: 57px;
    height: var(--control);
    padding: 0;
    overflow: hidden;
    border: 1px dashed var(--line);
    border-radius: 6px;
    background: var(--card);
    color: var(--muted);
    cursor: pointer;
  }

  .active .slot {
    border-color: var(--gold);
  }

  .strip[data-side="enemies"] .slot:not(:has(span[aria-hidden])) {
    border: 1px solid var(--red);
  }
</style>
