<script lang="ts">
  import { onMount } from "svelte";
  import logo from "../../src-tauri/icons/128x128@2x.png";
  import { greet, gsiInstalled, gsiStatus, installGsi, openLink } from "../lib/api";
  import { t } from "../lib/i18n.svelte";
  import { DISCORD_MARK, GITHUB_MARK } from "../lib/marks";

  let { open }: { open: () => void } = $props();

  let installed = $state(false);
  let live = $state(false);
  let failed = $state(false);

  const status = $derived(live ? "Live" : installed ? "Ready" : "Off");

  const report = (e: unknown) => console.error(e);

  async function refresh() {
    live = await gsiStatus().then((s) => s.connected, () => false);
    installed = live || (await gsiInstalled().catch(() => false));
  }

  // The first connection also shows where the community is; later ones do not.
  async function press() {
    failed = false;
    if (installed) {
      await greet().catch(report);
      open();
      return;
    }
    try {
      await installGsi();
      installed = true;
      await greet().catch(report);
    } catch (e) {
      failed = true;
      report(e);
    }
  }

  onMount(() => {
    refresh();
    const timer = setInterval(refresh, 1000);
    return () => clearInterval(timer);
  });
</script>

<div class="loader">
  <img src={logo} alt="" width="140" height="140" />
  <h1>Dota VisuAsist</h1>
  <p class="sub">{t("loaderSub")}</p>

  <section>
    <h2><i class={status}></i>{t(`loader${status}`)}</h2>
    <p class={["hint", failed && "failed"]} role="status">{failed ? t("gsiFailed") : t(`loader${status}Hint`)}</p>

    <div class="links">
      <button type="button" class="discord" onclick={() => openLink("discord").catch(report)}>
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d={DISCORD_MARK} /></svg>Discord
      </button>
      <button type="button" class="github" onclick={() => openLink("github").catch(report)}>
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d={GITHUB_MARK} /></svg>GitHub
      </button>
    </div>
    <button type="button" class="main" onclick={press}>
      {installed ? t("loaderOpen") : t("gsiButton")}
    </button>
  </section>
</div>

<style>
  .loader {
    position: relative;
    width: 100%;
    height: 100%;
  }

  img {
    position: absolute;
    top: 6px;
    left: 16px;
    object-fit: contain;
  }

  h1,
  .sub {
    position: absolute;
    left: 176px;
    white-space: nowrap;
  }

  h1 {
    top: 46px;
    color: #fff;
    font-size: 32px;
    font-weight: 400;
    line-height: 40px;
  }

  .sub {
    top: 91px;
    color: #ffeee2;
    font-size: 15px;
  }

  section {
    position: absolute;
    inset: 156px 18px 18px;
    display: flex;
    flex-direction: column;
    padding: 20px 22px 24px;
    border-radius: 34px;
    background: linear-gradient(rgb(22 22 27 / 62%), rgb(13 14 18 / 74%));
    box-shadow:
      var(--rim-card),
      0 4px 16px rgb(0 0 0 / 35%);
  }

  h2 {
    display: flex;
    align-items: center;
    gap: 11px;
    margin: 0;
    font-size: 19px;
    font-weight: 400;
    line-height: 20px;
  }

  h2 i {
    width: 11px;
    height: 11px;
    border-radius: 50%;
    background: var(--muted);
  }

  i.Ready {
    background: var(--gold);
  }

  i.Live {
    background: #96d66e;
  }

  .hint {
    flex: 1;
    margin-top: 14px;
    color: var(--muted);
    font-size: 15px;
    line-height: 20px;
  }

  .failed {
    color: var(--bad);
  }

  button {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 9px;
    border: 0;
    border-radius: var(--pill);
    box-shadow: var(--rim-card);
    cursor: pointer;
  }

  button:hover {
    filter: brightness(1.22);
  }

  button:active {
    transform: scale(0.98);
  }

  .links {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
    margin-bottom: 10px;
  }

  .links button {
    height: 40px;
    font-size: 16px;
  }

  .discord {
    background: linear-gradient(rgb(88 101 242 / 65%), rgb(88 101 242 / 43%));
  }

  .github {
    background: linear-gradient(rgb(62 66 78 / 65%), rgb(62 66 78 / 43%));
  }

  svg {
    width: 20px;
    height: 20px;
    fill: currentColor;
  }

  .main {
    height: 50px;
    background:
      linear-gradient(rgb(255 255 255 / 30%), transparent 46%),
      var(--grad-accent);
    color: #26120e;
    font-size: 19px;
  }
</style>
