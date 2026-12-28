<script lang="ts">
  import { useAdvice } from "../lib/advice.svelte";
  import { addHero, isTaken, LIMITS } from "../lib/draft";
  import { t, tagName } from "../lib/i18n.svelte";
  import { saveSettings, settings } from "../lib/settings.svelte";
  import { catalog, cm, cmPick, draft, heroById, pool, resetDraft, scan, setMe } from "../lib/store.svelte";
  import { POSITIONS, type Position } from "../lib/types";
  import CmBar from "./CmBar.svelte";
  import MeSlot from "./MeSlot.svelte";
  import HeroPicker from "./HeroPicker.svelte";
  import Portrait from "./Portrait.svelte";
  import PickRow from "./PickRow.svelte";
  import RankSelect from "./RankSelect.svelte";
  import ScanBar from "./ScanBar.svelte";
  import Segmented from "./Segmented.svelte";
  import TeamStrip from "./TeamStrip.svelte";

  const live = useAdvice();
  const result = $derived(live.result);
  const error = $derived(live.error);
  const loading = $derived(live.loading);
  const bans = $derived(live.bans);
  const manual = $derived(live.manual);
  const step = $derived(live.step);
  const banTurn = $derived(live.banTurn);
  let view = $state<"heroes" | "advice">("heroes");

  function pickHero(id: number) {
    if (draft.target === "me") {
      setMe(id);
      draft.target = "enemies";
      return;
    }
    if (manual) {
      cmPick(id);
      return;
    }
    let side = draft.target;
    // The screen scan may have filled the list under the cursor.
    if (draft.teams[side].length >= LIMITS[side]) side = side === "enemies" ? "allies" : "enemies";
    draft.teams = addHero(draft.teams, side, id);
    // A full list hands the cursor to the next one.
    if (draft.teams[side].length >= LIMITS[side]) {
      draft.target = side === "enemies" ? "allies" : "enemies";
    }
  }

  function setPosition(value: string) {
    settings.position = Number(value) as Position;
    saveSettings();
  }

  const advice = $derived(result?.advice);
  const groups = $derived(
    advice?.supports
      ? ([
          ["groupPoolMeta", advice.supports.poolMeta],
          ["groupMeta", advice.supports.meta],
          ["groupSituational", advice.supports.situational],
        ] as const)
      : null,
  );
  const enemyTags = $derived(advice?.enemies.has.filter(([, n]) => n > 0) ?? []);
  const poolEmpty = $derived(draft.mode === "pool" && pool().length === 0);
  const withoutStats = $derived(
    result?.withoutStats.map((id) => heroById(id)?.name ?? id).join(", ") ?? "",
  );
</script>

<div class="board">
<div class="controls">
  <Segmented
    label={t("format")}
    options={[
      { value: "ap", label: t("format_ap") },
      { value: "cm", label: t("format_cm") },
    ]}
    value={cm.active ? "cm" : "ap"}
    onchange={(v) => {
      cm.active = v === "cm";
      resetDraft();
    }}
  />
  <Segmented
    label={t("position")}
    options={POSITIONS.map((p) => ({ value: String(p), label: t(`pos${p}`) }))}
    value={String(settings.position)}
    onchange={setPosition}
  />
  <Segmented
    label={t("mode")}
    options={[
      { value: "best", label: t("mode_best") },
      { value: "pool", label: t("mode_pool") },
    ]}
    value={draft.mode}
    onchange={(v) => (draft.mode = v)}
  />
  <RankSelect />
  <button type="button" class="btn" onclick={resetDraft}>{t("reset")}</button>
  <ScanBar />
