# Pemetaan Nama: ntzshell -> ntzshell / ntz -> ntz

File ini adalah acuan tunggal untuk semua perubahan nama pada transformasi
ntzshell menjadi ntzshell (ntz -> ntz). Jangan mengubah nama secara sporadis di
tiap file; semua perubahan harus mengikuti pemetaan di bawah ini.

## 1. Nama proyek

| Lama | Baru |
|------|------|
| ntzshell | ntzshell |
| Ntzshell | Ntzshell |
| NTZSHELL | NTZSHELL |

## 2. Nama crate / folder crate

| Lama | Baru |
|------|------|
| ntz-* | ntz-* |
| ntzson | ntzson |
| (semua crate yang diawali `ntz`) | (diawali `ntz`) |

## 3. Nama binary utama

| Lama | Baru |
|------|------|
| ntz | ntz |

## 4. Path modul Rust (awalan crate)

| Lama | Baru |
|------|------|
| ntz:: | ntz:: |
| ntz_ | ntz_ |
| ntz- | ntz- |

## 5. Repository URL

| Lama | Baru |
|------|------|
| https://github.com/ntzshell/ntzshell | https://github.com/takebox/ntzshell |
| https://www.ntzshell.sh | https://github.com/takebox/ntzshell |

## 6. Nama yang DILARANG diubah

- Nama dependency eksternal (tokio, serde, clap, reedline, ratatui, dst.)
- Nama API sistem operasi
- Kata-kata yang mengandung "ntz" sebagai substring bukan nama proyek (number, null, nucleo, nix, dst.)

## 7. Pengecualian sisa nama lama

String `ntzshell`/`ntz` hanya boleh tersisa di:
- File pemetaan ini (PEMETAAN.md) dan laporan migrasi
- Komentar yang menjelaskan "sebelumnya bernama ntzshell"

Di luar itu, sisa nama lama harus NOL setelah transformasi.

## Aturan untuk replace `ntz` -> `ntz`

HANYA ganti `ntz` menjadi `ntz` dalam konteks berikut:
- `ntz-` (awalan crate) -> `ntz-`
- `ntz_` (awalan modul) -> `ntz_`
- `ntz::` (path Rust) -> `ntz::`
- `ntz` sebagai nama binary/package standalone -> `ntz`
- `ntzson` (nama crate) -> `ntzson`

JANGAN ganti `ntz` di dalam kata lain seperti:
- `number`, `null`, `nucleo`, `nix`, `run`, `ntzson` (kecuali sebagai nama crate yang sudah di-rename)

Perlu dicatat: `ntzshell` adalah nama proyek akhir, sedangkan `ntz` adalah singkatan paket/crate/binary dari ntzshell. Jangan campur keduanya dalam satu konteks yang salah.
