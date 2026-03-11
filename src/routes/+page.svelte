<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import {
    Card,
    CardContent,
    CardDescription,
    CardHeader,
    CardTitle,
  } from "$lib/components/ui/card";
  import { Input } from "$lib/components/ui/input";
  import { useReducer, useSpacetimeDB, useTable } from "spacetimedb/svelte";
  import { reducers, tables } from "../module_bindings";

  const [messages, messagesReady] = useTable(tables.chat_message);
  const connectionState = useSpacetimeDB();

  const setNameReducer = useReducer(reducers.setName);
  const sendMessageReducer = useReducer(reducers.sendMessage);

  let nameInput = "";
  let messageInput = "";
  let errorMessage = "";

  const formatTimestamp = (value: { toDate: () => Date }) =>
    value.toDate().toLocaleTimeString();

  const setName = async () => {
    const nextName = nameInput.trim();
    if (!nextName) return;
    try {
      await setNameReducer({ name: nextName });
      nameInput = "";
      errorMessage = "";
    } catch (error) {
      errorMessage = `Set name gagal: ${String(error)}`;
    }
  };

  const sendMessage = async () => {
    const body = messageInput.trim();
    if (!body) return;
    try {
      await sendMessageReducer({ body });
      messageInput = "";
      errorMessage = "";
    } catch (error) {
      errorMessage = `Send message gagal: ${String(error)}`;
    }
  };

  $: isConnected = $connectionState.isActive;
  $: status = isConnected ? "Connected" : "Disconnected";
  $: identityHex = $connectionState.identity?.toHexString() ?? "";
  $: isReady = $messagesReady;
  $: sortedMessages = [...$messages].sort((a, b) =>
    a.id < b.id ? -1 : a.id > b.id ? 1 : 0
  );
</script>

<main class="mx-auto flex w-full max-w-5xl flex-col gap-6 p-4 md:p-8">
  <Card>
    <CardHeader>
      <CardTitle>Svelte + SpaceTimeDB Chat</CardTitle>
      <CardDescription>
        Status:
        <span class="font-medium text-foreground">{status}</span>
        · Subscription:
        <span class="font-medium text-foreground">{isReady ? "Ready" : "Syncing..."}</span>
      </CardDescription>
      {#if identityHex}
        <CardDescription>
          Identity:
          <code class="rounded bg-muted px-1.5 py-0.5 text-xs">{identityHex}</code>
        </CardDescription>
      {/if}
      {#if errorMessage}
        <CardDescription class="text-destructive">{errorMessage}</CardDescription>
      {/if}
    </CardHeader>
  </Card>

  <div class="grid gap-6 md:grid-cols-2">
    <Card>
      <CardHeader>
        <CardTitle>Set Name</CardTitle>
        <CardDescription>Simpan display name untuk identity kamu.</CardDescription>
      </CardHeader>
      <CardContent>
        <form class="flex gap-2" on:submit|preventDefault={setName}>
          <Input
            bind:value={nameInput}
            placeholder="nama kamu"
            autocomplete="off"
            disabled={!isConnected}
          />
          <Button
            class=""
            type="submit"
            disabled={!isConnected || !nameInput.trim()}
          >
            Simpan
          </Button>
        </form>
      </CardContent>
    </Card>

    <Card>
      <CardHeader>
        <CardTitle>Send Message</CardTitle>
        <CardDescription>Kirim pesan ke room chat realtime.</CardDescription>
      </CardHeader>
      <CardContent>
        <form class="flex gap-2" on:submit|preventDefault={sendMessage}>
          <Input
            bind:value={messageInput}
            placeholder="tulis pesan"
            autocomplete="off"
            disabled={!isConnected}
          />
          <Button
            class=""
            type="submit"
            disabled={!isConnected || !messageInput.trim()}
          >
            Kirim
          </Button>
        </form>
      </CardContent>
    </Card>
  </div>

  <Card>
    <CardHeader>
      <CardTitle>Live Messages ({sortedMessages.length})</CardTitle>
      <CardDescription>Data berasal dari tabel `chat_message`.</CardDescription>
    </CardHeader>
    <CardContent class="pt-0">
      {#if !isReady}
        <p class="text-sm text-muted-foreground">Memuat data realtime...</p>
      {:else if sortedMessages.length === 0}
        <p class="text-sm text-muted-foreground">Belum ada pesan.</p>
      {:else}
        <ul class="space-y-2">
          {#each sortedMessages as message (message.id.toString())}
            <li class="rounded-lg border bg-muted/30 px-3 py-2">
              <div class="flex items-center gap-2">
                <span class="text-sm font-semibold">{message.senderName}</span>
                <span class="text-xs text-muted-foreground">{formatTimestamp(message.sentAt)}</span>
              </div>
              <p class="mt-1 text-sm">{message.body}</p>
            </li>
          {/each}
        </ul>
      {/if}
    </CardContent>
  </Card>
</main>
