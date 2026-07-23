export function tempColor(temp: number, warm = 60, hot = 80): string {
  if (temp >= hot) return '#ef4444';
  if (temp >= warm) return '#f59e0b';
  return '#22c55e';
}

export function tempClass(temp: number, warm = 60, hot = 80): string {
  if (temp >= hot) return 'temp-hot';
  if (temp >= warm) return 'temp-warm';
  return 'temp-cold';
}

export function formatBytes(bytes: number): string {
  if (bytes === 0) return '0 B';
  const units = ['B', 'KB', 'MB', 'GB', 'TB'];
  const i = Math.floor(Math.log(bytes) / Math.log(1024));
  return (bytes / Math.pow(1024, i)).toFixed(1) + ' ' + units[i];
}

export function formatHz(mhz: number): string {
  if (mhz >= 1000) return (mhz / 1000).toFixed(1) + ' GHz';
  return mhz + ' MHz';
}

export function formatWatts(watts: number): string {
  return watts.toFixed(0) + 'W';
}

export function pwmToPercent(pwm: number): number {
  return Math.round((pwm / 255) * 100);
}

export function percentToPwm(percent: number): number {
  return Math.round((percent / 100) * 255);
}

export function clamp(value: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, value));
}
