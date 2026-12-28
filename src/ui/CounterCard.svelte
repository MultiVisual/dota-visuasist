<script lang="ts">
  import { tagName } from "../lib/i18n.svelte";
  import { settings } from "../lib/settings.svelte";
  import type { CounterItem } from "../lib/types";
  import ItemIcon from "./ItemIcon.svelte";

  let { counter }: { counter: CounterItem } = $props();
  const why = $derived(counter.why[settings.lang] ?? counter.why.en ?? "");
</script>

<article>
  <div class="head">
    <ItemIcon item={counter.item} name={counter.name} />
    <h3 class="ellipsis" title={counter.name}>{counter.name}</h3>
    {#if counter.cost}<span class="cost">{counter.cost}</span>{/if}
  </div>
  <p>{why}</p>
  <p class="against">
    {counter.against.map((a) => `${a.hero} (${a.tags.map(tagName).join(", ")})`).join(" · ")}
  </p>
</article>

<style>
  article {
    display: flex;
    flex: none;
    flex-direction: column;
    gap: var(--s1);
    padding: var(--s2);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    background: var(--card);
    user-select: text;
  }

  .head {
    display: flex;
    align-items: center;
    gap: var(--s2);
  }

  h3 {
    flex: 1;
    margin: 0;
    font-size: 13px;
  }

  .cost {
    color: var(--gold);
    font-family: var(--mono);
    font-size: 12px;
  }

  p {
    font-size: 12px;
  }

  .against {
    color: var(--muted);
  }
</style>
