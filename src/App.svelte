<script lang="ts">
  import logo from "./assets/logo.png";
  import { onMount, untrack } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { errorDetail, errorKind, getHeroes, getPatch, setOverlay, setOverlayOptions, setReminders, setWindowMode } from "./lib/api";
  import { newYear } from "./lib/holiday";
  import { fill, t } from "./lib/i18n.svelte";
  import { loadSettingsFile, saveSettings, settings } from "./lib/settings.svelte";
  import type { ErrorKind, HeroRow, Loaded, Patch } from "./lib/types";
  import { build, catalog, draft, loadUserData, nextPanel, overlay } from "./lib/store.svelte";
  import Overlay from "./ui/Overlay.svelte";
  import DraftBoard from "./ui/DraftBoard.svelte";
  import BuildDialog from "./ui/BuildDialog.svelte";
  import Garland from "./ui/Garland.svelte";
  import ItemsPanel from "./ui/ItemsPanel.svelte";
  import MetaPanel from "./ui/MetaPanel.svelte";
  import ScanLoop from "./ui/ScanLoop.svelte";
  import PoolPanel from "./ui/PoolPanel.svelte";
  import SettingsPanel from "./ui/SettingsPanel.svelte";
  import SnowCaps from "./ui/SnowCaps.svelte";
  import Snowfall from "./ui/Snowfall.svelte";

  const TABS = [
    ["draft", "tabDraft"],
    ["pool", "tabPool"],
    ["items", "tabItems"],
    ["meta", "tabMeta"],
    ["settings", "tabSettings"],
  ] as const;
  let tab = $state<(typeof TABS)[number][0]>("draft");

  let heroes = $state.raw<Loaded<HeroRow[]> | null>(null);
  let patch = $state.raw<Loaded<Patch> | null>(null);
  let error = $state<ErrorKind | null>(null);
  let loading = $state(true);
  let detail = $state("");
  let profileError = $state("");
  let request = 0;
  let shownBracket = settings.bracket;

  async function reload(force: boolean) {
    const current = ++request;
    const bracket = settings.bracket;
    // Another rank's numbers must not stay under the new label while loading.
    if (bracket !== shownBracket) heroes = null;
    shownBracket = bracket;
    loading = true;
    error = null;
    detail = "";
    // The patch label is secondary: its failure must not hide the heroes.
    getPatch(force).then(
      (result) => (patch = result),
      () => {},
    );
    try {
      const result = await getHeroes(bracket, force);
      if (current === request) {
        if (!result.data.length) throw new Error(t("noHeroes"));
        heroes = result;
        catalog.heroes = result.data;
      }
      // A refresh overtaken by a rank change still updated the cache: read it again.
      else if (force && result.source === "network") reload(false);
    } catch (e) {
      if (current === request) {
        error = errorKind(e);
        detail = errorDetail(e);
        // Never show another bracket's numbers under the new selection.
        heroes = null;
      }
    } finally {
      if (current === request) loading = false;
    }
  }

  function applyWindowMode() {
    saveSettings();
    setWindowMode(settings.compact, settings.alwaysOnTop).catch((e) => console.error(e));
  }

  function toggle(key: "compact" | "alwaysOnTop") {
    settings[key] = !settings[key];
  }

  let windowMode = `${settings.compact}${settings.alwaysOnTop}`;
  $effect(() => {
    const mode = `${settings.compact}${settings.alwaysOnTop}`;
    if (mode !== windowMode) untrack(applyWindowMode);
    windowMode = mode;
  });

  $effect(() => {
    document.documentElement.lang = settings.lang;
  });

  $effect(() => {
    if (settings.bracket !== shownBracket) untrack(() => reload(false));
  });

  $effect(() => {
    setOverlayOptions(settings.autoMatch, settings.alwaysOnTop).catch((e) => console.error(e));
  });

  $effect(() => {
    const config = {
      enabled: settings.reminders,
      stopAfter: settings.stopAfter,
      role: settings.position,
      muted: [...settings.muted],
      walk: settings.walk,
      cheer: settings.winter,
    };
    setReminders(config, [...draft.teams.enemies]).catch((e) => console.error(e));
  });

  $effect(() => {
    document.documentElement.toggleAttribute("data-overlay", overlay.on);
  });

  onMount(() => {
    const unlisten = listen<{ on: boolean; clickable: boolean }>("overlay", (event) => {
      overlay.on = event.payload.on;
      overlay.clickable = event.payload.clickable;
      if (overlay.on) build.hero = null;
    });
    const panels = listen("overlay-panel", () => nextPanel());
    loadSettingsFile()
      .catch((e) => console.error(e))
      .finally(applyWindowMode);
    reload(false);
    loadUserData().catch((e) => (profileError = errorDetail(e) || t("error_storage")));
    return () => {
      unlisten.then((stop) => stop());
      panels.then((stop) => stop());
    };
  });

  const updated = $derived(
    heroes ? new Date(heroes.fetchedAt * 1000).toLocaleString(settings.lang) : "",
  );
  const warning = $derived(heroes?.warning ?? null);
  const holiday = newYear(new Date());
</script>

