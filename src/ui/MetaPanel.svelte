<script lang="ts">
  import { t } from "../lib/i18n.svelte";
  import type { ErrorKind, HeroRow } from "../lib/types";
  import HeroBrowser from "./HeroBrowser.svelte";
  import PatchView from "./PatchView.svelte";
  import Segmented from "./Segmented.svelte";
  import TierList from "./TierList.svelte";

  interface Props {
    rows: HeroRow[];
    loading: boolean;
    error: ErrorKind | null;
    reload: (force: boolean) => void;
  }
  let props: Props = $props();

  const VIEWS = ["tiers", "heroes", "patch"] as const;
  let view = $state<(typeof VIEWS)[number]>("tiers");
</script>

<div class="switch">
  <Segmented
    label={t("tabMeta")}
    options={VIEWS.map((v) => ({ value: v, label: t(`meta_${v}`) }))}
    value={view}
    onchange={(v) => (view = v)}
  />
</div>
{#if view === "tiers"}
  <TierList />
{:else if view === "heroes"}
  <HeroBrowser {...props} />
{:else}
  <PatchView />
{/if}

<style>
  .switch {
    display: flex;
    justify-content: center;
    padding: var(--s2) var(--s4);
  }
</style>
