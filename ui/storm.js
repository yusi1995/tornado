// A highway that runs to a tornado. `reach` says how far down it comes: 1 stands on the ground.
const C = { top: '#1b2a31', mid: '#3c565a', low: '#82978a', clear: '#e9dca8', cloud: '#1f2f36', land: '#24353a', night: '#121c20', road: '#2a383d', line: '#ffd230' }
const canvas = document.getElementById('storm')
const g = canvas.getContext('2d')
const calm = matchMedia('(prefers-reduced-motion: reduce)')

let seed = 11
const chance = () => (seed = seed * 48271 % 2147483647) / 2147483647
const make = (n, f) => Array.from({ length: n }, f)
const some = (n, lean) => make(n, () => ({ at: chance() ** lean, turn: chance() * 7, pace: .75 + chance() / 2, wide: .7 + chance() * .45, size: .7 + chance() * .7 }))
const body = some(1100, .75).sort((a, b) => b.at - a.at)
const grit = some(1000, .9)
const wall = some(150, 1)

const smears = Object.fromEntries(['cloud', 'mid', 'low', 'clear'].map(name => {
  const c = Object.assign(document.createElement('canvas'), { width: 64, height: 64 })
  const s = c.getContext('2d')
  const fade = s.createRadialGradient(32, 32, 0, 32, 32, 32)
  ;[[0, 'ff'], [.35, 'b8'], [.7, '33'], [1, '00']].forEach(([at, alpha]) => fade.addColorStop(at, C[name] + alpha))
  s.fillStyle = fade
  s.fillRect(0, 0, 64, 64)
  return [name, c]
}))
function puff(name, x, y, w, h, alpha) {
  g.globalAlpha = alpha
  g.drawImage(smears[name], x - w, y - h, w * 2, h * 2)
}
function blend(stops, x0, y0, x1, y1) {
  const fade = g.createLinearGradient(x0, y0, x1, y1)
  stops.forEach(([at, colour]) => fade.addColorStop(at, colour))
  return fade
}

let want = .45, reach = .3, lean = 0, pull = 0, awake = true, last = 0
addEventListener('pointermove', e => { pull = (e.clientX / innerWidth - .7) * .9 }, { passive: true })

