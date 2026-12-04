import * as anchor from "@coral-xyz/anchor";
import * as web3 from "@solana/web3.js";
import BN from "bn.js";
import * as web3 from "@solana/web3.js";
import { PublicKey } from "@solana/web3.js";import type { HelloAnchor } from "../target/types/hello_anchor";

import {
  harvestWithheldTokensToMint,
  withdrawWithheldTokensFromAccounts,
  withdrawWithheldTokensFromMint,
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
 
  });

  it("Add Full amount in Tresury", async () => {
    const accountsToWithdrawFrom = [];
console.log("Address", vestingTokenAccountValut.toString())
    accountsToWithdrawFrom.push(vestingTokenAccountValut);
    

    transactionSignature = await withdrawWithheldTokensFromAccounts(
      program.provider.connection,
      program.provider.wallet.payer, // Transaction fee payer
      mint, // Mint Account address
      vestingTokenAccountValut, // Destination account for fee withdrawal
      program.provider.publicKey, // Authority for fee withdrawal
      [], // Additional signers
      accountsToWithdrawFrom, // Token Accounts to withdrawal from
      undefined, // Confirmation options
      TOKEN_2022_PROGRAM_ID // Token Extension Program ID
    );
    console.log(
      "\nWithdraw Fee From Token Accounts:",
      `https://solscan.io/tx/${transactionSignature}?cluster=devnet`
    );

    // Harvest withheld fees from Token Accounts to Mint Account
    transactionSignature = await harvestWithheldTokensToMint(
      program.provider.connection,
      program.provider.wallet.payer, // Transaction fee payer
      mint, // Mint Account address
      [vestingTokenAccountValut], // Source Token Accounts for fee harvesting
      undefined, // Confirmation options
      TOKEN_2022_PROGRAM_ID // Token Extension Program ID
    );

    console.log(
      "\nHarvest Fee To Mint Account:",
      `https://solscan.io/tx/${transactionSignature}?cluster=devnet`
    );

    // Withdraw fees from Mint Account
    transactionSignature = await withdrawWithheldTokensFromMint(
      program.provider.connection,
      program.provider.wallet.payer, // Transaction fee payer
      mint, // Mint Account address
      vestingTokenAccountValut, // Destination account for fee withdrawal
      program.provider.publicKey, // Withdraw Withheld Authority
      undefined, // Additional signers
      undefined, // Confirmation options
      TOKEN_2022_PROGRAM_ID // Token Extension Program ID
    );

    console.log(
      "\nWithdraw Fee from Mint Account:",
      `https://solscan.io/tx/${transactionSignature}?cluster=devnet`
    );
  });
});
