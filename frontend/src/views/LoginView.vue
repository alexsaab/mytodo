<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useAuthStore } from '../stores/auth'

const { t } = useI18n()
const authStore = useAuthStore()

const form = ref({ email: '', password: '' })
const showError = ref(false)

async function handleSubmit() {
  showError.value = false
  try {
    await authStore.login(form.value)
  } catch {
    showError.value = true
  }
}
</script>

<template>
  <div class="min-h-screen flex items-center justify-center p-6" style="background: linear-gradient(135deg, #667eea 0%, #764ba2 50%, #f093fb 100%);">
    <div class="w-full max-w-md animate-scale-in">
      <div class="rounded-2xl shadow-2xl" style="background: var(--color-surface); padding: 40px;">
        <!-- Logo -->
        <div class="text-center" style="margin-bottom: 40px;">
          <div class="inline-flex items-center justify-center w-16 h-16 rounded-2xl mb-4" style="background: linear-gradient(135deg, #667eea, #764ba2);">
            <svg class="w-8 h-8 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 5H7a2 2 0 00-2 2v10a2 2 0 002 2h8a2 2 0 002-2V7a2 2 0 00-2-2h-2M9 5a2 2 0 002 2h2a2 2 0 002-2M9 5a2 2 0 012-2h2a2 2 0 012 2m-6 9l2 2 4-4" />
            </svg>
          </div>
          <h1 class="text-2xl font-bold" style="color: var(--color-text);">{{ t('auth.welcome') }}</h1>
          <p class="mt-1 text-sm" style="color: var(--color-text-secondary);">{{ t('auth.subtitle') }}</p>
        </div>

        <!-- Error -->
        <div v-if="showError && authStore.error" class="p-3 rounded-xl text-sm text-red-700 bg-red-50 dark:bg-red-900/30 dark:text-red-300" style="margin-bottom: 28px;">
          {{ authStore.error }}
        </div>

        <!-- Form -->
        <form @submit.prevent="handleSubmit">
          <div style="margin-bottom: 28px;">
            <label class="block text-sm font-medium" style="color: var(--color-text-secondary); margin-bottom: 10px;">{{ t('auth.email') }}</label>
            <input
              id="login-email"
              v-model="form.email"
              type="email"
              required
              class="w-full rounded-xl border text-sm transition-all focus:ring-2 focus:ring-indigo-500 focus:border-indigo-500 outline-none"
              style="background: var(--color-bg); border-color: var(--color-border); color: var(--color-text); padding: 16px 18px;"
              :placeholder="t('auth.email')"
            />
          </div>
          <div style="margin-bottom: 36px;">
            <label class="block text-sm font-medium" style="color: var(--color-text-secondary); margin-bottom: 10px;">{{ t('auth.password') }}</label>
            <input
              id="login-password"
              v-model="form.password"
              type="password"
              required
              class="w-full rounded-xl border text-sm transition-all focus:ring-2 focus:ring-indigo-500 focus:border-indigo-500 outline-none"
              style="background: var(--color-bg); border-color: var(--color-border); color: var(--color-text); padding: 16px 18px;"
              :placeholder="t('auth.password')"
            />
          </div>
          <button
            id="login-submit"
            type="submit"
            :disabled="authStore.loading"
            class="w-full rounded-2xl text-white font-bold transition-all hover:opacity-90 active:scale-[0.98] disabled:opacity-50"
            style="background: linear-gradient(135deg, #667eea, #764ba2); padding: 18px; font-size: 17px; letter-spacing: 0.3px;"
          >
            {{ authStore.loading ? t('common.loading') : t('auth.login') }}
          </button>
        </form>

        <!-- Register link -->
        <p class="text-center text-sm" style="color: var(--color-text-secondary); margin-top: 36px;">
          {{ t('auth.noAccount') }}
          <router-link to="/register" class="font-semibold hover:underline" style="color: var(--color-primary);">
            {{ t('auth.register') }}
          </router-link>
        </p>
      </div>
    </div>
  </div>
</template>
