import * as anchor from "@coral-xyz/anchor";
import BN from "bn.js";
import * as web3 from "@solana/web3.js";
import BN from "bn.js";
import * as web3 from "@solana/web3.js";
import { PublicKey } from "@solana/web3.js";import type { HelloAnchor } from "../target/types/hello_anchor";

import {
  ExtensionType,
  createInitializeMintInstruction,
  getMintLen,
  createAccount,
  createInitializeMetadataPointerInstruction,
  getMint,
  getTransferFeeAmount,
  harvestWithheldTokensToMint,
  withdrawWithheldTokensFromAccounts,
  withdrawWithheldTokensFromMint,
  transferCheckedWithFee,
  unpackAccount,
  TYPE_SIZE,
  LENGTH_SIZE,
  createInitializeTransferFeeConfigInstruction,
  AuthorityType,
  setAuthority,
  createMultisig,
  mintTo,
} from "@solana/spl-token";
import {
  getAccount,
  getOrCreateAssociatedTokenAccount,
  TOKEN_2022_PROGRAM_ID,
} from "@solana/spl-token";
describe("Test", () => {  // Configure the client to use the local cluster
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.HelloAnchor as anchor.Program<HelloAnchor>;
  

  let configPda;
  let configBump;
  let vestingTokenAccountValut;
  let userTokenAccount;
  let transactionSignature: string;
  const mint = new web3.PublicKey(
    "49jdQxUkKtuvorvnwWqDzUoYKEjfgroTzHkQqXG9YFMj"
  );
  before(async () => {
    // Derive PDA using your program ID
    [configPda, configBump] = await web3.PublicKey.findProgramAddressSync(
      [Buffer.from("sosana-vesting")],
      program.programId
    );

    [vestingTokenAccountValut] = web3.PublicKey.findProgramAddressSync(
      [Buffer.from("vesting"), configPda.toBuffer(), mint.toBuffer()],
      program.programId
    );
    userTokenAccount = await getOrCreateAssociatedTokenAccount(
      program.provider.connection,
      program.provider.wallet.payer,
      mint,
      program.provider.publicKey,
      undefined, // (Optional) token account keypair (only used for non-ATA)
      undefined, // Optional keypair, default to Associated Token Account
      undefined, // Confirmation options
      TOKEN_2022_PROGRAM_ID // Token Extension Program ID
    );
  });
  it("Admin add Balance In treasury", async () => {
    const txHash = await program.methods
      .addAmountTreasury(new BN(33938669_000_000))
      .accounts({
        config: configPda,
        userTokenAccount: userTokenAccount.address,
        vestingTokenAccount: vestingTokenAccountValut,
        owner: program.provider.publicKey,
        tokenMint: mint,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
        systemProgram: web3.SystemProgram.programId,
      })
      .signers([])
      .rpc();
    console.log(`Use 'solana confirm -v ${txHash}' to see the logs`);

    // Confirm transaction
    await program.provider.connection.confirmTransaction(txHash);
  });
  // it("Add Full amount in Tresury", async () => {
  //   const allAccounts = await program.provider.connection.getProgramAccounts(
  //     TOKEN_2022_PROGRAM_ID,
  //     {
  //       commitment: "confirmed",
  //       filters: [
  //         {
  //           memcmp: {
  //             offset: 0,
  //             bytes: mint.toString(), // Mint Account address
  //           },
  //         },
  //       ],
  //     }
  //   );
  //   console.log({ allAccounts });
  //     console.log({ vestingTokenAccountValut });
  //     const accountsToWithdrawFrom = [vestingTokenAccountValut];
  //     for (const accountInfo of allAccounts) {
  //   const account = unpackAccount(
  //     accountInfo.pubkey, // Token Account address
  //     accountInfo.account, // Token Account data
  //     TOKEN_2022_PROGRAM_ID // Token Extension Program ID
  //   );

  //   // Extract transfer fee data from each account
  //   const transferFeeAmount = getTransferFeeAmount(account);

  //   // Check if fees are available to be withdrawn
  //   if (transferFeeAmount !== null && transferFeeAmount.withheldAmount > 0) {
  //     accountsToWithdrawFrom.push(accountInfo.pubkey); // Add account to withdrawal list
  //   }
  // }
  //     transactionSignature = await withdrawWithheldTokensFromAccounts(
  //       program.provider.connection,
  //       program.provider.wallet.payer, // Transaction fee payer
  //       mint, // Mint Account address
  //       vestingTokenAccountValut, // Destination account for fee withdrawal
  //       program.provider.publicKey, // Authority for fee withdrawal
  //       undefined, // Additional signers
  //       accountsToWithdrawFrom, // Token Accounts to withdrawal from
  //       undefined, // Confirmation options
  //       TOKEN_2022_PROGRAM_ID // Token Extension Program ID
  //     );
  //     console.log(
  //       "\nWithdraw Fee From Token Accounts:",
  //       `https://solscan.io/tx/${transactionSignature}?cluster=devnet`
  //     );

  //     // Harvest withheld fees from Token Accounts to Mint Account
  //     transactionSignature = await harvestWithheldTokensToMint(
  //       program.provider.connection,
  //       program.provider.wallet.payer, // Transaction fee payer
  //       mint, // Mint Account address
  //       [vestingTokenAccountValut], // Source Token Accounts for fee harvesting
  //       undefined, // Confirmation options
  //       TOKEN_2022_PROGRAM_ID // Token Extension Program ID
  //     );

  //     console.log(
  //       "\nHarvest Fee To Mint Account:",
  //       `https://solscan.io/tx/${transactionSignature}?cluster=devnet`
  //     );

  //     // Withdraw fees from Mint Account
  //     transactionSignature = await withdrawWithheldTokensFromMint(
  //       program.provider.connection,
  //       program.provider.wallet.payer, // Transaction fee payer
  //       mint, // Mint Account address
  //       vestingTokenAccountValut, // Destination account for fee withdrawal
  //       program.provider.publicKey, // Withdraw Withheld Authority
  //       undefined, // Additional signers
  //       undefined, // Confirmation options
  //       TOKEN_2022_PROGRAM_ID // Token Extension Program ID
  //     );

  //     console.log(
  //       "\nWithdraw Fee from Mint Account:",
  //       `https://solscan.io/tx/${transactionSignature}?cluster=devnet`
  //     );
  // });
});
