# Meongklik

Meongklik menggantikan pointer mouse di Windows dengan kucing kecil. Titik kecil menandai posisi klik, dan kucingnya lari di sampingnya.

Ditulis dengan Rust. Hasilnya satu file exe yang bisa jalan sendiri, dan memorinya sekitar setengah MB.

**[Unduh dan install](#cara-install)** · [Cara pakai](#cara-pakai) · [Privasi](#privasi)

![Semua gerakan kucing](gerakan.gif)

## Yang bisa dia lakukan

| Yang lu lakukan | Kucingnya |
|---|---|
| Gerakin mouse | Jalan, lari, kadang nerkam |
| Klik | Nepuk pakai kaki |
| Drag | Gelantungan, gigit barangnya sambil lari, atau gigit sambil gelantungan, gantian tiap drag |
| Scroll | Menggulung |
| Gosok pelan di badannya | Dielus sampai keluar hati |
| Goyang mouse kencang | Pusing, lalu jatuh |
| Ngetik | Ikut ngetik di laptop mini |
| Ubah volume | MEOW |
| Putar lagu | Joget |
| Diam | Duduk, mandi, ngantuk, lalu tidur |

Dia juga kepanasan kalau CPU komputer kerja berat, dan ikut nunggu kalau Windows lagi loading.

![Tiga gaya waktu drag](art/drag.gif)

## Cara install

Butuh Windows 11 64-bit.

1. Unduh **[meongklik.exe](https://github.com/Yenvys/Meongklik/releases/latest/download/meongklik.exe)**.
2. Pindahkan ke tempat yang tetap, misalnya folder Documents.
3. Klik dua kali. Jendela setting terbuka dan pointer lu jadi kucing.

Windows bisa menampilkan peringatan **Windows protected your PC**, karena aplikasinya belum punya tanda tangan resmi. Kalau lu percaya file-nya, klik **More info**, lalu **Run anyway**. Kalau ragu, [buat sendiri dari kodenya](#buat-sendiri-dari-kode).

**Mau ikonnya di Desktop?** Klik kanan `meongklik.exe`, pilih **Show more options**, **Send to**, lalu **Desktop (create shortcut)**.

Biar nyala terus tiap komputer hidup, nyalakan **Jalan saat Windows nyala** di jendela setting. Kalau file exe-nya dipindah lagi, nyalakan ulang.

**Mau ganti ke versi baru?** Keluar dulu dari kucingnya, lalu timpa file lama dengan yang baru. Setting lu tetap ada.

## Cara pakai

Ikon kucing muncul di dekat jam. Klik kiri membuka setting, klik kanan membuka menu.

<img src="art/setting.png" alt="Jendela setting: enam warna, tiga ukuran, joget, jalan saat Windows nyala, dan jeda" width="320">

- **Jeda dan lanjut:** `Ctrl+Alt+K`. Pointer aslinya kembali selama dijeda.
- **Berhenti:** klik kanan ikonnya, lalu Keluar.
- **Fullscreen:** kucing sembunyi sendiri waktu ada game atau video fullscreen.
- **Pointer masih berupa titik** setelah aplikasinya dimatikan paksa: buka lagi, lalu Keluar.

### Cara hapus

1. Matikan **Jalan saat Windows nyala** di jendela setting.
2. Klik **Matikan kucing**, lalu hapus `meongklik.exe`.
3. Kalau mau setting-nya ikut hilang, jalankan `reg delete HKCU\Software\Meongklik /f` di PowerShell.

## Seberapa ringan

Diukur di satu PC Windows 11, dengan angka yang sama seperti di Task Manager:

| Kondisi | Memori | CPU |
|---|---|---|
| Diam | 0,35–0,56 MB | di bawah 0,1% |
| Lari terus, mouse 1000 Hz | 0,39–0,59 MB | 0,34–0,48% |
| Drag | 0,40–0,46 MB | di bawah 0,2% |

Waktu baru dibuka, memorinya sempat 1,5–2 MB selama kurang dari 0,2 detik.

## Privasi

Aplikasinya tidak memakai internet dan tidak merekam apa pun.

- **Keyboard:** dia cuma tahu ada ketikan, bukan tombol apa yang ditekan.
- **Suara:** yang dibaca cuma keras-pelannya suara speaker, bukan isinya. Mikrofon tidak dipakai.
- **Yang disimpan:** pilihan setting, di registry Windows (`HKCU\Software\Meongklik`). Kalau jalan otomatis dinyalakan, ada satu entri lagi di kunci `Run`.

## Batasan

- Kucing cuma tahu tombol mouse ditahan sambil digeser. Gaya drag juga muncul saat memblok teks atau memindahkan jendela.
- Video atau game yang suaranya nyambung terus bisa dikira lagu. Jogetnya bisa dimatikan di setting.
- Belum dites di Windows 10, layar berskala di atas 100%, dan dua monitor.

## Buat sendiri dari kode

Ini cuma perlu kalau lu nggak mau pakai file yang sudah jadi.

### 1. Pasang alatnya

Buka **PowerShell** dari menu Start, lalu jalankan dua perintah ini satu per satu:

```powershell
winget install Rustlang.Rustup
```

```powershell
winget install BrechtSanders.WinLibs.POSIX.UCRT
```

**Tutup PowerShell, lalu buka lagi** supaya alat yang baru dipasang terbaca. Setelah itu:

```powershell
rustup toolchain install stable-gnu
```

### 2. Unduh Meongklik

1. Di halaman ini, klik tombol hijau **Code**, lalu **Download ZIP**.
2. Klik kanan file ZIP-nya, lalu pilih **Extract All**.

### 3. Buat aplikasinya

1. Buka folder hasil ekstrak sampai kelihatan file `Cargo.toml`.
2. Klik kolom alamat di atas folder, ketik `powershell`, lalu tekan Enter.
3. Jalankan:

```powershell
cargo +stable-gnu build --release
```

Selesai kalau muncul tulisan `Finished`. File jadinya ada di folder `target`, lalu `release`. `meongklik.exe` bisa jalan sendiri, jadi boleh dipindah dan sisanya dihapus.

### Kalau ada masalah

| Yang muncul | Solusinya |
|---|---|
| `cargo` atau `rustup` *is not recognized* | Tutup semua jendela PowerShell, lalu buka lagi |
| `link.exe` *not found* | Pakai perintah yang ada `+stable-gnu`-nya |
| `dlltool.exe` *program not found*, atau `windres gagal` | WinLibs belum terpasang atau PowerShell belum dibuka ulang. Ulangi langkah 1 |
| *The system cannot find the path specified* | Alamat foldernya kepanjangan. Pindahkan ke tempat yang pendek, misalnya `C:\Meongklik` |
| *failed to remove file* waktu dibuat ulang | Kucingnya masih jalan. Klik kanan ikonnya di dekat jam, lalu Keluar |

## Buat yang mau ngoprek

```powershell
git clone https://github.com/Yenvys/Meongklik.git
cd Meongklik
cargo +stable-gnu test
```

| Tempat | Isi |
|---|---|
| `src/cat.rs` | Aturan tingkah dan gerak |
| `src/main.rs` | Jendela kucing, tray, dan input |
| `src/panel.rs` | Jendela setting |
| `art/cat.py` | Model dan pose kucing, dirender dengan Blender |
| `art/meongklik.ico` | Ikon file exe |

Gambar kucingnya sudah jadi di `art/cat.bin`, jadi Blender cuma perlu kalau mau mengubah posenya. Dites dengan Blender 5.3:

```powershell
blender -b --factory-startup -P art/cat.py -- gambar art/cat.bin
blender -b --factory-startup -P art/cat.py -- ikon art/meongklik.ico
```

## Inspirasi

- **Kucing hitamnya:** meme kucing hitam, yang [katanya bawa sial padahal mukanya polos](https://www.yahoo.com/lifestyle/articles/23-black-cat-memes-prove-080000438.html).
- **Kucing jadi pointer:** idenya dari [Cat cursor](https://catcursor.space). Proyek ini tidak ada hubungannya dengan mereka. Kode, model, dan gambarnya dibuat sendiri.
