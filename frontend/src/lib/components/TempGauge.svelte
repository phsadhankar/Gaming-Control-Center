<script lang="ts">
  let {
    value = 0,
    max = 100,
    label = '',
    unit = '°C',
    size = 'md',
    thresholds = { warm: 60, hot: 80 }
  } = $props();

  const percentage = $derived(Math.min(100, (value / max) * 100));
  const radius = 38;
  const circumference = 2 * Math.PI * radius;
  const offset = $derived(circumference - (percentage / 100) * circumference * 0.75);

  const strokeColor = $derived(
    value >= thresholds.hot ? '#ef4444' :
    value >= thresholds.warm ? '#f59e0b' :
    '#22c55e'
  );

  const textColor = $derived(
    value >= thresholds.hot ? 'text-gcc-red' :
    value >= thresholds.warm ? 'text-gcc-orange' :
    'text-gcc-green'
  );
</script>

<div class="gcc-card flex flex-col items-center gap-1">
  {#if label}
    <span class="text-xs text-gcc-text-dim uppercase tracking-wider">{label}</span>
  {/if}
  <div class="gcc-gauge relative">
    <svg class="w-24 h-24 -rotate-[135deg]" viewBox="0 0 80 80">
      <circle
        cx="40" cy="40" r={radius}
        fill="none"
        stroke="#1e1e30"
        stroke-width="6"
        stroke-dasharray={circumference}
        stroke-dashoffset={circumference * 0.25}
        stroke-linecap="round"
      />
      <circle
        cx="40" cy="40" r={radius}
        fill="none"
        stroke={strokeColor}
        stroke-width="6"
        stroke-dasharray={circumference}
        stroke-dashoffset={offset}
        stroke-linecap="round"
        class="transition-all duration-700 ease-out"
      />
    </svg>
    <div class="absolute inset-0 flex flex-col items-center justify-center">
      <span class="font-mono text-xl font-bold {textColor}">{value}</span>
      <span class="text-[10px] text-gcc-text-muted">{unit}</span>
    </div>
  </div>
</div>
