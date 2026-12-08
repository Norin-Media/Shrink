<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import { Channel, invoke } from '@tauri-apps/api/core'
import { getCurrentWebview } from '@tauri-apps/api/webview'
import { open } from '@tauri-apps/plugin-dialog'
import { version } from '../package.json'
import AutomationDialog from './AutomationDialog.vue'
import InfoPanel from './InfoPanel.vue'
import { messages, names, type Language, type Message } from './language'

function read(key: string) { try { return localStorage.getItem('shrink.' + key) } catch { return null } }
function remember(key: string, value: string) { try { localStorage.setItem('shrink.' + key, value) } catch {} }
const stored = read('language')
const language = ref<Language>(stored === 'de' || stored === 'sv' ? stored : 'en')
const t = computed(() => messages[language.value])
type Quality = 'balanced' | 'low'
const quality = ref<Quality>(read('quality') === 'low' ? 'low' : 'balanced')
watch(quality, value => remember('quality', value))
const folder = ref(read('folder') ?? '')
watch(language, v => { document.documentElement.lang = v; remember('language', v) }, { immediate: true })
watch(folder, v => remember('folder', v))
const basename = (p: string) => p.split(/[\\/]/).filter(Boolean).at(-1) || p
function size(bytes: number) {
  return new Intl.NumberFormat(language.value, { maximumFractionDigits: 2, style: 'unit', unit: 'megabyte' }).format(bytes / 1_000_000)
}
interface Result { path: string; inputBytes: number; outputBytes: number }
type Stage = 'waiting' | 'encoding' | 'verifying' | 'saved' | 'error'
interface Row { id: number; path: string; folder: string; quality: Quality; stage: Stage; percent?: number; output?: Result; reason?: Message; detail?: string }
const rows = ref<Row[]>([])
const drag = ref(false)
const dialogError = ref('')
let next = 0
let running = false
let unlisten: (() => void) | undefined
const finished = computed(() => rows.value.some(r => r.stage === 'saved' || r.stage === 'error'))
function clearFinished() { rows.value = rows.value.filter(r => r.stage !== 'saved' && r.stage !== 'error') }
function add(paths: string[]) {
  for (const path of paths) rows.value.push({ id: ++next, path, folder: folder.value, quality: quality.value, stage: 'waiting' })
  void drain()
}
async function drain() {
  if (running) return
  running = true
  try {
    for (let row; (row = rows.value.find(r => r.stage === 'waiting'));) {
      const current = row
      current.stage = 'encoding'
      const channel = new Channel<{ stage: 'encoding' | 'verifying'; percent: number | null }>()
      channel.onmessage = p => {
        if (current.stage === 'saved' || current.stage === 'error') return
        current.stage = p.stage
        current.percent = p.percent ?? undefined
      }
      try {
        current.output = await invoke<Result>('compress', { input: current.path, folder: current.folder || null, quality: current.quality, progress: channel })
        current.stage = 'saved'
      } catch (err) {
        const [code, ...detail] = String(err).split('\n')
        current.stage = 'error'
        current.reason = Object.hasOwn(messages.en, code) ? code as Message : 'error'
        current.detail = detail.join('\n') || String(err)
      }
    }
  } finally { running = false }
}
async function browse() {
  try {
    const selected = await open({ multiple: true, title: t.value.drop, filters: [
      { name: t.value.videos, extensions: ['mp4','mov','m4v','mkv','avi','webm','mpg','mpeg','mts','m2ts','ts','wmv','3gp','mxf','ogv'] },
      { name: t.value.all, extensions: ['*'] }
    ] })
    if (selected) add(selected)
  } catch (err) { dialogError.value = String(err) }
}
async function chooseFolder() {
  try {
    const selected = await open({ directory: true, title: t.value.choose, defaultPath: folder.value || undefined })
    if (selected) folder.value = selected
  } catch (err) { dialogError.value = String(err) }
}
async function visit(url: string) {
  try { await invoke('open_website', { url }) } catch (err) { dialogError.value = String(err) }
}
async function reveal(path: string) {
  try { await invoke('reveal', { path }) } catch (err) { dialogError.value = String(err) }
}
onMounted(async () => {
  unlisten = await getCurrentWebview().onDragDropEvent(({ payload }) => {
    drag.value = payload.type === 'over' || payload.type === 'enter'
    if (payload.type === 'drop') add(payload.paths)
  })
})
onUnmounted(() => unlisten?.())
</script>

