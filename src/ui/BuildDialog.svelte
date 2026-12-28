<script lang="ts">
  import { errorKind, heroBuild } from "../lib/api";
  import { t } from "../lib/i18n.svelte";
  import { ROLE_ITEMS } from "../lib/roles";
  import { settings } from "../lib/settings.svelte";
  import { build, draft, heroById } from "../lib/store.svelte";
  import type { Build, ErrorKind } from "../lib/types";
  import CounterCard from "./CounterCard.svelte";
  import ItemIcon from "./ItemIcon.svelte";
  import Portrait from "./Portrait.svelte";

  let { heroId }: { heroId: number } = $props();

  let data = $state.raw<Build | null>(null);
  let error = $state<ErrorKind | null>(null);
  let dialog: HTMLDialogElement;
  let request = 0;

  const hero = $derived(heroById(heroId));

  $effect(() => {
    dialog.showModal();
  });

  $effect(() => {
    const id = heroId;
    const enemies = [...draft.teams.enemies];
    const bans = [...draft.teams.bans];
    const position = settings.position;
    const current = ++request;
    data = null;
    error = null;
    heroBuild(id, position, enemies, bans).then(
      (value) => {
        if (current === request) data = value;
      },
      (e) => {
        if (current === request) error = errorKind(e);
      },
    );
  });
</script>

{#snippet foe(id: number, picked: boolean)}
  {const enemy = $derived(heroById(id))}
  {#if enemy}
    <span class="foe">
      <span class="image"><Portrait hero={enemy} /></span>
      <span class="ellipsis" title={enemy.name}>{enemy.name}</span>
      <span class="muted">{t(picked ? "foePicked" : "foeOpen")}</span>
    </span>
  {/if}
{/snippet}

<dialog bind:this={dialog} onclose={() => (build.hero = null)} aria-label={t("build")}>
  <header>
    {#if hero}
      <span class="image"><Portrait {hero} /></span>
      <h2 class="ellipsis">{hero.name}</h2>
    {/if}
    <button type="button" class="btn" onclick={() => dialog.close()}>{t("close")}</button>
  </header>
  <div class="content">
    {#if error}
      <p class="note" role="status">{t(`error_${error}`)}</p>
    {:else if !data}
      <p class="note">{t("loading")}</p>
    {:else}
      {#if data.threats.length}
        <h3>{t("whoCounters")}</h3>
        <div class="foes">
          {#each data.threats as threat (threat.id)}
            {@render foe(threat.id, threat.picked)}
          {/each}
        </div>
      {/if}
      {#if data.swaps.length}
        <h3>{t("swapTitle")}</h3>
        {#each data.swaps as swap (swap.stage + swap.take.item)}
          <article class="swap">
            <div class="line">
              <span class="stage">{t(`stage_${swap.stage}`)}</span>
              <ItemIcon item={swap.take.item} name={swap.take.name} />
              <strong class="ellipsis" title={swap.take.name}>{swap.take.name}</strong>
              {#if swap.instead}
                <span class="muted">{t("instead")}</span>
                <span class="dropped ellipsis" title={swap.instead.name}>{swap.instead.name}</span>
              {/if}
            </div>
            <p class="note">{swap.take.why[settings.lang] ?? swap.take.why.en}</p>
            <p class="note">{t("against")} {swap.against.map((id) => heroById(id)?.name ?? id).join(", ")}</p>
          </article>
        {/each}
      {/if}
      {#if data.saves.length}
        <h3>{t("savesTitle")}</h3>
        {#each data.saves as save (save.enemy)}
          <article class="swap">
            <div class="line">
              {@render foe(save.enemy, save.picked)}
              {#each save.items as item (item.item)}
                <span class="save" title={item.why[settings.lang] ?? item.why.en}>
                  <ItemIcon item={item.item} name={item.name} />
                  <span>{item.name}</span>
                </span>
              {/each}
            </div>
          </article>
        {/each}
      {/if}
      <h3>{t("roleTitle")}</h3>
      {#each ["lane", "fight"] as const as part (part)}
        <article class="swap">
          <div class="line">
            <span class="stage">{t(`part_${part}`)}</span>
            {#each ROLE_ITEMS[settings.position][part] as [key, name] (key)}
              <span class="save"><ItemIcon item={key} {name} /><span>{name}</span></span>
            {/each}
          </div>
          <p class="note">{t(`tip_${settings.position}_${part}`)}</p>
        </article>
      {/each}
      <p class="note">{t("buildSource")}</p>
      {#each data.stages as stage (stage.stage)}
        <h3>{t(`stage_${stage.stage}`)}</h3>
        <ul>
          {#each stage.items as item (item.item)}
            <li class={{ counters: item.counters }} title="{item.name} · {item.cost}">
              <ItemIcon item={item.item} name={item.name} />
              <span class="ellipsis">{item.name}</span>
              <span class="share">{Math.round(item.share)}%</span>
            </li>
          {/each}
        </ul>
      {/each}
      {#if data.counters.length}
        <h3>{t("againstDraft")}</h3>
        {#each data.counters as counter (counter.item)}
          <CounterCard {counter} />
        {/each}
      {/if}
    {/if}
  </div>
</dialog>

<style>
  .foes,
  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--s2);
  }

  .foe,
  .save {
    display: flex;
    align-items: center;
    gap: var(--s1);
    font-size: 12px;
  }

  .swap {
    display: flex;
    flex: none;
    flex-direction: column;
    gap: var(--s1);
    padding: var(--s2);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    background: var(--card);
  }

  .stage {
    min-width: 88px;
    color: var(--muted);
    font-size: 12px;
  }

  .muted {
    color: var(--muted);
    font-size: 12px;
  }

  .dropped {
    color: var(--muted);
    text-decoration: line-through;
  }

  dialog[open] {
    display: flex;
    flex-direction: column;
    width: min(720px, calc(100vw - 32px));
    max-height: calc(100vh - 32px);
    padding: 0;
    border: 1px solid var(--gold);
    border-radius: var(--radius);
    background: var(--bg);
    color: var(--text);
  }

  dialog::backdrop {
    background: rgb(0 0 0 / 60%);
  }

  header {
    display: flex;
    flex: none;
    align-items: center;
    gap: var(--s3);
    padding: var(--s3);
    border-bottom: 1px solid var(--line);
  }

  .image {
    display: flex;
    flex: none;
    width: 57px;
  }

  h2 {
    flex: 1;
    font-size: 15px;
  }

  .content {
    display: flex;
    flex-direction: column;
    gap: var(--s2);
    min-height: 0;
    overflow-y: auto;
    padding: var(--s3);
  }

  h3 {
    margin: 0;
    color: var(--gold);
    font-size: 13px;
  }

  ul {
    display: grid;
    flex: none;
    grid-template-columns: repeat(auto-fill, minmax(196px, 1fr));
    gap: var(--s2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--s2);
    min-width: 0;
    padding: var(--s1);
    border: 1px solid var(--line);
    border-radius: 6px;
    background: var(--card);
  }

  li.counters {
    border-color: var(--gold);
  }

  li .ellipsis {
    flex: 1;
  }

  .share {
    color: var(--muted);
    font-family: var(--mono);
    font-size: 12px;
  }

  .note {
    color: var(--muted);
    font-size: 12px;
  }
</style>
