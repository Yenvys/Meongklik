# Meongklik

Meongklik menggantikan pointer mouse di Windows dengan kucing kecil. Titik kecil menandai posisi klik, dan kucingnya lari di sampingnya.

Ditulis dengan Rust. Hasilnya satu file exe yang bisa jalan sendiri, dan waktu jalan memorinya biasanya sekitar setengah MB.

**[Unduh dan install](#cara-install)** · [Cara pakai](#cara-pakai) · [Privasi](#privasi)

![Gerakan dasar kucing hitam: diam, jalan, lari, duduk, loading, tidur, ditepuk, dielus, ngetik, joget, dan lainnya](gerakan.gif)

## Yang bisa dia lakukan

![Dua belas tingkah kucing: kaget terbang, nyapa, ngambek, lapar, makan, nyehehe, melet, huh, memelas, kejar ekor, kedip sebelah, dan nempel ke layar](art/tingkah.gif)

Kalau lu ngapa-ngapain:

| Yang terjadi | Kucingnya |
|---|---|
| Buka aplikasinya, atau balik lagi setelah 5 menit nggak nyentuh komputer | Nyapa |
| Gerakin mouse | Jalan, lari, kadang nerkam |
| Terkamannya sampai ke pointer | Kadang nyehehe (1 dari 3) |
| Klik | Nepuk pakai kaki |
| Klik 5 kali dalam 3 detik di badannya | Ngambek, sampai dielus atau selesai sendiri |
| Klik waktu dia tidur | Kaget terbang |
| Suara keras mendadak setelah 30 detik hening | Kaget terbang, paling sering 2 menit sekali |
| Drag | Gelantungan, gigit barangnya sambil lari, atau gigit sambil gelantungan, gantian tiap drag |
| Scroll | Menggulung |
| Gosok pelan di badannya | Dielus sampai keluar hati |
| Goyang mouse kencang | Pusing, jatuh, lalu ngambek |
| Ngetik | Ikut ngetik di laptop mini |
| Ngetik 20 detik atau lebih, lalu berhenti 2 detik tanpa nyentuh mouse | Huh?, paling sering 5 menit sekali |
| Ubah volume | MEOW |
| Putar lagu | Joget |
| Lagunya berhenti setelah dia joget minimal 20 detik | Melet |
| Colok charger waktu baterai 20% ke bawah | Makan |

Kalau lu diam, dia duduk, lalu ngantuk dan tidur. Selagi duduk, ini yang bisa muncul sendiri:

| Kapan | Kucingnya |
|---|---|
| Kadang-kadang | Mandi, penasaran, kedip |
| Tiap 15–30 detik | Kedip sebelah |
| Tiap 25–60 detik | Kejar ekor |
| Setengah jam nggak dielus | Memelas, sampai dielus atau selesai sendiri |
| Baterai 20% ke bawah dan nggak dicas | Lapar, diulang tiap 2 menit |
| 20 detik nggak ada input sama sekali | Kadang nempel ke layar (1 dari 3), paling sering 10 menit sekali |

Waktu nempel ke layar, kucingnya jadi besar, tapi klik lu tetap tembus dan dia balik ke ukuran biasa begitu ada input. Nggak muncul waktu fullscreen atau dijeda. Kalau jogetnya menyala, dia juga nggak muncul selama ada lagu. Mau dimatikan: sakelar **Nempel ke layar** di jendela setting atau menu ikonnya.

Kalau pointernya menjauh, dia berhenti bertingkah dan lari menyusul. Dia juga kepanasan kalau CPU komputer kerja berat, dan ikut nunggu kalau Windows lagi loading. Suara keras cuma terdengar kalau jogetnya menyala.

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

<img src="art/setting.png" alt="Jendela setting: enam warna, tiga ukuran, joget, nempel ke layar, jalan saat Windows nyala, dan jeda" width="320">

- **Jeda dan lanjut:** `Ctrl+Alt+K`. Pointer aslinya kembali selama dijeda.
- **Berhenti:** klik kanan ikonnya, lalu Keluar.
- **Fullscreen:** kucing sembunyi sendiri waktu ada game atau video fullscreen.
- **Pointer masih berupa titik** setelah aplikasinya dimatikan paksa: buka lagi, lalu Keluar.

### Cara hapus

1. Matikan **Jalan saat Windows nyala** di jendela setting.
2. Klik **Matikan kucing**, lalu hapus `meongklik.exe`.
3. Kalau mau setting-nya ikut hilang, jalankan `reg delete HKCU\Software\Meongklik /f` di PowerShell.

## Seberapa ringan

Diukur di satu PC Windows 11 dengan 8 inti, pakai angka yang sama seperti di Task Manager. Mouse-nya digerakkan naskah tes, dan rentangnya mencakup ketiga ukuran kucing.

| Kondisi | Memori | CPU |
|---|---|---|
| Diam, termasuk tidur | 0,05–0,79 MB | di bawah 0,1% |
| Lari terus | 0,07–0,67 MB | 0,14–0,40% |
| Drag | 0,27–0,75 MB | 0,09–0,51% |
| Tingkah baru | 0,18–0,77 MB | rata-rata di bawah 0,2% |
| Nempel ke layar | 0,17–0,90 MB | 0,11–0,30% |

Yang paling boros waktu nempel ke layar di ukuran Sedang dan Besar. Di tes yang mengulang nempel puluhan kali, puncaknya hampir selalu di sekitar 0,9 MB, dan sekali menyentuh 1,0 MB. Angka yang kecil muncul sesaat setelah aplikasinya melepas sisa memori.

Yang bisa lewat 1 MB cuma dua: sekejap waktu baru dibuka atau ditutup (sampai 1,7 MB, sekitar 0,1 detik), dan selama jendela setting terbuka (sekitar 1,8 MB).

## Privasi

Aplikasinya tidak memakai internet dan tidak merekam apa pun.

- **Keyboard:** dia cuma tahu ada ketikan, bukan tombol apa yang ditekan.
- **Suara:** yang dibaca cuma keras-pelannya suara speaker, bukan isinya. Mikrofon tidak dipakai.
- **Mouse:** posisi pointer, bentuknya, klik, dan scroll, supaya kucingnya bisa bereaksi.
- **Baterai:** isinya dan dicolok atau nggak, cuma buat milih tingkah.
- **Lama nggak ada input:** dihitung dari kapan input terakhir dan kapan layarnya terkunci, cuma buat milih tingkah.
- **Komputernya:** beban CPU (buat kepanasan), dan ukuran serta jenis jendela paling depan (buat tahu lagi fullscreen).
- **Yang disimpan:** pilihan setting, di registry Windows (`HKCU\Software\Meongklik`). Kalau jalan otomatis dinyalakan, ada satu entri lagi di kunci `Run`.

## Batasan

- Kucing cuma tahu tombol mouse ditahan sambil digeser. Gaya drag juga muncul saat memblok teks atau memindahkan jendela.
- Video atau game yang suaranya nyambung terus bisa dikira lagu. Jogetnya bisa dimatikan di setting.
- Waktu lu nonton video yang nggak fullscreen dan mouse-nya diam, kucing besar bisa nutupin sekitar 5 detik. Gerakin mouse, dia balik kecil.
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
| `art/effects.py` | Efek 2D dan urutan gambar tingkah, misalnya HAI, piring, dan tanda marah |
| `art/bake.py` | Mengecilkan hasil render dan memadatkannya jadi `art/cat.bin` |
| `art/meongklik.ico` | Ikon file exe |

Gambar kucingnya sudah jadi di `art/cat.bin`, jadi Blender cuma perlu kalau mau mengubah posenya. Dites dengan Blender 5.3. Padatkan butuh Python dengan numpy:

```powershell
blender -b --factory-startup -P art/cat.py -- gambar target/gambar
python art/bake.py padat target/gambar art/cat.bin
blender -b --factory-startup -P art/cat.py -- ikon art/meongklik.ico
```

## Inspirasi

- **Kucing hitamnya:** meme kucing hitam, yang [katanya bawa sial padahal mukanya polos](https://www.yahoo.com/lifestyle/articles/23-black-cat-memes-prove-080000438.html).
- **Kucing jadi pointer:** idenya dari [Cat cursor](https://catcursor.space). Proyek ini tidak ada hubungannya dengan mereka. Kode, model, dan gambarnya dibuat sendiri.
