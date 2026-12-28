<script lang="ts" generics="T extends string">
  interface Props {
    options: { value: T; label: string }[];
    value: T;
    label: string;
    onchange: (value: T) => void;
  }
  let { options, value, label, onchange }: Props = $props();

  let open = $state(false);
  let maxHeight = $state(360);

  /** The menu scrolls instead of running past the bottom of a small window. */
  function fitMenu() {
    if (trigger) maxHeight = Math.min(360, window.innerHeight - trigger.getBoundingClientRect().bottom - 12);
  }
  let root: HTMLDivElement;
  let trigger: HTMLButtonElement;
  const current = $derived(options.find((o) => o.value === value)?.label ?? "");

  function pick(next: T) {
    open = false;
    trigger.focus();
    onchange(next);
  }

  function onkeydown(event: KeyboardEvent) {
    if (event.key === "Escape" && open) {
      open = false;
      trigger.focus();
    }
  }
</script>

<svelte:window
  onpointerdown={(e) => {
    if (open && !root.contains(e.target as Node)) open = false;
  }}
  {onkeydown}
  onresize={fitMenu}
/>

<div
  class="dropdown"
  bind:this={root}
  onfocusout={(e) => {
    if (e.relatedTarget && !root.contains(e.relatedTarget as Node)) open = false;
  }}
>
  <button
    type="button"
    class="btn trigger"
    bind:this={trigger}
    aria-label="{label}: {current}"
    aria-expanded={open}
    title={label}
    onclick={() => {
      fitMenu();
      open = !open;
    }}
  >
    <span class="ellipsis">{current}</span>
    <svg width="10" height="6" viewBox="0 0 10 6" aria-hidden="true">
      <path d="M1 1l4 4 4-4" fill="none" stroke="currentColor" stroke-width="1.5" />
    </svg>
  </button>
  {#if open}
    <div class="menu" role="group" aria-label={label} style:max-height="{maxHeight}px">
      {#each options as option (option.value)}
        <button type="button" aria-pressed={option.value === value} onclick={() => pick(option.value)}>
          <span class="ellipsis">{option.label}</span>
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .dropdown {
    position: relative;
    flex: none;
    width: 148px;
  }

  .trigger {
    width: 100%;
  }

  .menu {
    position: absolute;
    z-index: 10;
    top: calc(var(--control) + var(--s1));
    left: 0;
    display: flex;
    flex-direction: column;
    width: 100%;
    overflow-y: auto;
    padding: var(--s1);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    background: var(--raised);
  }

  .menu button {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: center;
    height: var(--control);
    padding: 0 var(--s2);
    border: 0;
    border-radius: 6px;
    background: transparent;
    cursor: pointer;
  }

  .menu button:hover {
    background: var(--line);
  }

  .menu button[aria-pressed="true"] {
    color: var(--gold);
  }
</style>
