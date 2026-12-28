<script lang="ts">
  // The flakes of the MultiVisual style, over the whole window; takes no clicks.
  let canvas = $state<HTMLCanvasElement>();

  $effect(() => {
    const ctx = canvas?.getContext("2d");
    if (!canvas || !ctx || matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const draw = () => {
      // Nothing to animate behind the game or in the taskbar.
      if (!document.hasFocus()) return;
      const [w, h] = [canvas!.clientWidth, canvas!.clientHeight];
      if (canvas!.width !== w || canvas!.height !== h) [canvas!.width, canvas!.height] = [w, h];
      ctx.clearRect(0, 0, w, h);
      const now = performance.now() / 1000;
      for (let i = 0; i < 60; i++) {
        const speed = 16 + ((i * 37) % 26);
        const size = 1 + ((i * 13) % 17) / 8;
        const x = (i * 97.3 + 14 * Math.sin(now * 0.7 + i) + w) % w;
        const y = (i * 61.7 + now * speed) % h;
        ctx.fillStyle = `rgba(255, 255, 255, ${(70 + ((i * 29) % 90)) / 255})`;
        ctx.beginPath();
        ctx.arc(x, y, size, 0, Math.PI * 2);
        ctx.fill();
      }
    };
    const timer = setInterval(draw, 40);
    return () => clearInterval(timer);
  });
</script>

<canvas bind:this={canvas} aria-hidden="true"></canvas>

<style>
  canvas {
    position: fixed;
    inset: 0;
    z-index: 30;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }
</style>
