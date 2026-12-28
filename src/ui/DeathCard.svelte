<script lang="ts">
  // What happened before the last death and what in the shop answers it.
  import { counterItems } from "../lib/api";
  import { causes, remedies } from "../lib/death";
  import { fill, t } from "../lib/i18n.svelte";
  import { settings } from "../lib/settings.svelte";
  import { draft } from "../lib/store.svelte";
  import type { CounterItem, Death } from "../lib/types";
  import ItemIcon from "./ItemIcon.svelte";

  let { death, hero, owned }: { death: Death; hero: number | null; owned: ReadonlySet<string> } = $props();

  let counters = $state.raw<CounterItem[]>([]);
  $effect(() => {
    const [enemies, position, id] = [[...draft.teams.enemies], settings.position, hero];
    let stale = false;
    counters = [];
    if (!enemies.length) return;
    counterItems(enemies, position, id).then(
      (value) => !stale && (counters = value),
      (e) => console.error(e),
    );
    return () => (stale = true);
  });

  const what = $derived(causes(death));
  const advice = $derived(remedies(death, counters, owned));
</script>

<h2>{t("deathTitle")}</h2>
<p>
  {#if death.fellIn !== null}
    {fill("deathFell", { n: String(death.fellIn) })}
  {/if}
  {what.map((c) => t(`cause_${c}`)).join(" · ")}
</p>
{#each advice as item (item.item)}
  <div class="row">
    <ItemIcon item={item.item} name={item.name} />
    <span class="text">
      <strong>{item.name} · {item.cost}</strong>
      <span>{item.why[settings.lang] ?? item.why.en ?? ""}</span>
    </span>
  </div>
{:else}
  <p class="muted">{t(draft.teams.enemies.length ? "deathNoItem" : "deathNoEnemies")}</p>
{/each}
<p class="muted">{t("deathNote")}</p>

<style>
  h2 {
    color: var(--bad);
    font-size: 12px;
  }

  p {
    font-size: 12px;
    text-align: center;
  }

  .row {
    display: flex;
    align-items: center;
    gap: var(--s2);
  }

  .text {
    display: flex;
    flex-direction: column;
    min-width: 0;
    font-size: 11px;
  }

  .text span,
  .muted {
    color: var(--muted);
    font-size: 11px;
  }
</style>
