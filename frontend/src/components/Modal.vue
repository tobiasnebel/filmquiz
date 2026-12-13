<script setup lang="ts">
import { onMounted, ref } from 'vue'
const props = withDefaults(defineProps<{ label: string; wide?: boolean; dismissible?: boolean }>(), { dismissible: true })
const emit = defineEmits<{ close: [] }>()
const dialog = ref<HTMLDialogElement>()
onMounted(() => dialog.value?.showModal())
function cancel(event: Event) { event.preventDefault(); if (props.dismissible) emit('close') }
</script>

<template>
  <dialog ref="dialog" :aria-label="label" :class="['modal', { wide }]" @cancel="cancel"
    @click="event => { if (event.target === dialog && dismissible) emit('close') }">
    <div class="modal-content"><slot /></div>
  </dialog>
</template>
