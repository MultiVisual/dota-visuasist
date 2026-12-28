<script lang="ts">
  // Lives in App, so picks keep arriving while another tab is open.
  import { errorKind, gsiStatus, scanScreen } from "../lib/api";
  import { addScanned, confirmed, emptyTeams, type Teams } from "../lib/draft";
  import { settings } from "../lib/settings.svelte";
  import { cm, draft, resetDraft, scan, setMe } from "../lib/store.svelte";

  const INTERVAL = 700;
  let lastMatch = "";
  let seenGame = $state(false);

  // What the game itself reports: the match, the user's side and hero.
  // With automatic mode the game is watched all the time; the screen only while it drafts.
  const watching = $derived(scan.on || settings.autoMatch);
  const autoDraft = $derived(settings.autoMatch && !!scan.gsi?.connected && scan.gsi.drafting);

  $effect(() => {
    if (!watching) return;
    const timer = setInterval(async () => {
      const status = await gsiStatus().catch(() => null);
      scan.gsi = status;
      if (status?.connected) seenGame = true;
      if (!status?.connected || !status.drafting) return;
      if (status.matchId !== lastMatch) {
        if (lastMatch) resetDraft();
        lastMatch = status.matchId;
      }
      const side = status.radiant === null ? scan.side : status.radiant ? "radiant" : "dire";
      if (side !== scan.side) {
        // Heroes read under the wrong side are in the wrong lists: read them again.
        scan.side = side;
        scan.ignored = [];
        draft.teams = { ...draft.teams, allies: [], enemies: [] };
      }
      if (status.hero !== null && draft.me !== status.hero) setMe(status.hero);
      // The game's own draft is exact; the screen fills what it leaves out.
      const { radiant, dire, bans } = status.draft;
      const [ours, theirs] = scan.side === "radiant" ? [radiant, dire] : [dire, radiant];
      const skip = draft.me === null ? scan.ignored : [...scan.ignored, draft.me];
      draft.teams = addScanned(draft.teams, { allies: ours, enemies: theirs, bans }, skip);
    }, 1000);
    return () => {
      clearInterval(timer);
      scan.gsi = null;
      seenGame = false;
    };
  });

  // Once the game has reported, the screen is read only during its draft, so a closed
  // game does not leave the desktop being read. Without GSI it is always read.
  const paused = $derived(seenGame && !(scan.gsi?.connected && scan.gsi.drafting));

  // One scan at a time: the next starts after the previous one has finished.
  $effect(() => {
    if (!((scan.on && !paused) || autoDraft)) return;
    const captains = cm.active;
    let stopped = false;
    let timer: ReturnType<typeof setTimeout>;
    let before: Teams = emptyTeams();
    async function tick() {
      try {
        const result = await scanScreen(captains);
        if (stopped) return;
        const [ours, theirs] =
          scan.side === "radiant" ? [result.radiant, result.dire] : [result.dire, result.radiant];
        const now: Teams = {
          allies: ours.map((h) => h.id),
          enemies: theirs.map((h) => h.id),
          bans: result.bans.map((h) => h.id),
        };
        const skip = draft.me === null ? scan.ignored : [...scan.ignored, draft.me];
        draft.teams = addScanned(draft.teams, confirmed(now, before), skip);
        before = now;
        scan.found = now.allies.length + now.enemies.length + now.bans.length;
        scan.error = null;
      } catch (e) {
        if (stopped) return;
        scan.error = errorKind(e);
      }
      timer = setTimeout(tick, INTERVAL);
    }
    scan.found = null;
    scan.error = null;
    tick();
    return () => {
      stopped = true;
      clearTimeout(timer);
    };
  });
</script>
