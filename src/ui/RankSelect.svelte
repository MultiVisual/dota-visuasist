<script lang="ts">
  import { t } from "../lib/i18n.svelte";
  import { saveSettings, settings } from "../lib/settings.svelte";
  import { BRACKETS, type Bracket } from "../lib/types";
  import Dropdown from "./Dropdown.svelte";

  const names: Record<Exclude<Bracket, "all" | "high">, string> = {
    herald: "Herald",
    guardian: "Guardian",
    crusader: "Crusader",
    archon: "Archon",
    legend: "Legend",
    ancient: "Ancient",
    divine: "Divine",
    immortal: "Immortal",
  };
  const options = $derived(
    BRACKETS.map((value) => ({
      value,
      label: value === "all" || value === "high" ? t(`bracket_${value}`) : names[value],
    })),
  );

  function onchange(value: Bracket) {
    settings.bracket = value;
    saveSettings();
  }
</script>

<Dropdown label={t("bracket")} {options} value={settings.bracket} {onchange} />
