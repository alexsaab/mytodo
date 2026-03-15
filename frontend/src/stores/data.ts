import { defineStore } from 'pinia'
import { ref } from 'vue'
import { groupsApi, tagsApi } from '../api'

export const useGroupStore = defineStore('groups', () => {
  const groups = ref<any[]>([])

  async function fetchGroups() {
    const res = await groupsApi.list()
    groups.value = res.data
  }

  async function createGroup(data: { name: string; color?: string }) {
    const res = await groupsApi.create(data)
    groups.value.push(res.data)
    return res.data
  }

  async function deleteGroup(id: string) {
    await groupsApi.delete(id)
    groups.value = groups.value.filter((g) => g.id !== id)
  }

  return { groups, fetchGroups, createGroup, deleteGroup }
})

export const useTagStore = defineStore('tags', () => {
  const tags = ref<any[]>([])

  async function fetchTags() {
    const res = await tagsApi.list()
    tags.value = res.data
  }

  async function createTag(data: { name: string; color?: string }) {
    const res = await tagsApi.create(data)
    tags.value.push(res.data)
    return res.data
  }

  async function deleteTag(id: string) {
    await tagsApi.delete(id)
    tags.value = tags.value.filter((t) => t.id !== id)
  }

  return { tags, fetchTags, createTag, deleteTag }
})
