<script lang="ts">
  import { errorKind, installGsi, saveCapture } from "../lib/api";
  import { t } from "../lib/i18n.svelte";
  import { saveSettings, settings, SKINS, type Lang } from "../lib/settings.svelte";
  import { catalog } from "../lib/store.svelte";
  import ConfigPanel from "./ConfigPanel.svelte";
  import RemindersPanel from "./RemindersPanel.svelte";
  import Segmented from "./Segmented.svelte";

  const languages: { value: Lang; label: string }[] = [
    { value: "ru", label: "Русский" },
    { value: "uk", label: "Українська" },
    { value: "en", label: "English" },
  ];

  let saved = $state("");
  function snapshot() {
    // A short delay gives time to switch back to the game.
    saved = t("captureWait");
    setTimeout(() => {
      saveCapture().then(
        (r) => (saved = r.path),
        (e) => (saved = t(`error_${errorKind(e)}`)),
      );
    }, 5000);
  }

  let gsi = $state("");
  function connectGame() {
    installGsi().then(
      (path) => (gsi = `${path}\n${t("gsiLaunch")}`),
      () => (gsi = t("gsiFailed")),
    );
  }

  function setLang(lang: Lang) {
    settings.lang = lang;
    saveSettings();
  }
</script>

<section>
  <button
    type="button"
    class="btn"
    aria-pressed={settings.winter}
    onclick={() => {
      settings.winter = !settings.winter;
      saveSettings();
    }}
  >
    {t("winter")}
  </button>
  <h2>{t("skin")}</h2>
  <Segmented
    label={t("skin")}
    options={SKINS.map((value) => ({ value, label: t(`skin_${value}`) }))}
    value={settings.skin}
    onchange={(value) => {
      settings.skin = value;
      saveSettings();
    }}
  />
  <p>{t("overlayHow")}</p>
  <ConfigPanel />
  <RemindersPanel />
  <h2>{t("language")}</h2>
  <Segmented label={t("language")} options={languages} value={settings.lang} onchange={setLang} />
  {#if catalog.rules}
    <h2>{t("rulesFile")}</h2>
    <p>{catalog.rules.path}</p>
  {/if}
  <h2>{t("captureTitle")}</h2>
  <button type="button" class="btn" onclick={snapshot}>{t("captureButton")}</button>
  {#if saved}<p role="status">{saved}</p>{/if}
  <h2>{t("gsiTitle")}</h2>
  <button type="button" class="btn" onclick={connectGame}>{t("gsiButton")}</button>
  {#if gsi}<p class="gsi" role="status">{gsi}</p>{/if}
</section>

<style>
  .gsi {
    white-space: pre-line;
    overflow-wrap: anywhere;
  }

  section {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--s3);
    margin: var(--s6) auto;
    padding: var(--s6);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    background: var(--card);
  }

  p {
    max-width: 480px;
    color: var(--muted);
    font-size: 12px;
    text-align: center;
    overflow-wrap: anywhere;
    user-select: text;
  }

  h2 {
    font-size: 15px;
    line-height: 20px;
  }
</style>
