<script>
	import { cn } from "$lib/utils.js";

	let { class: className = undefined, children = undefined, ...restProps } = $props();
</script>

<div data-slot="card-footer" class={cn("flex items-center p-6 pt-0", className)} {...restProps}>
	{@render children?.()}
</div>
