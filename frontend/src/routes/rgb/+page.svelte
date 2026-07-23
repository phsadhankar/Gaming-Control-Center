<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount, onDestroy } from 'svelte';
  import { sensorData } from '$lib/stores/sensors';

  interface RgbZone {
    index: number;
    name: string;
    led_count: number;
    zone_type: string;
  }

  interface RgbDevice {
    index: number;
    name: string;
    device_type: string;
    description: string;
    location: string;
    modes: string[];
    zones: RgbZone[];
    led_count: number;
  }

  let devices = $state<RgbDevice[]>([]);
  let selectedDevice = $state(0);
  let device = $derived(devices.find(d => d.index === selectedDevice));
  let loading = $state(true);
  let error = $state('');
  let statusMessage = $state('');

  let selectedZone = $state(0);
  let zone = $derived(device?.zones[selectedZone]);

  let activeMode = $state('Static');
  let brightness = $state(80);
  let speed = $state(50);
  let tempReactive = $state(false);
  let tempReactiveColor = $state('#ef4444');
  let tempReactiveThreshold = $state(80);

  let colorR = $state(0);
  let colorG = $state(212);
  let colorB = $state(255);

  let pollInterval: ReturnType<typeof setInterval> | null = null;

  let presetColors = [
    '#ef4444', '#f59e0b', '#22c55e', '#00d4ff', '#3b82f6',
    '#a855f7', '#ec4899', '#ffffff', '#f97316', '#06b6d4',
    '#ff0000', '#00ff00', '#0000ff', '#ff00ff', '#ffff00'
  ];

  function toHex(r: number, g: number, b: number): string {
    return '#' + [r, g, b].map(v => v.toString(16).padStart(2, '0')).join('');
  }

  function updateFromHex(hex: string) {
    colorR = parseInt(hex.slice(1, 3), 16);
    colorG = parseInt(hex.slice(3, 5), 16);
    colorB = parseInt(hex.slice(5, 7), 16);
  }

  async function detectDevices() {
    loading = true;
    error = '';
    try {
      const result = await invoke<RgbDevice[]>('openrgb_list_devices_structured');
      devices = result;
      if (result.length > 0 && selectedDevice === 0) {
        selectedDevice = result[0].index;
        selectedZone = 0;
      }
      if (result.length === 0) {
        error = 'No OpenRGB-compatible devices detected. Is the daemon running?';
      }
    } catch (e: any) {
      error = typeof e === 'string' ? e : e?.message || 'Failed to detect devices';
      devices = [];
    }
    loading = false;
  }

  async function applyColor() {
    if (!device) return;
    const hex = toHex(colorR, colorG, colorB);
    try {
      statusMessage = await invoke<string>('openrgb_set_color', {
        device: String(device.index),
        color: hex,
      });
      setTimeout(() => statusMessage = '', 3000);
    } catch (e: any) {
      statusMessage = 'Error: ' + (typeof e === 'string' ? e : e?.message || 'Unknown');
    }
  }

  async function applyZoneColor() {
    if (!device || !zone) return;
    const hex = toHex(colorR, colorG, colorB);
    try {
      statusMessage = await invoke<string>('openrgb_set_zone_color', {
        device: String(device.index),
        zone: String(zone.index),
        color: hex,
      });
      setTimeout(() => statusMessage = '', 3000);
    } catch (e: any) {
      statusMessage = 'Error: ' + (typeof e === 'string' ? e : e?.message || 'Unknown');
    }
  }

  async function applyMode(mode: string) {
    if (!device) return;
    activeMode = mode;
    try {
      statusMessage = await invoke<string>('openrgb_set_mode', {
        device: String(device.index),
        mode: mode,
      });
      setTimeout(() => statusMessage = '', 3000);
    } catch (e: any) {
      statusMessage = 'Error: ' + (typeof e === 'string' ? e : e?.message || 'Unknown');
    }
  }

  async function applyBrightness() {
    if (!device) return;
    try {
      statusMessage = await invoke<string>('openrgb_set_brightness', {
        device: String(device.index),
        brightness: brightness,
      });
      setTimeout(() => statusMessage = '', 3000);
    } catch (e: any) {
      statusMessage = 'Error: ' + (typeof e === 'string' ? e : e?.message || 'Unknown');
    }
  }

  async function applySpeed() {
    if (!device) return;
    try {
      statusMessage = await invoke<string>('openrgb_set_speed', {
        device: String(device.index),
        speed: speed,
      });
      setTimeout(() => statusMessage = '', 3000);
    } catch (e: any) {
      statusMessage = 'Error: ' + (typeof e === 'string' ? e : e?.message || 'Unknown');
    }
  }

  onMount(() => {
    detectDevices();
  });

  onDestroy(() => {
    if (pollInterval) clearInterval(pollInterval);
  });

  let currentCpuTemp = $derived($sensorData.cpu.temp);
