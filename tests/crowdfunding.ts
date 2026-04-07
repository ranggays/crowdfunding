import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Crowdfunding } from "../target/types/crowdfunding";
import { PublicKey, LAMPORTS_PER_SOL, SystemProgram } from "@solana/web3.js";
import { assert, expect } from "chai";

describe("crowdfunding", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.Crowdfunding as Program<Crowdfunding>;

  // utk wallet
  const creator = provider.wallet as anchor.Wallet;
  const contributor1 = anchor.web3.Keypair.generate();
  const contributor2 = anchor.web3.Keypair.generate();

  // PDAs
  let campaignPda: PublicKey;
  let contribution1Pda: PublicKey;
  let contribution2Pda: PublicKey;

  // deadline (5 detik dr skrg)
  const deadline = Math.floor(Date.now() / 1000) + 5;
  const goal = new anchor.BN(2 * anchor.web3.LAMPORTS_PER_SOL);

  before(async () => {
    [campaignPda] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("campaign"), 
        creator.publicKey.toBuffer()
      ],
      program.programId,
    );

    [contribution1Pda] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("contribution"), 
        campaignPda.toBuffer(),
        contributor1.publicKey.toBuffer(),
      ],
      program.programId,
    );

    [contribution2Pda] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("contribution"),
        campaignPda.toBuffer(),
        contributor2.publicKey.toBuffer(),
      ],
      program.programId,
    );

    console.log("Airdropping to contributors...");
    for (const kp of [contributor1, contributor2]){
      const sig = await provider.connection.requestAirdrop(
        kp.publicKey,
        10 * LAMPORTS_PER_SOL,
      );
      await provider.connection.confirmTransaction(sig, "confirmed");
    }
    console.log("Airdropped done");
  });

  // TEST 1 : Create Campaign

  it("1. Create campaign", async () => {
    const tx = await program.methods
      .createCampaign(goal, new anchor.BN(deadline))
      .accounts({
        creator: creator.publicKey,
      })
      .rpc();

      console.log(" TX:", tx);

      const campaign = await program.account.campaign.fetch(campaignPda);
      assert.ok(campaign.creator.equals(creator.publicKey), "Creator matches");
      assert.ok(campaign.goal.eq(goal), "Goal matches");
      assert.ok(campaign.raised.eqn(0), "Raised = 0");
      assert.ok(!campaign.claimed, "Claimed = false");
      console.log("Campaign created successfully");
      console.log("goal = ", campaign.goal.toString());
  });

  // TEST 2 : Contributor1 contribute to campaign

  it("2. Contributor1 contribute 1.2 SOL", async () => {
    const amount = new anchor.BN(1.2 * LAMPORTS_PER_SOL);

    const tx = await program.methods
      .contribute(amount)
      .accountsPartial({
        campaign: campaignPda,           
        contribution: contribution1Pda,  
        contributor: contributor1.publicKey,
      })
      .signers([contributor1])
      .rpc();

    console.log(" TX:", tx);

    const campaign = await program.account.campaign.fetch(campaignPda);
    assert.ok(
      campaign.raised.eq(new anchor.BN(1.2 * LAMPORTS_PER_SOL)),
      "Raised = 1.2 SOL"
    );
    console.log("Contributor1 contributed successfully");
    console.log("Raised = ", campaign.raised.toNumber() / LAMPORTS_PER_SOL, " SOL");
  });

  // TEST 3 : Contributor2 contribute to campaign

  it("3. Contributor2 contribute 1 SOL", async () => {
    const amount = new anchor.BN(1 * LAMPORTS_PER_SOL);

    const tx = await program.methods
      .contribute(amount)
      .accountsPartial({
        campaign: campaignPda,
        contribution: contribution2Pda,
        contributor: contributor2.publicKey,
      })
      .signers([contributor2])
      .rpc();

    console.log("  TX:", tx);

    const campaign = await program.account.campaign.fetch(campaignPda);
    assert.ok(
      campaign.raised.gte(goal),
      "Raised = 1100 SOL"
    );
    console.log("Contributor2 contributed successfully");
    console.log("Raised = ", campaign.raised.toNumber() / LAMPORTS_PER_SOL, " SOL");
  });

  // TEST 4 : Withdraw befor deadline (should fail)

  it("4. Withdraw before deadline", async () => {
    try {
      await program.methods
        .withdraw()
        .accounts({
          creator: creator.publicKey,
        })
        .rpc();

      assert.fail("Withdraw should have failed before deadline");
    } catch (error: any) {
      expect(error.error.errorCode.code).to.equal("NotYet");
      console.log("Withdraw before deadline failed as expected");
    }
  });

  // TEST 5 : Wait until deadline, then withdraw
  
  it("5. Withdraw after deadline", async () => {
    console.log("Waiting for deadline...");
    await new Promise((resolve) => setTimeout(resolve, 8000));

    const creatorBefore = await provider.connection.getBalance(creator.publicKey);

    const tx = await program.methods
      .withdraw()
      .accounts({
        creator: creator.publicKey,
      })
      .rpc();

    console.log("  TX:", tx);

    const campaign = await program.account.campaign.fetch(campaignPda);
    assert.ok(campaign.claimed, "Claimed = true");

    const creatorAfter = await provider.connection.getBalance(creator.publicKey);
    assert.ok(creatorAfter > creatorBefore, "Creator balance should increase");
    console.log("Withdraw after deadline successful");
  });

  // TEST 6 : Withdraw again (should fail)

  it("6. Withdraw again", async () => {
    try {
      await program.methods
        .withdraw()
        .accounts({
          creator: creator.publicKey,
        })
        .rpc();

      assert.fail("Withdraw should have failed after campaign claimed");
    } catch (error: any) {
      expect(error.error.errorCode.code).to.equal("CampaignClaimed");
      console.log("Withdraw again failed as expected");
    }
  })
})