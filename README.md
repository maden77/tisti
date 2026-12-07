# Hybrid Fusion

Program Solana (Anchor 0.30) **burn-to-mint SPL fusion**: user membakar token input,
program men-token-mint token output dengan rasio konversi, dan memotong fee protokol
dari sisi output. Dilengkapi instruksi admin (rasio, fee, recipient, admin transfer,
pause/unpause), event on-chain, statistik per-user PDA, test integrasi, dan scaffold
frontend Vite + React.

## Arsitektur singkat

```
User ATA(input) ──burn (user signs)──▶ terbakar
                                            │
                          gross = input × num / den
                          fee    = gross × fee_bps / 10000
                                            │
                 ┌──────────────────────────┴──────────────────────────┐
                 ▼                                                        ▼
        User ATA(output) (user share)                        Fee ATA(output) (recipient)
                 └─ mint_to ditandatangani mint-authority PDA ─┘
```

- **Mint authority PDA** (`SEED_MINT_AUTHORITY`) satu-satunya otoritas mint output;
  program menandatangani CPI `mint_to`. Tidak ada keypair eksternal yang bisa mint.
- **Burn authority** = signature user; program tidak pernah bisa membakar token user.
- Semua perhitungan memakai `checked_mul/checked_div/checked_add` pada `u128`.

## Struktur folder akhir

```
hybrid_fusion/
├── Anchor.toml                  # konfigurasi cluster, program ID, scripts
├── Cargo.toml                   # workspace root (members = programs/*)
├── package.json                 # deps TS (anchor, web3.js, spl-token, mocha)
├── tsconfig.json
├── .gitignore / .env.example
├── README.md
├── migrations/
│   └── deploy.ts                # entrypoint `anchor deploy` (idempotent, log PDA)
├── programs/hybrid_fusion/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs               # declare_id! + #[program] dispatch
│       ├── constants.rs         # seeds + batas fee
│       ├── error.rs             # kode error kustom
│       ├── events.rs            # event on-chain
│       ├── state.rs             # FusionConfig, UserFusionState (+ InitSpace)
│       └── instructions/
│           ├── mod.rs
│           ├── initialize.rs        # buat config PDA (admin = payer)
│           ├── fusion_burn_mint.rs  # instruksi inti burn → mint
│           └── admin.rs             # set_ratio / set_fee_bps / set_fee_recipient /
│                                    # set_admin / pause / unpause
├── tests/
│   └── hybrid_fusion.ts         # mocha + chai: init, happy path, auth, pause
└── app/                         # (opsional) frontend Vite + React + wallet adapter
    ├── package.json / tsconfig.json / index.html
    ├── README.md
    └── src/
        ├── main.tsx             # providers (Connection/Wallet/Modal)
        ├── App.tsx              # UI fusion
        └── client.ts            # derive PDA + wrapper instruksi (UI-agnostic)
```

## Perbaikan struktur dibanding usulan awal

1. **`instructions/mod.rs` ditambahkan** — wajib agar `mod fusion_burn_mint` terdaftar
   di `lib.rs`; tanpa ini crate tidak compile.
2. **`Cargo.toml` root dibuat sebagai `[workspace]`** (`members = ["programs/*"]`,
   `resolver = "2"`) dengan profil `release` aman (`overflow-checks = true`,
   `lto = "fat"`, `panic = "abort"`).
3. **`programs/hybrid_fusion/Cargo.toml` dilengkapi dependency** (`anchor-lang 0.30.1`,
   `anchor-spl 0.30.1`, `spl-token 4`) dan `crate-type = ["cdylib", "lib"]`.
4. **Modul produksi ditambah**: `initialize.rs`, `admin.rs`, `events.rs`; instruksi
   tunggal `fusion_burn_mint` tidak cukup untuk operasi produksi (butuh admin, pause,
   rasio, fee).
5. **`state.rs` memakai `InitSpace`** untuk perhitungan ruang PDA otomatis dan
   statistik `u128` agar tidak overflow pada volume besar.
6. **`Anchor.toml` lengkap** dengan `[toolchain]`, `[programs.*]`, `[provider]`,
   `[scripts]`; placeholder Program ID diisi ulang oleh `anchor keys sync`.
7. **`tests/hybrid_fusion.ts`** memakai pola `anchor.workspace.*` + `@solana/spl-token`;
   `package.json` memuat toolchain test (mocha, chai, ts-mocha).
8. **`app/`** scaffold frontend disertakan sebagai modul opsional, terisolasi dari
   toolchain on-chain.
9. **`.gitignore` + `.env.example`** agar keypair/secret tidak ter-commit.

> Catatan konvensi: Anchor secara tradisional memakai nama folder `kebab-case`
> (`programs/hybrid-fusion/`). Folder `hybrid_fusion` tetap valid karena nama crate
> Rust memakai underscore; ubah ke kebab-case hanya jika mengikuti standar tim.

## Instruksi

