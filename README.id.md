<div align="right">

[English](README.md) · **Bahasa Indonesia**

</div>

# Praktikin: praktik dokter mandiri yang jalan tanpa internet, dengan rekam medis terenkripsi

[![Tauri](https://img.shields.io/badge/Tauri-24C8D8?style=flat-square&logo=tauri&logoColor=white)](#tech-stack)
[![Rust](https://img.shields.io/badge/Rust-000000?style=flat-square&logo=rust&logoColor=white)](#tech-stack)
[![Svelte](https://img.shields.io/badge/Svelte-FF3E00?style=flat-square&logo=svelte&logoColor=white)](#tech-stack)
[![SQLite](https://img.shields.io/badge/SQLite-003B57?style=flat-square&logo=sqlite&logoColor=white)](#tech-stack)

Praktikin mengelola satu praktik: antrean, rekam medis SOAP, resep dengan peringatan interaksi obat, tagihan dan tarif, stok obat, rujukan, dan surat cetak, dengan data pasien terenkripsi dan hak akses yang terkendali. Resepsionis mendaftarkan pasien dan mengatur antrean. Dokter membuka rekam medis, menulis catatan SOAP, meresepkan dengan pemeriksaan alergi dan interaksi, lalu menutup kunjungan. Tagihan, stok obat, dan surat dihasilkan dari kunjungan yang sama. Semuanya disimpan lokal, terenkripsi, dan dicadangkan terjadwal.

**Bentuk produk:** aplikasi desktop offline (Tauri dengan inti Rust dan antarmuka Svelte) untuk praktik dokter mandiri atau klinik pratama, dengan database SQLite terenkripsi di komputer klinik dan cadangan terjadwal.

> **Catatan hukum.** Rekam medis adalah data kesehatan yang sensitif. Ketentuan hukum yang berlaku untuk penyimpanan, retensi, pembagian, dan ekspornya (masa simpan rekam medis, persetujuan pasien, aturan pelindungan data pribadi) **belum** diperiksa. Pemilik harus mengonfirmasinya dengan penasihat hukum sebelum aplikasi dipakai untuk pasien sungguhan.

## Daftar isi

- [Latar belakang](#latar-belakang)
- [Peran dan hak akses](#peran-dan-hak-akses)
- [Fitur](#fitur)
- [Manfaat](#manfaat)
- [Referensi desain](#referensi-desain)
- [Arsitektur](#arsitektur)
- [Tech stack](#tech-stack)
- [Model data](#model-data)
- [Alur utama](#alur-utama)
- [Keamanan dan keandalan](#keamanan-dan-keandalan)
- [Pengujian](#pengujian)
- [Fase pengembangan](#fase-pengembangan)
- [Kustomisasi](#kustomisasi)
- [Status](#status)
- [Memulai](#memulai)
- [Penulis](#penulis)

## Latar belakang

Rekam medis tersimpan di map kertas atau spreadsheet tanpa kata sandi. Riwayat alergi tidak terlihat saat meresepkan, stok obat dihitung manual, dan tarif berbeda antara pasien umum dan pasien berasuransi. Internet klinik tidak bisa diandalkan, sementara data pasien sangat sensitif.

Praktik kecil butuh sistem yang tetap jalan saat internet mati dan tidak menyerahkan data pasien kepada pihak lain. Rekam yang rapi mempercepat pemeriksaan, mengurangi kesalahan resep, dan memudahkan penagihan dan pelaporan.

## Peran dan hak akses

Satu pemesan per instalasi, bukan multi-tenant: satu praktik, satu berkas database terenkripsi di satu komputer utama. Peran adalah kontrol akses di dalam praktik itu dan dipaksakan di inti Rust: setiap perintah Tauri memeriksa peran pengguna yang masuk sebelum menyentuh data. Menyembunyikan layar di antarmuka Svelte tidak pernah menjadi kontrolnya.

| Peran | Siapa | Boleh | Tidak boleh |
| --- | --- | --- | --- |
| **Dokter** | Dokter yang berpraktik | Membuka dan menulis rekam medis, menandatangani catatan dan addendum, meresepkan, memesan surat, melihat peringatan alergi dan interaksi, mengekspor data pasien atas permintaan, melihat laporan klinis | Menghapus catatan yang sudah ditandatangani, mengubah log audit, mengubah tarif atau mengelola pengguna |
| **Perawat** | Perawat klinik | Mencatat tanda vital dan status antrean, melihat rekam pasien di antreannya, menyiapkan (bukan menandatangani) draf catatan | Menandatangani catatan, meresepkan, melihat tagihan, mengubah tarif |
| **Resepsionis** | Meja depan | Mendaftarkan pasien, mengatur antrean dan janji, melihat identitas, antrean, dan status tagihan | Melihat isi SOAP, diagnosis, atau resep, mengubah stok |
| **Kasir** | Petugas penagihan (boleh resepsionis) | Membuat dan melunasi tagihan, menerbitkan kuitansi, mencatat pembayaran, piutang, kuitansi pembalik | Melihat isi SOAP, memberi diskon tanpa hak akses khusus, mengubah tarif |
| **Pemilik** | Pemilik praktik (boleh dokter) | Tarif, formularium, tabel interaksi, templat surat, pengguna dan peran, penghapusan stok, cadangan dan pemulihan, laporan keuangan | Membaca rekam medis kecuali juga dokter, menghapus atau mengubah log audit |

Hak akses tetap per peran dan dipaksakan pada setiap panggilan di inti Rust. Setiap pembukaan rekam ditulis ke log audit (siapa, pasien mana, kapan); aksi sensitif (diskon, pembalikan tagihan, penghapusan stok, ekspor data pasien, pemulihan cadangan, perubahan peran) juga mencatat alasan. Log audit tidak dapat diubah atau dihapus dari aplikasi.

## Fitur

**Pendaftaran dan antrean**
- Data pasien dengan nomor rekam medis unik; pencarian menurut nama dan tanggal lahir memperingatkan kemungkinan duplikat sebelum disimpan, dan dua rekam hanya dapat digabung oleh pemilik dengan catatan audit.
- Antrean harian dengan status menunggu, dipanggil, diperiksa, selesai; pasien darurat dapat didahulukan dengan alasan tercatat.
- Janji bertanggal waktu opsional; pasien yang tidak datang ditandai tanpa menghapus janji.
- Pasien yang dipanggil dua kali dan tidak ada dikembalikan ke akhir antrean satu kali, lalu ditandai tidak hadir.
- Nomor antrean diulang tiap hari dan nomor tidak dipakai ulang dalam hari yang sama.

**Rekam medis SOAP**
- Catatan subjektif, objektif, asesmen, dan rencana; tanda vital terstruktur (suhu, nadi, tekanan darah, SpO2) dengan validasi rentang wajar yang memperingatkan, tidak memblokir.
- Alergi tampil sebagai banner merah di setiap layar kunjungan; tidak dapat disembunyikan.
- Diagnosis dengan kode ICD-10 dari daftar lokal; asesmen wajib diisi sebelum catatan ditandatangani.
- Catatan yang ditandatangani terkunci; koreksi lewat addendum bercap waktu dan penulis, bukan menimpa.
- Draf kunjungan tersimpan otomatis tiap beberapa detik sehingga tidak hilang saat listrik padam, dan draf yang dipulihkan ditandai jelas.
- Tampilan riwayat pasien mendaftar kunjungan, diagnosis, dan resep sebelumnya berurutan waktu.

**Resep dan pemeriksaan interaksi**
- Obat dari formularium lokal dengan dosis, aturan pakai, dan jumlah; stok tersedia terlihat saat meresepkan.
- Pemeriksaan alergi: obat satu golongan dengan alergi pasien memunculkan peringatan kritis yang meminta alasan tertulis (memperingatkan, tidak memblokir).
- Pemeriksaan interaksi sederhana dari tabel pasangan obat yang dipelihara pemilik; tabel itu tidak menggantikan pertimbangan dokter dan versinya ditampilkan pada peringatan.
- Obat yang kedaluwarsa atau tanpa stok ditandai saat meresepkan; resep tetap dapat ditulis untuk obat yang dibeli di tempat lain.
- Resep dicetak atau dijadikan PDF; obat racikan dicatat per komponen.

**Tagihan dan tarif**
- Tarif untuk pemeriksaan, tindakan, dan obat; kelompok pasien umum dan berasuransi dengan tarif berbeda.
- Tagihan dibuat dari kunjungan; diskon memerlukan alasan dan hak akses khusus.
- Pembayaran tunai, transfer, atau kartu dicatat manual (tidak ada sistem pembayaran yang terintegrasi); pembayaran sebagian dan piutang didukung.
- Kuitansi bernomor berurutan tanpa celah; pembatalan membuat kuitansi pembalik, bukan penghapusan.
- Uang berupa rupiah bulat.

**Stok obat**
- Penerimaan obat dengan nomor batch dan tanggal kedaluwarsa; pengeluaran mengikuti kedaluwarsa terdekat lebih dulu.
- Obat kedaluwarsa tidak dapat diresepkan atau dikeluarkan; peringatan muncul 60 hari sebelumnya.
- Stok opname dengan selisih dan alasan tercatat; batas minimum menghasilkan daftar pesanan.
- Penghapusan obat kedaluwarsa atau rusak hanya oleh pemilik dan disertai alasan.

**Rujukan dan surat**
- Surat rujukan, surat sakit, dan surat keterangan sehat dari templat dengan data kunjungan; dokter meninjau dan menandatangani sebelum dicetak, dan cetak ulang ditandai sebagai salinan.
- Surat bernomor berurutan.

**Cadangan dan pemulihan**
- Cadangan terenkripsi terjadwal ke disk eksternal atau folder tujuan; cadangan yang gagal atau terlambat menampilkan peringatan di layar.
- Pemulihan hanya oleh pemilik, memeriksa integritas cadangan sebelum mengganti apa pun, dan menyimpan berkas saat ini di samping.

**Privasi dan hak akses**
- Dokter melihat rekam medis; resepsionis hanya melihat identitas, antrean, dan tagihan, bukan isi SOAP.
- Setiap pembukaan rekam dicatat di log audit (siapa, pasien mana, kapan); log tidak dapat diubah dari aplikasi.
- Ekspor data pasien atas permintaan pasien dilakukan dokter dan dicatat.
- Tidak ada data pasien yang keluar dari komputer: tidak ada sinkron awan, analitik, atau fitur AI.

**Administrasi**
- Pengguna, peran, dan penggantian kata sandi; pengguna yang terkunci dibuka oleh pemilik.
- Kop surat praktik, tarif, formularium, daftar diagnosis lokal, dan tabel interaksi dipelihara pemilik.

## Manfaat

**Bagi pemilik praktik:** rekam yang rapi dan aman, resep lebih aman, stok dan tagihan tanpa catatan ganda, dan tetap jalan saat internet mati.

**Bagi pasien:** riwayat dan alergi diperhitungkan, antrean tertib, dan surat selesai di tempat.

## Referensi desain

Mengikuti `../../refrensi-design/web/dashboard/dashboard-pulse-clinic-consultation.png`. Yang tampak di gambar: sidebar putih dengan grup menu (Overview, Care, Consulting Room, Account) berisi Today, Patients, Appointments, Queue, Prescriptions, Referrals; header nama pasien dengan usia dan nomor rekam; banner alergi merah muda di atas isi kunjungan; kartu catatan SOAP dengan empat isian dan tombol Save draft dan Sign note (hitam); panel kanan dengan obat berstatus Draft dan peringatan kritis yang meminta alasan tertulis, pemeriksaan yang diminta, dan diagnosis dengan kode ICD; daftar kunjungan sebelumnya dengan lencana Signed; palet hampir monokrom dengan merah hanya untuk bahaya. Dipinjam: banner alergi permanen, peringatan yang memperingatkan tetapi tidak memblokir, penandatanganan catatan, dan gaya tenang berwarna sedikit. Acuan gaya, bukan disalin persis.

## Arsitektur

```mermaid
flowchart LR
    A["UI Svelte"] -- "Perintah Tauri" --> B["Inti Rust<br/>(pemeriksaan peran)"]
    B --> C[("SQLite + SQLCipher<br/>satu berkas")]
    B --> D["Modul PDF dan cetak"]
    B --> E["Log audit<br/>tabel khusus, hanya tambah"]
    B --> F["Penjadwal cadangan terenkripsi"] --> G["Disk eksternal"]
    B --> H["Penyimpanan kredensial sistem<br/>(kunci database)"]
```

## Tech stack

Pemakai bekerja di satu komputer di ruang periksa, sering tanpa internet, dengan data yang tidak boleh keluar. Aplikasi harus ringan di komputer tua dan berjalan tanpa server.

| Lapisan | Teknologi | Alasan |
| --- | --- | --- |
| Aplikasi desktop | Tauri 2 (Rust) | Paket kecil dan hemat memori di komputer klinik tua; tanpa browser bawaan seberat Electron. |
| UI | Svelte 5 dengan Vite dan TypeScript | UI ringan dan responsif untuk formulir rekam yang panjang. |
| Database | SQLite terenkripsi SQLCipher (`rusqlite`) | Satu berkas lokal, tanpa server, terenkripsi saat disimpan; cocok untuk satu komputer. |
| Kunci enkripsi | Diturunkan dari kata sandi dan disimpan di penyimpanan kredensial sistem | Berkas database yang dicuri tidak dapat dibuka. |
| Cadangan | Ekspor terenkripsi terjadwal ke disk eksternal atau folder tujuan | Pemulihan setelah komputer rusak tanpa bergantung pada internet. |
| Cetak dan PDF | Pembuatan PDF di sisi Rust | Resep dan surat tercetak tanpa layanan luar. |
| Kualitas | `cargo test`, clippy, rustfmt, Vitest, svelte-check | Tes dan pemeriksaan statis di CI. |

## Model data

Patient, Allergy, Appointment, QueueEntry, Visit, SOAPNote, Addendum, VitalSigns, Diagnosis, Drug, Batch, StockMovement, Prescription, PrescriptionItem, InteractionPair, Rate, Bill, Payment, Referral, Letter, Backup, User, AuditLog.

## Alur utama

- **Kunjungan:** terdaftar → antre → dipanggil → diperiksa → catatan ditandatangani → resep dan tagihan → dibayar → selesai.
- **Koreksi:** catatan yang ditandatangani tidak pernah diedit; addendum ditambahkan dengan waktu dan penulis.
- **Meresepkan:** pemeriksaan alergi dan interaksi berjalan lebih dulu; peringatan kritis memerlukan alasan tertulis untuk melanjutkan.
- **Penagihan:** tagihan dari kunjungan → pembayaran (penuh, sebagian, atau piutang) → kuitansi; pembalikan membuat kuitansi pembalik.
- **Stok:** terima dengan batch dan kedaluwarsa → keluarkan kedaluwarsa terdekat dulu → batch kedaluwarsa diblokir → penghapusan oleh pemilik.
- **Cadangan:** ekspor terenkripsi terjadwal → pemeriksaan integritas → peringatan bila gagal atau terlambat; pemulihan menyimpan berkas saat ini di samping.
- Cabang: Tidak hadir, Dibatalkan, Koreksi lewat addendum, Tagihan dibalik. Setiap pembukaan dan perubahan rekam masuk ke log audit.

## Keamanan dan keandalan

- Data pasien terenkripsi saat disimpan; kata sandi pengguna di-hash dengan algoritma lambat dan terkunci sementara setelah gagal berulang.
- Hak akses per peran diperiksa di inti Rust, bukan sekadar disembunyikan di UI.
- Log audit hanya bisa ditambah dan terlindung dari penghapusan oleh pengguna biasa.
- Kunci database tidak pernah disimpan di repositori atau konfigurasi polos.
- Tidak ada data pasien yang dikirim ke layanan luar, termasuk AI; fitur yang mengirim data keluar berada di luar lingkup.
- Cadangan terenkripsi terjadwal dengan uji pemulihan; kegagalan cadangan memunculkan peringatan di layar.
- Penulisan ke disk memakai transaksi sehingga listrik padam tidak merusak rekam.
- Jendela Tauri memakai kebijakan keamanan konten yang ketat dan kapabilitas minimal.

## Pengujian

- Tes unit untuk tarif, stok batch dan kedaluwarsa, serta pemeriksaan alergi dan interaksi.
- Tes penguncian catatan dan addendum.
- Tes pemulihan dari cadangan; tes listrik padam saat menyimpan.
- Hak akses per peran terhadap setiap perintah.
- Tes enkripsi: berkas tanpa kunci tidak terbaca.
- Tes migrasi skema pada data lama.

Saat ini ada dua tes Rust untuk database terenkripsi (terbaca dengan kunci benar, tidak terbaca dengan kunci salah) dan tiga tes Vitest untuk format uang; sisanya direncanakan bersama tiap fase.

## Fase pengembangan

1. Pasien, antrean, dan kunjungan dengan catatan SOAP terenkripsi.
2. Resep, formularium, pemeriksaan alergi dan interaksi.
3. Tagihan, tarif, stok obat per batch, dan surat cetak.
4. Cadangan terjadwal, log audit lengkap, ekspor data pasien, dan laporan.

## Kustomisasi

Nama praktik, logo, kop surat, tarif, formularium, templat surat, daftar diagnosis lokal, tabel interaksi, jadwal cadangan, dan format nomor, lewat konfigurasi. Satu pemesan per instalasi, bukan multi-tenant. Ketentuan hukum yang berlaku untuk data kesehatan harus dikonfirmasi pemilik dengan penasihat hukum sebelum dipakai sungguhan.

## Status

Kerangka proyek sudah terpasang dan terverifikasi: antarmuka Svelte 5, inti Rust Tauri 2 dengan pembantu database SQLCipher, tes, dan CI. Fitur belum diimplementasikan. Jendela Tauri sendiri belum dijalankan dan tidak ada installer yang dibangun; yang dijalankan hanya build frontend dan tes Rust.

## Memulai

### Prasyarat

- Node.js 24+ dan npm
- Rust (stable) dengan Cargo
- Di Linux, pustaka sistem Tauri (WebKitGTK dan GTK); di macOS, Xcode command-line tools. Pengompilasi C, `perl`, dan `make` diperlukan karena SQLCipher dan OpenSSL dikompilasi dari sumber.

### Frontend

```bash
npm install
npm run check
npm test
npm run build
```

### Inti Rust

```bash
cd src-tauri
cargo test          # build pertama mengompilasi OpenSSL dan SQLCipher dan butuh beberapa menit
```

### Menjalankan aplikasi desktop

```bash
npm run tauri dev
```

Belum dijalankan di mesin pengembangan.

### Deployment

Installer dibangun dengan `npm run tauri build` di sistem operasi tujuan. Kontainerisasi tidak dipakai; pengemasan sisi server apa pun dibuat manual oleh pemilik.

## Penulis

**Rizky Eka Haryadi**  
[GitHub](https://github.com/Rizky28eka) · [LinkedIn](https://www.linkedin.com/in/rizky28eka/) · [Portfolio](https://heyeka.io)
