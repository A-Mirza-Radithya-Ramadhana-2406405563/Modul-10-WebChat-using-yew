## 3.1 Original Code

Saya menjalankan project client dan websocket server original tanpa melakukan perubahan kode.

### Hasil Percobaan

![alt text](images/simulasi.png)

Pada screenshot di atas, aplikasi berhasil berjalan di browser melalui alamat:

```bash
http://localhost:8000/chat
```

Tampilan chat berhasil muncul dengan daftar user di bagian kiri dan area chat di bagian tengah. Saya mencoba mengirim pesan antara dua user, yaitu `Mirza 1` dan `Mirza 2`.

Pesan yang muncul:

```text
Mirza 1: Halo Mirza 2
Mirza 2: Halo Mirza 1
```

Hal ini menunjukkan bahwa original code berhasil dijalankan dan tampilan client chat dapat digunakan.

## 3.2 Add Some Creativities to the Webclient

Pada bagian ini, saya menambahkan beberapa kreativitas sederhana pada webclient YewChat. Perubahan ini tidak mengubah fungsi utama aplikasi sebagai chat realtime, tetapi lebih berfokus pada tampilan dan kenyamanan pengguna.

### Perubahan yang Saya Buat

1. Saya menambahkan judul **YewChat** pada halaman login agar halaman awal aplikasi terlihat lebih jelas.
2. Saya menambahkan kalimat pembuka singkat pada halaman login supaya user memahami bahwa aplikasi ini adalah aplikasi chat.
3. Pada halaman chat, sidebar dibuat lebih informatif dengan menampilkan keterangan user yang sedang online.
4. Saya menambahkan fitur **Pesan Cepat** yang berisi beberapa contoh pesan singkat.
5. Ketika salah satu tombol **Pesan Cepat** diklik, isi pesan tersebut langsung masuk ke input chat.
6. Saya juga menambahkan validasi agar user tidak dapat mengirim pesan kosong.
7. Jika ruang chat masih kosong, aplikasi menampilkan teks sederhana untuk mengajak user mulai mengirim pesan.

### Hasil Percobaan

#### Halaman Login

![Halaman Login](images/image-1.png)

Pada gambar di atas, halaman login sudah diberi judul **YewChat** dan teks pembuka. Perubahan ini membuat halaman awal aplikasi terlihat lebih informatif dan tidak terlalu kosong.

#### Halaman Chat

![Halaman Chat dengan Pesan Cepat](images/image.png)

Pada gambar di atas, halaman chat sudah memiliki fitur **Pesan Cepat**. Ketika tombol pesan cepat diklik, teks dari tombol tersebut langsung masuk ke input chat. Dengan begitu, user bisa lebih cepat memulai percakapan tanpa harus mengetik pesan dari awal.

### Alasan Perubahan

Saya memilih perubahan yang sederhana karena aplikasi original sudah memiliki fungsi utama sebagai chat realtime. Oleh karena itu, kreativitas yang saya tambahkan lebih diarahkan pada peningkatan pengalaman pengguna.

Fitur **Pesan Cepat** ditambahkan agar user lebih mudah memulai percakapan. Selain itu, tampilan login dan sidebar dibuat lebih jelas supaya aplikasi terlihat lebih rapi dan mudah dipahami.

Validasi input kosong juga ditambahkan agar pesan yang dikirim tetap bermakna dan tidak menghasilkan chat kosong.

## Bonus: Change the websocket server!

Pada bonus ini saya menyesuaikan websocket server Rust, yang sebelumnya dibuat pada tutorial 2, yang ada di folder `chat-async` supaya bisa dipakai oleh client `YewChat`. Sebelumnya server Rust hanya mengirim dan menerima teks biasa. Masalahnya, client YewChat mengirim pesan websocket dalam bentuk teks juga, tetapi isi teksnya adalah JSON.

Contoh pesan register dari YewChat:

```json
{"messageType":"register","data":"Mirza","dataArray":null}
```

Contoh pesan chat dari YewChat:

```json
{"messageType":"message","data":"Halo","dataArray":null}
```

### Perubahan yang Saya Buat

1. Menambahkan `serde` dan `serde_json` pada `chat-async`.
2. Membuat struct `WebSocketMessage` agar format JSON server sama dengan format yang dipakai YewChat.
3. Saat client mengirim `register`, server menyimpan username berdasarkan koneksi client.
4. Server mengirim daftar user dalam bentuk JSON dengan `messageType: "users"`.
5. Saat client mengirim pesan chat, server membroadcast pesan dalam format JSON dengan `messageType: "message"`.
6. Server tidak lagi mengirim teks biasa seperti `Welcome to chat!`, karena pesan seperti itu tidak bisa diparse oleh YewChat.

### Mengapa Perubahan Ini Berhasil

Perubahan ini berhasil karena format komunikasi server sudah mengikuti format yang diharapkan oleh client YewChat. Walaupun websocket mengirim data sebagai teks, isi teks tersebut sekarang adalah JSON yang bisa di-deserialize oleh client.

Dengan begitu, YewChat bisa melakukan register user, menerima daftar user online, menerima pesan chat dari server, dan tetap menampilkan avatar serta isi pesan seperti sebelumnya.

### Pendapat Saya

Saya lebih memilih versi Rust untuk websocket server karena lebih cocok dengan project ini yang juga memakai Rust dan Yew di sisi client. Rust juga terasa lebih aman untuk mengatur tipe data JSON karena format pesannya bisa dibuat jelas lewat struct.

Namun, versi JavaScript lebih cepat dibuat dan lebih mudah dipahami untuk contoh sederhana. Jadi kalau tujuannya belajar konsep websocket, JavaScript lebih praktis. Tetapi kalau ingin project yang lebih rapi dan konsisten dengan ekosistem Rust, saya lebih memilih server Rust.
