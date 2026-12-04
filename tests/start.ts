import * as anchor from "@coral-xyz/anchor";
import BN from "bn.js";
import * as web3 from "@solana/web3.js";
import type { HelloAnchor } from "../target/types/hello_anchor";

describe("Test", () => {  // Configure the client to use the local cluster
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.HelloAnchor as anchor.Program<HelloAnchor>;
  

  let configPda;
  let configBump;
  before(async () => {
    // Derive PDA using your program ID
    [configPda, configBump] = await web3.PublicKey.findProgramAddressSync(
      [Buffer.from("sosana-vesting")],
      program.programId
    );
  });
  it("Vesting Start", async () => {
    const current_time = Math.floor(Date.now() / 1000);
    const start_at = current_time + 600;

    const date = new Date("2026-02-20T12:00:00");
    const timestamp = date.getTime() / 1000;
    console.log({ start_at });
    console.log({ timestamp });
    const txHash = await program.methods
      .vestingStart(new BN(start_at))
      .accounts({
        config: configPda,
        owner: program.provider.publicKey,
      })
      .signers([])
      .rpc();
    console.log(`Use 'solana confirm -v ${txHash}' to see the logs`);

    // Confirm transaction
    await program.provider.connection.confirmTransaction(txHash);

    // Fetch the created account
  });
});
