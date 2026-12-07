import { useMemo, useState } from "react";
import { useConnection, useWallet } from "@solana/wallet-adapter-react";
import { WalletMultiButton } from "@solana/wallet-adapter-react-ui";
import { BN } from "@coral-xyz/anchor";
import { loadProgram, fusionBurnMint } from "./client";

export default function App() {
  const { connection } = useConnection();
  const wallet = useWallet();
  const [amount, setAmount] = useState("1");
  const [busy, setBusy] = useState(false);
  const [result, setResult] = useState<string>("");

  const program = useMemo(
    () => (wallet.publicKey ? loadProgram(connection, wallet) : null),
    [connection, wallet],
  );

  const handleFusion = async () => {
    if (!program || !wallet.publicKey) return;
    setBusy(true);
    setResult("");
    try {
      // Assumes 9 decimals; adjust per deployment.
      const raw = new BN(amount).mul(new BN(10).pow(new BN(9)));
      const sig = await fusionBurnMint(program, wallet as never, raw);
      setResult(`Confirmed: ${sig}`);
    } catch (err) {
      setResult(`Error: ${(err as Error).message}`);
    } finally {
      setBusy(false);
    }
  };

  return (
    <>
      <div className="card">
        <WalletMultiButton />
      </div>

      <div className="card">
        <h2>Fusion</h2>
        <p>Connected: {wallet.publicKey?.toBase58() ?? "not connected"}</p>
        <label>Input amount (tokens)</label>
        <input
          value={amount}
          onChange={(e) => setAmount(e.target.value)}
          inputMode="decimal"
          disabled={busy}
        />
        <p style={{ marginTop: "0.75rem" }}>
          <button onClick={handleFusion} disabled={busy || !wallet.publicKey}>
            {busy ? "Processing…" : "Burn & Mint"}
          </button>
        </p>
        {result && <pre>{result}</pre>}
      </div>

      <div className="card">
        <h2>Notes</h2>
        <ul>
          <li>Program ID and mints are configured after <code>anchor build</code>.</li>
          <li>Use the admin wallet to call <code>initialize</code> (see <code>src/client.ts</code>).</li>
          <li>Output mint authority must be the mint-authority PDA derived from the program ID.</li>
        </ul>
      </div>
    </>
  );
}
