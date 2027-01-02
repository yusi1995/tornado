import { groups, quick } from './options.js'
import { storm } from './storm.js'
import { language, pick, speak, t } from './words.js'

const $ = (what, from = document) => from.querySelector(what)
const safe = text => String(text ?? '').replace(/[&<>"']/g, c => `&#${c.charCodeAt()};`)
const gb = bytes => bytes < 2 ** 30 ? Math.ceil(bytes / 2 ** 20) + ' MB' : (bytes / 2 ** 30).toLocaleString(language(), { maximumFractionDigits: bytes < 2 ** 33 ? 1 : 0 }) + ' GB'
const date = seconds => new Date(seconds * 1000).toLocaleString(language(), { day: 'numeric', month: 'long', hour: '2-digit', minute: '2-digit' })

// ---- Calls of the program: an answer comes back by its number.
const waiting = new Map()
let calls = 0
const ask = (what, with_ = {}) => new Promise((good, bad) => {
  waiting.set(++calls, [good, bad])
  window.ipc.postMessage(JSON.stringify({ id: calls, what, with: with_ }))
})
window.tornado = {
  answered(id, went, value) {
    const [good, bad] = waiting.get(id)
    waiting.delete(id)
    went ? good(value) : bad(new Error(value))
  },
  hears(name, value) {
    if (name === 'update') return say(t('updating', Math.round(100 * value.done / value.total)))
    if (name === 'all') all = value
    if (name === 'game') {
      const other = all.game.phase !== value.phase
      all.game = value
      if (!other && here === 'play') return home()
      if (!other) return
    }
    show()
  },
}

// ---- What there is, and where the player is.
let all, saves, log = '', here = 'play', group = 'picture', undo = null
const places = { play, settings, mods, saves: savesPage, pc, about }
const runs = () => ['fetching', 'starting', 'preparing', 'loading', 'playing'].includes(all.game.phase)

let quiet
function say(text, action) {
  const box = $('#says')
  box.innerHTML = `<span>${safe(text)}</span>${action ? `<button data-do="${action}">${t('back')}</button>` : ''}`
  box.hidden = false
  clearTimeout(quiet)
  quiet = setTimeout(() => { box.hidden = true }, action ? 8000 : 4500)
}
const wrong = why => why.message === 'runtime' ? sure(t('runtime'), t('runtimeWhy'), t('runtimeYes')).then(yes => yes && ask('open', { which: 'runtime' })) : say(why.message === 'runs' ? t('runsNow') : t('error', why.message))

function sure(title, why, yes, no = t('no')) {
  const box = $('#asks')
  box.innerHTML = `<form method="dialog"><h2>${safe(title)}</h2><p>${safe(why)}</p><div><button value="no" class="plain">${safe(no)}</button><button value="yes" class="main">${safe(yes)}</button></div></form>`
  box.returnValue = ''
  box.showModal()
  return new Promise(done => box.addEventListener('close', () => done(box.returnValue === 'yes'), { once: true }))
}

function menu() {
  $('.places').innerHTML = Object.keys(places).map(p => `<button data-place="${p}"${p === here ? ' aria-current="page"' : ''}>${t(p)}${p === 'about' && all.newer ? `<b class="new">${t('new')}</b>` : ''}</button>`).join('')
  const at = $('.places [aria-current]')
  $('.needle').style.translate = `0 ${at.offsetTop + at.offsetHeight / 2 - 2}px`
}

function show() {
  document.body.dataset.place = here
  menu()
  // (What has the focus keeps it: every part that can has a name of its own.)
  const held = document.activeElement?.dataset?.id, page = $('#page'), down = page.scrollTop
  page.innerHTML = places[here]()
  page.scrollTop = down
  if (held) $(`[data-id="${CSS.escape(held)}"]`)?.focus()
  const { phase, done, total } = all.game
  const ready = all.engine && !all.problem
  storm(['preparing', 'fetching'].includes(phase) ? .3 + .7 * (total ? done / total : 0) : ready ? 1 : .45, here === 'play' && !['loading', 'playing'].includes(phase))
}
function go(place) {
  here = place
  $('#page').scrollTop = 0
  show()
  if (place === 'saves') ask('saves').then(s => { saves = s; here === 'saves' && show() }, wrong)
  if (place === 'mods') ask('all').then(new_ => { all = new_; here === 'mods' && show() }, wrong)
  if (place === 'pc') ask('log').then(l => { log = l; here === 'pc' && show() }, wrong)
}

// ---- The pages.
const value = option => {
  const now = option.own ? all.config[option.own] : all.settings[option.key]
  // (A card without DLSS draws with FSR then.)
  return option.key === 'upscaler' && !all.system.nvidia && (!now || now === 'dlss' || now === 'default') ? 'fsr' : now
}
/** What this PC can choose. */
const offered = group => group.options.filter(o => all.system.nvidia || !o.nvidia).map(o => o.key === 'upscaler' && !all.system.nvidia ? { ...o, values: o.values.filter(([id]) => id !== 'dlss') } : o)
const offeredOf = key => groups.flatMap(offered).find(o => o.key === key)
const ready = values => values.upscaler === 'dlss' && !all.system.nvidia ? { ...values, upscaler: 'fsr' } : values
const named = (key, v = value(find(key))) => {
  const found = find(key).values.find(([id]) => id === v)
  return found ? pick(found.slice(1)) : v && v !== 'default' ? v : t('default')
}
const find = key => groups.flatMap(g => g.options).find(o => o.key === key)

function heading() {
  const { phase, done, total, fps, seconds, why } = all.game
  const clock = [seconds / 3600, seconds / 60 % 60, seconds % 60].map(n => String(Math.floor(n)).padStart(2, '0')).join(':')
  if (!all.engine) return [t('noEngine'), t('noEngineWhy')]
  if (phase === 'fetching') return [t('fetching'), t('fetchingWhy'), total ? done / total : 0]
  if (phase === 'starting') return [t('starting'), '']
  if (phase === 'preparing') return [t('preparing'), t('preparingWhy'), total ? done / total : 0]
  if (phase === 'loading') return [t('loading'), clock]
  if (phase === 'playing') return [t('playing'), `${clock}   ${Math.round(fps)} ${t('fps')}`]
  if (phase === 'failed') return [t('failed'), why]
  if (all.problem) return [t('setUp'), t(all.problem === 'none' ? 'setUpWhy' : 'wrongFolder')]
  return [t('ready'), `${all.system.card.replace(/NVIDIA GeForce |AMD /, '')}, ${gb(all.system.card_memory)}`]
}
const phase_ = () => all.game.phase
function button() {
  if (!all.engine) return ''
  if (phase_() === 'fetching') return ''
  if (runs()) return `<button class="go" data-id="go" data-do="stop">${t('stop')}</button>`
  if (all.problem) return `<button class="go" data-id="go" data-do="pick">${t('pick')}</button>`
  return `<button class="go" data-id="go" data-do="play">${t('play')}</button>` + (all.game.phase === 'failed' ? `${all.game.mods ? `<button class="plain" data-id="bare" data-do="bare">${t('bare')}</button>` : ''}<button class="plain" data-place="pc">${t('seeLog')}</button>` : '')
}
function play() {
  const [title, under, part] = heading()
  const hours = Math.floor(all.config.played / 3600), minutes = Math.floor(all.config.played / 60) % 60
  const facts = [
    [t('picture'), value(find('upscaler')) === 'off' ? named('upscaler') : `${named('upscaler')}, ${named('upscaler_mode')}`],
    [t('screen'), named('resolution')],
    [t('memory'), gb(all.system.card_memory)],
    [t('played'), hours ? `${hours} ${t('hours')} ${minutes} ${t('minutes')}` : `${minutes} ${t('minutes')}`],
  ]
  return `<section class="home"><div class="words">
    <h1>${safe(title)}</h1><p id="under">${safe(under)}</p>
    ${part === undefined ? '' : `<div class="part" role="progressbar" aria-valuenow="${Math.round(part * 100)}"><b>${Math.round(part * 100)}%</b><i style="--part:${part}"></i></div>`}
    <div class="row">${button()}</div></div>
    <dl class="facts">${facts.map(([a, b]) => `<div><dt>${a}</dt><dd>${safe(b)}</dd></div>`).join('')}</dl></section>`
}
/** Only what ticks on Play. */
function home() {
  const [, under, part] = heading()
  if ((part === undefined) !== !$('.part')) return show()
  $('#under').textContent = under
  if (part === undefined) return
  $('.part b').textContent = Math.round(part * 100) + '%'
  $('.part i').style.setProperty('--part', part)
  $('.part').ariaValueNow = Math.round(part * 100)
  storm(.3 + .7 * part, true)
}

function settings() {
  const shown = groups.find(g => g.id === group)
  return `<h1>${t('settings')}</h1>${runs() ? `<p class="note">${t('later')}</p>` : ''}
    <div class="quick"><span>${t('quick')}</span>${quick.map(([name, values], i) => `<button data-id="q${i}" data-quick="${i}" aria-pressed="${Object.entries(ready(values)).every(([k, v]) => value(find(k)) === v)}">${t(name)}</button>`).join('')}</div>
    <div class="tabs" role="tablist">${groups.map(g => `<button role="tab" data-id="g${g.id}" data-group="${g.id}" aria-selected="${g.id === group}">${pick(g.name)}</button>`).join('')}</div>
    ${offered(shown).map(row).join('')}`
}
function row(option) {
  const now = value(option), at = option.values.findIndex(([id]) => id === now)
  const control = option.values.length <= 5
    ? `<div class="few" role="radiogroup" aria-label="${safe(pick(option.name))}">${option.values.map(([, ...name], i) => `<button role="radio" data-id="${option.key}${i}" data-key="${option.key}" data-to="${i}" aria-checked="${i === at}">${safe(pick(name))}</button>`).join('')}</div>`
    : `<div class="many"><button data-id="${option.key}<" data-key="${option.key}" data-to="${at - 1}" ${at <= 0 ? 'disabled' : ''} aria-label="−">‹</button>
       <select data-id="${option.key}" data-key="${option.key}" aria-label="${safe(pick(option.name))}">${at < 0 ? `<option selected>${safe(named(option.key))}</option>` : ''}${option.values.map(([, ...name], i) => `<option value="${i}"${i === at ? ' selected' : ''}>${safe(pick(name))}</option>`).join('')}</select>
       <button data-id="${option.key}>" data-key="${option.key}" data-to="${at + 1}" ${at === option.values.length - 1 ? 'disabled' : ''} aria-label="+">›</button></div>`
  return `<div class="option"><div><h3>${pick(option.name)}</h3><p>${pick(option.about)}${at < 0 && option.values.length <= 5 ? ` <em>${safe(named(option.key))}.</em>` : ''}</p></div>${control}</div>`
}
async function set(values) {
  const before = {}, own = {}, file = {}
  for (const [key, v] of Object.entries(values)) {
    const option = find(key)
    before[key] = value(option) ?? ''
    option.own ? own[option.own] = v : file[key] = v
  }
  if (Object.keys(file).length) all = await ask('set', file)
  if (Object.keys(own).length) all = await ask('configure', own)
  show()
  return before
}

function mods() {
  const how = m => {
    const name = m.file.replace(/\.[^.]+$/, '')
    return !m.on ? '' : all.game.refused.includes(name) ? ` <em class="bad">${t('refused')}</em>` : all.game.loaded.includes(name) ? ` <em>${t('loaded')}</em>` : ''
  }
  return `<h1>${t('mods')}</h1>${runs() ? `<p class="note">${t('modsLater')}</p>` : ''}
    ${all.mods.map(m => `<div class="option"><div><h3>${m.known ? t('mod_' + m.known) : safe(m.file)}</h3><p>${m.known ? t('about_' + m.known) : t('about_other')}${how(m)}</p></div>
      <div class="few" role="radiogroup" aria-label="${safe(m.file)}">${[true, false].map(v => `<button role="radio" data-id="m${safe(m.file)}${v}" data-mod="${safe(m.file)}" data-on="${v}" aria-checked="${m.on === v}">${t(v ? 'on' : 'off')}</button>`).join('')}</div></div>`).join('') || `<p>${t('noMods')}</p>`}
    <div class="option"><div><h3>${t('addMod')}</h3><p>${t('addModWhy')}</p></div><button class="plain" data-open="mods">${t('openFolder')}</button></div>`
}

function savesPage() {
  if (!saves) return `<h1>${t('saves')}</h1>`
  return `<h1>${t('saves')}</h1><div class="option"><div><h3>${t('yourSaves')}</h3><p>${saves.size ? `${t('slots', saves.count)}, ${gb(saves.size)}. ${t('last', date(saves.when))}.` : t('none')}</p></div>
    <div class="row"><button class="plain" data-open="saves">${t('openFolder')}</button><button class="main" data-id="keep" data-do="keep" ${saves.size ? '' : 'disabled'}>${t('makeCopy')}</button></div></div>
    <h2>${t('copies')}</h2>${saves.copies.length ? saves.copies.map((c, i) => `<div class="option"><div><h3>${date(c.when)}</h3><p>${t('why_' + c.why)}, ${gb(c.size)}</p></div><button class="plain" data-id="c${i}" data-back="${i}">${t('goBack')}</button></div>`).join('') : `<p>${t('noCopies')}</p>`}`
}

function pc() {
  const s = all.system, low = 2 ** 30
  const rows = [
    [t('card'), `${s.card}, ${gb(s.card_memory)}`, !s.nvidia ? t(/AMD|Radeon/.test(s.card) ? 'amdCard' : 'badCard') : s.card_memory < 7.5 * low ? t('lowCard') : ''],
    [t('driver'), s.driver, ''], [t('processor'), s.processor, ''],
    [t('ram'), gb(s.memory), s.memory < 24 * low ? t('lowRam') : ''],
    [t('windows'), s.windows, s.windows && s.windows < 26100 ? t('tooOld') : ''],
    [t('disk'), gb(s.disk_free), s.disk_free < 30 * low ? t('lowDisk') : ''],
  ]
  return `<h1>${t('pc')}</h1><dl class="table">${rows.map(([a, b, c]) => `<div class="${c ? 'mind' : ''}"><dt>${a}</dt><dd>${safe(b)}${c ? `<p>${c}</p>` : ''}</dd></div>`).join('')}</dl>
    <div class="option"><div><h3>${t('folder')}</h3><p class="path">${safe(all.config.game)}</p></div><button class="plain" data-id="pick" data-do="pick" ${runs() ? 'disabled' : ''}>${t('change')}</button></div>
    <div class="option"><div><h3>${t('remake')}</h3><p>${t('remakeWhy')}</p></div><button class="plain" data-id="prepare" data-do="prepare" ${runs() || all.problem || !all.engine ? 'disabled' : ''}>${t('remake')}</button></div>
    <div class="option"><div><h3>${t('log')}</h3></div><button class="plain" data-open="logs">${t('openFolder')}</button></div><pre tabindex="0">${safe(log) || t('noLog')}</pre>`
}

function about() {
  return `<h1>Tornado ${all.version}</h1>
    <div class="option"><div><h3>${t('updates')}</h3><p>${all.newer ? t('newer', all.newer.version) + '.' : t('updatesWhy')}</p></div>${all.newer ? `<button class="main" data-id="update" data-do="update" ${runs() ? 'disabled' : ''}>${t('install')}</button>` : `<button class="plain" data-id="look" data-do="look">${t('look')}</button>`}</div><div class="said"><p>${t('aboutWhat')}</p><p>${t('free')}</p><div class="row"><button class="plain" data-open="licenses">${t('licenses')}</button></div></div>
    <div class="option"><div><h3>${t('language')}</h3></div><div class="few" role="radiogroup">${[['tr', 'Türkçe'], ['en', 'English']].map(([id, name]) => `<button role="radio" data-id="l${id}" data-language="${id}" aria-checked="${id === language()}">${name}</button>`).join('')}</div></div>`
}

// ---- What is pressed.
async function begin(what, how = {}) {
  let state = await ask(what, how)
  if (state.missing) {
    const from = state.missing.map(name => t('from_' + name)).join(' ')
    if (!await sure(t('fetchAsk'), `${t('fetchWhy')} ${from}`, t('fetchYes'))) return
    go('play')
    state = await ask(what, { ...how, fetch: true })
  }
  all.game = state
  go('play')
}
const deeds = {
  play: () => begin('play'),
  bare: () => begin('play', { bare: true }),
  prepare: () => begin('prepare'),
  look: () => ask('look').then(new_ => { all = new_; show(); if (!all.newer) say(t('newest')) }),
  async update() {
    if (!await sure(t('newer', all.newer.version), all.newer.notes.replace(/[#*`]/g, '').slice(0, 600), t('install'), t('notNow'))) return
    say(t('updating', 0))
    await ask('update')
  },
  async pick() {
    const new_ = await ask('pick', { which: 'game' })
    if (new_) { all = new_; show() }
  },
  async stop() {
    if (!['loading', 'playing'].includes(all.game.phase) || await sure(t('stopAsk'), t('stopWhy'), t('stopYes'), t('keepOn'))) await ask('stop')
  },
  async keep() { saves = await ask('keep'); show(); say(t('copied')) },
  async undo() {
    await set(undo)
    say(t('undone'))
  },
}
document.addEventListener('click', event => {
  const at = event.target.closest('button')
  if (!at) return
  const { place, group: tab, do: deed, key, to, quick: q, open, back, language: speaks, mod, on } = at.dataset
  const done = place ? go(place) : tab ? (group = tab, show())
    : deed ? deeds[deed]() : key ? set({ [key]: offeredOf(key).values[to][0] })
    : q ? set(ready(quick[q][1])).then(before => { undo = before; say(t('quickSet', t(quick[q][0])), 'undo') })
    : mod ? ask('configure', { mods: all.mods.filter(m => m.file === mod ? on === 'true' : m.on).map(m => m.file) }).then(new_ => { all = new_; show() })
    : open ? ask('open', { which: open })
    : back ? sure(t('goBackAsk'), t('goBackWhy', date(saves.copies[back].when)), t('goBack')).then(async yes => {
      if (!yes) return
      saves = await ask('back', { name: saves.copies[back].name })
      show()
      say(t('wentBack'))
    })
    : speaks ? ask('configure', { language: speaks }).then(new_ => { all = new_; speak(speaks); show() }) : null
  done?.catch?.(wrong)
})
document.addEventListener('change', event => {
  const { key } = event.target.dataset
  if (key) set({ [key]: offeredOf(key).values[event.target.value][0] }).catch(wrong)
})
document.addEventListener('keydown', event => {
  const step = { ArrowLeft: -1, ArrowRight: 1 }[event.key]
  const radio = step && event.target.closest('[role=radio], [role=tab]')
  const next = radio && radio.parentElement.children[[...radio.parentElement.children].indexOf(radio) + step]
  if (next) { next.focus(); next.click() }
})
addEventListener('resize', menu)
if (!location.search.includes('dev')) document.addEventListener('contextmenu', event => event.preventDefault())

ask('all').then(async answer => {
  all = answer
  speak(all.config.language)
  await document.fonts.ready
  show()
  document.body.classList.add('there')
  // (Without the net nothing is said: nobody asked.)
  ask('look').then(new_ => { all = new_; if (all.newer) { show(); say(t('newer', all.newer.version)) } }, () => {})
}, wrong)
