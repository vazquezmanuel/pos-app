<script setup lang="ts">
import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'

const status = ref('Pending...')
const isLoading = ref(false)

async function initDb() {
  isLoading.value = true
  status.value = 'Initializing...'
  
  try {
    const result = await invoke<string>('init_database')
    status.value = `Success: ${result}`
  } catch (error) {
    status.value = `Error: ${error}`
  } finally {
    isLoading.value = false
  }
}
</script>

<template>
  <main class="container">
    <h1>Grocery Store POS</h1>
    <p>v0.1.0 - Encrypted SQLite Test</p>
    
    <div class="card">
      <button @click="initDb" :disabled="isLoading">
        {{ isLoading ? 'Processing...' : 'Init DB' }}
      </button>
      <p class="status-msg" :class="{ 'error': status.startsWith('Error') }">{{ status }}</p>
    </div>
  </main>
</template>

<style>
* {
  margin: 0;
  padding: 0;
  box-sizing: border-box;
}

:root {
  font-family: Inter, system-ui, Avenir, Helvetica, Arial, sans-serif;
  font-size: 16px;
  line-height: 1.5;
  font-weight: 400;

  color: #0f0f0f;
  background-color: #f6f6f6;
}

.container {
  width: 100vw;
  height: 100vh;
  display: flex;
  flex-direction: column;
  justify-content: center;
  align-items: center;
  text-align: center;
}

h1 {
  font-size: 2rem;
  margin-bottom: 0.5rem;
}

.card {
  margin-top: 2rem;
  padding: 2rem;
  background: white;
  border-radius: 8px;
  box-shadow: 0 4px 6px rgba(0, 0, 0, 0.1);
  min-width: 300px;
}

button {
  padding: 0.75rem 1.5rem;
  font-size: 1rem;
  font-weight: 600;
  color: white;
  background-color: #fc6076;
  border: none;
  border-radius: 6px;
  cursor: pointer;
  transition: background-color 0.2s;
}

button:hover:not(:disabled) {
  background-color: #e55368;
}

button:disabled {
  opacity: 0.7;
  cursor: not-allowed;
}

.status-msg {
  margin-top: 1.5rem;
  font-weight: 500;
  color: #16a34a;
}

.status-msg.error {
  color: #dc2626;
}

@media (prefers-color-scheme: dark) {
  :root {
    color: #f6f6f6;
    background-color: #2f2f2f;
  }
  .card {
    background: #3f3f3f;
  }
}
</style>