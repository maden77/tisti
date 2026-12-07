# Hybrid Fusion — Frontend (Vite + React)

Minimal production-ready scaffold: wallet adapter connection, program client
(`src/client.ts`), and a burn-to-mint form.

## Setup

```bash
# 1. Build the on-chain program first (generates target/idl/hybrid_fusion.json)
cd ..
anchor build

# 2. Install and run the frontend
cd app
npm install
VITE_SOLANA_RPC_URL=https://api.devnet.solana.com npm run dev
```

## Files

- `src/main.tsx` — Wallet/Connection providers.
- `src/App.tsx` — UI: connect wallet, enter amount, call `fusion_burn_mint`.
- `src/client.ts` — PDA derivation + Anchor instruction wrappers (UI-agnostic).

## Before going live

1. Set the real `PROGRAM_ID` and mint addresses (replace placeholders in `Anchor.toml`,
   run `anchor keys sync`, rebuild).
2. Replace hardcoded decimals (assumed 9) with on-chain mint decimals.
3. Add ATA pre-creation and error-to-user-friendly message mapping.
4. Restrict `initialize` to a guarded deploy script in production.
