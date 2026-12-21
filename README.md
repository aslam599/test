# Meteor Horizon

Mod client Horizon (format native lama / horizon-mixins bundle) dengan lima
modul gaya Meteor Client:

- **Hitboxes** — box target diperbesar (expand 0–1, default 0.1) untuk
  aiming; target Players / All living, opsi cuma pas pegang senjata.
- **Attribute Swap** — sebelum hit, swap ke slot lain (Simple: slot tetap;
  Smart: enchant damage tertinggi / durability saver), swap-back dengan
  delay, opsi swap-on-miss.
- **Better Tooltips** — isi shulker box, info food, durability angka,
  item id (opsional).
- **Freecam** — kamera bebas WASD + jump/sneak, sprint 3x, mouse memutar
  kamera (player tidak ikut muter), mati otomatis kalau kena damage.
- **Inventory Tweaks** — sorting, steal, dump (keybind), shift+drag
  quick-move, delay aksi.

## Install (Horizon Offline Launcher, Nightly 280c0ed)

1. Di launcher: instance → **Mods** → **Add mods** → paste link repo ini:
   `https://github.com/aslam599/meteor_horizon`
2. Klik **Add from GitHub**, setujui trust native code.
3. Nyalakan **Meteor Horizon** (dan Mod Menu kalau mau), lalu **Play**.
   Build pertama compile game dari source, bisa beberapa menit.
4. Setting: in-game **Options > Mods > Meteor Horizon** — klik tombol
   untuk ganti nilai. Keybind toggle/sort/steal/dump di-bind di halaman
   yang sama (default belum terikat).

## Format

Bundle horizon-mixins lama: `mixins/meteor_horizon/horizon-mixin.toml`
+ helper `.rs`, dipin ke Horizon `280c0ed1227262fda4972902acc7302334e3574d`
(Nightly 280c0ed, game 26.3, NATIVE_HOOKS_API 411). Launcher mem-pack
folder ini jadi `.hnmod` dan meng-compile game dengan mod ini di dalamnya.

Versi format baru (`.hmod` / `horizon-mod.toml`, untuk launcher resmi
terbaru) ada di folder proyek terpisah dan tidak dipakai di repo ini.

## Keterbatasan yang diketahui

- Belum teruji in-game; compile/package mengikuti format bundle lama.
- Hitboxes bekerja lewat raycast expand saat attack (bukan mengubah box
  render/outline entity).
- Smart swap tidak punya shield-breaker (deteksi blocking target tidak
  tersedia di API lama); durability saver + enchant tertinggi jalan.
- Anti-drop tidak diport (tidak ada hook cancel drop yang aman di format
  lama).
- Tooltip food hanya muncul kalau komponen `minecraft:food` ada di stack;
  isi bundle belum ditampilkan (shulker box jalan).
- Freecam: chunk tetap load di sekitar player, jauh-jauh lihat void.
