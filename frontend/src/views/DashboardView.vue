<script setup lang="ts">
import { onMounted, ref, computed, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useAuthStore } from '../stores/auth'
import { useTaskStore } from '../stores/tasks'
import { useGroupStore, useTagStore } from '../stores/data'

const { t, locale } = useI18n()
const authStore = useAuthStore()
const taskStore = useTaskStore()
const groupStore = useGroupStore()
const tagStore = useTagStore()

// State
const sidebarOpen = ref(true)
const darkMode = ref(localStorage.getItem('theme') === 'dark')
const currentFilter = ref<string>('all')
const currentGroupId = ref<string | null>(null)
const searchQuery = ref('')
const newTaskTitle = ref('')
const showNewGroup = ref(false)
const newGroupName = ref('')
const newGroupColor = ref('#6366f1')
const showTaskDetail = ref(false)

// Computed
const filteredTasks = computed(() => {
  let list = taskStore.tasks
  if (currentFilter.value === 'today') {
    const today = new Date().toISOString().split('T')[0]
    list = list.filter(t => t.due_date === today)
  } else if (currentFilter.value === 'completed') {
    list = list.filter(t => t.is_completed)
  } else if (currentFilter.value === 'upcoming') {
    list = list.filter(t => t.due_date && !t.is_completed)
  }
  if (currentGroupId.value) {
    list = list.filter(t => t.group_id === currentGroupId.value)
  }
  if (searchQuery.value) {
    const q = searchQuery.value.toLowerCase()
    list = list.filter(t => t.title.toLowerCase().includes(q))
  }
  return list
})

const activeTasks = computed(() => filteredTasks.value.filter(t => !t.is_completed))
const completedTasks = computed(() => filteredTasks.value.filter(t => t.is_completed))

// Methods
async function createTask() {
  if (!newTaskTitle.value.trim()) return
  await taskStore.createTask({
    title: newTaskTitle.value,
    group_id: currentGroupId.value || undefined,
  })
  newTaskTitle.value = ''
}

async function toggleTask(id: string, current: boolean) {
  await taskStore.toggleTask(id, !current)
}

async function selectTask(id: string) {
  await taskStore.fetchTask(id)
  showTaskDetail.value = true
}

async function createGroup() {
  if (!newGroupName.value.trim()) return
  await groupStore.createGroup({ name: newGroupName.value, color: newGroupColor.value })
  newGroupName.value = ''
  showNewGroup.value = false
}

function selectGroup(id: string | null) {
  currentGroupId.value = id
  currentFilter.value = 'all'
}

function setFilter(filter: string) {
  currentFilter.value = filter
  currentGroupId.value = null
}

function toggleDark() {
  darkMode.value = !darkMode.value
  localStorage.setItem('theme', darkMode.value ? 'dark' : 'light')
  document.documentElement.classList.toggle('dark', darkMode.value)
}

function switchLocale(loc: string) {
  locale.value = loc
  localStorage.setItem('locale', loc)
}

function formatDate(date: string) {
  if (!date) return ''
  return new Date(date).toLocaleDateString(locale.value === 'ru' ? 'ru-RU' : locale.value === 'de' ? 'de-DE' : 'en-US', {
    month: 'short', day: 'numeric'
  })
}

function priorityColor(p: number) {
  return p === 3 ? '#ef4444' : p === 2 ? '#f59e0b' : p === 1 ? '#3b82f6' : 'var(--color-text-secondary)'
}

// --- Task Detail Panel Methods ---
const editingDescription = ref(false)
const descriptionText = ref('')
const newSubtaskTitle = ref('')
const showReminderForm = ref(false)
const reminderDate = ref('')
const reminderType = ref('notification')
const fileInput = ref<HTMLInputElement | null>(null)

async function updateTaskField(field: string, value: any) {
  if (!taskStore.selectedTask) return
  await taskStore.updateTask(taskStore.selectedTask.id, { [field]: value })
}

