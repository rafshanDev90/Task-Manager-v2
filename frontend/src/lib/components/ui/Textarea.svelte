<script lang="ts">
	import type { HTMLTextareaAttributes } from 'svelte/elements';

	interface Props extends HTMLTextareaAttributes {
		label?: string;
	}

	let { label, value = $bindable(''), class: className = '', ...rest }: Props = $props();
</script>

<label class="field">
	{#if label}
		<span class="field-label">{label}</span>
	{/if}
	<textarea bind:value class="field-input {className}" {...rest}></textarea>
</label>

<style>
	.field {
		display: flex;
		flex-direction: column;
		gap: 0.3rem;
	}

	.field-label {
		font-size: 0.8rem;
		font-weight: 600;
		color: #52525b;
	}

	.field-input {
		width: 100%;
		min-height: 4.5rem;
		padding: 0.55rem 0.7rem;
		border: 1px solid #d4d4d8;
		border-radius: 0.55rem;
		background: #fff;
		color: #18181b;
		font: inherit;
		resize: vertical;
	}

	.field-input:focus {
		outline: 2px solid #c7d2fe;
		outline-offset: 1px;
		border-color: #6366f1;
	}
</style>
