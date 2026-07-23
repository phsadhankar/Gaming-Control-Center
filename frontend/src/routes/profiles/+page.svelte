<script lang="ts">
  import { activeProfile, profilePresets, isIgpu } from '$lib/stores/sensors';

  let customProfiles = $state([
    { id: 'gaming-night', name: 'Gaming Night', icon: '🌙', desc: 'Balanced with subtle RGB', active: false },
    { id: 'streaming', name: 'Streaming Setup', icon: '📡', desc: 'Max GPU, quiet fans', active: false },
  ]);

  let showNewModal = $state(false);
  let newProfileName = $state('');
  let iGPU = $derived($isIgpu);

  function selectPreset(id: string) {
    $activeProfile = id;
  }

  function getProfileConfig(id: string) {
    return profilePresets[id as keyof typeof profilePresets];
  }

  function getProfileDesc(id: string): string {
    const base = getProfileConfig(id)?.description || '';
    if (iGPU && (id === 'performance' || id === 'maximum')) {
      return base + ' (dGPU features unavailable)';
    }
    return base;
  }
</script>

<svelte:head>
  <title>Profiles - GCC</title>
</svelte:head>

<div class="space-y-6">
  <div class="flex items-center justify-between">
    <div>
      <h1 class="text-2xl font-bold text-gcc-text">Profiles</h1>
      <p class="text-sm text-gcc-text-muted mt-1">Save and apply complete system configurations</p>
    </div>
    <button class="gcc-btn-accent" onclick={() => showNewModal = true}>+ New Profile</button>
  </div>

  <div>
    <h2 class="text-sm font-semibold text-gcc-text-dim mb-3 uppercase tracking-wider">Presets</h2>
    <div class="grid grid-cols-4 gap-4">
      {#each Object.entries(profilePresets) as [id, preset]}
        {@const config = getProfileConfig(id)}
        <button
          class="gcc-card text-left transition-all duration-200
                 {$activeProfile === id ? 'border-gcc-accent shadow-gcc-active bg-gcc-accent/5' : ''}"
          onclick={() => selectPreset(id)}
        >
          <div class="flex items-center justify-between mb-2">
            <span class="text-3xl">{preset.icon}</span>
            {#if $activeProfile === id}
              <span class="px-2 py-0.5 rounded-full text-[10px] font-bold bg-gcc-accent/20 text-gcc-accent border border-gcc-accent/30">
                ACTIVE
              </span>
            {/if}
          </div>
          <h3 class="text-base font-semibold text-gcc-text mb-1">{preset.label}</h3>
          <p class="text-xs text-gcc-text-muted mb-3">{getProfileDesc(id)}</p>

          <div class="space-y-1.5 text-[11px]">
            <div class="flex justify-between">
              <span class="text-gcc-text-muted">Fans</span>
              <span class="text-gcc-text capitalize">{preset.fanMode}</span>
            </div>
            <div class="flex justify-between">
              <span class="text-gcc-text-muted">GPU</span>
              <span class="text-gcc-text capitalize">{preset.gpuPerfLevel}</span>
            </div>
            <div class="flex justify-between">
              <span class="text-gcc-text-muted">RGB</span>
              <span class="text-gcc-text">{preset.rgbEnabled ? preset.rgbMode : 'Off'}</span>
            </div>
            <div class="flex justify-between">
              <span class="text-gcc-text-muted">MangoHud</span>
              <span class="text-gcc-text">{preset.mangohudEnabled ? 'On' : 'Off'}</span>
            </div>
          </div>

          {#if $activeProfile === id}
            <div class="mt-3 flex gap-2">
              <button class="gcc-btn text-xs flex-1" onclick={(e) => e.stopPropagation()}>Export</button>
              <button class="gcc-btn text-xs flex-1" onclick={(e) => e.stopPropagation()}>Edit</button>
            </div>
          {/if}
        </button>
      {/each}
    </div>
  </div>

  <div>
    <h2 class="text-sm font-semibold text-gcc-text-dim mb-3 uppercase tracking-wider">Custom Profiles</h2>
    <div class="grid grid-cols-4 gap-4">
      {#each customProfiles as profile}
        <div
          class="gcc-card text-left transition-all duration-200 cursor-pointer {profile.active ? 'border-gcc-purple shadow-gcc-purple bg-gcc-purple/5' : ''}"
        >
          <div class="flex items-center justify-between mb-2">
            <span class="text-3xl">{profile.icon}</span>
            <div class="flex gap-1">
              <button class="p-1 rounded hover:bg-gcc-card-hover text-gcc-text-muted hover:text-gcc-text"
                      title="Edit">
                ✏️
              </button>
              <button class="p-1 rounded hover:bg-gcc-card-hover text-gcc-text-muted hover:text-gcc-red"
                      title="Delete">
                🗑️
              </button>
            </div>
          </div>
          <h3 class="text-base font-semibold text-gcc-text mb-1">{profile.name}</h3>
          <p class="text-xs text-gcc-text-muted">{profile.desc}</p>

          <div class="mt-3 flex gap-2">
            <button class="gcc-btn-accent text-xs flex-1">Apply</button>
          </div>
        </div>
      {/each}

      <button
        class="gcc-card border-dashed flex flex-col items-center justify-center gap-2 text-gcc-text-muted
               hover:text-gcc-accent hover:border-gcc-accent/30 transition-all min-h-[200px]"
        onclick={() => showNewModal = true}
      >
        <span class="text-3xl">+</span>
        <span class="text-sm">Create Profile</span>
      </button>
    </div>
  </div>

  <div class="gcc-card">
    <h2 class="text-sm font-semibold text-gcc-text-dim mb-3 uppercase tracking-wider">Profile Contents</h2>
    <p class="text-xs text-gcc-text-muted mb-4">Each profile saves the following system state:</p>
    <div class="grid grid-cols-4 gap-3">
      <div class="bg-gcc-bg rounded-lg p-3 text-center">
        <span class="text-xl block mb-1">💨</span>
        <span class="text-xs text-gcc-text-dim">Fan Curves</span>
        <span class="block text-[10px] text-gcc-text-muted">Per-channel curves</span>
      </div>
      <div class="bg-gcc-bg rounded-lg p-3 text-center">
        <span class="text-xl block mb-1">🖥️</span>
        <span class="text-xs text-gcc-text-dim">GPU Settings</span>
        <span class="block text-[10px] text-gcc-text-muted">OC, power, perf level</span>
      </div>
      <div class="bg-gcc-bg rounded-lg p-3 text-center">
        <span class="text-xl block mb-1">💡</span>
        <span class="text-xs text-gcc-text-dim">RGB Lighting</span>
        <span class="block text-[10px] text-gcc-text-muted">Colors, modes, reactive</span>
      </div>
      <div class="bg-gcc-bg rounded-lg p-3 text-center">
        <span class="text-xl block mb-1">🎮</span>
        <span class="text-xs text-gcc-text-dim">MangoHud</span>
        <span class="block text-[10px] text-gcc-text-muted">Overlay config</span>
      </div>
    </div>
  </div>

  {#if showNewModal}
    <div class="fixed inset-0 bg-black/60 flex items-center justify-center z-50"
         onclick={() => showNewModal = false} role="dialog">
        <div class="gcc-card w-96" onclick={(e) => e.stopPropagation()}>
        <h2 class="text-lg font-semibold text-gcc-text mb-4">New Profile</h2>
        <input type="text" bind:value={newProfileName} placeholder="Profile name..."
               class="gcc-input w-full mb-4" />
        <div class="flex gap-2">
          <button class="gcc-btn flex-1" onclick={() => showNewModal = false}>Cancel</button>
          <button class="gcc-btn-accent flex-1"
                  onclick={() => {
                    customProfiles = [...customProfiles, {
                      id: newProfileName.toLowerCase().replace(/\s+/g, '-'),
                      name: newProfileName,
                      icon: '📋',
                      desc: 'Custom profile',
                      active: false
                    }];
                    showNewModal = false;
                    newProfileName = '';
                  }}>Create</button>
        </div>
      </div>
    </div>
  {/if}
</div>
