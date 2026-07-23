<script lang="ts">
  import { redirect } from '@sveltejs/kit';
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';

  onMount(() => {
    goto('/dashboard');
  });
</script>

<div class="flex items-center justify-center h-full">
  <p class="text-gcc-text-muted">Redirecting to dashboard...</p>
</div>
