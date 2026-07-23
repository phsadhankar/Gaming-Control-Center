<script lang="ts">
  import GaugeBar from '$lib/components/GaugeBar.svelte';
  import { sensorData, hasGpu, isIgpu } from '$lib/stores/sensors';
  import { formatHz, formatWatts } from '$lib/utils/format';

  let cpu = $derived($sensorData.cpu);
  let gpu = $derived($sensorData.gpu);
  let ram = $derived($sensorData.ram);
  let iGPU = $derived($isIgpu);
  let anyGpu = $derived($hasGpu);

  let activeTab = $state<'overview' | 'cpu' | 'gpu'>('overview');

  let cpuHistory = $state<number[]>(Array(60).fill(0));
  let gpuHistory = $state<number[]>(Array(60).fill(0));

  let selectedPreset = $state('balanced');

  let presets = [
    { id: 'eco', label: 'Eco Mode', icon: '🌿', desc: 'Minimum power, silent fans', color: 'gcc-green' },
    { id: 'balanced', label: 'Balanced', icon: '⚖️', desc: 'Optimal power-to-noise ratio', color: 'gcc-accent' },
    { id: 'performance', label: 'Performance', icon: '🔥', desc: 'High clocks, aggressive cooling', color: 'gcc-orange' },
    { id: 'maximum', label: 'Maximum', icon: '⚡', desc: 'Unrestricted power, max fans', color: 'gcc-red' },
  ];
</script>

<svelte:head>
  <title>Performance - GCC</title>
</svelte:head>

