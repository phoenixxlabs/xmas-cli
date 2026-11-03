import { describe, expect, it } from 'vitest'
import { Grid } from '../src/grid.js'
import { Watermark } from '../src/fx/watermark.js'

function logo(g: Grid): void {
  for (let y = 4; y < 14; y++) g.text(30, y, '⣿⣿⣿⣷⣶⣿⣿⣿⣿⣿⣿⣿⣿⣿')
}

describe('watermark', () => {
  it('keeps the logo after the agent wipes it and paints it behind other things', () => {
    const w = new Watermark()
    const shown = new Grid(100, 20)
    logo(shown)
    w.capture(shown)
    expect(w.captured).toBe(true)

    const later = new Grid(100, 20)
    later.text(32, 6, 'hello')
    w.draw(later)
    expect(later.rowText(6, 32, 37)).toBe('hello')
    expect(later.rowText(8, 30, 44)).toBe('⣿⣿⣿⣷⣶⣿⣿⣿⣿⣿⣿⣿⣿⣿')
    expect(later.rowText(2).trim()).toBe('')
  })

  it('follows a centred logo when the window is resized', () => {
    const w = new Watermark()
    const shown = new Grid(100, 20)
    for (let y = 4; y < 14; y++) shown.text(43, y, '⣿⣿⣿⣷⣶⣿⣿⣿⣿⣿⣿⣿⣿⣿')
    w.capture(shown)

    const wide = new Grid(60, 20)
    w.draw(wide)
    expect(wide.rowText(8, 23, 37)).toBe('⣿⣿⣿⣷⣶⣿⣿⣿⣿⣿⣿⣿⣿⣿')

    // a reflowed copy at the new width must not replace the good one
    const squashed = new Grid(60, 20)
    for (let y = 4; y < 14; y++) squashed.text(0, y, '⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿')
    w.capture(squashed)
    const again = new Grid(60, 20)
    w.draw(again)
    expect(again.rowText(8, 23, 37)).toBe('⣿⣿⣿⣷⣶⣿⣿⣿⣿⣿⣿⣿⣿⣿')
  })

  it('draws nothing when the logo no longer fits', () => {
    const w = new Watermark()
    const shown = new Grid(100, 20)
    logo(shown)
    w.capture(shown)
    const small = new Grid(10, 20)
    w.draw(small)
    expect(small.rowText(8).trim()).toBe('')
    const short = new Grid(100, 8)
    w.draw(short)
    expect(short.rowText(5).trim()).toBe('')
  })

  it('keeps a logo that started in the middle in the middle when the height changes', () => {
    const w = new Watermark()
    const shown = new Grid(100, 20)
    for (let y = 5; y < 15; y++) shown.text(43, y, '⣿⣿⣿⣷⣶⣿⣿⣿⣿⣿⣿⣿⣿⣿')
    w.capture(shown)
    const tall = new Grid(100, 40)
    w.draw(tall)
    expect(tall.rowText(15, 43, 57)).toBe('⣿⣿⣿⣷⣶⣿⣿⣿⣿⣿⣿⣿⣿⣿')
    expect(tall.rowText(14).trim()).toBe('')
    const squat = new Grid(100, 12)
    w.draw(squat)
    expect(squat.rowText(1, 43, 57)).toBe('⣿⣿⣿⣷⣶⣿⣿⣿⣿⣿⣿⣿⣿⣿')
  })

  it('ignores ordinary screens', () => {
    const w = new Watermark()
    const g = new Grid(100, 20)
    g.text(0, 0, 'just some text, no art here')
    w.capture(g)
    expect(w.captured).toBe(false)
  })
})