async function saveDescription() {
  if (!taskStore.selectedTask) return
  await taskStore.updateTask(taskStore.selectedTask.id, { description: descriptionText.value })
  editingDescription.value = false
}

async function addSubtask() {
  if (!newSubtaskTitle.value.trim() || !taskStore.selectedTask) return
  await taskStore.addSubtask(taskStore.selectedTask.id, newSubtaskTitle.value)
  newSubtaskTitle.value = ''
}

async function toggleSubtask(subtaskId: string, current: boolean) {
  if (!taskStore.selectedTask) return
  await taskStore.toggleSubtask(taskStore.selectedTask.id, subtaskId, !current)
}

async function deleteSubtask(subtaskId: string) {
  if (!taskStore.selectedTask) return
  await taskStore.deleteSubtask(taskStore.selectedTask.id, subtaskId)
}

async function addReminder() {
  if (!reminderDate.value || !taskStore.selectedTask) return
  await taskStore.addReminder(taskStore.selectedTask.id, {
    remind_at: new Date(reminderDate.value).toISOString(),
    reminder_type: reminderType.value,
  })
  showReminderForm.value = false
  reminderDate.value = ''
}

async function deleteReminder(reminderId: string) {
  if (!taskStore.selectedTask) return
  await taskStore.deleteReminder(taskStore.selectedTask.id, reminderId)
}

async function handleFileUpload(event: Event) {
  const target = event.target as HTMLInputElement
  if (!target.files?.length || !taskStore.selectedTask) return
  await taskStore.uploadFile(taskStore.selectedTask.id, target.files[0])
  target.value = ''
}

async function deleteFile(fileId: string) {
  if (!taskStore.selectedTask) return
  await taskStore.deleteFile(taskStore.selectedTask.id, fileId)
}

async function deleteCurrentTask() {
  if (!taskStore.selectedTask) return
  await taskStore.deleteTask(taskStore.selectedTask.id)
  showTaskDetail.value = false
}

// Watch selected task for description editing
watch(() => taskStore.selectedTask, (task) => {
  if (task) {
    descriptionText.value = task.description || ''
  }
}, { immediate: true })

// Init
onMounted(async () => {
  await Promise.all([
    taskStore.fetchTasks(),
    groupStore.fetchGroups(),
    tagStore.fetchTags(),
  ])
})
</script>

