/**
 * basket_fusion integration tests (mocha + chai), run by `anchor test`.
 *
 * Model B fixed-ratio vault, recipe 1 A + 0.5 B per 1 C (ratio A = 10^9,
 * ratio B = 5 * 10^8), protocol fee 50 bps (0.5%) taken in basket token C.
 *
 * Covers:
 *  1. initialize — config PDA with mints, recipe, fee and recipient.
 *  2. deposit 10 C — 10 A + 5 B into vault; 9.95 C user, 0.05 C fee.
 *  3. redeem 1 C — 0.05? no: 1 A + 0.5 B released; C burned.
 *  4. non-admin cannot change the fee.
 */
import * as anchor from "@coral-xyz/anchor";
import { Program, BN, AnchorProvider } from "@coral-xyz/anchor";
import {
  Keypair,
  PublicKey,
  LAMPORTS_PER_SOL,
  SystemProgram,
  Transaction,
  sendAndConfirmTransaction,
} from "@solana/web3.js";
import {
  createMint,
  getOrCreateAssociatedTokenAccount,
  mintTo,
  getAccount,
  createInitializeAccountInstruction,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";
import { assert } from "chai";

const nodePath = require("path");
const idl = require(
  nodePath.join(process.cwd(), "target", "idl", "basket_fusion.json"),
);

const DECIMALS = 9;
const UNIT = 10n ** BigInt(DECIMALS);
// 1 C = 1 A + 0.5 B
const RATIO_A = 1_000_000_000n;
const RATIO_B = 500_000_000n;

describe("basket_fusion", () => {
  const provider = AnchorProvider.env();
  anchor.setProvider(provider);
  const program = new Program(idl, provider) as any;

  const admin = (provider.wallet as unknown as { payer: Keypair }).payer;

  let user: Keypair;
  let feeRecipient: Keypair;

  let mintA: PublicKey;
  let mintB: PublicKey;
  let mintC: PublicKey;

  let configPda: PublicKey;
  let mintAuthPda: PublicKey;
  let vaultAuthPda: PublicKey;

  let userAtaA: Awaited<ReturnType<typeof getOrCreateAssociatedTokenAccount>>;
  let userAtaB: Awaited<ReturnType<typeof getOrCreateAssociatedTokenAccount>>;
  let userAtaC: Awaited<ReturnType<typeof getOrCreateAssociatedTokenAccount>>;
  let feeAtaC: Awaited<ReturnType<typeof getOrCreateAssociatedTokenAccount>>;
  let vaultAtaA: PublicKey;
  let vaultAtaB: PublicKey;

  before(async () => {
    [configPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("basket_config")],
      program.programId,
    );
    [mintAuthPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("basket_mint_authority")],
      program.programId,
    );
    [vaultAuthPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("basket_vault_authority")],
      program.programId,
    );

    user = Keypair.generate();
    feeRecipient = Keypair.generate();

    const sig = await provider.connection.requestAirdrop(
      user.publicKey,
      2 * LAMPORTS_PER_SOL,
    );
    await provider.connection.confirmTransaction(sig, "confirmed");

    // A and B are controlled by admin; C mint authority is the mint PDA.
    mintA = await createMint(provider.connection, admin, admin.publicKey, null, DECIMALS);
    mintB = await createMint(provider.connection, admin, admin.publicKey, null, DECIMALS);
    mintC = await createMint(
      provider.connection,
      admin,
      mintAuthPda,
      null,
      DECIMALS,
    );

    userAtaA = await getOrCreateAssociatedTokenAccount(
      provider.connection, admin, mintA, user.publicKey,
    );
    userAtaB = await getOrCreateAssociatedTokenAccount(
      provider.connection, admin, mintB, user.publicKey,
    );
    userAtaC = await getOrCreateAssociatedTokenAccount(
      provider.connection, admin, mintC, user.publicKey,
    );
    feeAtaC = await getOrCreateAssociatedTokenAccount(
      provider.connection, admin, mintC, feeRecipient.publicKey,
    );
    // Reserve plain token accounts owned by the vault-authority PDA (PDAs are
    // off-curve and cannot own associated token accounts).
    const createVaultAccount = async (mint: PublicKey, owner: PublicKey) => {
      const kp = Keypair.generate();
      const space = 165;
      const lamports =
        await provider.connection.getMinimumBalanceForRentExemption(space);
      const tx = new Transaction().add(
        SystemProgram.createAccount({
          fromPubkey: admin.publicKey,
          newAccountPubkey: kp.publicKey,
          lamports,
          space,
          programId: TOKEN_PROGRAM_ID,
        }),
        createInitializeAccountInstruction(kp.publicKey, mint, owner, TOKEN_PROGRAM_ID),
      );
      await sendAndConfirmTransaction(provider.connection, tx, [admin, kp]);
      return kp.publicKey;
    };
    vaultAtaA = await createVaultAccount(mintA, vaultAuthPda);
    vaultAtaB = await createVaultAccount(mintB, vaultAuthPda);

    // Seed the user with 100 A and 100 B.
    await mintTo(provider.connection, admin, mintA, userAtaA.address, admin, 100n * UNIT);
    await mintTo(provider.connection, admin, mintB, userAtaB.address, admin, 100n * UNIT);
  });

  it("initializes config with recipe A:B = 1:0.5 and 50 bps fee", async () => {
    await program.methods
      .initialize(
        new BN(RATIO_A.toString()),
        new BN(RATIO_B.toString()),
        50,
        feeRecipient.publicKey,
      )
      .accounts({
        admin: admin.publicKey,
        config: configPda,
        mintA,
        mintB,
        basketMint: mintC,
        mintAuthority: mintAuthPda,
        vaultAuthority: vaultAuthPda,
        systemProgram: SystemProgram.programId,
      })
      .signers([admin])
      .rpc();

    const config = await program.account.basketConfig.fetch(configPda);
    assert.equal(config.admin.toBase58(), admin.publicKey.toBase58());
    assert.equal(config.mintA.toBase58(), mintA.toBase58());
    assert.equal(config.mintB.toBase58(), mintB.toBase58());
    assert.equal(config.basketMint.toBase58(), mintC.toBase58());
    assert.equal(config.feeBps, 50);
    assert.equal(config.ratioA.toString(), RATIO_A.toString());
    assert.equal(config.ratioB.toString(), RATIO_B.toString());
    assert.isFalse(config.paused);
  });

  it("deposits 10 C: takes 10 A + 5 B, mints 9.95 C user + 0.05 C fee", async () => {
    const tenC = new BN((10n * UNIT).toString());

    await program.methods
      .deposit(tenC)
      .accounts({
        user: user.publicKey,
        config: configPda,
        mintA,
        mintB,
        basketMint: mintC,
        mintAuthority: mintAuthPda,
        vaultAuthority: vaultAuthPda,
        vaultA: vaultAtaA,
        vaultB: vaultAtaB,
        userAAta: userAtaA.address,
        userBAta: userAtaB.address,
        userBasketAta: userAtaC.address,
        feeBasketAta: feeAtaC.address,
      })
      .signers([user])
      .rpc();

    const vaultA = await getAccount(provider.connection, vaultAtaA);
    const vaultB = await getAccount(provider.connection, vaultAtaB);
    assert.equal(vaultA.amount, 10n * UNIT);
    assert.equal(vaultB.amount, 5n * UNIT);

    const userC = await getAccount(provider.connection, userAtaC.address);
    const feeC = await getAccount(provider.connection, feeAtaC.address);
    // Gross 10 C, fee 10 * 50/10000 = 0.05 C; user receives 9.95 C.
    const expectedFee = (10n * UNIT * 50n) / 10000n;
    assert.equal(userC.amount, 10n * UNIT - expectedFee);
    assert.equal(feeC.amount, expectedFee);

    const userA = await getAccount(provider.connection, userAtaA.address);
    const userB = await getAccount(provider.connection, userAtaB.address);
    assert.equal(userA.amount, 90n * UNIT);
    assert.equal(userB.amount, 95n * UNIT);

    const config = await program.account.basketConfig.fetch(configPda);
    assert.equal(config.totalCSupply.toString(), (10n * UNIT).toString());
    assert.equal(config.totalDepositedA.toString(), (10n * UNIT).toString());
    assert.equal(config.totalDepositedB.toString(), (5n * UNIT).toString());
    assert.equal(config.totalFeesMinted.toString(), ((10n * UNIT * 50n) / 10000n).toString());
  });

  it("redeems 1 C: burns C, releases 1 A + 0.5 B from the vault", async () => {
    const oneC = new BN(UNIT.toString());

    await program.methods
      .redeem(oneC)
      .accounts({
        user: user.publicKey,
        config: configPda,
        mintA,
        mintB,
        basketMint: mintC,
        vaultAuthority: vaultAuthPda,
        vaultA: vaultAtaA,
        vaultB: vaultAtaB,
        userBasketAta: userAtaC.address,
        userAAta: userAtaA.address,
        userBAta: userAtaB.address,
      })
      .signers([user])
      .rpc();

    const userC = await getAccount(provider.connection, userAtaC.address);
    assert.equal(userC.amount, 8_950_000_000n);

    const userA = await getAccount(provider.connection, userAtaA.address);
    const userB = await getAccount(provider.connection, userAtaB.address);
    assert.equal(userA.amount, 91n * UNIT);
    assert.equal(userB.amount, 95_500_000_000n);

    const vaultA = await getAccount(provider.connection, vaultAtaA);
    const vaultB = await getAccount(provider.connection, vaultAtaB);
    assert.equal(vaultA.amount, 9n * UNIT);
    assert.equal(vaultB.amount, 4_500_000_000n);

    const config = await program.account.basketConfig.fetch(configPda);
    assert.equal(config.totalCSupply.toString(), (9n * UNIT).toString());
    assert.equal(config.totalDepositedA.toString(), (9n * UNIT).toString());
    assert.equal(config.totalDepositedB.toString(), "4500000000");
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
});
