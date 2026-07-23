<script lang="ts">
  import TempGauge from '$lib/components/TempGauge.svelte';
  import GaugeBar from '$lib/components/GaugeBar.svelte';
  import { sensorData, hasGpu, isIgpu } from '$lib/stores/sensors';
  import { formatHz, formatWatts } from '$lib/utils/format';

  let gpu = $derived($sensorData.gpu);
  let cpu = $derived($sensorData.cpu);
  let ram = $derived($sensorData.ram);
  let iGPU = $derived($isIgpu);
  let anyGpu = $derived($hasGpu);

  let quickProfiles = [
    { id: 'eco', icon: '🌿', label: 'Eco', color: 'text-gcc-green border-gcc-green/30' },
    { id: 'balanced', icon: '⚖️', label: 'Balanced', color: 'text-gcc-accent border-gcc-accent/30' },
    { id: 'performance', icon: '🔥', label: 'Performance', color: 'text-gcc-orange border-gcc-orange/30' },
    { id: 'maximum', icon: '⚡', label: 'Maximum', color: 'text-gcc-red border-gcc-red/30' },
  ];
</script>

<svelte:head>
  <title>Dashboard - GCC</title>
</svelte:head>

<div class="space-y-6">
  <div>
    <h1 class="text-2xl font-bold text-gcc-text">System Dashboard</h1>
    <p class="text-sm text-gcc-text-muted mt-1">Real-time hardware monitoring</p>
  </div>

  <div class="grid grid-cols-4 gap-4">
    <div class="gcc-card group">
      <div class="flex items-center gap-3 mb-3">
        <span class="text-2xl">🔲</span>
        <div>
          <p class="text-xs text-gcc-text-dim">CPU</p>
          <p class="text-lg font-mono font-bold text-gcc-text">{cpu.usage.toFixed(0)}%</p>
        </div>
      </div>
      <div class="w-full h-2 bg-gcc-bg rounded-full overflow-hidden">
        <div class="h-full bg-gcc-accent rounded-full transition-all duration-500"
             style="width: {cpu.usage}%"></div>
      </div>
      <div class="mt-2 flex justify-between text-[10px] text-gcc-text-muted">
        <span>{formatHz(cpu.clock)}</span>
        <span>{cpu.cores} cores</span>
      </div>
    </div>

    <div class="gcc-card group">
      <div class="flex items-center gap-3 mb-3">
        <span class="text-2xl">{gpu?.vendor === 'nvidia' ? '🎮' : '🖥️'}</span>
        <div>
          <p class="text-xs text-gcc-text-dim">GPU {iGPU ? '(iGPU)' : ''}</p>
          <p class="text-lg font-mono font-bold text-gcc-text">{gpu ? `${gpu.usage.toFixed(0)}%` : 'N/A'}</p>
        </div>
      </div>
      <div class="w-full h-2 bg-gcc-bg rounded-full overflow-hidden">
        <div class="h-full bg-gcc-purple rounded-full transition-all duration-500"
             style="width: {gpu?.usage ?? 0}%"></div>
      </div>
      <div class="mt-2 flex justify-between text-[10px] text-gcc-text-muted">
        <span>{gpu ? formatHz(gpu.coreClock) : '--'}</span>
        <span>{gpu && !iGPU ? formatWatts(gpu.power) : 'shared'}</span>
      </div>
    </div>

    <div class="gcc-card group">
      <div class="flex items-center gap-3 mb-3">
        <span class="text-2xl">📦</span>
        <div>
          <p class="text-xs text-gcc-text-dim">RAM</p>
          <p class="text-lg font-mono font-bold text-gcc-text">{ram.percentage.toFixed(0)}%</p>
        </div>
      </div>
      <div class="w-full h-2 bg-gcc-bg rounded-full overflow-hidden">
        <div class="h-full bg-gcc-green rounded-full transition-all duration-500"
             style="width: {ram.percentage}%"></div>
      </div>
      <div class="mt-2 flex justify-between text-[10px] text-gcc-text-muted">
        <span>{ram.used.toFixed(1)} GB</span>
        <span>{ram.total.toFixed(1)} GB</span>
      </div>
    </div>

    <div class="gcc-card group">
      <div class="flex items-center gap-3 mb-3">
        <span class="text-2xl">🌐</span>
        <div>
          <p class="text-xs text-gcc-text-dim">Network</p>
          <p class="text-lg font-mono font-bold text-gcc-text">↑↓</p>
        </div>
      </div>
      <div class="w-full h-2 bg-gcc-bg rounded-full overflow-hidden">
        <div class="h-full bg-gcc-accent/50 rounded-full transition-all duration-500"
             style="width: 20%"></div>
      </div>
      <div class="mt-2 flex justify-between text-[10px] text-gcc-text-muted">
        <span>↓ {$sensorData.network.rxSpeed.toFixed(1)} Mb/s</span>
        <span>↑ {$sensorData.network.txSpeed.toFixed(1)} Mb/s</span>
      </div>
    </div>
  </div>

  <div class="grid grid-cols-4 gap-4">
    <TempGauge value={cpu.temp} max={100} label="CPU Temp" />
    {#if anyGpu && gpu}
      <TempGauge value={gpu.temp} max={100} label="GPU Temp" />
      <GaugeBar value={gpu.fanSpeed} max={100} label="GPU Fan" unit="%" />
      {#if !iGPU}
        <GaugeBar value={gpu.power} max={gpu.powerLimit || 250} label="GPU Power" unit="W" />
      {:else}
        <GaugeBar value={0} max={1} label="GPU Power" unit="" />
      {/if}
    {:else}
      <TempGauge value={0} max={100} label="GPU Temp" />
      <GaugeBar value={0} max={100} label="GPU Fan" unit="%" />
      <GaugeBar value={0} max={250} label="GPU Power" unit="W" />
    {/if}
  </div>

  <div>
    <h2 class="text-sm font-semibold text-gcc-text-dim mb-3 uppercase tracking-wider">Quick Actions</h2>
    <div class="grid grid-cols-4 gap-3">
      {#each quickProfiles as profile}
        <button class="gcc-card text-center hover:border-gcc-accent/50 transition-all duration-200 group">
          <span class="text-2xl block mb-1">{profile.icon}</span>
          <span class="text-sm font-medium">{profile.label}</span>
        </button>
      {/each}
    </div>
  </div>
</div>
