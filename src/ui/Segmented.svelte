<script lang="ts" generics="T extends string">
  interface Props {
    options: { value: T; label: string }[];
    value: T;
    label: string;
    onchange: (value: T) => void;
  }
  let { options, value, label, onchange }: Props = $props();
</script>

<div class="segmented" role="group" aria-label={label}>
  {#each options as option (option.value)}
    <button type="button" aria-pressed={option.value === value} onclick={() => option.value !== value && onchange(option.value)}>
      {option.label}
    </button>
  {/each}
</div>

<style>
  .segmented {
    display: inline-flex;
    flex: none;
    height: var(--control);
    padding: 3px;
    gap: 2px;
    border-radius: var(--pill);
    background: rgb(13 14 18 / 43%);
    box-shadow: var(--rim-card);
  }

  button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    height: var(--control-inner);
    min-width: 48px;
    padding: 0 var(--s3);
    border: 0;
    border-radius: var(--pill);
    background: transparent;
    color: var(--muted);
    white-space: nowrap;
    cursor: pointer;
    transition: background 0.2s;
  }

  button:hover {
    background: rgb(255 255 255 / 13%);
    color: var(--text);
  }

  button[aria-pressed="true"] {
    background: var(--grad-accent);
    color: var(--ink);
    font-weight: 600;
  }
</style>
