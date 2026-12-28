<script lang="ts">
  import { onMount } from "svelte";
  import { reminderKeys, testReminder } from "../lib/api";
  import { fill, t } from "../lib/i18n.svelte";
  import { saveSettings, settings, STOP_AFTER, WALK } from "../lib/settings.svelte";
  import Segmented from "./Segmented.svelte";

  let keys = $state.raw<string[]>([]);

  onMount(() => {
    reminderKeys().then(
      (value) => (keys = value),
      (e) => console.error(e),
    );
  });

  function toggle(key: string) {
    settings.muted = settings.muted.includes(key)
      ? settings.muted.filter((k) => k !== key)
      : [...settings.muted, key];
    saveSettings();
  }
</script>

<h2>{t("remindersTitle")}</h2>
<button
  type="button"
  class="btn"
  aria-pressed={settings.reminders}
  onclick={() => {
    settings.reminders = !settings.reminders;
    saveSettings();
  }}
>
  {t(settings.reminders ? "remindersOn" : "remindersOff")}
</button>
<p>{t("remindersNote")}</p>
{#if settings.reminders}
  <span>{t("stopAfter")}</span>
  <Segmented
    label={t("stopAfter")}
    options={STOP_AFTER.map((m) => ({
      value: String(m),
      label: m ? fill("minutes", { n: String(m) }) : t("never"),
    }))}
    value={String(settings.stopAfter)}
    onchange={(v) => {
      settings.stopAfter = Number(v);
      saveSettings();
    }}
  />
  <span>{t("walkTime")}</span>
  <Segmented
    label={t("walkTime")}
    options={WALK.map((s) => ({ value: String(s), label: fill("seconds", { n: String(s) }) }))}
    value={String(settings.walk)}
    onchange={(v) => {
      settings.walk = Number(v);
      saveSettings();
    }}
  />
  <div class="keys">
    {#each keys as key (key)}
      <button type="button" class="btn" aria-pressed={!settings.muted.includes(key)} onclick={() => toggle(key)}>
        {t(`rm_${key}` as Parameters<typeof t>[0])}
      </button>
    {/each}
  </div>
  <button type="button" class="btn" onclick={() => testReminder().catch((e) => console.error(e))}>
    {t("testReminder")}
  </button>
{/if}

<style>
  h2 {
    font-size: 15px;
    line-height: 20px;
  }

  p {
    max-width: 480px;
    color: var(--muted);
    font-size: 12px;
    text-align: center;
  }

  span {
    color: var(--muted);
  }

  .keys {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: var(--s1);
    max-width: 720px;
  }
</style>