function paint(time) {
  const w = canvas.width, h = canvas.height
  const ground = h * .79, foot = w * .7, top = h * .13, size = Math.min(w * .25, h * .47)
  g.globalAlpha = 1
  g.fillStyle = blend([[0, C.top], [.5, C.mid], [.86, C.low], [1, C.clear]], 0, 0, 0, ground)
  g.fillRect(0, 0, w, h)
  puff('clear', foot, ground, w * .5, h * .2, .9)

  for (const p of wall) {
    const a = p.turn + time * .05 * p.pace, lit = Math.sin(a) > .35
    puff(lit ? 'mid' : 'cloud', foot + Math.cos(a) * w * .52 * (.25 + p.at * 1.5), top * (.2 + .75 * p.wide) + Math.sin(a) * h * .045 - p.at * h * .045, w * .13 * p.size, h * .085 * p.size, lit ? .35 : .62)
  }
  puff('cloud', foot, top * .75, size * 1.55, h * .13, .95)
  const beat = time % 11
  if (beat < .5) {
    g.globalCompositeOperation = 'screen'
    puff('clear', foot - w * .13, top * .9, w * .3, h * .19, Math.max(0, Math.sin(beat * 25)) * (1 - beat * 2) * .8)
    g.globalCompositeOperation = 'source-over'
  }
  // Rain on the near side, for the words to stand on.
  g.globalAlpha = 1
  g.fillStyle = blend([[0, C.top], [.45, C.top + 'd2'], [1, C.top + '00']], 0, 0, w * .62, h * .1)
  g.fillRect(0, 0, w, ground)
  g.fillStyle = blend([[0, C.land], [1, C.night]], 0, ground, 0, h)
  g.fillRect(0, ground, w, h - ground)

  const along = (depth, side) => {
    const near = depth ** 2.1
    return [foot + (w * .1 - foot) * near + side * (w * .19 * near + 1.2), ground + (h * 1.02 - ground) * near]
  }
  const strip = (a, b, l, r, colour, alpha = 1) => {
    g.globalAlpha = alpha
    g.fillStyle = colour
    g.beginPath()
    for (const [d, s] of [[a, l], [a, r], [b, r], [b, l]]) g.lineTo(...along(d, s))
    g.fill()
  }
  strip(0, 1, -1, 1, C.road)
  strip(.05, 1, -.9, -.875, C.low, .55)
  strip(.05, 1, .875, .9, C.low, .55)
  for (let i = 0; i < 13; i++) {
    const at = (i + time * .35 % 1) / 13
    strip(at, Math.min(1, at + .04), -.045, .045, C.line)
  }
  g.strokeStyle = C.night
  g.globalAlpha = .9
  let before
  for (let i = 2; i < 11; i++) {
    const depth = 1.12 * .72 ** i, [x, y] = along(depth, 1.45), tall = h * .62 * depth ** 2.1 + 3
    g.lineWidth = Math.max(1, tall * .022)
    g.beginPath()
    g.moveTo(x, y); g.lineTo(x, y - tall)
    g.moveTo(x - tall * .11, y - tall * .93); g.lineTo(x + tall * .11, y - tall * .93)
    g.stroke()
    if (before) {
      const [bx, by, bt] = before
      g.lineWidth = Math.max(.7, tall * .008)
      g.beginPath()
      for (const s of [-.1, .1]) {
        g.moveTo(bx + s * bt, by - bt * .93)
        g.quadraticCurveTo((bx + s * bt + x + s * tall) / 2, (by - bt * .93 + y - tall * .93) / 2 + tall * .16, x + s * tall, y - tall * .93)
      }
      g.stroke()
    }
    before = [x, y, tall]
  }

  const low = ground + h * .012 - (1 - reach) * (ground - top) * .85
  const round = at => size * (.045 + .13 * at + .72 * at ** 3.2) * (.6 + .4 * reach)
  const axis = at => foot + Math.sin(time * .42 + at * 2.9) * size * .13 * (1 - at * .7) + lean * size * (1 - at) ** 1.4
  const level = at => low - at * (low - top * .72)
  for (const p of body) {
    const r = round(p.at), a = p.turn + time * p.pace * (.8 + 2.6 * (1 - p.at))
    const light = Math.cos(a - .5) + Math.sin(p.turn * 7 + p.at * 9) * .22
    const wide = (r * .34 + 6) * p.size
    puff(light > .62 ? 'low' : light > .05 ? 'mid' : 'cloud', axis(p.at) + Math.cos(a) * r * .72 * p.wide, level(p.at) + Math.sin(a) * r * .2, wide, wide * (.75 + .5 * (1 - p.at)), light > .62 ? .42 : .5)
  }
  const inks = [[C.night, .3, .0018], [C.clear, .2, .0014], [C.line, .85, .0024]].map(ink => [ink, new Path2D()])
  for (const p of grit) {
    const a = p.turn + time * p.pace * (1.3 + 3.4 * (1 - p.at)), r = round(p.at) * (.86 + p.wide * .22)
    const which = Math.sin(a) < -.1 ? 0 : p.size > 1.37 ? 2 : 1, x = axis(p.at), y = level(p.at), path = inks[which][1]
    path.moveTo(x + Math.cos(a) * r, y + Math.sin(a) * r * .24)
    path.ellipse(x, y, r, r * .24, 0, a, a + (which === 2 ? .16 : .1 + p.size * .3))
  }
  for (const [[colour, alpha, wide], path] of inks) {
    g.strokeStyle = colour
    g.globalAlpha = alpha
    g.lineWidth = Math.max(.8, h * wide)
    g.stroke(path)
  }
  for (const p of wall.slice(0, 46)) {
    const a = p.turn + time * .16
    puff(p.at > .6 ? 'mid' : 'cloud', foot + Math.cos(a) * size * .95 * p.at, top * .72 + Math.sin(a) * h * .03, size * .34 * p.size, h * .055 * p.size, .55)
  }
  const down = Math.max(0, (reach - .86) / .14)
  if (down) for (const p of body.slice(0, 130)) {
    const life = (p.at * 7 + time * .16 * p.pace) % 1, s = h * .036 * p.size * (.5 + life)
    puff(p.turn > 3 ? 'low' : 'mid', axis(0) + Math.cos(p.turn + time * 1.6) * size * (.07 + life * .5 * p.wide), ground - life * h * .085 * p.wide, s, s * .55, .5 * (1 - life) * down)
  }
  g.globalAlpha = 1
}

function beat(now) {
  requestAnimationFrame(beat)
  if (!awake || document.hidden || now - last < 31) return
  last = now
  reach += (want - reach) * .03
  lean += (pull - lean) * .04
  paint(now / 1000 + 40)
}
function fit() {
  const scale = Math.min(devicePixelRatio, 1.5)
  canvas.width = innerWidth * scale
  canvas.height = innerHeight * scale
  paint(last / 1000 + 40)
}
addEventListener('resize', fit)
fit()
if (!calm.matches) requestAnimationFrame(beat)

/** How far it reaches, and whether it may move (not while a game wants the card). */
export function storm(to, moves) {
  want = to
  awake = moves && !calm.matches
  if (!awake) { reach = to; paint(last / 1000 + 40) }
}
