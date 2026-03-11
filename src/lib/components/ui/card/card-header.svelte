<script>
	import { cn } from "$lib/utils.js";

	let { class: className = undefined, children = undefined, ...restProps } = $props();
</script>

<div data-slot="card-header" class={cn("flex flex-col gap-1.5 p-6", className)} {...restProps}>
	{@render children?.()}
</div>
