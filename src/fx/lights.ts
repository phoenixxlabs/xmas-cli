// lights strung along claude's own horizontal rules

import { A_BOLD, Color, Grid, hex, mix } from '../grid.js'
import type { Scene } from '../scene.js'

export interface LightsConfig {
  enabled: boolean
  // cells between bulbs
  spacing: number
}

const WIRE = hex('#3b5875')
const BULBS = [hex('#ff4d5e'), hex('#46d68c'), hex('#ffd166'), hex('#6cc4ff')]

// brightness goes in a few coarse steps, a few times a second. fading smoothly recolours every
// bulb on every frame and that flood of colour changes is what makes a terminal lag
const steps = (v: number, n: number): number => Math.round(v * n) / n

export function drawLights(g: Grid, scene: Scene, t: number, working: boolean, cfg: LightsConfig): void {
  if (!cfg.enabled) return
  const sp = Math.max(3, Math.floor(cfg.spacing))
  for (const r of scene.rules) {
    for (let x = r.x0; x < r.x1; x++) {
      const i = r.y * g.cols + x
      const rel = x - r.x0
      const phase = rel % sp
      const isBulb = phase === Math.floor(sp / 2) || phase === Math.floor(sp / 2) + 1
      if (!isBulb) {
        g.fg[i] = WIRE
        continue
      }
      const n = Math.floor(rel / sp)
      const level = working
        ? steps(Math.pow(Math.max(0, Math.sin(x * 0.42 - (Math.floor(t * 12) / 12) * 7)), 2), 3)
        : steps(0.5 + 0.5 * Math.sin((Math.floor(t * 4) / 4) * 1.5 + n * 2.3 + r.y * 0.7), 4)
      const color: Color = mix(WIRE, BULBS[n % BULBS.length]!, 0.45 + 0.55 * level)
      if (g.ch[i] === '─') g.ch[i] = '━'
      g.fg[i] = color
      g.at[i] = A_BOLD
    }
  }
}
