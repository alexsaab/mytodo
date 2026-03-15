<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useAuthStore } from '../stores/auth'

const { t, locale } = useI18n()
const authStore = useAuthStore()

const form = ref({ email: '', password: '', name: '', locale: localStorage.getItem('locale') || 'en' })
const showError = ref(false)

function selectLocale(loc: string) {
  form.value.locale = loc
  locale.value = loc
  localStorage.setItem('locale', loc)
}

async function handleSubmit() {
  showError.value = false
  try {
    await authStore.register(form.value)
  } catch {
    showError.value = true
  }
}
</script>

<template>
  <div class="min-h-screen flex items-center justify-center p-6" style="background: linear-gradient(135deg, #667eea 0%, #764ba2 50%, #f093fb 100%);">
    <div class="w-full max-w-md animate-scale-in">
      <div class="rounded-2xl shadow-2xl" style="background: var(--color-surface); padding: 40px;">
        <div class="text-center" style="margin-bottom: 40px;">
          <div class="inline-flex items-center justify-center w-16 h-16 rounded-2xl mb-4" style="background: linear-gradient(135deg, #667eea, #764ba2);">
            <svg class="w-8 h-8 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M18 9v3m0 0v3m0-3h3m-3 0h-3m-2-5a4 4 0 11-8 0 4 4 0 018 0zM3 20a6 6 0 0112 0v1H3v-1z" />
            </svg>
          </div>
          <h1 class="text-2xl font-bold" style="color: var(--color-text);">{{ t('auth.register') }}</h1>
          <p class="mt-1 text-sm" style="color: var(--color-text-secondary);">{{ t('auth.subtitle') }}</p>
        </div>

        <div v-if="showError && authStore.error" class="p-3 rounded-xl text-sm text-red-700 bg-red-50 dark:bg-red-900/30 dark:text-red-300" style="margin-bottom: 28px;">
          {{ authStore.error }}
        </div>

        <form @submit.prevent="handleSubmit">
          <!-- Language selector -->
          <div style="margin-bottom: 28px;">
            <label class="block text-sm font-medium" style="color: var(--color-text-secondary); margin-bottom: 10px;">{{ t('common.language') }}</label>
            <div class="flex gap-2">
              <button
                v-for="loc in [{ key: 'ru', label: '🇷🇺 Русский' }, { key: 'en', label: '🇬🇧 English' }, { key: 'de', label: '🇩🇪 Deutsch' }]"
                :key="loc.key"
                type="button"
                @click="selectLocale(loc.key)"
                class="flex-1 rounded-xl text-sm font-medium transition-all border"
                :style="form.locale === loc.key
                  ? 'background: linear-gradient(135deg, #667eea, #764ba2); color: white; border-color: transparent; padding: 12px 8px;'
                  : 'background: var(--color-bg); color: var(--color-text-secondary); border-color: var(--color-border); padding: 12px 8px;'"
              >
                {{ loc.label }}
              </button>
            </div>
          </div>

          <div style="margin-bottom: 28px;">
            <label class="block text-sm font-medium" style="color: var(--color-text-secondary); margin-bottom: 10px;">{{ t('auth.name') }}</label>
            <input
              id="register-name"
              v-model="form.name"
              type="text"
              required
              class="w-full rounded-xl border text-sm transition-all focus:ring-2 focus:ring-indigo-500 focus:border-indigo-500 outline-none"
              style="background: var(--color-bg); border-color: var(--color-border); color: var(--color-text); padding: 16px 18px;"
              :placeholder="t('auth.name')"
            />
          </div>
          <div style="margin-bottom: 28px;">
            <label class="block text-sm font-medium" style="color: var(--color-text-secondary); margin-bottom: 10px;">{{ t('auth.email') }}</label>
            <input
              id="register-email"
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
              id="register-password"
              v-model="form.password"
              type="password"
              required
              minlength="6"
              class="w-full rounded-xl border text-sm transition-all focus:ring-2 focus:ring-indigo-500 focus:border-indigo-500 outline-none"
              style="background: var(--color-bg); border-color: var(--color-border); color: var(--color-text); padding: 16px 18px;"
              :placeholder="t('auth.password')"
            />
          </div>
          <button
            id="register-submit"
            type="submit"
            :disabled="authStore.loading"
            class="w-full rounded-2xl text-white font-bold transition-all hover:opacity-90 active:scale-[0.98] disabled:opacity-50"
            style="background: linear-gradient(135deg, #667eea, #764ba2); padding: 18px; font-size: 17px; letter-spacing: 0.3px;"
          >
            {{ authStore.loading ? t('common.loading') : t('auth.register') }}
          </button>
        </form>

        <p class="text-center text-sm" style="color: var(--color-text-secondary); margin-top: 36px;">
          {{ t('auth.hasAccount') }}
          <router-link to="/login" class="font-semibold hover:underline" style="color: var(--color-primary);">
            {{ t('auth.login') }}
          </router-link>
        </p>
      </div>
    </div>
  </div>
</template>
