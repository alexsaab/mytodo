import axios from 'axios'
import { useAuthStore } from '../stores/auth'

const api = axios.create({
  baseURL: '/api',
  headers: { 'Content-Type': 'application/json' },
})

// Request interceptor to attach JWT
api.interceptors.request.use((config) => {
  const token = localStorage.getItem('access_token')
  if (token) {
    config.headers.Authorization = `Bearer ${token}`
  }
  return config
})

// Response interceptor to handle token refresh
api.interceptors.response.use(
  (response) => response,
  async (error) => {
    const originalRequest = error.config
    if (error.response?.status === 401 && !originalRequest._retry) {
      originalRequest._retry = true
      const refreshToken = localStorage.getItem('refresh_token')
      if (refreshToken) {
        try {
          const res = await axios.post('/api/auth/refresh', { refresh_token: refreshToken })
          const { access_token, refresh_token: newRefresh } = res.data
          localStorage.setItem('access_token', access_token)
          localStorage.setItem('refresh_token', newRefresh)
          originalRequest.headers.Authorization = `Bearer ${access_token}`
          return api(originalRequest)
        } catch {
          const authStore = useAuthStore()
          authStore.logout()
        }
      }
    }
    return Promise.reject(error)
  }
)

export default api

// Auth API
export const authApi = {
  register: (data: { email: string; password: string; name: string; locale?: string }) =>
    api.post('/auth/register', data),
  login: (data: { email: string; password: string }) =>
    api.post('/auth/login', data),
  getProfile: () => api.get('/auth/profile'),
  updateProfile: (data: { name?: string; locale?: string }) =>
    api.put('/auth/profile', data),
  logout: () => api.post('/auth/logout'),
}

// Tasks API
export const tasksApi = {
  list: (params?: Record<string, any>) => api.get('/tasks', { params }),
  get: (id: string) => api.get(`/tasks/${id}`),
  create: (data: any) => api.post('/tasks', data),
  update: (id: string, data: any) => api.put(`/tasks/${id}`, data),
  delete: (id: string) => api.delete(`/tasks/${id}`),
}

// Subtasks API
export const subtasksApi = {
  list: (taskId: string) => api.get(`/tasks/${taskId}/subtasks`),
  create: (taskId: string, data: { title: string }) =>
    api.post(`/tasks/${taskId}/subtasks`, data),
  update: (taskId: string, id: string, data: any) =>
    api.put(`/tasks/${taskId}/subtasks/${id}`, data),
  delete: (taskId: string, id: string) =>
    api.delete(`/tasks/${taskId}/subtasks/${id}`),
}

// Groups API
export const groupsApi = {
  list: () => api.get('/groups'),
  create: (data: { name: string; color?: string; icon?: string }) =>
    api.post('/groups', data),
  update: (id: string, data: any) => api.put(`/groups/${id}`, data),
  delete: (id: string) => api.delete(`/groups/${id}`),
}

// Tags API
export const tagsApi = {
  list: () => api.get('/tags'),
  create: (data: { name: string; color?: string }) =>
    api.post('/tags', data),
  update: (id: string, data: any) => api.put(`/tags/${id}`, data),
  delete: (id: string) => api.delete(`/tags/${id}`),
}

// Reminders API
export const remindersApi = {
  list: (taskId: string) => api.get(`/tasks/${taskId}/reminders`),
  create: (taskId: string, data: { remind_at: string; reminder_type: string }) =>
    api.post(`/tasks/${taskId}/reminders`, data),
  update: (taskId: string, id: string, data: any) =>
    api.put(`/tasks/${taskId}/reminders/${id}`, data),
  delete: (taskId: string, id: string) =>
    api.delete(`/tasks/${taskId}/reminders/${id}`),
}

// Files API
export const filesApi = {
  list: (taskId: string) => api.get(`/tasks/${taskId}/files`),
  upload: (taskId: string, formData: FormData) =>
    api.post(`/tasks/${taskId}/files`, formData, {
      headers: { 'Content-Type': 'multipart/form-data' },
    }),
  download: (id: string) => api.get(`/files/${id}`, { responseType: 'blob' }),
  delete: (taskId: string, id: string) =>
    api.delete(`/tasks/${taskId}/files/${id}`),
}