</div>
{#if manual}<CmBar />{/if}

<div class="teams">
  <TeamStrip side="enemies" />
  <TeamStrip side="allies" />
  <TeamStrip side="bans" />
  <MeSlot active={draft.target === "me"} ontoggle={() => (draft.target = draft.target === "me" ? "enemies" : "me")} />
</div>

<div class="switch">
  <Segmented
    label={t("advice")}
    options={[
      { value: "heroes", label: t("heroes") },
      { value: "advice", label: t("advice") },
    ]}
    value={view}
    onchange={(v) => (view = v)}
  />
</div>

<div class="body" data-view={view}>
  <div class="left">
    <HeroPicker disabled={(id) =>
      draft.target === "me"
        ? draft.teams.enemies.includes(id)
        : id === draft.me || isTaken(draft.teams, id) || (manual && !step)} onpick={pickHero} />
  </div>
  <div class="right" aria-busy={loading}>
    {#if error}
      <p class="note bad" role="status">{t(`error_${error}`)}</p>
    {:else if !advice}
      <p class="note">{t("loading")}</p>
    {:else}
      <p class="note">
        {t(`phase_${advice.phase}`)}
        {#if advice.allies.missing.length}
          · {t("missing")}: {advice.allies.missing.map(tagName).join(", ")}
        {/if}
      </p>
      {#if enemyTags.length}
        <p class="note">{t("enemyHas")}: {enemyTags.map(([tag, n]) => `${tagName(tag)} ×${n}`).join(", ")}</p>
      {/if}
      {#if result?.warning}<p class="note bad">{t(`error_${result.warning}`)}</p>{/if}
      {#if withoutStats}<p class="note bad">{t("noStats")}{withoutStats}</p>{/if}
      {#if result?.rulesError}<p class="note bad" title={result.rulesError}>{t("rulesError")}</p>{/if}

      {#if banTurn}
        <h2>{t("banAdvice")}</h2>
        <div class="bans">
          {#each bans as ban (ban.id)}
            {const hero = $derived(heroById(ban.id))}
            {#if hero}
              <button type="button" title="{hero.name} · {t(`pos${ban.position}`)}" aria-label={hero.name} onclick={() => pickHero(ban.id)}>
                <Portrait {hero} />
              </button>
            {/if}
          {/each}
        </div>
      {/if}

      {#if poolEmpty}
        <p class="note">{t("emptyPool")}</p>
      {:else if groups}
        {#each groups as [title, picks] (title)}
          <h2>{t(title)}</h2>
          {#each picks as pick (pick.id)}
            <PickRow {pick} />
          {:else}
            <p class="note">{t("noPicks")}</p>
          {/each}
        {/each}
      {:else}
        {#each advice.picks as pick (pick.id)}
          <PickRow {pick} />
        {:else}
          <p class="note">{t("noPicks")}</p>
        {/each}
      {/if}
    {/if}
  </div>
</div>
</div>

<style>
  .board {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-height: 0;
  }

  .controls {
    display: flex;
    flex-wrap: wrap;
    gap: var(--s2);
    padding: var(--s2) var(--s4);
    justify-content: center;
  }

  .teams {
    display: flex;
    flex-wrap: wrap;
    gap: var(--s2) var(--s6);
    padding: 0 var(--s4) var(--s2);
    justify-content: center;
  }

  .switch {
    display: none;
    justify-content: center;
    padding-bottom: var(--s2);
  }

  .body {
    display: grid;
    flex: 1;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr);
    gap: var(--s3);
    min-height: 0;
    padding: 0 var(--s4) var(--s2);
  }

  .left,
  .right {
    display: flex;
    flex-direction: column;
    gap: var(--s2);
    min-width: 0;
    min-height: 0;
  }

  .right {
    overflow-y: auto;
  }

  .note {
    color: var(--muted);
    font-size: 12px;
  }

  .note.bad {
    color: var(--bad);
  }

  .bans {
    display: grid;
    flex: none;
    grid-template-columns: repeat(6, minmax(0, 1fr));
    gap: var(--s1);
  }

  .bans button {
    display: flex;
    padding: 0;
    overflow: hidden;
    border: 1px solid var(--red);
    border-radius: 6px;
    background: none;
    cursor: pointer;
  }

  h2 {
    padding-top: var(--s1);
    color: var(--gold);
    font-size: 13px;
  }

  @media (max-width: 760px) {
    /* Narrow windows scroll the whole board so the lists keep a usable height. */
    .board {
      overflow-y: auto;
    }

    .board > * {
      flex-shrink: 0;
    }

    .switch {
      display: flex;
    }

    .body {
      flex: none;
      grid-template-columns: minmax(0, 1fr);
      height: 360px;
    }

    .body[data-view="heroes"] .right,
    .body[data-view="advice"] .left {
      display: none;
    }
  }
</style>
