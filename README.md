```markdown
# Incremental Resizing Hash Map (`Hmap`) dalam Rust

Repositori ini berisi implementasi kustom dari struktur data **Hash Map** menggunakan teknik **Incremental Resizing** (peningkatan ukuran secara bertahap). Pendekatan ini membagi beban biaya komputasi dari proses alokasi ulang memori (*rehashing*) ke setiap operasi penyisipan (`insert`), alih-alih melakukan pemindahan seluruh elemen sekaligus (*bulk resizing*) yang dapat memicu lonjakan latensi (*latency spikes*).

Proyek ini sangat cocok untuk dipelajari guna memahami bagaimana struktur data internal seperti `std::collections::HashMap` mengatasi masalah latensi pada sistem berbasis waktu nyata (*real-time systems*).

---

## 🚀 Fitur Utama

1. **Incremental Resizing**: Ketika salah satu ember (*bucket*) melebihi ambang batas kapasitas `BSIZE / 2`, peta data akan menginisialisasi tabel baru (`grow`). Setiap kali ada operasi `insert` berikutnya, satu per satu *bucket* dari tabel lama (`main`) dipindahkan ke tabel baru secara bertahap melalui fungsi `move_bucket()`.
2. **Kustom Hasher (`MHash`)**: Mengimplementasikan *trait* `std::hash::Hasher` dengan algoritma hashing kustom berbasis manipulasi bitwise dan modular terhadap `u64::MAX`.
3. **Pemanfaatan `Borrow` Trait**: Fungsi pencarian seperti `get` dan `get_mut` mendukung pencarian menggunakan referensi kunci yang fleksibel (misal: mencari entri ber-kunci `String` menggunakan literal `&str`).

---

## 📦 Struktur Berkas

* **`hasher.rs`**: Berisi implementasi `MHash` yang mengimplementasikan `Hasher` serta fungsi pembantu `hash<T: Hash>(seed: u64, t: T) -> u64`.
* **`lib.rs`**: Berisi komponen utama struktur data:
    * `BucketList<K, V>`: Abstraksi rantai *bucket* (*chained-bucket list*) menggunakan vektor di dalam vektor (`Vec<Vec<(K, V)>>`).
    * `Hmap<K, V>`: Manajer utama yang mengatur koordinasi pemindahan data antara list `main` dan `grow`.

---

## 🛠️ Analisis Arsitektur & Perbaikan Kode

Jika Anda meneliti kode di dalam `lib.rs`, terdapat beberapa bug logis dan struktural yang perlu Anda perhatikan (atau perbaiki jika digunakan untuk produksi):

### 1. Bug pada Fungsi `get_mut`
Pada berkas `lib.rs`, fungsi `get_mut` pada `Hmap` ditulis sebagai berikut:
```rust
pub fn get_mut<KR>(&mut self, kr: &KR) -> Option<&mut V> {
    if let Some(b) = self.main.get_mut(kr) {
        Some(b); // Bug: Ekspresi ini menghasilkan () dan nilainya terbuang sia-sia
    }
    self.grow.get_mut(kr) // Hanya mengembalikan nilai dari `grow`
}
