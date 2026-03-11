<script lang="ts">
	import { browser } from '$app/environment';
	import type { Identity } from 'spacetimedb';
	import { createSpacetimeDBProvider } from 'spacetimedb/svelte';
	import { DbConnection, type ErrorContext } from '../module_bindings';
	import './layout.css';
	import favicon from '$lib/assets/favicon.svg';

	let { children } = $props();

	const HOST = import.meta.env.VITE_SPACETIMEDB_HOST ?? 'ws://127.0.0.1:3000';
	const DB_NAME = import.meta.env.VITE_SPACETIMEDB_DB_NAME ?? 'sveltekit-spacetime-chat';
	const TOKEN_KEY = `${HOST}/${DB_NAME}/auth_token`;

	if (browser) {
		const onConnect = (_conn: DbConnection, identity: Identity, token: string) => {
			localStorage.setItem(TOKEN_KEY, token);
			console.log('Connected to SpacetimeDB with identity:', identity.toHexString());
		};

		const onDisconnect = () => {
			console.log('Disconnected from SpacetimeDB');
		};

		const onConnectError = (_ctx: ErrorContext, err: Error) => {
			console.log('Error connecting to SpacetimeDB:', err);
		};

		const connectionBuilder = DbConnection.builder()
			.withUri(HOST)
			.withDatabaseName(DB_NAME)
			.withToken(localStorage.getItem(TOKEN_KEY) || undefined)
			.onConnect(onConnect)
			.onDisconnect(onDisconnect)
			.onConnectError(onConnectError);

		createSpacetimeDBProvider(connectionBuilder);
	}
</script>

<svelte:head><link rel="icon" href={favicon} /></svelte:head>
{@render children()}
