<script lang="ts">
  // The overlay during the pick: what is already chosen and what to take.
  import { useAdvice } from "../lib/advice.svelte";
  import { removeHero } from "../lib/draft";
  import { fill, t, tagName } from "../lib/i18n.svelte";
  import { heroById, draft, scan } from "../lib/store.svelte";
  import type { Reason, Side } from "../lib/types";
  import Portrait from "./Portrait.svelte";
  const live = useAdvice();
  const advice = $derived(live.result?.advice);
  const picks = $derived.by(() => {
    const groups = advice?.supports;
    const all = groups ? [...groups.poolMeta, ...groups.meta, ...groups.situational] : (advice?.picks ?? []);
    return [...all].sort((a, b) => b.score - a.score).slice(0, 5);
  });

  function why(r: Reason | undefined): string {
    if (!r) return "";
    if (r.kind === "need") return fill("r_need", { tag: tagName(r.tag) });
    if (r.kind === "stat") {
      return fill("r_stat", { hero: r.hero, value: r.value.toFixed(1), games: String(r.games) });
    }
    if (r.kind === "pair") return r.note ? `${r.hero}: ${r.note}` : fill("r_hard", { hero: r.hero });
    if (r.kind === "together") {
      return fill("r_together", { hero: r.hero, value: r.value.toFixed(1), games: String(r.games) });
    }
    if (r.kind === "open") return fill("r_open", { hero: r.hero });
    return fill(`r_${r.kind}`, { hero: r.hero, tag: tagName(r.tag), answer: tagName(r.answer) });
  }

  // A click corrects a wrong recognition.
  function remove(side: Side, id: number) {
    draft.teams = removeHero(draft.teams, side, id);
    scan.ignored = [...scan.ignored, id];
  }
</script>

  {#each ["enemies", "allies"] as const as side (side)}
    <div class="team">
      <span class="label">{t(`side_${side}`)}</span>
      {#each draft.teams[side] as id (id)}
        {const hero = $derived(heroById(id))}
        {#if hero}
          <button type="button" class="face" title={hero.name} aria-label={hero.name} onclick={() => remove(side, id)}>
            <Portrait {hero} />
          </button>
        {/if}
      {/each}
    </div>
  {/each}

  {#if live.banTurn && live.bans.length}
    <h2>{t("banAdvice")}</h2>
    <div class="team">
      {#each live.bans.slice(0, 6) as ban (ban.id)}
        {const hero = $derived(heroById(ban.id))}
        {#if hero}
          <span class="face" title={hero.name}><Portrait {hero} /></span>
        {/if}
      {/each}
    </div>
  {/if}

  {#if live.error}
    <p class="hint bad">{t(`error_${live.error}`)}</p>
  {/if}
  {#each picks as pick (pick.id)}
    {const hero = $derived(heroById(pick.id))}
    {#if hero}
      <div class={["pick", { pool: pick.inPool }]}>
        <span class="face"><Portrait {hero} /></span>
        <span class="text">
          <strong class="ellipsis">{hero.name}</strong>
          <span class="ellipsis" title={why(pick.reasons[0])}>{why(pick.reasons[0])}</span>
        </span>
        {#each pick.threats.slice(0, 2) as threat (threat.id)}
          {const enemy = $derived(heroById(threat.id))}
          {#if enemy}
            <span class="face threat" title="{t('threats')} {enemy.name}"><Portrait hero={enemy} /></span>
          {/if}
        {/each}
        <span class="score">{pick.score.toFixed(1)}</span>
      </div>
    {/if}
  {/each}

<style>
  .label,
  .hint {
    color: var(--muted);
    font-size: 11px;
  }

  .bad {
    color: var(--bad);
  }

  .team {
    display: flex;
    align-items: center;
    gap: var(--s1);
    min-height: 24px;
  }

  .label {
    color: var(--muted);
    font-size: 11px;
  }

  .face {
    display: flex;
    flex: none;
    width: 40px;
    padding: 0;
    overflow: hidden;
    border: 0;
    border-radius: var(--s1);
    background: none;
  }

  .threat {
    width: 24px;
    border: 1px solid var(--red);
  }

  .pick {
    display: flex;
    flex: none;
    align-items: center;
    gap: var(--s2);
    padding: var(--s1);
    border: 1px solid var(--line);
    border-radius: var(--s1);
  }

  .pick.pool {
    border-color: var(--gold);
  }

  .text {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
    font-size: 12px;
  }

  .text span {
    color: var(--muted);
    font-size: 11px;
  }

  .score {
    font-family: var(--mono);
    font-size: 12px;
  }

  h2 {
    color: var(--gold);
    font-size: 12px;
  }
</style>
