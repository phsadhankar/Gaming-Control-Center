<script lang="ts">
  import TempGauge from '$lib/components/TempGauge.svelte';
  import GaugeBar from '$lib/components/GaugeBar.svelte';
  import { sensorData, hasGpu, isIgpu, isDgpu } from '$lib/stores/sensors';
  import { formatHz, formatWatts } from '$lib/utils/format';

  let gpu = $derived($sensorData.gpu);
  let iGPU = $derived($isIgpu);
  let dGPU = $derived($isDgpu);
  let anyGpu = $derived($hasGpu);

  let coreOffset = $state(0);
  let memOffset = $state(0);
  let powerLimit = $state(200);
  let voltageOffset = $state(0);
  let perfLevel = $state('auto');

  let perfLevels = ['auto', 'low', 'high', 'manual'];
</script>

<svelte:head>
  <title>GPU Control - GCC</title>
</svelte:head>

<div class="space-y-6">
  <div class="flex items-center justify-between">
    <div>
      <h1 class="text-2xl font-bold text-gcc-text">GPU Control</h1>
      <p class="text-sm text-gcc-text-muted mt-1">
        {#if anyGpu}
          {$sensorData.gpuName}
          {#if iGPU}
            <span class="px-2 py-0.5 ml-2 rounded-full text-[10px] font-medium bg-gcc-accent/10 text-gcc-accent border border-gcc-accent/20">Integrated</span>
          {/if}
        {:else}
          No GPU detected — connect a dGPU or check drivers
        {/if}
      </p>
    </div>
    {#if anyGpu}
      <div class="gcc-card px-3 py-1.5 flex items-center gap-2 text-xs">
        <span class="w-2 h-2 rounded-full bg-gcc-green"></span>
        {$sensorData.gpuVendor} GPU Active
      </div>
    {/if}
  </div>

  {#if anyGpu && gpu}
    <div class="grid grid-cols-4 gap-4">
      <TempGauge value={gpu.temp} max={100} label="GPU Temp" />
      {#if dGPU}
        <div class="gcc-card flex flex-col items-center gap-2">
          <span class="text-xs text-gcc-text-dim uppercase tracking-wider">Fan Speed</span>
          <div class="text-3xl font-mono font-bold text-gcc-accent">{gpu.fanSpeed}%</div>
          <span class="text-xs text-gcc-text-muted">{gpu.fanRpm} RPM</span>
          <div class="w-full h-1.5 bg-gcc-bg rounded-full overflow-hidden mt-2">
            <div class="h-full bg-gcc-accent rounded-full transition-all duration-500"
                 style="width: {gpu.fanSpeed}%"></div>
          </div>
        </div>
      {:else}
        <div class="gcc-card flex flex-col items-center justify-center gap-1">
          <span class="text-xs text-gcc-text-dim uppercase tracking-wider">Fan Speed</span>
          <span class="text-2xl font-mono font-bold text-gcc-text-muted">N/A</span>
          <span class="text-xs text-gcc-text-muted">iGPU — no fan</span>
        </div>
      {/if}
      <div class="gcc-card flex flex-col items-center justify-center gap-1">
        <span class="text-xs text-gcc-text-dim uppercase tracking-wider">Core Clock</span>
        <span class="text-2xl font-mono font-bold text-gcc-purple">{formatHz(gpu.coreClock)}</span>
      </div>
      <div class="gcc-card flex flex-col items-center justify-center gap-1">
        <span class="text-xs text-gcc-text-dim uppercase tracking-wider">Memory Clock</span>
        <span class="text-2xl font-mono font-bold text-gcc-purple">
          {gpu.memClock > 0 ? formatHz(gpu.memClock) : 'Shared'}
        </span>
      </div>
    </div>

    <div class="grid grid-cols-3 gap-4">
      <GaugeBar value={gpu.usage} max={100} label="GPU Usage" unit="%" />
      <GaugeBar value={gpu.memUsed} max={gpu.memTotal || 1} label="VRAM" unit=" MB" />
      {#if dGPU}
        <GaugeBar value={gpu.power} max={gpu.powerLimit || 250} label="Power Draw" unit="W" />
      {:else}
        <GaugeBar value={0} max={1} label="Power" unit="" disabled />
      {/if}
    </div>

    {#if iGPU}
      <div class="gcc-card border-gcc-accent/20 bg-gcc-accent/5">
        <div class="flex items-center gap-2 mb-2">
          <span class="text-gcc-accent">ℹ️</span>
          <span class="text-sm font-semibold text-gcc-accent">Integrated GPU — Read-Only Mode</span>
        </div>
        <p class="text-xs text-gcc-text-muted leading-relaxed">
          Intel integrated graphics operate within shared system memory and power.
          Fan control, overclocking, and power limits are managed by the CPU and motherboard.
          To boost GPU performance, plug in a dedicated GPU (AMD/NVIDIA) for full control.
        </p>
      </div>
    {/if}

    {#if dGPU}
      <div class="gcc-card">
        <h2 class="text-sm font-semibold text-gcc-text-dim mb-4 uppercase tracking-wider">Performance Level</h2>
        <div class="grid grid-cols-4 gap-2">
          {#each perfLevels as level}
            <button
              class="px-4 py-3 rounded-lg text-sm font-medium transition-all duration-200 border
                     {perfLevel === level
                       ? 'bg-gcc-accent/10 border-gcc-accent text-gcc-accent'
                       : 'bg-gcc-bg border-gcc-border text-gcc-text-dim hover:border-gcc-accent/30 hover:text-gcc-text'}"
              onclick={() => perfLevel = level}
            >
              {level.charAt(0).toUpperCase() + level.slice(1)}
            </button>
          {/each}
        </div>
        <p class="text-xs text-gcc-text-muted mt-2">
          {#if perfLevel === 'auto'}Driver-managed power states
          {:else if perfLevel === 'low'}Reduced clocks for battery saving
          {:else if perfLevel === 'high'}Maximum performance, higher power draw
          {:else}Manual control via overclocking settings
          {/if}
        </p>
      </div>

      <div class="gcc-card">
        <h2 class="text-sm font-semibold text-gcc-text-dim mb-4 uppercase tracking-wider">Overclocking</h2>
        <div class="grid grid-cols-2 gap-6">
          <div class="space-y-4">
            <div>
              <div class="flex justify-between mb-1">
                <span class="text-xs text-gcc-text-dim">Core Clock Offset</span>
                <span class="text-xs font-mono text-gcc-accent">{coreOffset >= 0 ? '+' : ''}{coreOffset} MHz</span>
              </div>
              <input type="range" min="-200" max="300" step="10" bind:value={coreOffset}
                     class="gcc-slider" />
            </div>

            <div>
              <div class="flex justify-between mb-1">
                <span class="text-xs text-gcc-text-dim">Memory Clock Offset</span>
                <span class="text-xs font-mono text-gcc-accent">{memOffset >= 0 ? '+' : ''}{memOffset} MHz</span>
              </div>
              <input type="range" min="-500" max="1500" step="25" bind:value={memOffset}
                     class="gcc-slider" />
            </div>

            <div>
              <div class="flex justify-between mb-1">
                <span class="text-xs text-gcc-text-dim">Power Limit</span>
                <span class="text-xs font-mono text-gcc-accent">{powerLimit}W</span>
              </div>
              <input type="range" min="100" max="300" step="5" bind:value={powerLimit}
                     class="gcc-slider" />
            </div>
          </div>

          <div class="space-y-4">
            <div>
              <div class="flex justify-between mb-1">
                <span class="text-xs text-gcc-text-dim">Voltage Offset</span>
                <span class="text-xs font-mono text-gcc-accent">{voltageOffset >= 0 ? '+' : ''}{voltageOffset} mV</span>
              </div>
              <input type="range" min="-100" max="100" step="5" bind:value={voltageOffset}
                     class="gcc-slider" />
            </div>

            <div class="bg-gcc-bg rounded-lg p-3 mt-4">
              <div class="flex items-center gap-2 mb-2">
                <span class="text-gcc-orange">⚠️</span>
                <span class="text-xs font-semibold text-gcc-orange">Warning</span>
              </div>
              <p class="text-xs text-gcc-text-muted leading-relaxed">
                Overclocking may cause system instability. Changes are applied immediately.
                The watchdog will force safe settings if temperatures exceed critical limits.
              </p>
            </div>

            <div class="flex gap-2">
              <button class="gcc-btn-accent flex-1">Apply Settings</button>
              <button class="gcc-btn flex-1">Reset to Default</button>
            </div>
          </div>
        </div>
      </div>
    {/if}
  {:else}
    <div class="gcc-card text-center py-16">
      <span class="text-4xl block mb-3">🖥️</span>
      <p class="text-lg text-gcc-text-muted mb-2">No GPU Detected</p>
      <p class="text-xs text-gcc-text-muted max-w-md mx-auto leading-relaxed">
        Your system is currently running on CPU-integrated graphics only.
        Connect a dedicated GPU (AMD or NVIDIA) via PCIe for full GPU control,
        overclocking, fan management, and RGB lighting.
      </p>
      <div class="mt-4 gcc-card inline-block">
        <p class="text-xs text-gcc-text-dim">
          Detected: Intel UHD Graphics (integrated) &bull; <span class="text-gcc-accent">Plug in a dGPU for full control</span>
        </p>
      </div>
    </div>
  {/if}
</div>
