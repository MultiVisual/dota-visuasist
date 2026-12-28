<script lang="ts">
  import { filterSort } from "../lib/heroes";
  import { t } from "../lib/i18n.svelte";
  import { catalog } from "../lib/store.svelte";
  import type { HeroRow } from "../lib/types";
  import Portrait from "./Portrait.svelte";

  interface Props {
    heroes?: HeroRow[];
    disabled?: (id: number) => boolean;
    selected?: (id: number) => boolean;
    onpick: (id: number) => void;
  }
  let { heroes, disabled = () => false, selected = () => false, onpick }: Props = $props();

  let query = $state("");
  const visible = $derived(filterSort(heroes ?? catalog.heroes, query, "any", "name"));

  function onkeydown(event: KeyboardEvent) {
    if (event.key !== "Enter") return;
    const first = visible.find((h) => !disabled(h.id));
    if (first) {
      onpick(first.id);
      query = "";
    }
  }
</script>

<div class="picker">
  <input type="search" placeholder={t("search")} aria-label={t("search")} bind:value={query} {onkeydown} />
  <div class="grid">
    {#each visible as hero (hero.id)}
      <button
        type="button"
        title={hero.name}
        aria-label={hero.name}
        aria-pressed={selected(hero.id)}
        disabled={disabled(hero.id)}
        onclick={() => onpick(hero.id)}
      >
        <Portrait {hero} />
      </button>
    {/each}
  </div>
</div>

<style>
  .picker {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--s2);
    min-width: 0;
    min-height: 0;
  }

  input {
    flex: none;
    width: 100%;
    height: var(--control);
    padding: 0 var(--s3);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    background: var(--card);
  }

  .grid {
    display: grid;
    flex: 1;
    grid-template-columns: repeat(auto-fill, minmax(64px, 1fr));
    grid-auto-rows: max-content;
    align-content: start;
    gap: var(--s3) var(--s1);
    min-height: 0;
    padding-top: var(--s3);
    overflow-y: auto;
  }

  button {
    display: flex;
    padding: 0;
    overflow: hidden;
    border: 2px solid transparent;
    border-radius: 6px;
    background: none;
    cursor: pointer;
  }

  button:hover:not(:disabled) {
    border-color: var(--line);
  }

  button[aria-pressed="true"] {
    border-color: var(--gold);
  }

  button:disabled {
    opacity: 0.25;
    cursor: default;
  }
</style>
