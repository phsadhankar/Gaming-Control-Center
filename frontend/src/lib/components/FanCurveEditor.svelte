<script lang="ts">
  let {
    points = [] as { temp: number; speed: number }[],
    onPointsChange = (pts: { temp: number; speed: number }[]) => {},
    tempRange = { min: 0, max: 100 },
    speedRange = { min: 0, max: 100 },
    interactive = true,
    sourceLabel = 'CPU Temp'
  } = $props();

  let svgEl: SVGElement;
  let dragging = $state(-1);
  let viewBox = { w: 400, h: 200 };

  const margin = { top: 10, right: 10, bottom: 30, left: 40 };
  const plotW = viewBox.w - margin.left - margin.right;
  const plotH = viewBox.h - margin.top - margin.bottom;

  function tempToX(temp: number): number {
    return margin.left + ((temp - tempRange.min) / (tempRange.max - tempRange.min)) * plotW;
  }

  function speedToY(speed: number): number {
    return margin.top + plotH - ((speed - speedRange.min) / (speedRange.max - speedRange.min)) * plotH;
  }

  function xToTemp(x: number): number {
    return tempRange.min + ((x - margin.left) / plotW) * (tempRange.max - tempRange.min);
  }

  function yToSpeed(y: number): number {
    return speedRange.min + ((margin.top + plotH - y) / plotH) * (speedRange.max - speedRange.min);
  }

  const sortedPoints = $derived([...points].sort((a, b) => a.temp - b.temp));

  const pathD = $derived(
    sortedPoints.length > 1
      ? sortedPoints.map((p, i) => `${i === 0 ? 'M' : 'L'} ${tempToX(p.temp)} ${speedToY(p.speed)}`).join(' ')
      : ''
  );

  const areaD = $derived(
    sortedPoints.length > 1
      ? `${pathD} L ${tempToX(sortedPoints[sortedPoints.length - 1].temp)} ${margin.top + plotH} L ${tempToX(sortedPoints[0].temp)} ${margin.top + plotH} Z`
      : ''
  );

  function getMousePos(e: MouseEvent | TouchEvent): { x: number; y: number } {
    const rect = svgEl.getBoundingClientRect();
    const scaleX = viewBox.w / rect.width;
    const scaleY = viewBox.h / rect.height;
    if ('touches' in e) {
      return {
        x: (e.touches[0].clientX - rect.left) * scaleX,
        y: (e.touches[0].clientY - rect.top) * scaleY
      };
    }
    return {
      x: (e.clientX - rect.left) * scaleX,
      y: (e.clientY - rect.top) * scaleY
    };
  }

  function onPointerDown(e: MouseEvent | TouchEvent, idx: number) {
    if (!interactive) return;
    e.preventDefault();
    dragging = idx;
  }

  function onPointerMove(e: MouseEvent | TouchEvent) {
    if (dragging < 0 || !interactive) return;
    e.preventDefault();
    const pos = getMousePos(e);
    const newTemp = Math.round(xToTemp(pos.x));
    const newSpeed = Math.round(Math.max(speedRange.min, Math.min(speedRange.max, yToSpeed(pos.y))));

    const clampedTemp = Math.max(tempRange.min, Math.min(tempRange.max, newTemp));
    const newPts = [...sortedPoints];
    newPts[dragging] = { temp: clampedTemp, speed: newSpeed };
    onPointsChange(newPts);
  }

  function onPointerUp() {
    dragging = -1;
  }

  function addPoint(e: MouseEvent) {
    if (!interactive) return;
    const pos = getMousePos(e);
    const temp = Math.round(xToTemp(pos.x));
    const speed = Math.round(yToSpeed(pos.y));
    if (temp >= tempRange.min && temp <= tempRange.max && speed >= speedRange.min && speed <= speedRange.max) {
      onPointsChange([...sortedPoints, { temp, speed: Math.max(0, Math.min(100, speed)) }].sort((a, b) => a.temp - b.temp));
    }
  }
</script>

<div class="gcc-card">
  <div class="flex items-center justify-between mb-2">
    <span class="text-xs text-gcc-text-dim uppercase tracking-wider">Fan Curve</span>
    <span class="text-xs text-gcc-text-muted">Source: {sourceLabel}</span>
  </div>
  <svg
    bind:this={svgEl}
    viewBox="0 0 {viewBox.w} {viewBox.h}"
    class="w-full cursor-crosshair select-none"
    role="img"
    aria-label="Fan curve editor"
  >
    <defs>
      <linearGradient id="areaGrad" x1="0" y1="0" x2="0" y2="1">
        <stop offset="0%" stop-color="#00d4ff" stop-opacity="0.3" />
        <stop offset="100%" stop-color="#00d4ff" stop-opacity="0.02" />
      </linearGradient>
    </defs>

    {#each [0, 25, 50, 75, 100] as tick}
      {@const y = margin.top + plotH - (tick / 100) * plotH}
      <line x1={margin.left} y1={y} x2={margin.left + plotW} y2={y}
            stroke="#1e1e30" stroke-width="1" />
      <text x={margin.left - 4} y={y + 4} text-anchor="end"
            class="fill-gcc-text-muted text-[8px]">{tick}%</text>
    {/each}

    {#each [0, 20, 40, 60, 80, 100] as tick}
      {@const x = margin.left + (tick / 100) * plotW}
      <line x1={x} y1={margin.top} x2={x} y2={margin.top + plotH}
            stroke="#1e1e30" stroke-width="1" />
      <text x={x} y={viewBox.h - 4} text-anchor="middle"
            class="fill-gcc-text-muted text-[8px]">{tempRange.min + (tick / 100) * (tempRange.max - tempRange.min)}°</text>
    {/each}

    <line x1={margin.left} y1={margin.top + plotH}
          x2={margin.left + plotW} y2={margin.top + plotH}
          stroke="#2a2a40" stroke-width="2" />

    {#if areaD}
      <path d={areaD} fill="url(#areaGrad)" />
    {/if}

    {#if pathD}
      <path d={pathD} fill="none" stroke="#00d4ff" stroke-width="2.5" stroke-linecap="round"
            stroke-linejoin="round" />
    {/if}

    {#each sortedPoints as point, i}
      <circle
        cx={tempToX(point.temp)}
        cy={speedToY(point.speed)}
        r={dragging === i ? 8 : 6}
        fill={dragging === i ? '#00d4ff' : '#14141f'}
        stroke="#00d4ff"
        stroke-width="2"
        class="transition-all duration-100"
        style="filter: drop-shadow(0 0 {dragging === i ? '6px' : '3px'} rgba(0, 212, 255, 0.5))"
        onpointerdown={(e) => onPointerDown(e, i)}
        role="button"
        tabindex="-1"
        aria-label="Fan curve point {i + 1}"
      />
    {/each}

    <rect x={margin.left} y={margin.top} width={plotW} height={plotH}
          fill="transparent" ondblclick={addPoint} role="presentation" />
  </svg>

  <div class="flex justify-between mt-2 text-[10px] text-gcc-text-muted">
    <span>{sortedPoints.length} control points</span>
    <span>Double-click to add • Drag to move</span>
  </div>
</div>
