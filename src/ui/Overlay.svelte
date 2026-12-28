<script lang="ts">
  // The whole screen over the game: separate widgets, each placed by the player.
  import { gameView } from "../lib/api";
  import { t } from "../lib/i18n.svelte";
  import { defaultLayout, WIDGETS } from "../lib/layout";
  import { saveSettings, settings, SKINS } from "../lib/settings.svelte";
  import { overlay } from "../lib/store.svelte";
  import type { GameView } from "../lib/types";
  import DraftPanel from "./DraftPanel.svelte";
  import GameOverlay from "./GameOverlay.svelte";
  import Segmented from "./Segmented.svelte";
  import Widget from "./Widget.svelte";

  /** Stands in for a match while the widgets are being placed. */
  const SAMPLE: GameView = {
    clock: 720, paused: false, hero: null, alive: false, respawn: 30, gold: 1200, items: [], lastHits: 40, denies: 5,
    gpm: 350, level: 9, main: [], charges: {}, abilities: {}, buybackCost: 800, buybackCooldown: 0, wardCooldown: 0,
    enemyInvis: false, xpm: 420, kills: 3, deaths: 2, assists: 6,
    timers: [{ key: "stack", seconds: 34 }, { key: "bounty", seconds: 96 }, { key: "wisdom", seconds: 120 }],
    deathLog: [{ clock: 715, fellIn: 2, burst: true, stunned: true, silenced: false, hexed: false }],
  };

  let game = $state.raw<GameView | null>(null);
  $effect(() => {
    const read = () =>
      gameView().then(
        (value) => (game = value),
        () => (game = null),
      );
    read();
    const timer = setInterval(read, 1000);
    return () => clearInterval(timer);
  });

  // Follows the game unless the player chose a panel by hand. The clock runs from the
  // pre-game on, so the pick itself still shows the draft.
  const inGame = $derived(overlay.panel === "game" || (overlay.panel === "auto" && game !== null));
  const shown = $derived(game ?? (overlay.clickable ? SAMPLE : null));
  const hidden = $derived(WIDGETS.filter((id) => !settings.layout[id].on));

  function show(id: (typeof WIDGETS)[number]) {
    settings.layout[id] = { ...settings.layout[id], on: true };
    saveSettings();
  }

  function reset() {
    settings.layout = defaultLayout();
    saveSettings();
  }
</script>

{#if overlay.clickable}
  <div class="bar">
    <p>{t("editHint")}</p>
    <div class="buttons">
      <Segmented
        label={t("ovPanel")}
        options={(["auto", "draft", "game"] as const).map((value) => ({ value, label: t(`ov_${value}`) }))}
        value={overlay.panel}
        onchange={(value) => (overlay.panel = value)}
      />
      <Segmented
        label={t("skin")}
        options={SKINS.map((value) => ({ value, label: t(`skin_${value}`) }))}
        value={settings.skin}
        onchange={(value) => {
          settings.skin = value;
          saveSettings();
        }}
      />
      {#each hidden as id (id)}
        <button type="button" class="btn" onclick={() => show(id)}>+ {t(`w_${id}`)}</button>
      {/each}
      <button type="button" class="btn" onclick={reset}>{t("resetLayout")}</button>
    </div>
  </div>
{/if}

{#if inGame}
  {#if shown}
    <GameOverlay game={shown} />
  {/if}
{:else}
  <Widget id="draft"><DraftPanel /></Widget>
{/if}

<style>
  .bar {
    position: absolute;
    bottom: 24%;
    left: 50%;
    z-index: 3;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--s2);
    width: max-content;
    max-width: 80%;
    padding: var(--s3) var(--s4);
    border-radius: 22px;
    background: var(--glass-panel);
    box-shadow: var(--rim-card);
    transform: translateX(-50%);
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: var(--s2);
  }
</style>
