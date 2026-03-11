<script>
	import { cn } from "$lib/utils.js";

	let { class: className = undefined, children = undefined, ...restProps } = $props();
</script>

<div
	data-slot="card"
	class={cn("bg-card text-card-foreground flex flex-col rounded-xl border shadow-sm", className)}
	{...restProps}
>
	{@render children?.()}
</div>