{#if overlay.on}
  <Overlay />
{:else}
{#if settings.winter}<Snowfall />{/if}
<div class="app">
  <div class="window">
  {#if settings.winter}<SnowCaps radius={26} bottom /><Garland />{/if}
  <header>
    <nav>
      <img class="logo" src={logo} alt="Dota VisuAsist" width="40" height="40" />
      {#each TABS as [id, key] (id)}
        <button type="button" class="tab" aria-current={tab === id} onclick={() => (tab = id)}>
          {t(key)}
        </button>
      {/each}
    </nav>
    <div class="toggles">
      <button type="button" class="btn" title="Ctrl+F9" onclick={() => setOverlay(true).catch((e) => console.error(e))}>
        {t("overlay")}
      </button>
      <button
        type="button"
        class="btn"
        aria-pressed={settings.autoMatch}
        onclick={() => {
          settings.autoMatch = !settings.autoMatch;
          saveSettings();
        }}
      >
        {t("autoOverlay")}
      </button>
      <button type="button" class="btn" aria-pressed={settings.compact} onclick={() => toggle("compact")}>
        {t("compact")}
      </button>
      <button
        type="button"
        class="btn"
        aria-pressed={settings.alwaysOnTop}
        onclick={() => toggle("alwaysOnTop")}
      >
        {t("onTop")}
      </button>
    </div>
  </header>

  <main>
    {#if tab !== "settings" && catalog.heroes.length === 0}
      <div class="soon" role="status">
        {#if loading}
          <p>{t("loading")}</p>
        {:else}
          <p role="alert">{detail || (error && error !== "unknown" ? t(`error_${error}`) : t("noHeroes"))}</p>
          <button type="button" class="btn" onclick={() => reload(true)}>{t("retry")}</button>
        {/if}
      </div>
    {:else if tab === "draft"}
      <DraftBoard />
    {:else if tab === "pool"}
      <PoolPanel />
    {:else if tab === "items"}
      <ItemsPanel />
    {:else if tab === "meta"}
      <MetaPanel rows={heroes?.data ?? []} {loading} {error} {reload} />
    {:else}
      <SettingsPanel />
    {/if}
  </main>

  <footer>
    <span class="badge">{t("patch")} {patch?.data.version ?? "—"}</span>
    {#if settings.winter && holiday}
      <span class="holiday">{holiday.days ? fill("nyDays", { n: String(holiday.days) }) : t("nyNow")}</span>
    {/if}
    {#if heroes}
      <span class="ellipsis" title="{t(`source_${heroes.source}`)} · {t('updated')}: {updated}">
        {t(`source_${heroes.source}`)} · {t("updated")}: {updated}
      </span>
    {/if}
    {#if profileError}<span class="warning ellipsis" title={profileError}>{profileError}</span>{/if}
    {#if warning}
      <span class="warning ellipsis" title={t(`error_${warning}`)}>{t(`error_${warning}`)}</span>
    {/if}
  </footer>
  </div>
</div>
{/if}

<ScanLoop />

{#if build.hero !== null}
  <BuildDialog heroId={build.hero} />
{/if}

<style>
  .logo {
    flex: none;
    align-self: center;
    margin: -6px var(--s1) -6px 0;
    object-fit: contain;
  }

  /* Room around the glass window for the snow lying on its edges. */
  .app {
    height: 100%;
    padding: 18px var(--s3) var(--s2);
  }

  .window {
    position: relative;
    display: grid;
    grid-template-rows: auto minmax(0, 1fr) auto;
    grid-template-columns: minmax(0, 1fr);
    height: 100%;
    border-radius: 26px;
    background: var(--glass-card);
    box-shadow:
      var(--rim-card),
      0 22px 60px rgb(0 0 0 / 47%);
  }

  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: center;
    gap: var(--s2) var(--s4);
    padding: 24px var(--s3) var(--s2);
    border-bottom: 1px solid var(--line);
  }

  nav {
    display: flex;
    align-items: center;
    gap: 2px;
  }

  .tab {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    height: var(--control);
    padding: 0 10px;
    border: 0;
    border-radius: var(--pill);
    background: transparent;
    color: var(--muted);
    font-weight: 600;
    white-space: nowrap;
    cursor: pointer;
  }

  .tab:hover {
    color: var(--text);
  }

  .tab[aria-current="true"] {
    background: var(--grad-accent);
    box-shadow: var(--glow);
    color: var(--ink);
  }

  .toggles {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 6px;
  }

  .toggles .btn {
    padding: 0 var(--s3);
  }

  main {
    display: flex;
    flex-direction: column;
    min-height: 0;
    overflow-y: auto;
  }

  .soon {
    margin: auto;
    padding: var(--s4);
    color: var(--muted);
    text-align: center;
  }

  footer {
    display: flex;
    align-items: center;
    gap: var(--s3);
    height: calc(var(--control) + var(--s3));
    padding: 0 var(--s4) var(--s3);
    border-top: 1px solid var(--line);
    color: var(--muted);
    font-size: 12px;
    white-space: nowrap;
  }

  .badge {
    display: inline-flex;
    flex: none;
    align-items: center;
    justify-content: center;
    height: 20px;
    padding: 0 var(--s2);
    border-radius: var(--pill);
    background: var(--grad-accent);
    color: var(--ink);
    font-weight: 600;
  }

  .holiday {
    color: var(--gold);
  }

  .warning {
    margin-left: auto;
    color: var(--bad);
  }
</style>
