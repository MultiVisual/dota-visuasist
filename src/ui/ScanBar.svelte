<script lang="ts">
  import { fill, t } from "../lib/i18n.svelte";
  import { draft, scan } from "../lib/store.svelte";
  import Segmented from "./Segmented.svelte";

  const status = $derived(
    scan.gsi?.connected && !scan.gsi.drafting
      ? t("scanWaiting")
      : scan.error
      ? t(`error_${scan.error}`)
      : scan.found === null
        ? t("scanStarting")
        : fill("scanFound", { n: String(scan.found) }),
  );
</script>

<div class="bar">
  <button type="button" class="btn" aria-pressed={scan.on} onclick={() => (scan.on = !scan.on)}>
    {t("scanToggle")}
  </button>
  {#if scan.on}
    <Segmented
      label={t("scanSide")}
      options={[
        { value: "radiant", label: "Radiant" },
        { value: "dire", label: "Dire" },
      ]}
      value={scan.side}
      onchange={(v) => {
        scan.side = v;
        draft.teams = { ...draft.teams, allies: [], enemies: [] };
        scan.ignored = [];
      }}
    />
    <span role="status">{status}</span>
    <span>{t(scan.gsi?.connected ? "gsiOn" : "gsiOff")}</span>
    {#if draft.me === null}<span>{t("scanSetMe")}</span>{/if}
  {/if}
</div>

<style>
  /* Its controls are laid out by the row it sits in. */
  .bar {
    display: contents;
  }

  span {
    align-self: center;
    color: var(--muted);
    font-size: 12px;
  }
</style>
