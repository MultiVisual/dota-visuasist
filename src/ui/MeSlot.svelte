<script lang="ts">
  import { t } from "../lib/i18n.svelte";
  import { build, draft, heroById, setMe } from "../lib/store.svelte";
  import Portrait from "./Portrait.svelte";

  let { active, ontoggle }: { active: boolean; ontoggle: () => void } = $props();

  const me = $derived(draft.me === null ? undefined : heroById(draft.me));
</script>

<div class="me">
  <button type="button" class="btn" aria-pressed={active} onclick={ontoggle}>{t("myHero")}</button>
  {#if me}
    <button type="button" class="slot" title={me.name} aria-label={me.name} onclick={() => setMe(null)}>
      <Portrait hero={me} />
    </button>
    <button type="button" class="btn" onclick={() => (build.hero = me.id)}>{t("build")}</button>
  {/if}
</div>

<style>
  .me {
    display: flex;
    gap: var(--s2);
  }

  .slot {
    display: flex;
    align-items: center;
    width: 57px;
    height: var(--control);
    padding: 0;
    overflow: hidden;
    border: 1px solid var(--gold);
    border-radius: 6px;
    background: none;
    cursor: pointer;
  }
</style>
