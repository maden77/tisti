/**
 * Integration tests (mocha + chai) run via `anchor test`.
 *
 * Covers:
 *  1. `initialize` — config PDA created with ratio / fee / recipient.
 *  2. `fusion_burn_mint` — input burned, output minted, fee split correctly.
 *  3. Authorization — non-admin cannot change fee.
 *  4. Pause switch — fusion rejected while paused, works after unpause.
 */
import * as anchor from "@coral-xyz/anchor";
import { Program, BN, AnchorProvider } from "@coral-xyz/anchor";
import { Keypair, PublicKey, LAMPORTS_PER_SOL } from "@solana/web3.js";
import {
  createMint,
  getOrCreateAssociatedTokenAccount,
  mintTo,
  getAccount,
} from "@solana/spl-token";
import { assert } from "chai";
// CommonJS require resolved from the working directory so it also works
// after `tsc` emits to `dist/`. Node 22 ESM loader rejects bare JSON imports.
const nodePath = require("path");
const idl = require(
  nodePath.join(process.cwd(), "target", "idl", "hybrid_fusion.json"),
);

const DECIMALS = 9;
const ONE_TOKEN = 10n ** BigInt(DECIMALS);

describe("hybrid_fusion", () => {
  const provider = AnchorProvider.env();
  anchor.setProvider(provider);
  // Cast to `any`: the generated IDL types union account shapes across all
  // instructions and reject per-instruction account objects under strict TS.
  const program = new Program(idl, provider) as any;

  const admin = (provider.wallet as unknown as { payer: Keypair }).payer;

  let user: Keypair;
  let feeRecipient: Keypair;

  let inputMint: PublicKey;
  let outputMint: PublicKey;

  let userInputAta: Awaited<ReturnType<typeof getOrCreateAssociatedTokenAccount>>;
  let userOutputAta: Awaited<ReturnType<typeof getOrCreateAssociatedTokenAccount>>;
  let feeAta: Awaited<ReturnType<typeof getOrCreateAssociatedTokenAccount>>;

  let configPda: PublicKey;
  let mintAuthPda: PublicKey;
  let userStatePda: PublicKey;

  before(async () => {
    [configPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("config")],
      program.programId,
    );
    [mintAuthPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("mint_authority")],
      program.programId,
    );

    user = Keypair.generate();
    feeRecipient = Keypair.generate();

    const sig = await provider.connection.requestAirdrop(
      user.publicKey,
      2 * LAMPORTS_PER_SOL,
    );
    await provider.connection.confirmTransaction(sig, "confirmed");

    // Input mint: admin controls supply. Output mint: PDA controls authority.
    inputMint = await createMint(
      provider.connection,
      admin,
      admin.publicKey,
      null,
      DECIMALS,
    );
    outputMint = await createMint(
      provider.connection,
      admin,
      mintAuthPda, // program PDA signs mint_to later
      null,
      DECIMALS,
    );

    userInputAta = await getOrCreateAssociatedTokenAccount(
      provider.connection,
      admin,
      inputMint,
      user.publicKey,
    );
    userOutputAta = await getOrCreateAssociatedTokenAccount(
      provider.connection,
      admin,
      outputMint,
      user.publicKey,
    );
    feeAta = await getOrCreateAssociatedTokenAccount(
      provider.connection,
      admin,
      outputMint,
      feeRecipient.publicKey,
    );

    // Fund the user's input ATA with 10 tokens.
    await mintTo(
      provider.connection,
      admin,
      inputMint,
      userInputAta.address,
      admin,
      10n * ONE_TOKEN,
    );

    [userStatePda] = PublicKey.findProgramAddressSync(
      [Buffer.from("user_fusion"), configPda.toBuffer(), user.publicKey.toBuffer()],
      program.programId,
    );
  });

  it("initializes the config PDA with ratio 2:1 and 0.5% fee", async () => {
    await program.methods
      .initialize(new BN(2), new BN(1), 50, feeRecipient.publicKey)
      .accounts({
        admin: admin.publicKey,
        config: configPda,
        inputMint,
        outputMint,
        mintAuthority: mintAuthPda,
      })
      .signers([admin])
      .rpc();

    const config = await program.account.fusionConfig.fetch(configPda);
    assert.equal(config.admin.toBase58(), admin.publicKey.toBase58());
    assert.equal(config.inputMint.toBase58(), inputMint.toBase58());
    assert.equal(config.outputMint.toBase58(), outputMint.toBase58());
    assert.equal(config.feeBps, 50);
    assert.equal(config.ratioNumerator.toNumber(), 2);
    assert.equal(config.ratioDenominator.toNumber(), 1);
    assert.isFalse(config.paused);
  });

  it("fuses 10 input tokens: burns input, mints 19.9 to user, 0.1 fee", async () => {
    const inputRaw = new BN((10n * ONE_TOKEN).toString());

    await program.methods
      .fusionBurnMint(inputRaw)
      .accounts({
        user: user.publicKey,
        config: configPda,
        userState: userStatePda,
        inputMint,
        outputMint,
        userInputAta: userInputAta.address,
        userOutputAta: userOutputAta.address,
        feeRecipientAta: feeAta.address,
        mintAuthority: mintAuthPda,
      })
      .signers([user])
      .rpc();

    // Input fully burned.
    const inputAfter = await getAccount(provider.connection, userInputAta.address);
    assert.equal(Number(inputAfter.amount), 0);

    // User receives gross 20.0 minus fee 0.1 = 19.9 tokens.
    const userOut = await getAccount(provider.connection, userOutputAta.address);
    assert.equal(userOut.amount, 19900000000n);

    // Fee recipient receives 0.1 tokens.
    const feeOut = await getAccount(provider.connection, feeAta.address);
    assert.equal(feeOut.amount, 100000000n);

    // Aggregate config totals.
    const config = await program.account.fusionConfig.fetch(configPda);
    assert.equal(config.totalFusedInput.toString(), (10n * ONE_TOKEN).toString());
    assert.equal(config.totalMintedOutput.toString(), (20n * ONE_TOKEN).toString());
    assert.equal(config.totalFeesMinted.toString(), (10n * 10n ** 7n).toString());

    // User statistics PDA.
    const state = await program.account.userFusionState.fetch(userStatePda);
    assert.equal(state.fusionCount.toNumber(), 1);
    assert.equal(state.totalInputFused.toString(), (10n * ONE_TOKEN).toString());
    assert.equal(state.totalOutputMinted.toString(), "19900000000");
    assert.equal(state.totalFeesPaid.toString(), "100000000");
  });

  it("rejects a fee change signed by a non-admin", async () => {
    const outsider = Keypair.generate();
    const sig = await provider.connection.requestAirdrop(
      outsider.publicKey,
      LAMPORTS_PER_SOL,
    );
    await provider.connection.confirmTransaction(sig, "confirmed");

    let failed = false;
    try {
      await program.methods
        .setFeeBps(200)
        .accounts({ admin: outsider.publicKey, config: configPda })
        .signers([outsider])
        .rpc();
    } catch (err) {
      failed = true;
      assert.include(JSON.stringify(err), "UnauthorizedAdmin");
    }
    assert.isTrue(failed, "non-admin fee change must fail");
  });

  it("pauses the protocol, rejects fusion, then resumes", async () => {
    await program.methods
      .pause()
      .accounts({ admin: admin.publicKey, config: configPda })
      .signers([admin])
      .rpc();

    let failed = false;
    try {
      await program.methods
        .fusionBurnMint(new BN(ONE_TOKEN.toString()))
        .accounts({
          user: user.publicKey,
          config: configPda,
          userState: userStatePda,
          inputMint,
          outputMint,
          userInputAta: userInputAta.address,
          userOutputAta: userOutputAta.address,
          feeRecipientAta: feeAta.address,
          mintAuthority: mintAuthPda,
        })
        .signers([user])
        .rpc();
    } catch (err) {
      failed = true;
      assert.include(JSON.stringify(err), "ProtocolPaused");
    }
    assert.isTrue(failed, "fusion must fail while paused");

    await program.methods
      .unpause()
      .accounts({ admin: admin.publicKey, config: configPda })
      .signers([admin])
      .rpc();

    // Re-fund input and fuse 1 token after resume.
    await mintTo(
      provider.connection,
      admin,
      inputMint,
      userInputAta.address,
      admin,
      ONE_TOKEN,
    );
    await program.methods
      .fusionBurnMint(new BN(ONE_TOKEN.toString()))
      .accounts({
        user: user.publicKey,
        config: configPda,
        userState: userStatePda,
        inputMint,
        outputMint,
        userInputAta: userInputAta.address,
        userOutputAta: userOutputAta.address,
        feeRecipientAta: feeAta.address,
        mintAuthority: mintAuthPda,
      })
      .signers([user])
      .rpc();

    const userOut = await getAccount(provider.connection, userOutputAta.address);
    assert.equal(userOut.amount, 19900000000n + 1990000000n); // +1.99 tokens
  });
});
