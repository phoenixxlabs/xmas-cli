// codex draws a big braille logo on startup and then wipes it. we keep a copy and put it back,
// dim, behind everything for the rest of the session. it's drawn last and only into blank cells,
// so codex's own text, the snow and the sleigh all end up in front of it

import { Color, Grid, hex } from '../grid.js'

const DIM: Color = hex('#22364c')
const MIN_ROWS = 6
const MIN_DOTS = 10

const isBraille = (c: string): boolean => c >= '⠁' && c <= '⣿'

export class Watermark {
  private art: {
    x: number
    y: number
    lines: string[]
    dots: number
    cols: number
    centered: boolean
    middle: boolean
  } | null = null

  get captured(): boolean {
    return this.art !== null
  }

  // spots the logo as codex drew it and keeps the fullest copy
  capture(g: Grid): void {
    let start = -1
    for (let y = 0; y <= g.rows; y++) {
      const text = y < g.rows ? g.rowText(y) : ''
      let dots = 0
      for (const c of text) if (isBraille(c)) dots++
      if (dots >= MIN_DOTS) {
        if (start < 0) start = y
        continue
      }
      if (start >= 0 && y - start >= MIN_ROWS) this.keep(g, start, y)
      start = -1
    }
  }

  private keep(g: Grid, y0: number, y1: number): void {
    let x0 = g.cols
    let x1 = 0
    for (let y = y0; y < y1; y++) {
      for (let x = 0; x < g.cols; x++) {
        if (isBraille(g.ch[y * g.cols + x]!)) {
          x0 = Math.min(x0, x)
          x1 = Math.max(x1, x + 1)
        }
      }
    }
    const lines: string[] = []
    for (let y = y0; y < y1; y++) {
      let line = ''
      for (let x = x0; x < x1; x++) {
        const c = g.ch[y * g.cols + x]!
        line += isBraille(c) ? c : ' '
      }
      lines.push(line)
    }
    const dots = lines.join('').replace(/[^⠁-⣿]/g, '').length
    // a copy taken at another width is reflowed and can't be trusted over the one we have
    if (this.art && this.art.cols !== g.cols) return
    if (!this.art || dots > this.art.dots) {
      const centered = Math.abs(x0 - (g.cols - x1)) <= 2
      const middle = Math.abs(y0 - (g.rows - y1)) <= 2
      this.art = { x: x0, y: y0, lines, dots, cols: g.cols, centered, middle }
    }
  }

  reset(): void {
    this.art = null
  }

  draw(g: Grid): void {
    const a = this.art
    if (!a) return
    const w = a.lines[0]?.length ?? 0
    const h = a.lines.length
    // too big for the window now, drawing part of it would just look broken
    if (w > g.cols || h > g.rows) return
    // stays in the middle if it started there, otherwise it only moves as far as it has to
    const left = a.centered ? Math.floor((g.cols - w) / 2) : Math.min(a.x, g.cols - w)
    const top = a.middle ? Math.floor((g.rows - h) / 2) : Math.min(a.y, g.rows - h)
    a.lines.forEach((line, r) => {
      const y = top + r
      for (let c = 0; c < line.length; c++) {
        const x = left + c
        if (x >= g.cols || line[c] === ' ') continue
        const i = y * g.cols + x
        if (g.isBlank(i)) {
          g.ch[i] = line[c]!
          g.fg[i] = DIM
          g.at[i] = 0
        }
      }
    })
  }
}
