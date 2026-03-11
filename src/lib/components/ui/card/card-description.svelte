<script>
	import { cn } from "$lib/utils.js";

	let { class: className = undefined, children = undefined, ...restProps } = $props();
</script>

<p data-slot="card-description" class={cn("text-muted-foreground text-sm", className)} {...restProps}>
	{@render children?.()}
</p>
