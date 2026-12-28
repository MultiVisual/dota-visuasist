<script lang="ts">
  import { fill, t, tagName } from "../lib/i18n.svelte";
  import { build, heroById } from "../lib/store.svelte";
  import type { Breakdown, Pick, Reason } from "../lib/types";
  import Portrait from "./Portrait.svelte";

  let { pick }: { pick: Pick } = $props();

  let open = $state(false);
  const hero = $derived(heroById(pick.id));
  const signed = (v: number) => `${v > 0 ? "+" : ""}${v.toFixed(1)}`;

  function text(r: Reason): string {
    switch (r.kind) {
      case "need":
        return fill("r_need", { tag: tagName(r.tag) });
      case "stat":
        return fill("r_stat", { hero: r.hero, value: signed(r.value), games: String(r.games) });
      case "pair":
        return r.note ? `${r.hero}: ${r.note}` : fill("r_hard", { hero: r.hero });
      case "together":
        return fill("r_together", { hero: r.hero, value: signed(r.value), games: String(r.games) });
      case "open":
        return fill("r_open", { hero: r.hero });
      default:
        return fill(`r_${r.kind}`, { hero: r.hero, tag: tagName(r.tag), answer: tagName(r.answer) });
    }
  }

  const parts = $derived(
    (Object.entries(pick.parts) as [keyof Breakdown, number][]).filter(([, v]) => Math.abs(v) >= 0.05),
  );
</script>

{#if hero}
  <article class={{ pool: pick.inPool }}>
    <div class="row">
    <button type="button" class="head" aria-expanded={open} onclick={() => (open = !open)}>
      <span class="image"><Portrait {hero} /></span>
      <span class="name ellipsis" title={hero.name}>{hero.name}</span>
      {#if pick.inPool}<span class="badge">{t("inPool")}</span>{/if}
      <span class="score">{signed(pick.score)}</span>
    </button>
    <button type="button" class="btn open" onclick={() => (build.hero = pick.id)}>{t("build")}</button>
    </div>
    {#if pick.threats.length}
      <div class="threats">
        <span>{t("threats")}</span>
        {#each pick.threats as threat (threat.id)}
          {const enemy = $derived(heroById(threat.id))}
          {#if enemy}
            <span class="threat" title={enemy.name}><Portrait hero={enemy} /></span>
          {/if}
        {/each}
      </div>
    {/if}
    <ul>
      {#each open ? pick.reasons : pick.reasons.slice(0, 2) as reason, i (i)}
        <li class={{ risk: reason.kind === "countered" || reason.kind === "open" || ((reason.kind === "stat" || reason.kind === "together") && reason.value < 0) }}>
          {text(reason)}
        </li>
      {/each}
    </ul>
    {#if open}
      <dl>
        {#each parts as [key, value] (key)}
          <div>
            <dt>{t(`p_${key}`)}</dt>
            <dd>{signed(value)}</dd>
          </div>
        {/each}
      </dl>
    {/if}
  </article>
{/if}

<style>
  .threats {
    display: flex;
    align-items: center;
    gap: var(--s1);
    padding: 0 var(--s2) var(--s1);
    color: var(--bad);
    font-size: 12px;
  }

  .threat {
    display: flex;
    width: 34px;
    overflow: hidden;
    border: 1px solid var(--red);
    border-radius: var(--s1);
  }

  article {
    flex: none;
    border: 1px solid var(--line);
    border-radius: var(--radius);
    background: var(--card);
  }

  article.pool {
    border-color: var(--gold);
  }

  .row {
    display: flex;
    align-items: center;
    padding-right: var(--s1);
  }

  .head {
    display: flex;
    flex: 1;
    min-width: 0;
    align-items: center;
    gap: var(--s2);
    height: 40px;
    padding: 0 var(--s2);
    border: 0;
    background: none;
    cursor: pointer;
  }

  .image {
    display: flex;
    flex: none;
    width: 50px;
    overflow: hidden;
    border-radius: var(--s1);
  }

  .name {
    flex: 1;
    font-weight: 600;
    text-align: left;
  }

  .badge {
    display: inline-flex;
    flex: none;
    align-items: center;
    justify-content: center;
    height: 20px;
    padding: 0 var(--s2);
    border: 1px solid var(--gold);
    border-radius: var(--s1);
    color: var(--gold);
    font-size: 11px;
  }

  .score {
    flex: none;
    min-width: 48px;
    font-family: var(--mono);
    font-weight: 500;
    text-align: right;
  }

  ul {
    margin: 0;
    padding: 0 var(--s2) var(--s2);
    color: var(--muted);
    font-size: 12px;
    list-style: none;
    user-select: text;
  }

  li.risk {
    color: var(--bad);
  }

  dl {
    display: flex;
    flex-wrap: wrap;
    gap: var(--s2) var(--s4);
    margin: 0;
    padding: var(--s2);
    border-top: 1px solid var(--line);
    font-size: 12px;
  }

  dl div {
    display: flex;
    gap: var(--s1);
  }

  dt {
    color: var(--muted);
  }

  dd {
    margin: 0;
    font-family: var(--mono);
  }
</style>
