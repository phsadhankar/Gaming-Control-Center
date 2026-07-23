<script lang="ts">
  import { page } from '$app/stores';
  import { gpuVendor, gpuName, hasGpu } from '$lib/stores/sensors';

  const navItems = [
    { path: '/dashboard', label: 'Dashboard', icon: '📊' },
    { path: '/gpu', label: 'GPU Control', icon: '🖥️' },
    { path: '/fans', label: 'Fan Control', icon: '💨' },
    { path: '/rgb', label: 'RGB Lighting', icon: '💡' },
    { path: '/performance', label: 'Performance', icon: '⚡' },
    { path: '/mangohud', label: 'MangoHud', icon: '🎮' },
    { path: '/profiles', label: 'Profiles', icon: '📋' },
    { path: '/setup', label: 'Setup', icon: '🔧' },
  ];

  let collapsed = $state(false);
</script>

<aside class="flex flex-col h-full border-r border-gcc-border bg-gcc-card/50 backdrop-blur-sm"
       class:w-16={collapsed} class:w-56={!collapsed}>
  <div class="flex items-center gap-3 px-4 py-4 border-b border-gcc-border">
    <span class="text-xl">🎮</span>
    {#if !collapsed}
      <h1 class="text-lg font-bold text-gcc-accent tracking-tight">GCC</h1>
    {/if}
    <button
      class="ml-auto text-gcc-text-muted hover:text-gcc-text transition-colors"
      onclick={() => collapsed = !collapsed}
    >
      {collapsed ? '→' : '←'}
    </button>
  </div>

  <nav class="flex-1 py-2 overflow-y-auto">
    {#each navItems as item}
      <a
        href={item.path}
        class="flex items-center gap-3 px-4 py-2.5 mx-2 rounded-lg text-sm transition-all duration-150
               {$page.url.pathname.startsWith(item.path)
                 ? 'bg-gcc-accent/10 text-gcc-accent border border-gcc-accent/20'
                 : 'text-gcc-text-dim hover:text-gcc-text hover:bg-gcc-card-hover border border-transparent'}"
        title={collapsed ? item.label : ''}
      >
        <span class="text-lg flex-shrink-0">{item.icon}</span>
        {#if !collapsed}
          <span>{item.label}</span>
        {/if}
      </a>
    {/each}
  </nav>

  <div class="border-t border-gfc-border p-3">
    {#if !collapsed}
      <div class="gcc-card text-xs">
        <div class="flex items-center gap-2 mb-1">
          <span class="text-gcc-accent">●</span>
          {#if $hasGpu}
            <span class="text-gcc-text-dim truncate">{$gpuName}</span>
          {:else}
            <span class="text-gcc-text-dim">No GPU detected</span>
          {/if}
        </div>
        <p class="text-gcc-text-muted">
          {#if $hasGpu}
            {$gpuVendor} GPU
          {:else}
            Run setup to configure
          {/if}
        </p>
      </div>
    {:else}
      <div class="flex justify-center">
        <span class="text-gcc-text-muted text-xs">{$hasGpu ? '●' : '○'}</span>
      </div>
    {/if}
  </div>
</aside>
