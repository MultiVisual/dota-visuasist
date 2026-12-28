<script lang="ts">
  import { errorKind, getPatchNotes, getPatchVersions } from "../lib/api";
  import { t } from "../lib/i18n.svelte";
  import { settings } from "../lib/settings.svelte";
  import type { ErrorKind, PatchEntry, PatchNotes } from "../lib/types";
  import Dropdown from "./Dropdown.svelte";
  import Segmented from "./Segmented.svelte";

  const LANGUAGES = { ru: "russian", uk: "ukrainian", en: "english" } as const;
  const SECTIONS = ["heroes", "items", "general"] as const;

  let versions = $state.raw<string[]>([]);
  let version = $state("");
  let section = $state<(typeof SECTIONS)[number]>("heroes");
  let query = $state("");
  let notes = $state.raw<PatchNotes | null>(null);
  let error = $state<ErrorKind | null>(null);
  let request = 0;

  $effect(() => {
    getPatchVersions().then(
      (value) => {
        versions = value;
        version = value[0] ?? "";
      },
      (e) => (error = errorKind(e)),
    );
  });

  $effect(() => {
    const language = LANGUAGES[settings.lang];
    if (!version) return;
    const current = ++request;
    notes = null;
    error = null;
    getPatchNotes(version, language).then(
      (value) => {
        if (current === request) notes = value;
      },
      (e) => {
        if (current === request) error = errorKind(e);
      },
    );
  });

  const entries = $derived<PatchEntry[]>(
    (notes?.[section] ?? []).filter((e) => e.title.toLowerCase().includes(query.trim().toLowerCase())),
  );
</script>

<div class="controls">
  <Dropdown
    label={t("patch")}
    options={versions.map((v) => ({ value: v, label: v }))}
    value={version}
    onchange={(v) => (version = v)}
  />
  <Segmented
    label={t("meta_patch")}
    options={SECTIONS.map((s) => ({ value: s, label: t(`notes_${s}`) }))}
    value={section}
    onchange={(v) => (section = v)}
  />
  <input type="search" placeholder={t("notesSearch")} aria-label={t("notesSearch")} bind:value={query} />
</div>

<div class="list">
  {#if error}
    <p class="note" role="status">{t(`error_${error}`)}</p>
  {:else if !notes}
    <p class="note">{t("loading")}</p>
  {:else}
    {#each entries as entry, i (i)}
      <article>
        <h3>{entry.title}</h3>
        <ul>
          {#each entry.notes as line, j (j)}
            <li style:margin-left="{(line.indent - 1) * 12}px">{line.text}</li>
          {/each}
        </ul>
      </article>
    {:else}
      <p class="note">{t("nothing")}</p>
    {/each}
  {/if}
</div>

<style>
  .controls {
    display: flex;
    flex-wrap: wrap;
    gap: var(--s2);
    padding: 0 var(--s4) var(--s2);
    justify-content: center;
  }

  input {
    flex: 1 1 160px;
    min-width: 0;
    height: var(--control);
    padding: 0 var(--s3);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    background: var(--card);
  }

  .list {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--s2);
    min-height: 0;
    overflow-y: auto;
    padding: 0 var(--s4) var(--s3);
    user-select: text;
  }

  article {
    flex: none;
    padding: var(--s2) var(--s3);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    background: var(--card);
    content-visibility: auto;
    contain-intrinsic-size: auto 96px;
  }

  h3 {
    margin: 0 0 var(--s1);
    color: var(--gold);
    font-size: 13px;
  }

  ul {
    margin: 0;
    padding-left: var(--s4);
    font-size: 12px;
  }

  .note {
    color: var(--muted);
    text-align: center;
  }
</style>
