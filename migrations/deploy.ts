/**
 * Anchor migration: `anchor deploy` entrypoint.
 *
 * This migration is idempotent and read-only with respect to program state:
 * it derives the protocol PDAs, logs deployment facts, and reports whether
 * the config PDA has been initialized. The `initialize` instruction needs
 * real SPL mint addresses, so it is invoked from the app UI or the test
 * suite after the mints have been created.
 */
import type { Program } from "@coral-xyz/anchor";
import { PublicKey } from "@solana/web3.js";
import type { HybridFusion } from "../target/types/hybrid_fusion";

export const CONFIG_SEED = "config";
export const MINT_AUTHORITY_SEED = "mint_authority";
export const USER_FUSION_SEED = "user_fusion";

export function findConfigPda(programId: PublicKey): { pda: PublicKey; bump: number } {
  const [pda, bump] = PublicKey.findProgramAddressSync(
    [Buffer.from(CONFIG_SEED)],
    programId,
  );
  return { pda, bump };
}

export function findMintAuthorityPda(
  programId: PublicKey,
): { pda: PublicKey; bump: number } {
  const [pda, bump] = PublicKey.findProgramAddressSync(
    [Buffer.from(MINT_AUTHORITY_SEED)],
    programId,
  );
  return { pda, bump };
}

export function findUserStatePda(
  programId: PublicKey,
  config: PublicKey,
  owner: PublicKey,
): { pda: PublicKey; bump: number } {
  const [pda, bump] = PublicKey.findProgramAddressSync(
    [Buffer.from(USER_FUSION_SEED), config.toBuffer(), owner.toBuffer()],
    programId,
  );
  return { pda, bump };
}

export default async function (program: Program<HybridFusion>): Promise<void> {
  const { pda: configPda } = findConfigPda(program.programId);
  const { pda: mintAuthPda } = findMintAuthorityPda(program.programId);

  console.log("Program ID         :", program.programId.toBase58());
  console.log("Config PDA         :", configPda.toBase58());
  console.log("Mint authority PDA :", mintAuthPda.toBase58());

  try {
    const config = await program.account.fusionConfig.fetch(configPda);
    console.log("Config state       : already initialized");
    console.log("  admin            :", config.admin.toBase58());
    console.log("  input mint       :", config.inputMint.toBase58());
    console.log("  output mint      :", config.outputMint.toBase58());
    console.log("  fee bps          :", config.feeBps.toString());
    console.log("  ratio            :", `${config.ratioNumerator}/${config.ratioDenominator}`);
    console.log("  paused           :", config.paused);
  } catch {
    console.log("Config PDA not initialized yet.");
    console.log("Next steps:");
    console.log("  1. Create the input SPL mint (any authority).");
    console.log(
      "  2. Create the output SPL mint with mint authority =",
      mintAuthPda.toBase58(),
    );
    console.log("  3. Call `initialize` with ratio, fee_bps, and fee_recipient.");
  }
}
