<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';

  interface SetupStatus {
    hwmon_group: boolean;
    video_group: boolean;
    openrgb_installed: boolean;
    lact_installed: boolean;
    nvidia_smi_installed: boolean;
    sensors_installed: boolean;
    mangohud_installed: boolean;
    openrgb_daemon_running: boolean;
    lact_daemon_running: boolean;
  }

  let status = $state<SetupStatus | null>(null);
  let installing = $state<Record<string, boolean>>({});
  let messages = $state<Record<string, string>>({});
  let loading = $state(true);

  interface Tool {
    id: string;
    name: string;
    package: string;
    installed: keyof SetupStatus;
    daemon?: keyof SetupStatus;
    daemonLabel?: string;
    icon: string;
    description: string;
  }

  const tools: Tool[] = [
    {
      id: 'sensors', name: 'lm_sensors', package: 'lm_sensors',
      installed: 'sensors_installed', icon: '🌡️',
      description: 'Hardware temperature and voltage monitoring',
    },
    {
      id: 'openrgb', name: 'OpenRGB', package: 'openrgb',
      installed: 'openrgb_installed', daemon: 'openrgb_daemon_running',
      daemonLabel: 'OpenRGB Server', icon: '💡',
      description: 'RGB lighting control for all devices',
    },
    {
      id: 'lact', name: 'LACT', package: 'lact',
      installed: 'lact_installed', daemon: 'lact_daemon_running',
      daemonLabel: 'LACT Daemon', icon: '🔧',
      description: 'AMD GPU control and monitoring daemon',
    },
    {
      id: 'mangohud', name: 'MangoHud', package: 'mangohud',
      installed: 'mangohud_installed', icon: '🎮',
      description: 'In-game overlay for FPS and hardware stats',
    },
  ];

  async function refreshStatus() {
    loading = true;
    try {
      status = await invoke<SetupStatus>('check_system_setup');
    } catch (e) {
      console.error('Failed to check setup:', e);
    }
    loading = false;
  }

  async function installTool(tool: Tool) {
    installing[tool.id] = true;
    messages[tool.id] = '';
    try {
      const result = await invoke<string>('install_package', { package: tool.package });
      messages[tool.id] = 'Installed successfully';
      await refreshStatus();
    } catch (e: any) {
      messages[tool.id] = typeof e === 'string' ? e : e?.message || 'Install failed';
    }
    installing[tool.id] = false;
  }

  function clearMessage(toolId: string) {
    setTimeout(() => { messages[toolId] = ''; }, 4000);
  }

  onMount(refreshStatus);
</script>

<svelte:head>
  <title>Setup - GCC</title>
</svelte:head>

<div class="space-y-6">
  <div class="flex items-center justify-between">
    <div>
      <h1 class="text-2xl font-bold text-gcc-text">System Setup</h1>
      <p class="text-sm text-gcc-text-muted mt-1">Install and manage system dependencies</p>
    </div>
    <button class="gcc-btn" onclick={refreshStatus} disabled={loading}>
      {loading ? 'Checking...' : 'Refresh'}
    </button>
  </div>

  <div class="gcc-card">
    <h2 class="text-sm font-semibold text-gcc-text-dim mb-4 uppercase tracking-wider">System Groups</h2>
    <div class="grid grid-cols-3 gap-3">
      <div class="flex items-center gap-3 p-3 rounded-lg bg-gcc-bg">
        <span class="text-lg {status?.hwmon_group ? 'text-gcc-green' : 'text-gcc-red'}">
          {status?.hwmon_group ? '✓' : '✗'}
        </span>
        <div>
          <p class="text-xs font-medium text-gcc-text">hwmon</p>
          <p class="text-[10px] text-gcc-text-muted">Fan control access</p>
        </div>
      </div>
      <div class="flex items-center gap-3 p-3 rounded-lg bg-gcc-bg">
        <span class="text-lg {status?.video_group ? 'text-gcc-green' : 'text-gcc-red'}">
          {status?.video_group ? '✓' : '✗'}
        </span>
        <div>
          <p class="text-xs font-medium text-gcc-text">video</p>
          <p class="text-[10px] text-gcc-text-muted">GPU device access</p>
        </div>
      </div>
      <div class="flex items-center gap-3 p-3 rounded-lg bg-gcc-bg">
        <span class="text-lg text-gcc-green">✓</span>
        <div>
          <p class="text-xs font-medium text-gcc-text">i2c</p>
          <p class="text-[10px] text-gcc-text-muted">I2C bus access</p>
        </div>
      </div>
    </div>
    {#if status && (!status.hwmon_group || !status.video_group)}
      <p class="text-[10px] text-gcc-orange mt-3">
        Missing groups may limit hardware access. Run the setup script or add your user manually.
      </p>
    {/if}
  </div>

  <div class="gcc-card">
    <h2 class="text-sm font-semibold text-gcc-text-dim mb-4 uppercase tracking-wider">Tools</h2>
    <div class="space-y-3">
      {#each tools as tool}
        {@const isInstalled = status ? status[tool.installed] : null}
        {@const daemonRunning = tool.daemon && status ? status[tool.daemon] : null}
        <div class="flex items-center gap-4 p-4 rounded-lg bg-gcc-bg border border-gcc-border/50">
          <span class="text-2xl">{tool.icon}</span>
          <div class="flex-1 min-w-0">
            <div class="flex items-center gap-2">
              <p class="text-sm font-medium text-gcc-text">{tool.name}</p>
              {#if isInstalled === null}
                <span class="text-[10px] text-gcc-text-muted">checking...</span>
              {:else if isInstalled}
                <span class="text-[10px] text-gcc-green bg-gcc-green/10 px-1.5 py-0.5 rounded">Installed</span>
              {:else}
                <span class="text-[10px] text-gcc-red bg-gcc-red/10 px-1.5 py-0.5 rounded">Not Installed</span>
              {/if}
            </div>
            <p class="text-[10px] text-gcc-text-muted mt-0.5">{tool.description}</p>
            {#if tool.daemon && isInstalled}
              <p class="text-[10px] mt-1 {daemonRunning ? 'text-gcc-green' : 'text-gcc-text-muted'}">
                {tool.daemonLabel}: {daemonRunning ? 'Running' : 'Stopped'}
              </p>
            {/if}
          </div>
          <div class="flex gap-2 flex-shrink-0">
            {#if isInstalled === false}
              <button
                class="gcc-btn-accent text-xs"
                onclick={() => { installTool(tool); clearMessage(tool.id); }}
                disabled={installing[tool.id]}
              >
                {installing[tool.id] ? 'Installing...' : 'Install'}
              </button>
            {/if}
          </div>
        </div>
        {#if messages[tool.id]}
          <p class="text-[10px] text-gcc-accent px-4 -mt-1">{messages[tool.id]}</p>
        {/if}
      {/each}
    </div>
  </div>
</div>
