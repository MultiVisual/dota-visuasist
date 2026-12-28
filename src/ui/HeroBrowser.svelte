<script lang="ts">
  import { filterSort, SORTS, type Sort } from "../lib/heroes";
  import { t } from "../lib/i18n.svelte";
  import { type Attr, type ErrorKind, type HeroRow } from "../lib/types";
  import Dropdown from "./Dropdown.svelte";
  import HeroCard from "./HeroCard.svelte";
  import RankSelect from "./RankSelect.svelte";
  import Segmented from "./Segmented.svelte";

  interface Props {
    rows: HeroRow[];
    loading: boolean;
    error: ErrorKind | null;
    reload: (force: boolean) => void;
  }
  let { rows, loading, error, reload }: Props = $props();

  let query = $state("");
  let attr = $state<Attr | "any">("any");
  let sort = $state<Sort>("name");

  // OpenDota can return zeros for a whole rank; say so instead of showing bare dashes.
  const noRankData = $derived(rows.length > 0 && rows.every((h) => h.picks === 0));
  const visible = $derived(filterSort(rows, query, attr, sort));
  const attrs = $derived(
    (["any", "str", "agi", "int", "all"] as const).map((value) => ({
      value,
      label: value === "any" ? t("attrAny") : t(`attr_${value}`),
    })),
  );
</script>

<div class="toolbar">
  <input type="search" placeholder={t("search")} aria-label={t("search")} bind:value={query} />
  <Segmented label={t("attribute")} options={attrs} value={attr} onchange={(v) => (attr = v)} />
  <RankSelect />
  <Dropdown
    label={t("sort")}
    options={SORTS.map((value) => ({ value, label: t(`sort_${value}`) }))}
    value={sort}
    onchange={(v) => (sort = v)}
  />
  <button type="button" class="btn refresh" disabled={loading} onclick={() => reload(true)}>
    {t("refresh")}
  </button>
</div>

{#if noRankData}
  <p class="notice" role="status">{t("noRankData")}</p>
{/if}

{#if rows.length === 0}
  <div class="empty" role="status">
    {#if loading}
      <p>{t("loading")}</p>
    {:else}
      <p>{t(`error_${error ?? "unknown"}`)}</p>
      <button type="button" class="btn" onclick={() => reload(true)}>{t("retry")}</button>
    {/if}
  </div>
{:else if visible.length === 0}
  <div class="empty" role="status"><p>{t("nothing")}</p></div>
{:else}
  <div class="grid" aria-busy={loading}>
    {#each visible as hero (hero.id)}
      <HeroCard {hero} />
    {/each}
  </div>
{/if}

<style>
  .toolbar {
    display: flex;
    flex-wrap: wrap;
    gap: var(--s2);
    padding: var(--s3) var(--s4);
    justify-content: center;
  }

  input {
    flex: 1 1 112px;
    min-width: 0;
    height: var(--control);
    padding: 0 var(--s3);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    background: var(--card);
  }

  .refresh {
    min-width: 104px;
  }

  .notice {
    margin: 0 var(--s4) var(--s3);
    padding: var(--s2) var(--s3);
    border: 1px solid var(--gold);
    border-radius: var(--radius);
    color: var(--gold);
    text-align: center;
  }

  .grid {
    display: grid;
    flex: 1;
    grid-template-columns: repeat(auto-fill, minmax(136px, 1fr));
    grid-auto-rows: max-content;
    align-content: start;
    gap: var(--s3);
    min-height: 0;
    overflow-y: auto;
    padding: 0 var(--s4) var(--s4);
  }

  .empty {
    display: flex;
    flex: 1;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--s3);
    padding: var(--s4);
    color: var(--muted);
    text-align: center;
  }
</style>
