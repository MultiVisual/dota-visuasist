import { errorKind, recommend, suggestBans } from "./api";
import { STEPS } from "./cm";
import { settings } from "./settings.svelte";
import { catalog, cm, draft, scan } from "./store.svelte";
import type { Ban, ErrorKind, Recommendation } from "./types";

/**
 * Advice for the current draft, recalculated whenever anything that affects it changes.
 * Call while a component is being created: it owns the effects.
 */
export function useAdvice() {
  let result = $state.raw<Recommendation | null>(null);
  let error = $state<ErrorKind | null>(null);
  let loading = $state(false);
  let bans = $state.raw<Ban[]>([]);
  let request = 0;
  let banRequest = 0;

  // With screen reading on, the game drives the draft; steps are only for manual entry.
  const manual = $derived(cm.active && !scan.on);
  const step = $derived(manual ? STEPS[cm.history.length] : undefined);
  const banTurn = $derived(
    manual ? step?.action === "ban" && step.first === cm.weFirst : cm.active && draft.teams.enemies.length < 5,
  );

  $effect(() => {
    const input = {
      position: settings.position,
      bracket: settings.bracket,
      mode: draft.mode,
      allies: [...draft.teams.allies],
      enemies: [...draft.teams.enemies],
      bans: draft.me === null ? [...draft.teams.bans] : [...draft.teams.bans, draft.me],
    };
    void catalog.profile;
    void catalog.heroes;
    const current = ++request;
    loading = true;
    recommend(input).then(
      (value) => {
        if (current !== request) return;
        result = value;
        error = null;
        loading = false;
      },
      (e) => {
        if (current !== request) return;
        result = null;
        error = errorKind(e);
        loading = false;
      },
    );
  });

  $effect(() => {
    const current = ++banRequest;
    // Suggestions for the previous turn must not stay clickable.
    bans = [];
    if (!banTurn) return;
    suggestBans({
      position: settings.position,
      bracket: settings.bracket,
      mode: "best",
      allies: [...draft.teams.allies],
      enemies: [...draft.teams.enemies],
      bans: [...draft.teams.bans],
    }).then(
      (value) => {
        if (current === banRequest) bans = value;
      },
      (e) => {
        if (current === banRequest) error = errorKind(e);
      },
    );
  });

  return {
    get result() {
      return result;
    },
    get error() {
      return error;
    },
    get loading() {
      return loading;
    },
    get bans() {
      return bans;
    },
    get manual() {
      return manual;
    },
    get step() {
      return step;
    },
    get banTurn() {
      return banTurn;
    },
  };
}
