<script lang="ts">
  let { value = 0, max = 100, label = '', unit = '', size = 'md' } = $props();

  const percentage = $derived(Math.min(100, (value / max) * 100));
  const color = $derived(
    percentage < 50 ? 'text-gcc-green' :
    percentage < 75 ? 'text-gcc-orange' :
    'text-gcc-red'
  );
  const barColor = $derived(
    percentage < 50 ? 'bg-gcc-green' :
    percentage < 75 ? 'bg-gcc-orange' :
    'bg-gcc-red'
  );
</script>

<div class="gcc-card flex flex-col gap-2">
  <div class="flex items-center justify-between">
    <span class="text-xs text-gcc-text-dim uppercase tracking-wider">{label}</span>
    <span class="font-mono text-lg font-bold {color}">{value}{unit}</span>
  </div>
  <div class="w-full h-1.5 bg-gcc-bg rounded-full overflow-hidden">
    <div class="h-full rounded-full transition-all duration-500 {barColor}"
         style="width: {percentage}%"></div>
  </div>
  <div class="flex justify-between text-[10px] text-gcc-text-muted">
    <span>0{unit}</span>
    <span>{max}{unit}</span>
  </div>
</div>