<div class="space-y-6">
  <div>
    <h1 class="text-2xl font-bold text-gcc-text">Performance Control</h1>
    <p class="text-sm text-gcc-text-muted mt-1">System power profiles and real-time monitoring</p>
  </div>

  <div class="grid grid-cols-4 gap-3">
    {#each presets as preset}
      <button
        class="gcc-card text-left transition-all duration-200 {selectedPreset === preset.id ? 'border-gcc-accent shadow-gcc-active bg-gcc-accent/5' : ''}"
        onclick={() => selectedPreset = preset.id}
      >
        <span class="text-2xl block mb-2">{preset.icon}</span>
        <p class="text-sm font-semibold text-gcc-text">{preset.label}</p>
        <p class="text-xs text-gcc-text-muted mt-1">{preset.desc}</p>
        {#if selectedPreset === preset.id}
          <div class="mt-2 flex items-center gap-1">
            <span class="w-1.5 h-1.5 rounded-full bg-gcc-accent animate-pulse"></span>
            <span class="text-[10px] text-gcc-accent font-medium">Active</span>
          </div>
        {/if}
      </button>
    {/each}
  </div>

  <div class="flex gap-2 border-b border-gcc-border pb-2">
    {#each ['overview', 'cpu', 'gpu'] as tab}
      <button
        class="px-4 py-2 text-sm font-medium rounded-t-lg transition-all
               {activeTab === tab
                 ? 'text-gcc-accent border-b-2 border-gcc-accent'
                 : 'text-gcc-text-muted hover:text-gcc-text'}"
        onclick={() => activeTab = tab}
      >
        {tab.toUpperCase()}
      </button>
    {/each}
  </div>

  {#if activeTab === 'overview'}
    <div class="grid grid-cols-2 gap-4">
      <div class="gcc-card">
        <h3 class="text-xs text-gcc-text-dim uppercase tracking-wider mb-3">CPU Usage Over Time</h3>
        <div class="h-32 flex items-end gap-px">
          {#each cpuHistory as val, i}
            <div class="flex-1 bg-gcc-accent/80 rounded-t transition-all duration-300"
                 style="height: {Math.max(2, val)}%"></div>
          {/each}
        </div>
        <div class="flex justify-between mt-1 text-[10px] text-gcc-text-muted">
          <span>-60s</span><span>-30s</span><span>now</span>
        </div>
      </div>

      <div class="gcc-card">
        <h3 class="text-xs text-gcc-text-dim uppercase tracking-wider mb-3">GPU Usage Over Time</h3>
        <div class="h-32 flex items-end gap-px">
          {#each gpuHistory as val, i}
            <div class="flex-1 bg-gcc-purple/80 rounded-t transition-all duration-300"
                 style="height: {Math.max(2, val)}%"></div>
          {/each}
        </div>
        <div class="flex justify-between mt-1 text-[10px] text-gcc-text-muted">
          <span>-60s</span><span>-30s</span><span>now</span>
        </div>
      </div>
    </div>

    <div class="grid grid-cols-4 gap-4">
      <GaugeBar value={cpu.temp} max={100} label="CPU Temp" unit="°C" />
      <GaugeBar value={cpu.usage} max={100} label="CPU Usage" unit="%" />
      <GaugeBar value={gpu?.temp ?? 0} max={100} label="GPU Temp" unit="°C" />
      <GaugeBar value={gpu?.power ?? 0} max={gpu?.powerLimit ?? 250} label="GPU Power" unit="W" />
    </div>
  {/if}

  {#if activeTab === 'cpu'}
    <div class="grid grid-cols-2 gap-4">
      <div class="gcc-card space-y-4">
        <h3 class="text-sm font-semibold text-gcc-text-dim">CPU Information</h3>
        <div class="space-y-2">
          <div class="flex justify-between">
            <span class="text-xs text-gcc-text-muted">Utilization</span>
            <span class="text-sm font-mono text-gcc-accent">{cpu.usage.toFixed(1)}%</span>
          </div>
          <div class="flex justify-between">
            <span class="text-xs text-gcc-text-muted">Temperature</span>
            <span class="text-sm font-mono text-gcc-orange">{cpu.temp}°C</span>
          </div>
          <div class="flex justify-between">
            <span class="text-xs text-gcc-text-muted">Core Clock</span>
            <span class="text-sm font-mono text-gcc-purple">{formatHz(cpu.clock)}</span>
          </div>
          <div class="flex justify-between">
            <span class="text-xs text-gcc-text-muted">Active Cores</span>
            <span class="text-sm font-mono text-gcc-text">{cpu.cores}</span>
          </div>
        </div>
      </div>

      <div class="gcc-card">
        <h3 class="text-sm font-semibold text-gcc-text-dim mb-3">Core Usage</h3>
        <div class="grid grid-cols-4 gap-2">
          {#each Array(Math.min(cpu.cores || 8, 16)) as _, i}
            <div class="text-center">
              <div class="w-full h-16 bg-gcc-bg rounded-lg relative overflow-hidden">
                <div class="absolute bottom-0 w-full bg-gcc-accent/80 rounded-b transition-all duration-500"
                     style="height: {Math.max(5, Math.random() * 100)}%"></div>
              </div>
              <span class="text-[10px] text-gcc-text-muted mt-1 block">C{i}</span>
            </div>
          {/each}
        </div>
      </div>
    </div>
  {/if}

  {#if activeTab === 'gpu'}
    {#if anyGpu && gpu}
      <div class="grid grid-cols-2 gap-4">
        <div class="gcc-card space-y-4">
          <h3 class="text-sm font-semibold text-gcc-text-dim">GPU Information</h3>
          <div class="space-y-2">
            <div class="flex justify-between">
              <span class="text-xs text-gcc-text-muted">Model</span>
              <span class="text-sm font-mono text-gcc-text">{gpu.name}</span>
            </div>
            <div class="flex justify-between">
              <span class="text-xs text-gcc-text-muted">Type</span>
              <span class="text-sm font-mono text-gcc-text">
                {iGPU ? 'Integrated (read-only)' : 'Dedicated'}
              </span>
            </div>
            <div class="flex justify-between">
              <span class="text-xs text-gcc-text-muted">Temperature</span>
              <span class="text-sm font-mono text-gcc-orange">{gpu.temp}°C</span>
            </div>
            <div class="flex justify-between">
              <span class="text-xs text-gcc-text-muted">Utilization</span>
              <span class="text-sm font-mono text-gcc-accent">{gpu.usage.toFixed(1)}%</span>
            </div>
            <div class="flex justify-between">
              <span class="text-xs text-gcc-text-muted">Core Clock</span>
              <span class="text-sm font-mono text-gcc-purple">{formatHz(gpu.coreClock)}</span>
            </div>
            <div class="flex justify-between">
              <span class="text-xs text-gcc-text-muted">Memory Clock</span>
              <span class="text-sm font-mono text-gcc-purple">
                {gpu.memClock > 0 ? formatHz(gpu.memClock) : 'Shared'}
              </span>
            </div>
            <div class="flex justify-between">
              <span class="text-xs text-gcc-text-muted">VRAM</span>
              <span class="text-sm font-mono text-gcc-text">{gpu.memUsed} MB / {gpu.memTotal} MB</span>
            </div>
            {#if !iGPU}
              <div class="flex justify-between">
                <span class="text-xs text-gcc-text-muted">Power</span>
                <span class="text-sm font-mono text-gcc-text">{formatWatts(gpu.power)} / {formatWatts(gpu.powerLimit)}</span>
              </div>
              <div class="flex justify-between">
                <span class="text-xs text-gcc-text-muted">Fan Speed</span>
                <span class="text-sm font-mono text-gcc-accent">{gpu.fanSpeed}% ({gpu.fanRpm} RPM)</span>
              </div>
            {/if}
          </div>
        </div>

        <div class="gcc-card space-y-4">
          <h3 class="text-sm font-semibold text-gcc-text-dim">Power Breakdown</h3>
          {#if !iGPU}
            <GaugeBar value={gpu.power} max={gpu.powerLimit} label="Power Draw" unit="W" />
            <GaugeBar value={gpu.fanSpeed} max={100} label="Fan Duty" unit="%" />
          {:else}
            <GaugeBar value={gpu.usage} max={100} label="GPU Utilization" unit="%" />
            <p class="text-xs text-gcc-text-muted">Integrated GPU shares system power — no independent controls</p>
          {/if}
          <GaugeBar value={gpu.memUsed} max={gpu.memTotal || 1} label="VRAM Usage" unit=" MB" />
        </div>
      </div>
    {:else}
      <div class="gcc-card text-center py-12">
        <span class="text-3xl block mb-2">🖥️</span>
        <p class="text-gcc-text-muted">No GPU detected. Connect a dGPU or check drivers.</p>
      </div>
    {/if}
  {/if}
</div>
