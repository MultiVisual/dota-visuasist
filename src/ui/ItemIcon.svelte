<script lang="ts">
  import { itemImage } from "../lib/api";

  let { item, name }: { item: string; name: string } = $props();

  let failed = $state(false);
  $effect(() => {
    void item;
    failed = false;
  });
</script>

<span class="icon">
  {#if failed}
    <span aria-hidden="true">{name.slice(0, 2)}</span>
  {:else}
    <img src={itemImage(item)} alt="" loading="lazy" onerror={() => (failed = true)} />
  {/if}
</span>

<style>
  .icon {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: center;
    width: 44px;
    height: 32px;
    overflow: hidden;
    border-radius: var(--s1);
    background: var(--raised);
    color: var(--muted);
    font-size: 11px;
  }

  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
</style>
