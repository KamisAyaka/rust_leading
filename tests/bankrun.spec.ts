import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { PublicKey } from "@solana/web3.js";

// @ts-ignore
import { Leading } from "../target/types/leading";

describe("Leading", () => {
  // Configure the client to use the local cluster.
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.Leading as Program<Leading>;

  it("Test Init User", async () => {
    try {
      // Generate a new mint for testing
      const testMint = anchor.web3.Keypair.generate();

      // First check if user account exists
      const [userAccount] = PublicKey.findProgramAddressSync(
        [Buffer.from("user"), provider.wallet.publicKey.toBuffer()],
        program.programId
      );

      const tx = await program.methods
        .initUser(testMint.publicKey)
        .accounts({
          signer: provider.wallet.publicKey,
        })
        .rpc({ commitment: "confirmed" });

      console.log("Create User Account", tx);
    } catch (error) {
      console.log("Init user error:", error);
    }
  });
});
