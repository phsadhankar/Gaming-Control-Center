import { writable, derived } from 'svelte/store';

export interface GpuInfo {
  vendor: 'amd' | 'nvidia' | 'intel' | 'unknown';
  name: string;
  cardPath: string;
  hwmonPath: string;
  pciId: string;
  driver: string;
}

export interface SensorData {
  cpu: {
    temp: number;
    usage: number;
    clock: number;
    cores: number;
  };
  gpu: GpuInfo & {
    temp: number;
    usage: number;
    fanSpeed: number;
    fanRpm: number;
    power: number;
    powerLimit: number;
    coreClock: number;
    memClock: number;
    memUsed: number;
    memTotal: number;
  } | null;
  gpuVendor: string;
  gpuName: string;
  ram: {
    used: number;
    total: number;
    percentage: number;
  };
  fans: Array<{
    name: string;
    hwmonPath: string;
    channel: number;
    rpm: number;
    pwm: number;
    enable: number;
  }>;
  network: {
    rxSpeed: number;
    txSpeed: number;
  };
}

export const sensorData = writable<SensorData>({
  cpu: { temp: 0, usage: 0, clock: 0, cores: 0 },
  gpu: null,
  gpuVendor: 'None',
  gpuName: 'No GPU detected',
  ram: { used: 0, total: 0, percentage: 0 },
  fans: [],
  network: { rxSpeed: 0, txSpeed: 0 }
});

export const cpuTemp = derived(sensorData, ($d) => $d.cpu.temp);
export const gpuTemp = derived(sensorData, ($d) => $d.gpu?.temp ?? 0);
export const gpuUsage = derived(sensorData, ($d) => $d.gpu?.usage ?? 0);
export const gpuVendor = derived(sensorData, ($d) => $d.gpuVendor);
export const gpuName = derived(sensorData, ($d) => $d.gpuName);
export const hasGpu = derived(sensorData, ($d) => $d.gpu !== null);
export const isIgpu = derived(sensorData, ($d) => $d.gpuVendor === 'Intel');
export const isDgpu = derived(sensorData, ($d) => $d.gpuVendor === 'AMD' || $d.gpuVendor === 'NVIDIA');

export const activeProfile = writable<string>('balanced');

export const profilePresets = {
  eco: {
    label: 'Eco',
    icon: '🌿',
    description: 'Silent operation, reduced power',
    fanMode: 'silent' as const,
    gpuPerfLevel: 'low' as const,
    rgbEnabled: false,
    rgbMode: 'static' as const,
    rgbColor: '#22c55e',
    mangohudEnabled: false
  },
  balanced: {
    label: 'Balanced',
    icon: '⚖️',
    description: 'Default balanced performance',
    fanMode: 'auto' as const,
    gpuPerfLevel: 'auto' as const,
    rgbEnabled: true,
    rgbMode: 'static' as const,
    rgbColor: '#00d4ff',
    mangohudEnabled: true
  },
  performance: {
    label: 'Performance',
    icon: '🔥',
    description: 'Aggressive cooling and clocks',
    fanMode: 'aggressive' as const,
    gpuPerfLevel: 'high' as const,
    rgbEnabled: true,
    rgbMode: 'breathing' as const,
    rgbColor: '#f59e0b',
    mangohudEnabled: true
  },
  maximum: {
    label: 'Maximum',
    icon: '⚡',
    description: 'Full power, max fans',
    fanMode: 'max' as const,
    gpuPerfLevel: 'high' as const,
    rgbEnabled: true,
    rgbMode: 'rainbow' as const,
    rgbColor: '#a855f7',
    mangohudEnabled: true
  }
};