</script>

<svelte:head>
  <title>RGB Lighting - GCC</title>
</svelte:head>

<div class="space-y-6">
  <div class="flex items-center justify-between">
    <div>
      <h1 class="text-2xl font-bold text-gcc-text">RGB Lighting</h1>
      <p class="text-sm text-gcc-text-muted mt-1">Control OpenRGB-compatible devices</p>
    </div>
    <div class="flex gap-2 items-center">
      {#if statusMessage}
        <span class="text-xs text-gcc-accent bg-gcc-accent/10 px-3 py-1.5 rounded-lg border border-gcc-accent/20">
          {statusMessage}
        </span>
      {/if}
      <button class="gcc-btn text-xs" onclick={detectDevices} disabled={loading}>
        {loading ? 'Scanning...' : '🔄 Detect Devices'}
      </button>
    </div>
  </div>

  {#if error}
    <div class="gcc-card border-gcc-orange/30 bg-gcc-orange/5">
      <div class="flex items-center gap-2">
        <span class="text-gcc-orange">⚠️</span>
        <span class="text-sm text-gcc-orange">{error}</span>
      </div>
    </div>
  {/if}

  {#if devices.length > 0}
    <div class="grid grid-cols-{Math.min(devices.length, 4)} gap-4">
      {#each devices as dev}
        <button
          class="gcc-card text-left transition-all duration-200 {selectedDevice === dev.index ? 'border-gcc-accent shadow-gcc-active' : ''}"
          onclick={() => { selectedDevice = dev.index; selectedZone = 0; }}
        >
          <div class="flex items-center justify-between mb-2">
            <span class="text-lg">{dev.device_type === 'Motherboard' ? '🔧' : dev.device_type === 'DRAM' ? '💾' : '💡'}</span>
            <span class="w-2 h-2 rounded-full bg-gcc-green"></span>
          </div>
          <p class="text-sm font-medium text-gcc-text truncate">{dev.name}</p>
          <p class="text-xs text-gcc-text-muted">{dev.device_type} • {dev.led_count} LEDs</p>
          <div class="mt-1 text-[10px] text-gcc-text-muted">{dev.zones.length} zones</div>
        </button>
      {/each}
    </div>

    {#if device}
      {#if device.zones.length > 0}
        <div class="gcc-card">
          <h2 class="text-sm font-semibold text-gcc-text-dim mb-3 uppercase tracking-wider">Zones</h2>
          <div class="flex gap-2 flex-wrap">
            {#each device.zones as z}
              <button
                class="px-3 py-2 rounded-lg text-xs font-medium transition-all duration-200 border
                       {selectedZone === z.index
                         ? 'bg-gcc-accent/10 border-gcc-accent text-gcc-accent'
                         : 'bg-gcc-bg border-gcc-border text-gcc-text-dim hover:border-gcc-accent/30'}"
                onclick={() => selectedZone = z.index}
              >
                {z.name}
                <span class="text-gcc-text-muted ml-1">({z.led_count} LEDs)</span>
              </button>
            {/each}
          </div>
          {#if zone}
            <p class="text-[10px] text-gcc-text-muted mt-2">
              Type: {zone.zone_type} • {zone.led_count} addressable LEDs
            </p>
          {/if}
        </div>
      {/if}

      <div class="grid grid-cols-2 gap-6">
        <div class="space-y-4">
          <div class="gcc-card">
            <h2 class="text-sm font-semibold text-gcc-text-dim mb-3 uppercase tracking-wider">Mode</h2>
            <div class="grid grid-cols-4 gap-2">
              {#each device.modes as mode}
                <button
                  class="px-3 py-2 rounded-lg text-xs font-medium transition-all duration-200 border
                         {activeMode === mode
                           ? 'bg-gcc-accent/10 border-gcc-accent text-gcc-accent'
                           : 'bg-gcc-bg border-gcc-border text-gcc-text-dim hover:border-gcc-accent/30'}"
                  onclick={() => applyMode(mode)}
                >
                  {mode}
                </button>
              {/each}
            </div>
          </div>

          <div class="gcc-card">
            <h2 class="text-sm font-semibold text-gcc-text-dim mb-3 uppercase tracking-wider">Color</h2>
            <div class="grid grid-cols-5 gap-2 mb-4">
              {#each presetColors as color}
                <button
                  class="w-full aspect-square rounded-lg border-2 transition-all duration-150 hover:scale-110"
                  style="background: {color}; border-color: {toHex(colorR, colorG, colorB) === color ? '#fff' : 'transparent'}"
                  aria-label="Select color {color}"
                  onclick={() => updateFromHex(color)}
                ></button>
              {/each}
            </div>

            <div class="space-y-3">
              <div class="flex items-center gap-3">
                <span class="text-xs text-gcc-text-muted w-12">Hex:</span>
                <input
                  type="text"
                  value={toHex(colorR, colorG, colorB)}
                  class="gcc-input flex-1 font-mono text-xs"
                  readonly
                />
                <div class="w-8 h-8 rounded-lg border border-gcc-border"
                     style="background: {toHex(colorR, colorG, colorB)}"></div>
              </div>

              <div class="flex items-center gap-3">
                <span class="text-xs text-gcc-text-muted w-12">R:</span>
                <input type="range" min="0" max="255" bind:value={colorR} class="gcc-slider flex-1" />
                <span class="w-8 text-right font-mono text-xs text-gcc-red">{colorR}</span>
              </div>
              <div class="flex items-center gap-3">
                <span class="text-xs text-gcc-text-muted w-12">G:</span>
                <input type="range" min="0" max="255" bind:value={colorG} class="gcc-slider flex-1" />
                <span class="w-8 text-right font-mono text-xs text-gcc-green">{colorG}</span>
              </div>
              <div class="flex items-center gap-3">
                <span class="text-xs text-gcc-text-muted w-12">B:</span>
                <input type="range" min="0" max="255" bind:value={colorB} class="gcc-slider flex-1" />
                <span class="w-8 text-right font-mono text-xs text-gcc-blue">{colorB}</span>
              </div>
            </div>

            <div class="flex gap-2 mt-4">
              <button class="gcc-btn-accent flex-1" onclick={applyColor}>
                Apply to All LEDs
              </button>
              {#if zone && device.zones.length > 1}
                <button class="gcc-btn flex-1" onclick={applyZoneColor}>
                  Apply to {zone.name}
                </button>
              {/if}
            </div>
          </div>
        </div>

        <div class="space-y-4">
          <div class="gcc-card">
            <h2 class="text-sm font-semibold text-gcc-text-dim mb-3 uppercase tracking-wider">Brightness & Speed</h2>
            <div class="space-y-4">
              <div>
                <div class="flex justify-between mb-1">
                  <span class="text-xs text-gcc-text-dim">Brightness</span>
                  <span class="text-xs font-mono text-gcc-accent">{brightness}%</span>
                </div>
                <input type="range" min="0" max="100" bind:value={brightness} class="gcc-slider" />
              </div>
              <button class="gcc-btn text-xs w-full" onclick={applyBrightness}>Apply Brightness</button>
              <div>
                <div class="flex justify-between mb-1">
                  <span class="text-xs text-gcc-text-dim">Speed</span>
                  <span class="text-xs font-mono text-gcc-accent">{speed}%</span>
                </div>
                <input type="range" min="0" max="100" bind:value={speed} class="gcc-slider" />
              </div>
              <button class="gcc-btn text-xs w-full" onclick={applySpeed}>Apply Speed</button>
            </div>
          </div>

          <div class="gcc-card">
            <h2 class="text-sm font-semibold text-gcc-text-dim mb-3 uppercase tracking-wider">Temperature Reactive</h2>
            <div class="flex items-center justify-between mb-3">
              <span class="text-sm text-gcc-text">Link to CPU temperature</span>
              <button
                class="relative w-10 h-5 rounded-full transition-colors duration-200 {tempReactive ? 'bg-gcc-accent' : 'bg-gcc-bg border border-gcc-border'}"
                onclick={() => tempReactive = !tempReactive}
              >
                <span class="absolute top-0.5 left-0.5 w-4 h-4 rounded-full bg-white transition-transform duration-200
                             {tempReactive ? 'translate-x-5' : ''}"></span>
              </button>
            </div>
            {#if tempReactive}
              <div class="space-y-3 bg-gcc-bg rounded-lg p-3">
                <p class="text-xs text-gcc-text-muted">
                  LEDs change color based on CPU temperature.
                  Current temp: <span class="font-mono text-gcc-accent">{currentCpuTemp.toFixed(0)}°C</span>
                </p>
                <div class="flex items-center gap-3">
                  <span class="text-xs text-gcc-text-dim">Alert color:</span>
                  <input type="color" bind:value={tempReactiveColor} class="w-8 h-8 rounded cursor-pointer bg-transparent" />
                  <span class="text-xs font-mono">{tempReactiveColor}</span>
                </div>
                <div class="flex items-center gap-3">
                  <span class="text-xs text-gcc-text-dim">Threshold:</span>
                  <span class="text-xs font-mono text-gcc-orange">{tempReactiveThreshold}°C</span>
                </div>
                <input type="range" min="50" max="95" bind:value={tempReactiveThreshold} class="gcc-slider" />
              </div>
            {/if}
          </div>

          <div class="gcc-card">
            <h2 class="text-sm font-semibold text-gcc-text-dim mb-3 uppercase tracking-wider">Zone Mapping</h2>
            <p class="text-xs text-gcc-text-muted mb-3">
              Map LED zones to system metrics for live hardware monitoring on your devices.
            </p>
            <div class="space-y-2">
              {#each device.zones as z, i}
                <div class="flex items-center gap-3">
                  <span class="text-xs text-gcc-text-dim w-24 truncate">{z.name}:</span>
                  <select class="gcc-input flex-1 text-xs">
                    <option value="static">Static Color</option>
                    <option value="cpu_temp">CPU Temperature</option>
                    <option value="gpu_temp">GPU Temperature</option>
                    <option value="gpu_usage">GPU Usage</option>
                    <option value="fan_speed">Fan Speed</option>
                  </select>
                </div>
              {/each}
            </div>
          </div>
        </div>
      </div>
    {/if}
  {:else if !loading && !error}
    <div class="gcc-card text-center py-12">
      <span class="text-3xl block mb-2">💡</span>
      <p class="text-gcc-text-muted mb-2">No RGB devices found</p>
      <p class="text-xs text-gcc-text-muted">
        Ensure OpenRGB daemon is running: <code class="text-gcc-accent">systemctl --user start openrgb</code>
      </p>
    </div>
  {/if}
</div>
