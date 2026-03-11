# sveltekit-spacetime

Starter SvelteKit yang sudah ditambah modul **SpaceTimeDB (Rust)**.

## Lokasi modul Rust SpaceTimeDB

- Module path: `spacetimedb`
- Source reducer/table: `spacetimedb/src/lib.rs`

## Prasyarat

- SpaceTimeDB CLI (`spacetime`)
- Rust toolchain (`cargo`, `rustc`)

## Perintah yang tersedia

```sh
# Jalankan app SvelteKit
bun run dev

# Build modul Rust SpaceTimeDB
bun run stdb:build

# Publish modul ke SpaceTimeDB
bun run stdb:publish

# Publish modul ke SpaceTimeDB lokal
bun run stdb:publish:local

# Generate TypeScript client bindings (output: src/module_bindings)
bun run stdb:generate
```

## Tutorial Start Local

Ikuti langkah ini untuk menjalankan SpaceTimeDB lokal dan app SvelteKit.

1. Pastikan dependency sudah siap.

```sh
bun install
spacetime version
rustc --version
```

2. Jalankan server SpaceTimeDB lokal di terminal pertama.

```sh
spacetime start --listen-addr 127.0.0.1:3000
```

3. Publish module ke server lokal di terminal kedua (dari root project ini).

```sh
bun run stdb:build
bun run stdb:publish:local
```

4. Generate TypeScript client bindings ke `src/module_bindings`.

```sh
bun run stdb:generate
```

5. Jalankan web app SvelteKit.

```sh
bun run dev
```

6. Buka app di browser.

```text
http://localhost:5173
```

Jika reducer/table di `spacetimedb/src/lib.rs` berubah, jalankan ulang:

```sh
bun run stdb:build
bun run stdb:publish:local
bun run stdb:generate
```

## Catatan reducer bawaan

Modul contoh ini menyediakan:

- `set_name(name: String)`
- `send_message(body: String)`
- Tabel publik `player_name` dan `chat_message`
