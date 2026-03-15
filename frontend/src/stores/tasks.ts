import { defineStore } from 'pinia'
import { ref } from 'vue'
import { tasksApi, subtasksApi, remindersApi, filesApi } from '../api'

export interface Task {
  id: string
  title: string
  description?: string
  group_id?: string
  priority: number
  is_completed: boolean
  due_date?: string
  position: number
  created_at: string
  updated_at: string
  subtasks?: any[]
  tags?: any[]
  reminders?: any[]
  attachments?: any[]
}

export const useTaskStore = defineStore('tasks', () => {
  const tasks = ref<Task[]>([])
  const selectedTask = ref<Task | null>(null)
  const loading = ref(false)

  async function fetchTasks(filters?: Record<string, any>) {
    loading.value = true
    try {
      const res = await tasksApi.list(filters)
      tasks.value = res.data
    } finally {
      loading.value = false
    }
  }

  async function fetchTask(id: string) {
    const res = await tasksApi.get(id)
    selectedTask.value = res.data
    return res.data
  }

  async function createTask(data: any) {
    const res = await tasksApi.create(data)
    tasks.value.unshift(res.data)
    return res.data
  }

  async function updateTask(id: string, data: any) {
    const res = await tasksApi.update(id, data)
    const idx = tasks.value.findIndex((t) => t.id === id)
    if (idx !== -1) tasks.value[idx] = { ...tasks.value[idx], ...res.data }
    if (selectedTask.value?.id === id) {
      selectedTask.value = { ...selectedTask.value, ...res.data }
    }
    return res.data
  }

  async function deleteTask(id: string) {
    await tasksApi.delete(id)
    tasks.value = tasks.value.filter((t) => t.id !== id)
    if (selectedTask.value?.id === id) selectedTask.value = null
  }

  async function toggleTask(id: string, is_completed: boolean) {
    return updateTask(id, { is_completed })
  }

  // Subtasks
  async function addSubtask(taskId: string, title: string) {
    const res = await subtasksApi.create(taskId, { title })
    if (selectedTask.value?.id === taskId) {
      selectedTask.value.subtasks = [...(selectedTask.value.subtasks || []), res.data]
    }
    return res.data
  }

  async function toggleSubtask(taskId: string, subtaskId: string, is_completed: boolean) {
    const res = await subtasksApi.update(taskId, subtaskId, { is_completed })
    if (selectedTask.value?.id === taskId) {
      const idx = selectedTask.value.subtasks?.findIndex((s: any) => s.id === subtaskId)
      if (idx !== undefined && idx !== -1 && selectedTask.value.subtasks) {
        selectedTask.value.subtasks[idx] = res.data
      }
    }
    return res.data
  }

  async function deleteSubtask(taskId: string, subtaskId: string) {
    await subtasksApi.delete(taskId, subtaskId)
    if (selectedTask.value?.id === taskId) {
      selectedTask.value.subtasks = selectedTask.value.subtasks?.filter((s: any) => s.id !== subtaskId)
    }
  }

  // Reminders
  async function addReminder(taskId: string, data: { remind_at: string; reminder_type: string }) {
    const res = await remindersApi.create(taskId, data)
    if (selectedTask.value?.id === taskId) {
      selectedTask.value.reminders = [...(selectedTask.value.reminders || []), res.data]
    }
    return res.data
  }

  async function deleteReminder(taskId: string, reminderId: string) {
    await remindersApi.delete(taskId, reminderId)
    if (selectedTask.value?.id === taskId) {
      selectedTask.value.reminders = selectedTask.value.reminders?.filter((r: any) => r.id !== reminderId)
    }
  }

  // File attachments
  async function uploadFile(taskId: string, file: File) {
    const formData = new FormData()
    formData.append('file', file)
    const res = await filesApi.upload(taskId, formData)
    if (selectedTask.value?.id === taskId) {
      selectedTask.value.attachments = [...(selectedTask.value.attachments || []), ...res.data]
    }
    return res.data
  }

  async function deleteFile(taskId: string, fileId: string) {
    await filesApi.delete(taskId, fileId)
    if (selectedTask.value?.id === taskId) {
      selectedTask.value.attachments = selectedTask.value.attachments?.filter((a: any) => a.id !== fileId)
    }
  }

  return {
    tasks, selectedTask, loading,
    fetchTasks, fetchTask, createTask, updateTask, deleteTask, toggleTask,
    addSubtask, toggleSubtask, deleteSubtask,
    addReminder, deleteReminder,
    uploadFile, deleteFile,
  }
})
