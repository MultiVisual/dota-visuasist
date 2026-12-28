<script lang="ts">
  import { t } from "../lib/i18n.svelte";
  import { build } from "../lib/store.svelte";
  import type { HeroRow } from "../lib/types";
  import Portrait from "./Portrait.svelte";

  let { hero }: { hero: HeroRow } = $props();

  const percent = (value: number | null) => (value === null ? "—" : `${value.toFixed(1)}%`);
  const tone = $derived(hero.winRate === null ? "" : hero.winRate >= 50 ? "good" : "bad");
</script>

<button type="button" class="card" onclick={() => (build.hero = hero.id)}>
  <div class="frame" data-attr={hero.primaryAttr}>
    <Portrait {hero} />
  </div>
  <h2 class="ellipsis" title={hero.name}>{hero.name}</h2>
  <dl>
    <div>
      <dt class="ellipsis" title={t("winShort")}>{t("winShort")}</dt>
      <dd class={tone}>{percent(hero.winRate)}</dd>
    </div>
    <div>
      <dt class="ellipsis" title={t("pickShort")}>{t("pickShort")}</dt>
      <dd>{percent(hero.pickRate)}</dd>
    </div>
  </dl>
</button>

<style>
  .card {
    padding: 0;
    cursor: pointer;
    text-align: center;
    display: flex;
    flex-direction: column;
    min-width: 0;
    overflow: hidden;
    border: 1px solid var(--line);
    border-radius: var(--radius);
    background: var(--card);
  }

  .frame {
    border-bottom: 2px solid var(--muted);
  }

  .frame[data-attr="str"] {
    border-color: var(--bad);
  }

  .frame[data-attr="agi"] {
    border-color: var(--good);
  }

  .frame[data-attr="int"] {
    border-color: #5a9be0;
  }

  .frame[data-attr="all"] {
    border-color: var(--gold);
  }

  h2 {
    padding: var(--s2) var(--s2) 0;
    font-size: 13px;
    font-weight: 600;
    text-align: center;
  }

  dl {
    display: grid;
    grid-template-columns: 1fr 1fr;
    margin: 0;
    padding: var(--s2) var(--s1);
  }

  dl div {
    display: flex;
    flex-direction: column;
    align-items: center;
    min-width: 0;
  }

  dt {
    max-width: 100%;
    color: var(--muted);
    font-size: 11px;
  }

  dd {
    margin: 0;
    font-family: var(--mono);
    font-size: 12px;
    font-weight: 500;
  }

  .good {
    color: var(--good);
  }

  .bad {
    color: var(--bad);
  }
</style>