<template>
  <div class="h-screen flex overflow-hidden" style="background: var(--color-bg);">
    <!-- Sidebar -->
    <aside
      :class="['flex flex-col border-r transition-all duration-300 shrink-0', sidebarOpen ? 'w-64' : 'w-0 overflow-hidden']"
      style="background: var(--color-surface); border-color: var(--color-border);"
    >
      <!-- Logo -->
      <div class="p-5 flex items-center gap-3 border-b" style="border-color: var(--color-border);">
        <div class="w-9 h-9 rounded-xl flex items-center justify-center shrink-0" style="background: linear-gradient(135deg, #667eea, #764ba2);">
          <svg class="w-5 h-5 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 5H7a2 2 0 00-2 2v10a2 2 0 002 2h8a2 2 0 002-2V7a2 2 0 00-2-2h-2M9 5a2 2 0 002 2h2a2 2 0 002-2M9 5a2 2 0 012-2h2a2 2 0 012 2m-6 9l2 2 4-4" />
          </svg>
        </div>
        <span class="font-bold text-lg" style="color: var(--color-text);">MyToDo</span>
      </div>

      <!-- Search -->
      <div class="p-4">
        <div class="relative">
          <svg class="w-4 h-4 absolute left-3 top-1/2 -translate-y-1/2" style="color: var(--color-text-secondary);" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
          </svg>
          <input
            v-model="searchQuery"
            :placeholder="t('common.search')"
            class="w-full pl-9 pr-3 rounded-xl border text-sm outline-none focus:ring-2 focus:ring-indigo-500"
            style="background: var(--color-bg); border-color: var(--color-border); color: var(--color-text); padding-top: 12px; padding-bottom: 12px;"
          />
        </div>
      </div>

      <!-- Nav Items -->
      <nav class="flex-1 overflow-y-auto px-4 space-y-1">
        <button
          v-for="item in [
            { key: 'all', icon: '📋', label: t('nav.allTasks') },
            { key: 'today', icon: '☀️', label: t('nav.today') },
            { key: 'upcoming', icon: '📅', label: t('nav.upcoming') },
            { key: 'completed', icon: '✅', label: t('nav.completed') },
          ]"
          :key="item.key"
          @click="setFilter(item.key)"
          :class="['w-full flex items-center gap-3 rounded-xl transition-all', currentFilter === item.key && !currentGroupId ? 'font-semibold' : 'hover:opacity-80']"
          :style="currentFilter === item.key && !currentGroupId ? 'background: var(--color-primary); color: white; padding: 12px 16px; font-size: 14px;' : 'color: var(--color-text); padding: 12px 16px; font-size: 14px;'"
        >
          <span>{{ item.icon }}</span>
          <span>{{ item.label }}</span>
        </button>

        <!-- Groups -->
        <div class="pt-4">
          <div class="flex items-center justify-between px-3 mb-2">
            <span class="text-xs font-semibold uppercase tracking-wider" style="color: var(--color-text-secondary);">{{ t('nav.groups') }}</span>
            <button @click="showNewGroup = !showNewGroup" class="text-lg leading-none hover:opacity-70" style="color: var(--color-primary);">+</button>
          </div>

          <!-- New group form -->
          <div v-if="showNewGroup" class="mx-3 mb-2 p-2 rounded-lg border animate-fade-in" style="border-color: var(--color-border);">
            <input
              v-model="newGroupName"
              @keyup.enter="createGroup"
              :placeholder="t('nav.newGroup')"
              class="w-full text-sm rounded-xl border outline-none mb-2"
              style="background: var(--color-bg); border-color: var(--color-border); color: var(--color-text); padding: 10px 14px;"
            />
            <div class="flex gap-2 items-center">
              <input v-model="newGroupColor" type="color" class="w-6 h-6 rounded cursor-pointer" />
              <button @click="createGroup" class="text-sm font-medium rounded-xl text-white transition-all hover:opacity-90" style="background: linear-gradient(135deg, #667eea, #764ba2); padding: 8px 16px;">{{ t('common.save') }}</button>
            </div>
          </div>

          <button
            v-for="group in groupStore.groups"
            :key="group.id"
            @click="selectGroup(group.id)"
            :class="['w-full flex items-center gap-3 rounded-xl transition-all', currentGroupId === group.id ? 'font-semibold' : 'hover:opacity-80']"
            :style="currentGroupId === group.id ? 'background: var(--color-primary); color: white; padding: 10px 16px; font-size: 14px;' : 'color: var(--color-text); padding: 10px 16px; font-size: 14px;'"
          >
            <span class="w-3 h-3 rounded-full shrink-0" :style="{ background: group.color || '#6366f1' }"></span>
            <span class="truncate">{{ group.name }}</span>
          </button>
        </div>
      </nav>

      <!-- Bottom: User + Settings -->
      <div class="p-4 border-t space-y-2" style="border-color: var(--color-border);">
        <!-- Language Switcher -->
        <div class="flex gap-1 justify-center">
          <button
            v-for="loc in ['en', 'ru', 'de']"
            :key="loc"
            @click="switchLocale(loc)"
            :class="['px-2 py-1 rounded text-xs font-medium transition-all', locale === loc ? 'text-white' : '']"
            :style="locale === loc ? 'background: var(--color-primary);' : 'color: var(--color-text-secondary);'"
          >
            {{ loc.toUpperCase() }}
          </button>
          <button @click="toggleDark" class="px-2 py-1 rounded text-xs" style="color: var(--color-text-secondary);">
            {{ darkMode ? '☀️' : '🌙' }}
          </button>
        </div>

        <!-- User -->
        <div class="flex items-center gap-2 px-2">
          <div class="w-8 h-8 rounded-full flex items-center justify-center text-sm font-semibold text-white shrink-0" style="background: linear-gradient(135deg, #667eea, #764ba2);">
            {{ authStore.user?.name?.charAt(0)?.toUpperCase() || '?' }}
          </div>
          <span class="text-sm truncate flex-1" style="color: var(--color-text);">{{ authStore.user?.name }}</span>
          <button @click="authStore.logout()" class="text-xs hover:opacity-70" style="color: var(--color-text-secondary);" :title="t('nav.logout')">
            <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M17 16l4-4m0 0l-4-4m4 4H7m6 4v1a3 3 0 01-3 3H6a3 3 0 01-3-3V7a3 3 0 013-3h4a3 3 0 013 3v1" />
            </svg>
          </button>
        </div>
      </div>
    </aside>

    <!-- Main Content Area -->
    <main class="flex-1 flex flex-col min-w-0">
      <!-- Top bar -->
      <header class="flex items-center gap-3 px-8 py-5 border-b shrink-0" style="border-color: var(--color-border);">
        <button @click="sidebarOpen = !sidebarOpen" class="lg:hidden p-1.5 rounded-lg hover:opacity-70" style="color: var(--color-text);">
          <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 6h16M4 12h16M4 18h16" /></svg>
        </button>
        <h2 class="text-xl font-bold" style="color: var(--color-text);">
          {{ currentGroupId ? groupStore.groups.find(g => g.id === currentGroupId)?.name : t(`nav.${currentFilter === 'all' ? 'allTasks' : currentFilter}`) }}
        </h2>
        <span class="text-sm px-2 py-0.5 rounded-full" style="background: var(--color-primary); color: white;">
          {{ filteredTasks.length }}
        </span>
      </header>

      <!-- Content -->
      <div class="flex-1 flex overflow-hidden">
        <!-- Task List -->
        <div class="flex-1 overflow-y-auto p-8">
          <!-- Add Task Input -->
          <div class="mb-6">
            <div class="flex gap-2">
              <input
                v-model="newTaskTitle"
                @keyup.enter="createTask"
                :placeholder="t('task.newTask')"
                id="new-task-input"
                class="flex-1 rounded-2xl border outline-none focus:ring-2 focus:ring-indigo-500 transition-all"
                style="background: var(--color-surface); border-color: var(--color-border); color: var(--color-text); padding: 16px 20px; font-size: 15px;"
              />
              <button
                @click="createTask"
                id="add-task-btn"
                class="rounded-2xl text-white font-bold transition-all hover:opacity-90 active:scale-95"
                style="background: linear-gradient(135deg, #667eea, #764ba2); padding: 16px 24px; font-size: 18px;"
              >
                +
              </button>
            </div>
          </div>

          <!-- Empty state -->
          <div v-if="!filteredTasks.length && !taskStore.loading" class="text-center py-20 animate-fade-in">
            <div class="text-6xl mb-4">📝</div>
            <h3 class="text-lg font-semibold mb-1" style="color: var(--color-text);">{{ t('task.noTasks') }}</h3>
            <p class="text-sm" style="color: var(--color-text-secondary);">{{ t('task.noTasksSubtitle') }}</p>
          </div>

          <!-- Loading -->
          <div v-if="taskStore.loading" class="text-center py-20">
            <div class="inline-block w-8 h-8 border-4 border-indigo-500 border-t-transparent rounded-full animate-spin"></div>
          </div>

          <!-- Active Tasks -->
          <div class="space-y-2 mb-6">
            <div
              v-for="task in activeTasks"
              :key="task.id"
              @click="selectTask(task.id)"
              class="group flex items-center gap-3 rounded-2xl border cursor-pointer transition-all hover:shadow-md animate-fade-in"
              style="background: var(--color-surface); border-color: var(--color-border); padding: 16px 20px;"
            >
              <!-- Checkbox -->
              <button
                @click.stop="toggleTask(task.id, task.is_completed)"
                class="w-6 h-6 rounded-full border-2 shrink-0 flex items-center justify-center transition-all hover:border-indigo-500"
                :style="{ borderColor: priorityColor(task.priority) }"
              ></button>

              <!-- Content -->
              <div class="flex-1 min-w-0">
                <p class="font-medium truncate" style="color: var(--color-text); font-size: 15px;">{{ task.title }}</p>
                <div class="flex items-center gap-2 mt-0.5">
                  <span v-if="task.due_date" class="text-xs" :style="{ color: new Date(task.due_date) < new Date() ? '#ef4444' : 'var(--color-text-secondary)' }">
                    📅 {{ formatDate(task.due_date) }}
                  </span>
                </div>
              </div>

              <!-- Priority indicator -->
              <div v-if="task.priority > 0" class="w-2 h-2 rounded-full shrink-0" :style="{ background: priorityColor(task.priority) }"></div>
            </div>
          </div>

          <!-- Completed Tasks -->
          <div v-if="completedTasks.length" class="mt-6">
            <p class="text-xs font-semibold uppercase tracking-wider mb-3 px-1" style="color: var(--color-text-secondary);">
              {{ t('task.completed') }} ({{ completedTasks.length }})
            </p>
            <div class="space-y-2">
              <div
                v-for="task in completedTasks"
                :key="task.id"
                @click="selectTask(task.id)"
                class="flex items-center gap-3 rounded-2xl border cursor-pointer transition-all opacity-60 hover:opacity-80"
                style="background: var(--color-surface); border-color: var(--color-border); padding: 16px 20px;"
              >
                <button
                  @click.stop="toggleTask(task.id, task.is_completed)"
                  class="w-5 h-5 rounded-full border-2 shrink-0 flex items-center justify-center transition-all"
                  style="border-color: var(--color-success); background: var(--color-success);"
                >
                  <svg class="w-3 h-3 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M5 13l4 4L19 7" /></svg>
                </button>
                <p class="text-sm line-through truncate" style="color: var(--color-text-secondary);">{{ task.title }}</p>
              </div>
            </div>
          </div>
        </div>

        <!-- Task Detail Panel -->
        <aside
          v-if="showTaskDetail && taskStore.selectedTask"
          class="w-96 border-l overflow-y-auto shrink-0 animate-slide-in hidden lg:block"
          style="background: var(--color-surface); border-color: var(--color-border);"
        >
          <div class="p-8">
            <!-- Close button -->
            <div class="flex items-center justify-between mb-6">
              <h3 class="font-bold text-lg" style="color: var(--color-text);">{{ t('common.edit') }}</h3>
              <button @click="showTaskDetail = false" class="p-1.5 rounded-lg hover:opacity-70" style="color: var(--color-text-secondary);">
                <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" /></svg>
              </button>
            </div>

            <!-- Title -->
            <input
              :value="taskStore.selectedTask.title"
              @change="updateTaskField('title', ($event.target as HTMLInputElement).value)"
              class="w-full font-bold bg-transparent outline-none"
              style="color: var(--color-text); font-size: 20px; margin-bottom: 20px;"
            />

            <!-- Description -->
            <div class="mb-6">
              <label class="text-xs font-semibold uppercase tracking-wider mb-2 block" style="color: var(--color-text-secondary);">{{ t('task.description') }}</label>
              <textarea
                v-if="editingDescription"
                v-model="descriptionText"
                @blur="saveDescription"
                class="w-full rounded-xl border text-sm outline-none resize-none"
                style="background: var(--color-bg); border-color: var(--color-border); color: var(--color-text); padding: 14px 16px;"
                rows="3"
                autofocus
              ></textarea>
              <p
                v-else
                @click="editingDescription = true"
                class="rounded-xl text-sm cursor-pointer min-h-[60px]"
                style="background: var(--color-bg); color: var(--color-text-secondary); padding: 14px 16px;"
              >
                {{ taskStore.selectedTask.description || t('task.description') + '...' }}
              </p>
            </div>

            <!-- Due Date -->
            <div class="mb-4">
              <label class="text-xs font-semibold uppercase tracking-wider mb-2 block" style="color: var(--color-text-secondary);">{{ t('task.dueDate') }}</label>
              <input
                type="date"
                :value="taskStore.selectedTask.due_date"
                @change="updateTaskField('due_date', ($event.target as HTMLInputElement).value)"
                class="w-full rounded-xl border text-sm outline-none"
                style="background: var(--color-bg); border-color: var(--color-border); color: var(--color-text); padding: 14px 16px;"
              />
            </div>

            <!-- Priority -->
            <div class="mb-4">
              <label class="text-xs font-semibold uppercase tracking-wider mb-2 block" style="color: var(--color-text-secondary);">{{ t('task.priority') }}</label>
              <div class="flex gap-2">
                <button
                  v-for="p in [0, 1, 2, 3]"
                  :key="p"
                  @click="updateTaskField('priority', p)"
                  :class="['rounded-xl text-sm font-medium transition-all', taskStore.selectedTask.priority === p ? 'text-white' : '']"
                  :style="taskStore.selectedTask.priority === p ? { background: priorityColor(p), padding: '10px 16px' } : { color: 'var(--color-text-secondary)', background: 'var(--color-bg)', padding: '10px 16px' }"
                >
                  {{ t(`task.priorities.${['none', 'low', 'medium', 'high'][p]}`) }}
                </button>
              </div>
            </div>

            <!-- Group -->
            <div class="mb-4">
              <label class="text-xs font-semibold uppercase tracking-wider mb-2 block" style="color: var(--color-text-secondary);">{{ t('task.group') }}</label>
              <select
                :value="taskStore.selectedTask.group_id || ''"
                @change="updateTaskField('group_id', ($event.target as HTMLSelectElement).value || null)"
                class="w-full rounded-xl border text-sm outline-none"
                style="background: var(--color-bg); border-color: var(--color-border); color: var(--color-text); padding: 14px 16px;"
              >
                <option value="">—</option>
                <option v-for="g in groupStore.groups" :key="g.id" :value="g.id">{{ g.name }}</option>
              </select>
            </div>

            <!-- Subtasks -->
            <div class="mb-6">
              <label class="text-xs font-semibold uppercase tracking-wider mb-2 block" style="color: var(--color-text-secondary);">{{ t('task.subtasks') }}</label>
              <div class="space-y-1 mb-2">
                <div
                  v-for="sub in taskStore.selectedTask.subtasks"
                  :key="sub.id"
                  class="flex items-center gap-2 px-2 py-1.5 rounded-lg group"
                  style="background: var(--color-bg);"
                >
                  <button
                    @click="toggleSubtask(sub.id, sub.is_completed)"
                    :class="['w-4 h-4 rounded border shrink-0 flex items-center justify-center transition-all', sub.is_completed ? 'border-green-500 bg-green-500' : 'border-gray-300']"
                  >
                    <svg v-if="sub.is_completed" class="w-2.5 h-2.5 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M5 13l4 4L19 7" /></svg>
                  </button>
                  <span :class="['text-sm flex-1', sub.is_completed ? 'line-through opacity-50' : '']" style="color: var(--color-text);">{{ sub.title }}</span>
                  <button @click="deleteSubtask(sub.id)" class="opacity-0 group-hover:opacity-100 text-xs" style="color: var(--color-danger);">✕</button>
                </div>
              </div>
              <input
                v-model="newSubtaskTitle"
                @keyup.enter="addSubtask"
                :placeholder="t('task.newSubtask')"
                class="w-full rounded-xl border text-sm outline-none"
                style="background: var(--color-bg); border-color: var(--color-border); color: var(--color-text); padding: 12px 16px;"
              />
            </div>

            <!-- Reminders -->
            <div class="mb-6">
              <div class="flex items-center justify-between mb-2">
                <label class="text-xs font-semibold uppercase tracking-wider" style="color: var(--color-text-secondary);">{{ t('task.reminders') }}</label>
                <button @click="showReminderForm = !showReminderForm" class="text-xs" style="color: var(--color-primary);">+ {{ t('reminder.add') }}</button>
              </div>
              <div v-if="showReminderForm" class="p-3 rounded-lg border mb-2 space-y-2 animate-fade-in" style="border-color: var(--color-border);">
                <input v-model="reminderDate" type="datetime-local" class="w-full rounded-xl border text-sm outline-none" style="background: var(--color-bg); border-color: var(--color-border); color: var(--color-text); padding: 12px 16px;" />
                <select v-model="reminderType" class="w-full rounded-xl border text-sm outline-none" style="background: var(--color-bg); border-color: var(--color-border); color: var(--color-text); padding: 12px 16px;">
                  <option value="notification">🔔 {{ t('reminder.notification') }}</option>
                  <option value="alarm">⏰ {{ t('reminder.alarm') }}</option>
                  <option value="email">📧 {{ t('reminder.email') }}</option>
                </select>
                <button @click="addReminder" class="w-full rounded-xl text-white text-sm font-semibold transition-all hover:opacity-90" style="background: linear-gradient(135deg, #667eea, #764ba2); padding: 14px;">{{ t('common.save') }}</button>
              </div>
              <div v-for="r in taskStore.selectedTask.reminders" :key="r.id" class="flex items-center justify-between px-3 py-2 rounded-lg mb-1" style="background: var(--color-bg);">
                <span class="text-sm" style="color: var(--color-text);">
                  {{ r.reminder_type === 'alarm' ? '⏰' : r.reminder_type === 'email' ? '📧' : '🔔' }}
                  {{ new Date(r.remind_at).toLocaleString() }}
                </span>
                <button @click="deleteReminder(r.id)" class="text-xs" style="color: var(--color-danger);">✕</button>
              </div>
            </div>

            <!-- Attachments -->
            <div class="mb-6">
              <label class="text-xs font-semibold uppercase tracking-wider mb-2 block" style="color: var(--color-text-secondary);">{{ t('task.attachments') }}</label>
              <div v-for="att in taskStore.selectedTask.attachments" :key="att.id" class="flex items-center justify-between px-3 py-2 rounded-lg mb-1" style="background: var(--color-bg);">
                <div class="flex items-center gap-2 min-w-0">
                  <span class="text-lg">📎</span>
                  <span class="text-sm truncate" style="color: var(--color-text);">{{ att.original_name }}</span>
                </div>
                <button @click="deleteFile(att.id)" class="text-xs shrink-0" style="color: var(--color-danger);">✕</button>
              </div>
              <button
                @click="fileInput?.click()"
                class="w-full rounded-xl border border-dashed text-sm text-center cursor-pointer hover:opacity-70 transition-all"
                style="border-color: var(--color-border); color: var(--color-text-secondary); padding: 14px 16px;"
              >
                📤 {{ t('task.uploadFile') }}
              </button>
              <input ref="fileInput" type="file" class="hidden" @change="handleFileUpload" accept=".png,.jpg,.jpeg,.pdf,.doc,.docx,.txt,.zip,.rar,.xls,.xlsx,.ppt,.pptx" />
            </div>

            <!-- Delete -->
            <button
              @click="deleteCurrentTask"
              class="w-full rounded-2xl font-semibold transition-all hover:opacity-90"
              style="background: #fef2f2; color: #ef4444; padding: 16px; font-size: 15px;"
            >
              🗑️ {{ t('task.delete') }}
            </button>
          </div>
        </aside>
      </div>
    </main>
  </div>
</template>
