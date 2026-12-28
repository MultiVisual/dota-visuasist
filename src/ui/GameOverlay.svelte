<script lang="ts">
  // The overlay during a match: next purchases and the timers of the map.
  import { heroBenchmarks, heroBuild, heroGuide, itemProgress } from "../lib/api";
  import { fill, t } from "../lib/i18n.svelte";
  import { nextItems, nextSkill, sellHint, talentAt } from "../lib/next";
  import { settings } from "../lib/settings.svelte";
  import { draft, heroById, overlay } from "../lib/store.svelte";
  import type { Build, GameView, HeroGuide, ItemProgress, Mark } from "../lib/types";
  import DeathCard from "./DeathCard.svelte";
  import ItemIcon from "./ItemIcon.svelte";
  import StatsCard from "./StatsCard.svelte";
  import Widget from "./Widget.svelte";

  let { game }: { game: GameView } = $props();

  const hero = $derived(game.hero ?? draft.me);
  let build = $state.raw<Build | null>(null);
  let guide = $state.raw<HeroGuide | null>(null);
  let progress = $state.raw<ItemProgress>({ owned: [], remaining: {}, worth: 0 });
  let marks = $state.raw<Partial<Record<string, Mark>>>({});
  let failed = $state(false);
  let retryBuild = $state(0);
  let retryGuide = $state(0);
  let retryMarks = $state(0);
  const RETRY = 30_000;

  $effect(() => {
    void retryBuild;
    const id = hero;
    const [position, enemies, bans] = [settings.position, [...draft.teams.enemies], [...draft.teams.bans]];
    build = null;
    failed = false;
    if (id === null) return;
    let stale = false;
    let timer: ReturnType<typeof setTimeout>;
    heroBuild(id, position, enemies, bans).then(
      (value) => !stale && (build = value),
      () => {
        if (stale) return;
        failed = true;
        timer = setTimeout(() => retryBuild++, RETRY);
      },
    );
    return () => {
      stale = true;
      clearTimeout(timer);
    };
  });

  $effect(() => {
    void retryGuide;
    const id = hero;
    guide = null;
    if (id === null) return;
    let stale = false;
    let timer: ReturnType<typeof setTimeout>;
    heroGuide(id).then(
      (value) => !stale && (guide = value),
      (e) => {
        console.error(e);
        if (!stale) timer = setTimeout(() => retryGuide++, RETRY);
      },
    );
    return () => {
      stale = true;
      clearTimeout(timer);
    };
  });

  // A new array arrives every second; only a changed inventory is looked up.
  const inventory = $derived([...game.items].sort().join(","));
  const targets = $derived.by(() => {
    if (!build) return "";
    const popular = build.stages.flatMap((s) => s.items.map((i) => i.item));
    return [...new Set([...popular, ...build.swaps.map((s) => s.take.item)])].join(",");
  });
  $effect(() => {
    const items = inventory ? inventory.split(",") : [];
    itemProgress(targets ? targets.split(",") : [], items).then(
      (value) => (progress = value),
      () => (progress = { owned: items, remaining: {}, worth: 0 }),
    );
  });

  $effect(() => {
    void retryMarks;
    const [id, bracket, support] = [hero, settings.bracket, settings.position >= 4];
    marks = {};
    if (id === null) return;
    let stale = false;
    let timer: ReturnType<typeof setTimeout>;
    heroBenchmarks(id, bracket, support).then(
      (value) => !stale && (marks = value),
      (e) => {
        console.error(e);
        if (!stale) timer = setTimeout(() => retryMarks++, RETRY);
      },
    );
    return () => {
      stale = true;
      clearTimeout(timer);
    };
  });

  // The last death stays up while dead and shortly after.
  const death = $derived.by(() => {
    const last = game.deathLog.at(-1);
    return last && (!game.alive || game.clock - last.clock < 25) ? last : null;
  });

  const owned = $derived(new Set(progress.owned));
  const next = $derived(build ? nextItems(build, owned, game.clock, game.gold, 2, progress.remaining) : []);
  const skill = $derived(guide ? nextSkill(guide.orders, game.abilities) : null);
  const talent = $derived(guide ? talentAt(guide.talents, game.level) : null);
  const sell = $derived(sellHint(game.main, owned, next[0]?.item));
  // The counter item that matters most now, with the reason for it.
  const answer = $derived(build?.swaps.find((s) => !owned.has(s.take.item))?.take ?? null);

  const support = $derived(settings.position >= 4);
  const kit = $derived(
    [
      { key: "ward_observer", name: "Observer" },
      { key: "ward_sentry", name: "Sentry" },
      { key: "dust", name: "Dust" },
      { key: "smoke_of_deceit", name: "Smoke" },
    ].map((k) => ({
      ...k,
      have: game.items.includes(k.key) || (k.key.startsWith("ward_") && game.items.includes("ward_dispenser")),
      charges: game.charges[k.key],
      urgent: k.key === "dust" && game.enemyInvis && !game.items.some((i) => ["dust", "ward_sentry", "ward_dispenser", "gem"].includes(i)),
    })),
  );

  const buyback = $derived(game.gold - game.buybackCost);
  const hasTp = $derived(game.items.includes("tpscroll"));
  // A widget with nothing to say takes no place on the screen.
  const kitShown = $derived(
    support ||
      (game.buybackCost > 0 && (game.clock >= 1500 || !game.alive)) ||
      (!hasTp && game.clock >= 180) ||
      (!game.alive && game.respawn > 0),
  );

  /** Minutes and seconds until the gold is there at the current income. */
  function eta(missing: number): string {
    return game.gpm > 0 && missing > 0 ? `≈${time(Math.round((missing / game.gpm) * 60))}` : "";
  }

  function time(seconds: number): string {
    const sign = seconds < 0 ? "-" : "";
    const abs = Math.abs(seconds);
    return `${sign}${Math.floor(abs / 60)}:${String(abs % 60).padStart(2, "0")}`;
  }

  const csPerMinute = $derived(game.clock >= 60 ? (game.lastHits / (game.clock / 60)).toFixed(1) : null);
