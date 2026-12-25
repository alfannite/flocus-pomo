<div align="center">

<img src="src-tauri/icons/icon.png" alt="Logo Flocus Pomo" width="128" />

# Flocus Pomo

**Timer pomodoro mungil berbentuk widget kaca, lengkap dengan pengendali Spotify.**

![macOS](https://img.shields.io/badge/macOS-12%2B-111?logo=apple&logoColor=white)
![Windows](https://img.shields.io/badge/Windows-belum%20diuji-7c8aa5)
![Linux](https://img.shields.io/badge/Linux-belum%20diuji-7c8aa5)
![Tauri 2](https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white)
[![Lisensi MIT](https://img.shields.io/badge/lisensi-MIT-f3a9c4)](LICENSE)

[Fitur](#fitur) · [Pasang](#pasang) · [Cara pakai](#cara-pakai) · [Tanya jawab](#tanya-jawab) · [Pengembangan](#pengembangan)

<img src="docs/preview.jpg" alt="Widget Flocus Pomo dalam empat warna dan jendela Pengaturan" width="860" />

<sub>Ilustrasi dari antarmuka aplikasi dengan data contoh. Di macOS 26, kacanya memakai Liquid Glass asli.</sub>

</div>

## Apa itu Flocus Pomo?

Teknik pomodoro membagi pekerjaan menjadi sesi fokus pendek yang diselingi istirahat. Flocus Pomo menaruh timernya di layar sebagai widget kecil yang selalu terlihat. Airnya naik perlahan seiring waktu berjalan, dan musik Spotify bisa ikut mulai dan berhenti bersama timer.

Tidak perlu akun atau login. Pengaturan disimpan di komputermu sendiri.

## Fitur

- **Timer pomodoro**: fokus, istirahat, dan istirahat panjang dengan durasi yang bisa diatur.
- **Mode jam**: widget bisa menampilkan jam dan tanggal, format 24 atau 12 jam.
- **Tampilan kaca**: bening atau buram, dengan animasi air dan riak saat disentuh.
- **Bisa disesuaikan**: tiga ukuran, warna kaca, warna angka, empat jenis font, dan ketebalan.
- **Pengendali Spotify**: judul, sampul, putar, jeda, dan ganti lagu langsung dari widget.
- **Musik ikut timer**: lagu diputar saat timer mulai dan berhenti saat dijeda.
- **Tetap tepat saat komputer sleep**: waktu tidur komputer ikut dihitung.

## Pasang

Tidak perlu terminal atau npm. Buka **[halaman Releases](https://github.com/alfannite/flocus-pomo/releases)**, lalu unduh satu file yang sesuai:

| Sistem | File yang diunduh |
|---|---|
| macOS (Intel dan Apple Silicon) | yang berakhiran `.dmg` |
| Windows 10 / 11 | yang berakhiran `-setup.exe` |
| Ubuntu, Debian | yang berakhiran `.deb` |
| Fedora, openSUSE | yang berakhiran `.rpm` |
| Linux lainnya | yang berakhiran `.AppImage` |

> [!NOTE]
> Kalau halamannya masih kosong, rilis pertama sedang disiapkan. Baru versi macOS Intel yang sudah diuji langsung.

### macOS

1. Buka file `.dmg`.
2. Seret **Flocus Pomo** ke folder **Applications**.
3. Buka dari Applications. Saat pertama kali, macOS akan memblokirnya karena aplikasi ini belum punya sertifikat Apple.
4. Buka **Pengaturan Sistem > Privasi & Keamanan**, gulir ke bawah, lalu klik **Tetap Buka**. Ini cukup sekali.

### Windows

1. Klik dua kali file `-setup.exe`.
2. Kalau muncul "Windows protected your PC", klik **More info**, lalu **Run anyway**. Peringatan ini muncul karena aplikasinya belum punya sertifikat penerbit.
3. Ikuti langkahnya sampai selesai, lalu buka **Flocus Pomo** dari menu Start.

### Linux

Buka file `.deb` atau `.rpm` dengan pengelola aplikasi. Untuk `.AppImage`, izinkan file itu dijalankan sebagai program, lalu klik dua kali.

### Mencopot

| Sistem | Caranya |
|---|---|
| macOS | Tutup penuh, lalu pindahkan aplikasinya ke Tong Sampah |
| Windows | **Settings > Apps > Flocus Pomo > Uninstall** |
| Linux | Lewat pengelola aplikasi, atau hapus file AppImage |

## Cara pakai

### Tombol di widget

| Tombol | Fungsi |
|---|---|
| ▶ / ⏸ | Mulai atau jeda timer |
| ↺ | Ulang dari awal |
| ⏭ | Lewati sesi |

Seret widget untuk memindahkannya. Titik di samping tulisan "Fokus" menunjukkan jumlah sesi fokus yang sudah selesai.

### Menu klik kanan

Klik kanan widget untuk memulai timer, melewati sesi, menyembunyikan widget, membuka **Pengaturan…**, atau memilih **Tutup Penuh Flocus**. Widget yang disembunyikan bisa dimunculkan lagi dari ikon di menu bar atau system tray.

### Spotify

1. Pasang [aplikasi desktop Spotify](https://www.spotify.com/download/). Flocus Pomo mendeteksinya sendiri dan memberi tahu bila tidak ada.
2. Di macOS, pilih **Izinkan** saat diminta izin mengendalikan Spotify.
3. Putar lagu. Judul dan tombolnya muncul di widget ukuran Sedang dan Besar.

Dari **Pengaturan > Spotify** kamu bisa membuka lagu yang disukai, riwayat, dan antrean, atau mencari lagu. Semuanya dibuka di aplikasi Spotify. Matikan **Musik ikut timer** kalau tidak ingin lagu mengikuti timer.

### Pengaturan bawaan

| Pengaturan | Nilai awal |
|---|---|
| Fokus | 25 menit |
| Istirahat | 5 menit |
| Istirahat panjang | 15 menit, setiap 4 fokus |
| Mulai sesi berikutnya otomatis | Mati |
| Musik ikut timer | Nyala |

## Dukungan tiap sistem

| | macOS | Windows | Linux |
|---|---|---|---|
| Efek kaca | Liquid Glass di macOS 26, blur di versi lama | Acrylic | Semi transparan tanpa blur |
| Jalur ke Spotify | AppleScript | Kontrol media Windows | MPRIS |
| Perubahan dari Spotify terbaca | Seketika | Sekitar 1 detik | Sekitar 1 detik |
| Status pengujian | Diuji di macOS 26 Intel | Belum dijalankan | Belum dijalankan |

## Tanya jawab

<details>
<summary><b>Kenapa notifikasi tidak muncul di macOS?</b></summary>

macOS menolak notifikasi dari aplikasi tanpa sertifikat Apple. Sebagai gantinya, akhir sesi ditandai dengan bunyi, widget yang muncul kembali, dan ikon Dock yang memantul.
</details>

<details>
<summary><b>Widget bilang "Izin belum diberikan". Bagaimana memperbaikinya?</b></summary>

Buka **Pengaturan Sistem > Privasi & Keamanan > Otomatisasi**, lalu aktifkan **Spotify** untuk Flocus Pomo. Izin ini bisa diminta lagi setelah aplikasi diperbarui.
</details>

<details>
<summary><b>Apa yang terjadi kalau komputer sleep saat timer berjalan?</b></summary>

Waktunya tetap dihitung. Kalau sesi berakhir selama sleep, sesi itu selesai saat komputer bangun, dan sesi berikutnya tidak ikut terlewati.
</details>

<details>
<summary><b>Kenapa daftar playlist-ku tidak tampil di dalam aplikasi?</b></summary>

Untuk itu dibutuhkan login Spotify. Flocus Pomo sengaja tidak memintanya, jadi pemilihan lagu dilakukan di aplikasi Spotify.
</details>

<details>
<summary><b>Terasa berat di komputerku?</b></summary>

Matikan **Animasi air** di Pengaturan. Itu bagian yang paling banyak memakai prosesor.
</details>

## Pengembangan

Bagian ini hanya untuk yang ingin mengubah kodenya.

| Sistem | Yang dibutuhkan |
|---|---|
| Semua | [Node.js](https://nodejs.org) 20.19+ atau 22.12+, dan [Rust](https://rustup.rs) |
| macOS | Xcode Command Line Tools (`xcode-select --install`). Aplikasi Xcode tidak perlu |
| Windows | [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/), pilih "Desktop development with C++" |
| Linux | WebKitGTK 4.1 dan pustaka pendukung, lihat [panduan Tauri](https://v2.tauri.app/start/prerequisites/#linux) |

```bash
git clone https://github.com/alfannite/flocus-pomo.git
cd flocus-pomo
npm install
npm run tauri dev   # jalankan dengan muat ulang otomatis
npm test            # tes logika timer, pengaturan, dan Spotify
```

Untuk membuat installer sendiri, tambahkan jenis paket sesuai sistemmu. Hasilnya ada di `src-tauri/target/release/bundle/`.

```bash
npm run tauri build -- --bundles app,dmg            # macOS
npm run tauri build -- --bundles nsis               # Windows
npm run tauri build -- --bundles deb,rpm,appimage   # Linux
```

Dibuat dengan [Tauri 2](https://v2.tauri.app) (Rust), Vite, dan JavaScript tanpa framework.

```text
index.html, src/widget.*      Widget
settings.html, src/settings.* Jendela Pengaturan
src/music.js                  Tampilan pemutar, dipakai keduanya
src/ripple.js                 Riak air (WebGL)
src-tauri/src/timer.rs        Logika timer
src-tauri/src/player/         Spotify untuk tiap sistem
src-tauri/src/notify.rs       Penanda akhir sesi
src-tauri/icons/icon.svg      Logo sumber
```

Setelah mengubah logo, jalankan `npx tauri icon src-tauri/icons/icon.svg`.

Workflow [`build.yml`](.github/workflows/build.yml) membuat installer untuk ketiga sistem dan menaruhnya di draft release. Jalankan manual dari tab **Actions**, atau push tag `v*`.

## Berkontribusi

Laporan masalah dan usulan diterima lewat [Issues](https://github.com/alfannite/flocus-pomo/issues). Sebutkan sistem operasi dan versinya. Hasil uji coba di Windows dan Linux sangat membantu.

Untuk mengirim perubahan kode:

1. Fork repo ini dan buat branch baru.
2. Pastikan `npm test` lulus. Tambahkan tes kalau mengubah logika timer.
3. Buka pull request dengan penjelasan singkat.

## Lisensi

[MIT](LICENSE) © 2026 alfannite

Proyek ini tidak berafiliasi dengan Spotify. "Flocus" juga dipakai oleh produk lain yang tidak terkait, jadi nama aplikasi ini masih sementara.
