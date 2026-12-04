<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { version } from '../package.json'
import logo from './assets/webbproffs.svg'

defineProps<{ label: string; description: string }>()
const emit = defineEmits<{ error: [message: string] }>()
const panel = ref<HTMLDetailsElement>()

function closeFromOutside(event: PointerEvent) {
  if (panel.value?.open && event.target instanceof Node && !panel.value.contains(event.target)) {
    panel.value.open = false
  }
}

function onEscape(event: KeyboardEvent) {
  if (event.key === 'Escape' && panel.value?.open) {
    panel.value.open = false
    panel.value.querySelector('summary')?.focus()
  }
}

async function openWebsite() {
  try {
    await invoke('open_webbproffs')
  } catch (error) {
    emit('error', String(error))
  }
}

onMounted(() => {
  document.addEventListener('pointerdown', closeFromOutside)
  document.addEventListener('keydown', onEscape)
})
onUnmounted(() => {
  document.removeEventListener('pointerdown', closeFromOutside)
  document.removeEventListener('keydown', onEscape)
})
</script>

<template>
  <details ref="panel" class="about">
    <summary :aria-label="label" :title="label">
      <svg aria-hidden="true" width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7">
        <circle cx="12" cy="12" r="9" />
        <path d="M12 11.2v5" stroke-linecap="round" />
        <circle cx="12" cy="7.7" r="1" fill="currentColor" stroke="none" />
      </svg>
    </summary>
    <section :aria-label="label">
      <img :src="logo" alt="Webbproffs" />
      <p class="product"><strong>Shrink</strong> <span>v{{ version }}</span></p>
      <p class="description">{{ description }}</p>
      <a href="https://webbproffs.se" @click.prevent="openWebsite">webbproffs.se</a>
    </section>
  </details>
</template>

<style scoped>
.about { position: relative; flex: none; }
summary {
  display: grid; place-items: center; width: 29px; height: 29px;
  color: #677a96; cursor: pointer; border-radius: 50%; list-style: none;
}
summary::-webkit-details-marker { display: none; }
summary:hover, details[open] summary { background: #f1f4f8; color: #42577a; }
summary:focus-visible, a:focus-visible { outline: 2px solid #4c66b4; outline-offset: 2px; }
section {
  position: absolute; right: 0; bottom: calc(100% + 8px); z-index: 2;
  width: min(286px, calc(100vw - 28px)); padding: 16px;
  background: white; border: 1px solid #dce2ea; border-radius: 8px;
  box-shadow: 0 8px 24px rgb(35 48 70 / 14%);
}
img { display: block; width: auto; height: 28px; }
p { margin: 0; }
.product { margin-top: 12px; color: #263348; font-size: 14px; }
.product span { margin-left: 3px; color: #63738b; font-size: 12px; }
.description { margin: 5px 0 12px; color: #55657b; line-height: 1.55; }
a { color: #2468a6; font-weight: 600; text-decoration: none; }
a:hover { text-decoration: underline; }
</style>