| Instruksi | Signer | Fungsi |
|---|---|---|
| `initialize` | admin (payer) | Buat `FusionConfig` PDA; set mints, rasio, fee bps, recipient. Output mint authority harus PDA. |
| `fusion_burn_mint` | user | Bakar `input_amount` token input; mint output = user share + fee share; update statistik. |
| `set_ratio` | admin | Ubah `output = input × numerator / denominator`. |
| `set_fee_bps` | admin | Fee 0–10000 bps, dipotong dari output. |
| `set_fee_recipient` | admin | Ganti owner fee ATA. |
| `set_admin` | admin | Transfer role admin (old admin sign). |
| `pause` / `unpause` | admin | Blokir / izinkan `fusion_burn_mint`. |

## Keamanan yang diterapkan

- Constraint account ketat: mint cocok dengan config, owner ATA sesuai, PDA bump dicek.
- Validasi parameter: rasio positif, fee ≤ 10000 bps, recipient/admin bukan pubkey nol,
  input ≠ output mint.
- Ar checked math di seluruh perhitungan total (anti overflow/underflow).
- PDA authority untuk mint; tidak ada transfer authority mint ke keypair.
- Pause switch sebagai responsif emergency; setiap perubahan admin emit event.
- Event on-chain untuk indexer (`FusionExecuted`, `RatioUpdated`, `FeeBpsUpdated`, …).

## Perintah

```bash
# Prasyarat: Solana CLI + Anchor 0.30.1
anchor build            # compile program, generate target/idl
anchor keys sync        # isi Program ID asli ke Anchor.toml + declare_id!
anchor test             # jalankan tests/hybrid_fusion.ts di localnet
anchor deploy           # deploy ke cluster sesuai Anchor.toml
```

Frontend:

```bash
cd app
npm install
VITE_SOLANA_RPC_URL=https://api.devnet.solana.com npm run dev
```

## Checklist deploy produksi

1. `anchor build` → `anchor keys sync` → verifikasi Program ID di `lib.rs` & `Anchor.toml`.
2. Buat output SPL mint dengan `mint_authority` = PDA mint authority program.
3. Jalankan `initialize` dari wallet admin (gunakan multisig/ledger untuk admin).
4. Verifikasi `config` via `migrations/deploy.ts` (`anchor deploy` mencetak PDA & state).
5. Set fee recipient ATA; uji satu transaksi kecil di devnet/mainnet-beta.
6. Simpan keypair admin di HSM/multisig; rotasi via `set_admin`; gunakan `pause`
   jika terdeteksi anomali.
7. Tambahkan monitor untuk event `FusionExecuted` dan akun PDA di explorer/indexer.

## Menjalankan di GitHub

GitHub **tidak mengeksekusi program Solana** — ia menjalankan CI dan meng-host
frontend statis. Eksekusi on-chain tetap terjadi di localnet (test), devnet, atau mainnet.

### 1. CI otomatis — `.github/workflows/anchor-ci.yml`

- Trigger: setiap push ke `main`/`master` dan setiap pull request.
- Install Rust stable, Solana CLI `1.18.26`, Anchor `0.30.1`, Node 22.
- Jalankan `anchor build` → `anchor keys sync` → `anchor test` (localnet validator + mocha/chai).
- Hijau = program compile bersih dan seluruh test lulus.

### 2. Frontend di GitHub Pages — `.github/workflows/frontend-pages.yml`

- Aktifkan: **Settings → Pages → Source: GitHub Actions**.
- Job menjalankan `anchor build` (agar `target/idl/*.json` ada), build `app/`
  dengan path aset relatif (`--base=./`), lalu publish `app/dist`.
- Set repository variable/secret `VITE_PROGRAM_ID` ke Program ID hasil deploy,
  karena IDL awal masih berisi placeholder.
- Wallet tetap terhubung ke RPC Solana (default devnet); ubah
  `VITE_SOLANA_RPC_URL` untuk environment lain.

### 3. Deploy on-chain otomatis (opsional, berhati-hati)

`anchor deploy` butuh keypair berdana — **jangan commit keypair**. Simpan sebagai
Actions secret: **Settings → Secrets and variables → Actions → `ANCHOR_WALLET`**
(isi JSON keypair). Contoh job tambahan (hindari untuk mainnet tanpa multisig):

```yaml
  deploy-devnet:
    needs: build-and-test
    runs-on: ubuntu-latest
    if: github.ref == 'refs/heads/main'
    steps:
      - uses: actions/checkout@v4
      # ... langkah install Rust / Solana / Anchor / Node sama seperti anchor-ci.yml
      - name: Restore wallet dari secret
        run: |
          mkdir -p "$HOME/.config/solana"
          echo "${{ secrets.ANCHOR_WALLET }}" > "$HOME/.config/solana/id.json"
          chmod 600 "$HOME/.config/solana/id.json"
      - name: Deploy ke devnet
        run: anchor deploy --provider.cluster devnet
```

### 4. GitHub Codespaces

```bash
anchor build
anchor test
cd app && npm install && npm run dev -- --host 0.0.0.0
```

Batasan: validator Solana di Actions hanya hidup selama job test (tidak persisten);
deploy mainnet memerlukan keypair berdana yang disimpan sebagai secret, bukan di repo.
