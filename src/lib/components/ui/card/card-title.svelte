<script>
	import { cn } from "$lib/utils.js";

	let { class: className = undefined, children = undefined, ...restProps } = $props();
</script>

<h3 data-slot="card-title" class={cn("leading-none font-semibold tracking-tight", className)} {...restProps}>
	{@render children?.()}
</h3>
