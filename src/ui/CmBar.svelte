<script lang="ts">
  import { STEPS } from "../lib/cm";
  import { fill, t } from "../lib/i18n.svelte";
  import { cm, cmSetFirst, cmUndo } from "../lib/store.svelte";
  import Segmented from "./Segmented.svelte";

  const step = $derived(STEPS[cm.history.length]);
  const ours = $derived(step?.first === cm.weFirst);
  const label = $derived(
    !step
      ? t("cm_done")
      : t(step.action === "ban" ? (ours ? "cm_ourBan" : "cm_theirBan") : ours ? "cm_ourPick" : "cm_theirPick"),
  );

</script>

<div class="bar">
  <span class="caption">{t("firstPick")}</span>
  <Segmented
    label={t("firstPick")}
    options={[
      { value: "us", label: t("weFirst") },
      { value: "them", label: t("theyFirst") },
    ]}
    value={cm.weFirst ? "us" : "them"}
    onchange={(v) => cmSetFirst(v === "us")}
  />
  <button type="button" class="btn" disabled={!cm.history.length} onclick={cmUndo}>
    {t("undo")}
  </button>
  <strong role="status">
    {label}
    {#if step}· {fill("cm_step", { n: String(cm.history.length + 1), total: String(STEPS.length) })}{/if}
  </strong>
</div>

<style>
  .bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--s2);
    padding: 0 var(--s4) var(--s2);
    justify-content: center;
  }

  .caption {
    color: var(--muted);
  }

  strong {
    color: var(--gold);
    font-weight: 600;
  }
</style>
