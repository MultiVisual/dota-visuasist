<script lang="ts">
  // Named copies of the settings, kept as files in the program's folder.
  import { onMount } from "svelte";
  import { configDelete, configFolder, configList, configRead, configRename, configSave } from "../lib/api";
  import { t } from "../lib/i18n.svelte";
  import { applySettings, saveSettings, settings } from "../lib/settings.svelte";

  let names = $state.raw<string[]>([]);
  let name = $state("");
  let message = $state("");
  /** The row that is being renamed, and the one waiting for a second press of Delete. */
  let renaming = $state<string | null>(null);
  let fresh = $state("");
  let deleting = $state<string | null>(null);

  async function refresh() {
    names = await configList();
  }

  async function run(action: () => Promise<unknown>, done = "") {
    deleting = null;
    try {
      await action();
      message = done;
      await refresh();
    } catch (e) {
      console.error(e);
      message = t("configFailed");
    }
  }

  onMount(() => {
    refresh().catch((e) => console.error(e));
  });

  const save = (as: string) => run(() => configSave(as, JSON.stringify(settings)), t("configSaved"));

  const load = (from: string) =>
    run(async () => {
      applySettings(await configRead(from));
      saveSettings();
    }, t("configLoaded"));

  function create(event: SubmitEvent) {
    event.preventDefault();
    const as = name.trim();
    if (!as) return;
    // An existing config is only replaced by its own "Overwrite" button.
    if (names.some((n) => n.toLowerCase() === as.toLowerCase())) message = t("configExists");
    else save(as).then(() => (name = ""));
  }

  function rename(event: SubmitEvent) {
    event.preventDefault();
    const [from, to] = [renaming, fresh.trim()];
    renaming = null;
    if (from && to && from !== to) run(() => configRename(from, to));
  }

  function remove(target: string) {
    if (deleting !== target) deleting = target;
    else run(() => configDelete(target));
  }
</script>

<h2>{t("configsTitle")}</h2>
<form onsubmit={create}>
  <input type="text" maxlength="40" placeholder={t("configName")} aria-label={t("configName")} bind:value={name} />
  <button type="submit" class="btn" disabled={!name.trim()}>{t("configSave")}</button>
</form>
{#each names as item (item)}
  <div class="row">
    {#if renaming === item}
      <form onsubmit={rename}>
        <input type="text" maxlength="40" aria-label={t("configName")} bind:value={fresh} />
        <button type="submit" class="btn">{t("configOk")}</button>
      </form>
    {:else}
      <span class="ellipsis" title={item}>{item}</span>
      <button type="button" class="btn" onclick={() => load(item)}>{t("configLoad")}</button>
      <button type="button" class="btn" onclick={() => save(item)}>{t("configOverwrite")}</button>
      <button
        type="button"
        class="btn"
        onclick={() => {
          [renaming, fresh, deleting] = [item, item, null];
        }}>{t("configRename")}</button
      >
      <button type="button" class={["btn", { danger: deleting === item }]} onclick={() => remove(item)}>
        {t(deleting === item ? "configSure" : "configDelete")}
      </button>
    {/if}
  </div>
{:else}
  <p>{t("configEmpty")}</p>
{/each}
<button type="button" class="btn" onclick={() => run(configFolder)}>{t("configFolder")}</button>
{#if message}<p role="status">{message}</p>{/if}

<style>
  h2 {
    font-size: 15px;
    line-height: 20px;
  }

  p {
    color: var(--muted);
    font-size: 12px;
    text-align: center;
  }

  form,
  .row {
    display: flex;
    align-items: center;
    gap: var(--s2);
  }

  .row span {
    width: 160px;
    text-align: left;
  }

  /* Every row is as wide as the others, also while Delete asks for the second press. */
  .row button:last-child {
    width: 144px;
  }

  input {
    width: 180px;
    height: var(--control);
    padding: 0 var(--s3);
    border: 0;
    border-radius: var(--pill);
    background: rgb(13 14 18 / 43%);
    box-shadow: var(--rim-card);
  }

  .danger {
    background: var(--bad);
    color: var(--ink);
    font-weight: 600;
  }
</style>