<template>
  <main :class="{ dragging: drag }">
    <button class="drop" :class="{ compact: rows.length }" @click="browse">
      <svg aria-hidden="true" viewBox="0 0 48 48" fill="none"><rect x="5" y="9" width="38" height="30" rx="7"/><path d="m21 17 10 7-10 7z"/></svg>
      <span>{{ drag ? t.ready : rows.length ? t.add : t.drop }}</span>
      <small v-if="!rows.length">MP4 · H.264 · 30 fps</small>
    </button>
    <ul v-if="rows.length" class="queue">
      <li v-for="row in rows" :key="row.id">
        <div class="name"><strong :title="row.path">{{ basename(row.path) }}</strong>
          <small v-if="row.output" :title="row.output.path">{{ basename(row.output.path) }} · {{ size(row.output.inputBytes) }} → {{ size(row.output.outputBytes) }}</small>
          <small v-else-if="row.reason" class="error" :title="row.detail">{{ t[row.reason] }}</small>
        </div>
        <button v-if="row.output" class="saved" :title="t.show + ' · ' + row.output.path" :aria-label="t.show + ' · ' + basename(row.output.path)" @click="reveal(row.output.path)">✓ {{ t.saved }} ↗</button>
        <span v-else-if="row.stage !== 'error'" class="status">{{ t[row.stage] }}<template v-if="row.stage === 'encoding' && row.percent !== undefined"> · {{ row.percent }}%</template></span>
        <progress v-if="row.stage === 'encoding' || row.stage === 'verifying'" :value="row.stage === 'encoding' ? row.percent : undefined" max="100" :aria-label="t[row.stage]"></progress>
      </li>
    </ul>
    <div v-if="finished" class="clear"><button @click="clearFinished">{{ t.clear }}</button></div>
    <p v-if="dialogError" class="error notice" role="alert">{{ dialogError }} <button @click="dialogError = ''">{{ t.close }}</button></p>
  </main>
  <footer>
    <div class="destination">
      <svg aria-hidden="true" viewBox="0 0 24 24"><path d="M3 7V5h6l2 2h10v12H3z"/></svg>
      <span>{{ t.saveTo }}</span>
      <button class="folder" :title="folder || t.choose" @click="chooseFolder">{{ folder ? basename(folder) : t.same }} <span>⌄</span></button>
      <button v-if="folder" class="reset" :aria-label="t.reset" :title="t.reset" @click="folder = ''">×</button>
    </div>
    <div class="footer-actions">
      <label class="quality">
        <span>{{ t.quality }}</span>
        <select v-model="quality">
          <option value="balanced">{{ t.balanced }} · 1080p</option>
          <option value="low">{{ t.low }} · 720p</option>
        </select>
      </label>
      <AutomationDialog product="Shrink" :language="language" />
      <label class="language" :title="t.language + ' · ' + names[language]">
        <svg aria-hidden="true" viewBox="0 0 60 36">
          <g v-if="language === 'sv'"><path fill="#006aa7" d="M0 0h60v36H0z"/><path fill="#fecc02" d="M18 0h7v36h-7zM0 15h60v7H0z"/></g>
          <g v-else-if="language === 'de'"><path d="M0 0h60v12H0z"/><path fill="#d00" d="M0 12h60v12H0z"/><path fill="#ffce00" d="M0 24h60v12H0z"/></g>
          <g v-else><path fill="#012169" d="M0 0h60v36H0z"/><path stroke="white" stroke-width="7" d="m0 0 60 36m0-36L0 36"/><path stroke="#c8102e" stroke-width="2.5" d="m0 0 60 36m0-36L0 36"/><path stroke="white" stroke-width="12" d="M30 0v36M0 18h60"/><path stroke="#c8102e" stroke-width="7" d="M30 0v36M0 18h60"/></g>
        </svg>
        <span aria-hidden="true">⌄</span>
        <select v-model="language" :aria-label="t.language"><option v-for="(name, code) in names" :key="code" :lang="code" :value="code">{{ name }}</option></select>
      </label>
      <InfoPanel product="Shrink" :version="version" :label="t.about" :description="t.description" @visit="visit" />
    </div>
  </footer>
</template>
