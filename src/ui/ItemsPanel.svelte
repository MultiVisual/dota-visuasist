<script lang="ts">
  import { counterItems, errorKind } from "../lib/api";
  import { addHero, isTaken } from "../lib/draft";
  import { t } from "../lib/i18n.svelte";
  import { saveSettings, settings } from "../lib/settings.svelte";
  import { catalog, cm, draft, scan, setMe } from "../lib/store.svelte";
  import { POSITIONS, type CounterItem, type ErrorKind, type Position } from "../lib/types";
  import CounterCard from "./CounterCard.svelte";
  import HeroPicker from "./HeroPicker.svelte";
  import MeSlot from "./MeSlot.svelte";
  import Segmented from "./Segmented.svelte";
  import TeamStrip from "./TeamStrip.svelte";

  let target = $state<"enemies" | "me">("enemies");
  let allRoles = $state(false);
  let items = $state.raw<CounterItem[]>([]);
  let error = $state<ErrorKind | null>(null);
  let request = 0;

  $effect(() => {
    const enemies = [...draft.teams.enemies];
    const position = allRoles ? null : settings.position;
    const hero = draft.me;
    void catalog.heroes;
    const current = ++request;
    counterItems(enemies, position, hero).then(
      (value) => {
        if (current !== request) return;
        items = value;
        error = null;
      },
      (e) => {
        if (current !== request) return;
        items = [];
        error = errorKind(e);
      },
    );
  });

  function pick(id: number) {
    if (target === "me") {
      setMe(id);
      target = "enemies";
    } else if (!(cm.active && !scan.on)) {
      draft.teams = addHero(draft.teams, "enemies", id);
    }
  }
</script>

<div class="controls">
  <Segmented
    label={t("position")}
    options={POSITIONS.map((p) => ({ value: String(p), label: t(`pos${p}`) }))}
    value={String(settings.position)}
    onchange={(v) => {
      settings.position = Number(v) as Position;
      saveSettings();
    }}
  />
  <button type="button" class="btn" aria-pressed={allRoles} onclick={() => (allRoles = !allRoles)}>
    {t("allRoles")}
  </button>
</div>
<div class="controls">
  <TeamStrip side="enemies" />
  <MeSlot active={target === "me"} ontoggle={() => (target = target === "me" ? "enemies" : "me")} />
</div>

<div class="body">
  <HeroPicker
    disabled={(id) =>
      target === "enemies" ? (cm.active && !scan.on) || isTaken(draft.teams, id) : draft.teams.enemies.includes(id)}
    onpick={pick}
  />
  <div class="list">
    {#if error}
      <p class="note" role="status">{t(`error_${error}`)}</p>
    {:else if draft.teams.enemies.length === 0}
      <p class="note">{t("noEnemies")}</p>
    {:else}
      {#each ["early", "mid", "late"] as const as stage (stage)}
        {@render group(stage, items.filter((i) => i.stage === stage))}
      {/each}
      {#if items.length === 0}<p class="note">{t("noItems")}</p>{/if}
    {/if}
  </div>
</div>

{#snippet group(stage: "early" | "mid" | "late", list: CounterItem[])}
  {#if list.length}
    <h2>{t(`stage_${stage}`)}</h2>
    {#each list as counter (counter.item)}
      <CounterCard {counter} />
    {/each}
  {/if}
{/snippet}

<style>
  .controls {
    display: flex;
    flex-wrap: wrap;
    gap: var(--s2) var(--s6);
    padding: var(--s2) var(--s4) 0;
    justify-content: center;
  }

  .body {
    display: grid;
    flex: 1;
    grid-template-columns: minmax(0, 2fr) minmax(0, 3fr);
    grid-template-rows: minmax(0, 1fr);
    gap: var(--s3);
    min-height: 200px;
    padding: var(--s2) var(--s4);
  }

  .list {
    display: flex;
    flex-direction: column;
    gap: var(--s2);
    min-height: 0;
    overflow-y: auto;
  }

  h2 {
    color: var(--gold);
    font-size: 13px;
  }

  .note {
    color: var(--muted);
    text-align: center;
  }

  @media (max-width: 760px) {
    .body {
      grid-template-columns: minmax(0, 1fr);
      grid-template-rows: minmax(0, 1fr) minmax(0, 2fr);
    }
  }
</style>
