<script lang="ts">
  import '../app.css';
  import Sidebar from '$lib/components/Sidebar.svelte';
  import { onMount, onDestroy } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { sensorData, type SensorData } from '$lib/stores/sensors';

  let { children } = $props();
  let ready = $state(false);
  let pollInterval: ReturnType<typeof setInterval> | null = null;

  async function pollSensors() {
    try {
      const raw: any = await invoke('get_system_sensors');
      const gpus: any[] = await invoke('get_detected_gpus');
      const gpu = gpus.length > 0 ? gpus[0] : null;

      const mapped: SensorData = {
        cpu: {
          temp: raw.cpu_temp,
          usage: raw.cpu_usage,
          clock: raw.cpu_clock,
          cores: raw.cpu_cores,
        },
        gpu: gpu ? {
          vendor: gpu.vendor === 'intel' ? 'intel' : gpu.vendor === 'amd' ? 'amd' : gpu.vendor === 'nvidia' ? 'nvidia' : 'unknown',
          name: raw.gpu_name || gpu.name || 'Unknown GPU',
          cardPath: gpu.card_path || '',
          hwmonPath: gpu.hwmon_path || '',
          pciId: gpu.pci_id || '',
          driver: gpu.driver || '',
          temp: raw.gpu_temp,
          usage: raw.gpu_usage,
          fanSpeed: raw.gpu_fan_speed,
          fanRpm: raw.gpu_fan_rpm,
          power: raw.gpu_power,
          powerLimit: raw.gpu_power_limit,
          coreClock: raw.gpu_core_clock,
          memClock: raw.gpu_mem_clock,
          memUsed: raw.gpu_mem_used,
          memTotal: raw.gpu_mem_total,
        } : null,
        gpuVendor: raw.gpu_vendor || 'None',
        gpuName: raw.gpu_name || 'No GPU detected',
        ram: {
          used: raw.ram_used,
          total: raw.ram_total,
          percentage: raw.ram_percentage,
        },
        fans: (raw.fans || []).map((f: any) => ({
          name: f.name,
          hwmonPath: f.hwmon_path,
          channel: f.channel,
          rpm: f.rpm,
          pwm: f.pwm,
          enable: f.enable,
        })),
        network: { rxSpeed: 0, txSpeed: 0 },
      };

      sensorData.set(mapped);
    } catch (e) {
      console.warn('Sensor poll failed:', e);
    }
  }

  onMount(() => {
    ready = true;
    pollSensors();
    pollInterval = setInterval(pollSensors, 1000);
  });

  onDestroy(() => {
    if (pollInterval) clearInterval(pollInterval);
  });
</script>

{#if ready}
  <div class="flex h-screen w-screen overflow-hidden bg-gcc-bg">
    <Sidebar />
    <main class="flex-1 overflow-y-auto p-6">
      {@render children()}
    </main>
  </div>
{/if}
