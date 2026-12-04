import * as anchor from "@coral-xyz/anchor";
import * as web3 from "@solana/web3.js";
import * as web3 from "@solana/web3.js";
import { TOKEN_2022_PROGRAM_ID } from "@solana/spl-token";import type { HelloAnchor } from "../target/types/hello_anchor";

describe("Affiliate Contract Initilize", () => {  // Configure the client to use the local cluster
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.HelloAnchor as anchor.Program<HelloAnchor>;
  

  let configPda;
  let configBump;
  let vestingTokenAccountValut;
  let liquidityTokenAccountValut;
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
    [liquidityTokenAccountValut] = web3.PublicKey.findProgramAddressSync(
      [Buffer.from("sosana-liquidity"), configPda.toBuffer(), mint.toBuffer()],
      program.programId
    );
  });
  it("initialize Config", async () => {
    const txHash = await program.methods
      .initialize(program.provider.publicKey, mint)
      .accounts({
        config: configPda,
        vestingTokenAccount: vestingTokenAccountValut,
        liquidityTokenAccount: liquidityTokenAccountValut,
        signer: program.provider.publicKey,
        tokenMint: mint,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
        systemProgram: web3.SystemProgram.programId,
      })
      .signers([])
      .rpc();

    console.log(`Use 'solana confirm -v ${txHash}' to see the logs`);

    // Confirm transaction
    await program.provider.connection.confirmTransaction(txHash);
    const config = await program.account.config.all();
  });
});
