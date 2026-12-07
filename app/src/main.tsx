import React from "react";
import ReactDOM from "react-dom/client";
import type { FC, ReactNode } from "react";
import { ConnectionProvider, WalletProvider } from "@solana/wallet-adapter-react";
import { WalletModalProvider } from "@solana/wallet-adapter-react-ui";
import { PhantomWalletAdapter, SolflareWalletAdapter } from "@solana/wallet-adapter-wallets";
import "@solana/wallet-adapter-react-ui/styles.css";
import App from "./App";

// The wallet-adapter components' published prop types do not line up with the
// installed React 18 JSX types (TS2786), so they are wrapped with permissive
// local component types; runtime behavior is unchanged.
const ConnectionProviderC = ConnectionProvider as unknown as FC<{
  endpoint: string;
  children?: ReactNode;
}>;
const WalletProviderC = WalletProvider as unknown as FC<{
  wallets: unknown[];
  autoConnect?: boolean;
  children?: ReactNode;
}>;
const WalletModalProviderC = WalletModalProvider as unknown as FC<{ children?: ReactNode }>;

const RPC_URL = import.meta.env.VITE_SOLANA_RPC_URL ?? "https://api.devnet.solana.com";

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <ConnectionProviderC endpoint={RPC_URL}>
      <WalletProviderC wallets={[new PhantomWalletAdapter(), new SolflareWalletAdapter()]} autoConnect>
        <WalletModalProviderC>
          <App />
        </WalletModalProviderC>
      </WalletProviderC>
    </ConnectionProviderC>
  </React.StrictMode>,
);
