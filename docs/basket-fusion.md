# Basket Fusion — Model B: Vault Basket dengan Rasio Tetap

Program kedua di workspace `tisti`: `programs/basket_fusion`. Program lama
`hybrid_fusion` tidak diubah.

## 1. Konsep singkat

Dua token meme (A dan B, keduanya di Solana) disimpan di dua vault yang
dikendalikan PDA program. User menyetor A + B sesuai resep rasio tetap, lalu
menerima token basket **C** sebagai bukti kepemilikan (receipt token). Saat
menukar kembali (redeem), token C dibakar dan user menerima A + B dengan
rasio yang sama.

Beda dengan mekanisme lain:

| Model | Ciri | Hasil |
|---|---|---|
| Burn murni (Model A) | A dan B dibakar total, C hanya bukti | tidak bisa menukar kembali |
| **Vault basket ini (Model B)** | A/B diam di vault, C bisa ditukar kembali 1:1 resep | bisa redeem, harga resep tetap |
| LP pool (AMM) | rasio berubah mengikuti harga, ada swap | ada slippage dan harga pasar |

Tidak ada oracle dan tidak ada kurva harga: rasio A:B per unit C adalah
konstanta yang hanya boleh diubah saat supply C = 0.

## 2. Resep dan rumus

Skala rasio `BASKET_SCALE = 10^9` (mengikuti asumsi desimal C = 9).

```
deposit_a = basket_amount * ratio_a / BASKET_SCALE
deposit_b = basket_amount * ratio_b / BASKET_SCALE
fee_c     = basket_amount * fee_bps / 10_000
user_c    = basket_amount - fee_c
```

Contoh pada tes (rasio A = `1_000_000_000`, rasio B = `500_000_000`, fee 50 bps = 0,5%):

- Setor `10 C` → wajib menyetor **10 A + 5 B**; mint `9,95 C` ke user dan `0,05 C` ke fee recipient.
- Redeem `1 C` → burn `1 C`; vault mengeluarkan **1 A + 0,5 B**.

Rumus redeem identik: `out_a = basket_amount * ratio_a / SCALE`, dst.

## 3. Arsitektur akun

PDA ( Seeds ) program:

| PDA | Seed | Tanda tangan untuk |
|---|---|---|
| `BasketConfig` | `["basket_config"]` | penyimpan semua parameter & total |
| Mint authority | `["basket_mint_authority"]` | `mint_to` token C |
| Vault authority | `["basket_vault_authority"]` | transfer keluar A/B dari vault saat redeem |

Akun token:

- `mint_a`, `mint_b`: mint cadangan, authority bebas (biasanya tim/treasury).
- `basket_mint` (C): authority-nya **harus** PDA mint authority; tervalidasi di `initialize` dan `deposit`.
- Vault A / vault B: token account biasa (bukan ATA) milik PDA vault authority, karena PDA off-curve tidak bisa menjadi owner ATA.
- ATA user (A/B/C) dan ATA fee recipient (C) dibuat di sisi klien.

Keamanan:

- C hanya bisa dicetak oleh PDA mint authority (`mint_to` dengan seeds).
- Cadangan hanya bisa keluar lewat tanda tangan PDA vault authority setelah C dibakar.
- `initialize` menolak mint yang sama berulang dan menolak mint C yang authority-nya bukan PDA.
- Deposit/redeem ditolak saat `paused = true`.
- Perubahan rasio hanya saat `paused` dan `total_c_supply = total_deposited_a = total_deposited_b = 0`.
- `require_keys_eq!` admin di setiap instruksi admin; admin tidak boleh pubkey nol.
- Akun SPL dibaca manual (`unpack`) agar frame `try_accounts` tidak melebihi stack SBF 4096 byte (pola yang sama dengan perbaikan `hybrid_fusion`).

## 4. Instruksi on-chain

| Instruksi | Signer | Fungsi |
|---|---|---|
| `initialize(ratio_a, ratio_b, fee_bps, fee_recipient)` | admin | buat config PDA, validasi mint |
| `deposit(basket_amount)` | user | transfer A/B ke vault, mint C (fee dipotong dalam C) |
| `redeem(basket_amount)` | user | burn C, transfer A/B dari vault |
| `set_recipe(ratio_a, ratio_b)` | admin | ubah resep (hanya supply 0 & paused) |
| `set_fee_bps(fee_bps)` | admin | 0..=10_000 bps |
| `set_fee_recipient(pubkey)` | admin | owner ATA fee C |
| `set_admin(new_admin)` | admin | transfer peran admin |
| `pause()` / `unpause()` | admin | tutup/buka deposit & redeem |

Event: `BasketInitialized`, `Deposited`, `Redeemed`, `RecipeUpdated`,
`FeeBpsUpdated`, `FeeRecipientUpdated`, `AdminTransferred`, `PauseToggled`.

## 5. Hasil verifikasi lokal

`anchor test --skip-build` (localnet, Agave test validator):

- `basket_fusion`: 4 tes lulus — initialize, deposit 10 C, redeem 1 C, tolak fee non-admin.
- `hybrid_fusion`: 4 tes lulus (tidak terpengaruh).
- Total **8 passing**, 0 failing.

Perintah:

```bash
anchor build
anchor keys sync          # menulis pubkey keypair lokal ke Anchor.toml + declare_id
anchor build              # rebuild IDL dengan program ID final
anchor test --skip-build
```

## 6. Rencana deploy

1. `anchor build` di mesin deploy; keypair `target/deploy/basket_fusion-keypair.json` **jangan di-commit**.
2. `anchor keys sync`, salin program ID final ke `Anchor.toml` (devnet/mainnet) dan `declare_id!`.
3. Deploy: `anchor deploy --provider.cluster devnet`.
4. Di klien: buat mint A, mint B, dan mint C dengan authority = PDA mint authority; buat ATA user/fee; buat dua vault token account milik PDA vault authority; panggil `initialize`.
5. Deposit: pastikan user punya saldo A/B cukup; program mentransfer ke vault dan mencetak C.
6. Redeem: user menandatangani burn C; vault PDA menandatangani transfer keluar.

## 7. Batasan dan catatan

- Rasio fixed, bukan harga pasar: bila nilai A/B berubah, C bukan token harga pasar, melainkan voucher cadangan resep tetap.
- Desimal A/B tidak divalidasi program; pastikan kebijakan desimal konsisten saat mint (contoh tes memakai 9 desimal).
- Fee selalu diambil dalam token C; recipient adalah owner ATA C fee.
- Snapshot total di config memakai `u128`; akun vault tetap menjadi sumber kebenaran saldo.
