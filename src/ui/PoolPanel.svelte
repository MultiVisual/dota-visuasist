<script lang="ts">
  import { accountId } from "../lib/account";
  import { errorKind, importPool } from "../lib/api";
  import { fill, t } from "../lib/i18n.svelte";
  import { saveSettings, settings } from "../lib/settings.svelte";
  import { catalog, pool, togglePool } from "../lib/store.svelte";
  import { POSITIONS, type ErrorKind, type Position } from "../lib/types";
  import HeroPicker from "./HeroPicker.svelte";
  import Segmented from "./Segmented.svelte";

  let onlyRole = $state(true);
  let error = $state<ErrorKind | null>(null);

  let account = $state("");
  let message = $state("");
  let busy = $state(false);

  async function runImport() {
    const id = accountId(account);
    if (id === null) {
      message = t("importBad");
      return;
    }
    busy = true;
    try {
      const result = await importPool(id);
      catalog.profile = result.profile;
      message = result.added ? fill("importDone", { n: String(result.added) }) : t("importEmpty");
    } catch (e) {
      message = t(`error_${errorKind(e)}`);
    } finally {
      busy = false;
    }
  }

  const selected = $derived(new Set(pool()));
  // Chosen heroes stay listed even when the role filter would hide them.
  const heroes = $derived(
    catalog.heroes.filter(
      (h) =>
        !onlyRole || selected.has(h.id) || catalog.rules?.positions[h.slug]?.includes(settings.position),
    ),
  );

  function toggle(id: number) {
    togglePool(settings.position, id).then(
      () => (error = null),
      (e) => (error = errorKind(e)),
    );
  }
</script>

<div class="panel">
  <div class="controls">
    <Segmented
      label={t("position")}
      options={POSITIONS.map((p) => ({ value: String(p), label: t(`pos${p}`) }))}
      value={String(settings.position)}
      onchange={(v) => {
        settings.position = Number(v) as Position;
        saveSettings();
      }}
    />
    <button type="button" class="btn" aria-pressed={onlyRole} onclick={() => (onlyRole = !onlyRole)}>
      {t("onlyRole")}
    </button>
  </div>
  <form
    class="controls"
    onsubmit={(e) => {
      e.preventDefault();
      runImport();
    }}
  >
    <input placeholder={t("importHint")} aria-label={t("importTitle")} bind:value={account} />
    <button type="submit" class="btn" disabled={busy}>{t("importButton")}</button>
    {#if message}<p role="status">{message}</p>{/if}
  </form>
  <p>{t("poolHint")} · {t("poolCount")}: {selected.size}</p>
  {#if error}<p class="bad" role="status">{t(`error_${error}`)}</p>{/if}
  <HeroPicker {heroes} selected={(id) => selected.has(id)} onpick={toggle} />
</div>

<style>
  .panel {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--s2);
    min-height: 0;
    padding: var(--s2) var(--s4);
  }

  .controls {
    display: flex;
    flex-wrap: wrap;
    gap: var(--s2);
    justify-content: center;
  }

  input {
    flex: 0 1 520px;
    min-width: 0;
    height: var(--control);
    padding: 0 var(--s3);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    background: var(--card);
  }

  form p {
    align-self: center;
  }

  p {
    color: var(--muted);
    font-size: 12px;
    text-align: center;
  }

  .bad {
    color: var(--bad);
  }
</style>