</script>

<Widget id="next">
<p class="line">
  <strong>{time(game.clock)}</strong>
  <span class="ellipsis">{hero === null ? "" : (heroById(hero)?.name ?? "")}</span>
</p>
<h2>{t("ovNext")}</h2>
{#if hero === null}
  <p class="muted">{t("ovNoHero")}</p>
{:else if failed}
  <p class="muted">{t("ovNoBuild")}</p>
{/if}
{#each next as item (item.item)}
  {const usual = $derived(guide?.timings[item.item])}
  <div class={["row", { counter: item.counter }]}>
    <ItemIcon item={item.item} name={item.name} />
    <span class="what">
      <span class="ellipsis" title={item.name}>{item.name}</span>
      {#if usual}<small class="ellipsis">{fill("ovUsual", { t: time(usual) })}</small>{/if}
    </span>
    <strong class={{ ready: item.missing === 0 }}>
      {#if item.missing}
        {fill("ovMissing", { n: String(item.missing) })}<br /><small>{eta(item.missing)}</small>
      {:else}
        {t("ovReady")}
      {/if}
    </strong>
  </div>
  <div class="bar"><i style="width: {item.cost ? Math.max(0, 100 - (item.missing / item.cost) * 100) : 100}%"></i></div>
{/each}
{#if answer}
  <p class="muted counter">{answer.name}: {answer.why[settings.lang] ?? answer.why.en ?? ""}</p>
{/if}
{#if sell}
  <p class="muted">{fill("ovSell", { item: sell.replaceAll("_", " ").replace(/^./, (c) => c.toUpperCase()) })}</p>
{/if}
</Widget>

{#if skill || talent || overlay.clickable}
<Widget id="skill">
{#if !skill && !talent}
  <p class="muted">{t("w_skill")}</p>
{/if}
{#if skill && guide}
  <div class="row"><span>{t("ovSkill")}</span><strong class="ready">{guide.names[skill] ?? skill}</strong></div>
{/if}
{#if talent}
  <p class="muted">{fill("ovTalent", { level: String(talent.level), name: talent.name, share: talent.share.toFixed(0) })}</p>
{/if}
</Widget>

{/if}

{#if kitShown || overlay.clickable}
<Widget id="kit">
{#if support}
  <div class="kit">
    {#each kit as k (k.key)}
      <span class={{ have: k.have, urgent: k.urgent }}>{k.name}{k.have && k.charges ? ` ${k.charges}` : ""}</span>
    {/each}
  </div>
{/if}

{#if game.buybackCost > 0 && (game.clock >= 1500 || !game.alive)}
  <div class={["row", { soon: buyback < 0 }]}>
    <span>{t("ovBuyback")}</span>
    <strong>{game.buybackCooldown > 0 ? time(game.buybackCooldown) : buyback >= 0 ? `+${buyback}` : buyback}</strong>
  </div>
{/if}
{#if !hasTp && game.clock >= 180}
  <p class="muted counter">{t("rm_tp")}</p>
{/if}
{#if !game.alive && game.respawn > 0}
  <p class="muted">{fill("ovRespawn", { n: String(game.respawn) })}</p>
{/if}

{#if !kitShown}
  <p class="muted">{t("w_kit")}</p>
{/if}
</Widget>
{/if}

<Widget id="timers">
<h2>{t("ovTimers")}</h2>
{#each game.timers.slice(0, 3) as timer (timer.key)}
  {const walk = $derived(timer.key === "stack" || timer.key === "pull" ? settings.walk : 0)}
  <div class={["row", { soon: timer.seconds <= 20 + walk }]}>
    <span class="ellipsis">{t(`rm_${timer.key}` as Parameters<typeof t>[0])}</span>
    <strong>{time(timer.seconds)}</strong>
  </div>
{/each}
</Widget>

{#if death || overlay.clickable}
<Widget id="death" alert>
{#if death}
  <DeathCard {death} {hero} {owned} />
{:else}
  <p class="muted">{t("w_death")}</p>
{/if}
</Widget>

{/if}

<Widget id="stats">
<StatsCard {game} {marks} worth={progress.worth} />
</Widget>

<style>
  .what {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
  }

  .what small {
    font-size: 10px;
  }

  .row strong {
    text-align: right;
  }

  .bar {
    flex: none;
    height: 4px;
    border-radius: var(--pill);
    background: rgb(0 0 0 / 45%);
  }

  .bar i {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: var(--gold);
    box-shadow: 0 0 6px color-mix(in srgb, var(--gold) 60%, transparent);
    transition: width 0.6s;
  }

  .line {
    display: flex;
    justify-content: center;
    gap: var(--s2);
    font-size: 12px;
  }

  h2 {
    color: var(--gold);
    font-size: 12px;
  }

  .row {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: space-between;
    gap: var(--s2);
    min-height: 24px;
    font-size: 12px;
  }

  .row > span:not(:only-child) {
    flex: 1;
    min-width: 0;
  }

  .row strong {
    font-family: var(--mono);
    font-size: 11px;
    white-space: nowrap;
  }

  .counter {
    color: var(--gold);
  }

  small {
    color: var(--muted);
  }

  .kit {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: var(--s1);
    font-size: 11px;
  }

  .kit span {
    padding: 0 var(--s1);
    border: 1px solid var(--line);
    border-radius: var(--s1);
    color: var(--muted);
  }

  .kit .have {
    border-color: var(--gold);
    color: inherit;
  }

  .kit .urgent {
    border-color: var(--red);
    color: var(--bad);
  }

  .ready,
  .soon {
    color: var(--gold);
  }

  .muted {
    color: var(--muted);
    font-size: 11px;
    text-align: center;
  }
</style>
