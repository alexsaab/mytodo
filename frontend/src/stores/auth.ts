import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { authApi } from '../api'
import router from '../router'

export const useAuthStore = defineStore('auth', () => {
  const user = ref<any>(null)
  const loading = ref(false)
  const error = ref('')

  const isAuthenticated = computed(() => !!localStorage.getItem('access_token'))

  async function register(data: { email: string; password: string; name: string; locale?: string }) {
    loading.value = true
    error.value = ''
    try {
      const res = await authApi.register(data)
      localStorage.setItem('access_token', res.data.access_token)
      localStorage.setItem('refresh_token', res.data.refresh_token)
      user.value = res.data.user
      await router.push('/').catch(() => {})
      // Fallback redirect if router.push didn't navigate
      setTimeout(() => {
        if (window.location.pathname !== '/') {
          window.location.href = '/'
        }
      }, 100)
    } catch (err: any) {
      error.value = err.response?.data?.error || 'Registration failed'
    } finally {
      loading.value = false
    }
  }

  async function login(data: { email: string; password: string }) {
    loading.value = true
    error.value = ''
    try {
      const res = await authApi.login(data)
      localStorage.setItem('access_token', res.data.access_token)
      localStorage.setItem('refresh_token', res.data.refresh_token)
      user.value = res.data.user
      await router.push('/').catch(() => {})
      // Fallback redirect if router.push didn't navigate
      setTimeout(() => {
        if (window.location.pathname !== '/') {
          window.location.href = '/'
        }
      }, 100)
    } catch (err: any) {
      error.value = err.response?.data?.error || 'Login failed'
    } finally {
      loading.value = false
    }
  }

  async function fetchProfile() {
    if (!isAuthenticated.value) return
    try {
      const res = await authApi.getProfile()
      user.value = res.data
    } catch {
      logout()
    }
  }

  function logout() {
    localStorage.removeItem('access_token')
    localStorage.removeItem('refresh_token')
    user.value = null
    router.push('/login').catch(() => {
      window.location.href = '/login'
    })
  }

  return { user, loading, error, isAuthenticated, register, login, fetchProfile, logout }
})
