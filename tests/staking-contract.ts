import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { StakingContract } from "../target/types/staking_contract";
import keys from '../keys/admin.json'
import key2 from '../keys/user.json'
import { Connection, Keypair, LAMPORTS_PER_SOL, PublicKey, Transaction, sendAndConfirmTransaction } from "@solana/web3.js";
import { createAssociatedTokenAccountInstruction, createMint, getAssociatedTokenAddress, getOrCreateAssociatedTokenAccount, mintTo, NATIVE_MINT } from "@solana/spl-token";
import { BN } from "bn.js";
import { bs58 } from "@coral-xyz/anchor/dist/cjs/utils/bytes";

const connection = new Connection("https://devnet.helius-rpc.com/?api-key=3b970149-3a5e-4ddf-a186-83f6ffe0279b")
// const connection = new Connection("http://localhost:8899", "confirmed")
const GLOBAL_SEED = "GLOBAL_SEED"
const STAKE_SEED = "STAKE_SEED"

export function sleep(ms: number) {
  return new Promise(resolve => setTimeout(resolve, ms));
}

describe("staking-contract", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  // custom setting 
  const user = Keypair.fromSecretKey(bs58.decode(keys.key))   // admin
  const user2 = Keypair.fromSecretKey(new Uint8Array(key2))   // user
  let mint: PublicKey = new PublicKey("dF7VohU28MoCiLPsMsxvmkf4gKxWxuFrqr2qhGSa7Nh")
  const tokenDecimal = 9
  const amount = new BN(1000000000).mul(new BN(10 ** tokenDecimal))
  const minimum_stake_amount = new BN(10 ** 9)
  const minimum_stake_period = 3
  const reward_start_month = 6
  const reward_start_percent = 4
  const reward_end_percent = 10

  const program = anchor.workspace.StakingContract as Program<StakingContract>;

  // it("Airdrop to admin wallet", async () => {
  //   console.log(`Requesting airdrop to admin for 1SOL : ${user.publicKey.toBase58()}`)
  //   const sig1 = await connection.requestAirdrop(
  //     user.publicKey,
  //     1e10
  //   );
  //   const sig2 = await connection.requestAirdrop(
  //     user2.publicKey,
  //     10 ** 10
  //   );
  //   await connection.confirmTransaction(sig1)
  //   await connection.confirmTransaction(sig2)
  //   // 2 - Fetch the latest blockhash
  //   console.log("admin wallet balance : ", (await connection.getBalance(user.publicKey)) / 10 ** 9, "SOL")
  //   console.log("user balance : ", (await connection.getBalance(user.publicKey)) / 10 ** 9, "SOL")
  // })

  // it("Mint token to admin wallet and user wallet", async () => {
  //   console.log("Trying to create and mint token to admin's wallet")
  //   console.log("Here, contract uses this token as G-Bonk")
  //   try {
  //     mint = await createMint(connection, user, user.publicKey, user.publicKey, tokenDecimal)
  //     console.log('mint address: ' + mint.toBase58());

  //     const adminAta = (await getOrCreateAssociatedTokenAccount(connection, user, mint, user.publicKey)).address
  //     const userAta = (await getOrCreateAssociatedTokenAccount(connection, user2, mint, user2.publicKey)).address

  //     //minting 100 new tokens to the token address we just created
  //     const sig1 = await mintTo(connection, user, mint, adminAta, user.publicKey, BigInt(amount.toString()))
  //     const sig2 = await mintTo(connection, user, mint, userAta, user.publicKey, BigInt(amount.toString()))
  //   } catch (error) {
  //     console.log("Token creation error \n", error)
  //   }
  // })

  it("Is initialized!", async () => {
    console.log("admin address", user.publicKey.toBase58())
    console.log("Admin initializes the smart contract")
    try {
      const [globalState] = PublicKey.findProgramAddressSync(
        [Buffer.from(GLOBAL_SEED)],
        program.programId
      )

      const tx = await program.methods
        .initialize(
          minimum_stake_amount,
          minimum_stake_period,
          reward_start_month,
          reward_start_percent,
          reward_end_percent,
        )
        .accounts({
          admin: user.publicKey,
          mint
        })
        .signers([user])
        .transaction()
      tx.feePayer = user.publicKey
      tx.recentBlockhash = (await connection.getLatestBlockhash()).blockhash
      console.log(await connection.simulateTransaction(tx))
      await sendAndConfirmTransaction(connection, tx, [user])
      console.log("Below is global state value")
      const globalStateValue = await program.account.globalState.fetch(globalState)
      console.log("globalStateValue: \n", globalStateValue)
    } catch (error) {
      console.log("error in initialization :", error)
    }
  })


 


  // it("admin stake token again", async () => {
  //   const sig = await program.methods
  //     .stake(new BN(1000))
  //     .accounts({
  //       owner: user.publicKey,
  //       directReferrerStakingState: null,
  //       secondReferrerStakingState: null,
  //       thirdReferrerStakingState: null
  //     })
  //     .signers([user])
  //     .rpc()
  //   console.log("admin stake token :", sig)
  // })
   
  // it("refer", async () => {
  //   const sig = await program.methods
  //     .refer()
  //     .accounts({
  //       admin: user.publicKey,
  //       referredUser: user2.publicKey,
  //       referrer: user.publicKey
  //     })
  //     .signers([user])
  //     .rpc()
  //   console.log("referral ~ sig:", sig)
  // })
  
  // it("Is Stake token!", async () => {
  //   const transaction = await program.methods
  //     .stake(new BN(10000))
  //     .accounts({
  //       owner: user2.publicKey,
  //       directReferrerStakingState: null,
  //       secondReferrerStakingState: null,
  //       thirdReferrerStakingState: null
  //     })
  //     .signers([user2])
  //     .transaction()

  //   transaction.feePayer = user2.publicKey
  //   transaction.recentBlockhash = (await connection.getLatestBlockhash()).blockhash
  //   console.log(await connection.simulateTransaction(transaction))
  //   const sig = await sendAndConfirmTransaction(connection, transaction, [user2])
  // })

  // it("user2 stake token again", async () => {
  //   const directReferrerStakingState = PublicKey.findProgramAddressSync(
  //     [Buffer.from(STAKE_SEED), user.publicKey.toBuffer()],
  //     program.programId
  //   )[0]

  //   const sig = await program.methods
  //     .stake(new BN(1000))
  //     .accounts({
  //       owner: user2.publicKey,
  //       directReferrerStakingState,
  //       secondReferrerStakingState: null,
  //       thirdReferrerStakingState: null
  //     })
  //     .signers([user2])
  //     .rpc()
  //   console.log("user stake token again :", sig)
  // })

  // it("Is Withdraw token from vault by user!", async () => {
  //   await sleep(1000)
  //   console.log("Trying to withdraw lp token from vault (after stake period)")
  //   console.log("Here, this transaction fails, because stake period set to 2 days, but it is not expired")
  //   try {
  //     const [globalState] = PublicKey.findProgramAddressSync(
  //       [Buffer.from(GLOBAL_SEED)],
  //       program.programId
  //     )

  //     const [StakingState] = PublicKey.findProgramAddressSync(
  //       [Buffer.from(STAKE_SEED), user2.publicKey.toBuffer()],
  //       program.programId
  //     )

  //     console.log("StakingState:", StakingState.toBase58())

  //     const userAta = await getAssociatedTokenAddress(
  //       mint, user2.publicKey
  //     )

  //     const transaction = await program.methods
  //       .userWithdraw(new BN(100))
  //       .accounts({
  //         owner: user2.publicKey,
  //       })
  //       .signers([user2])
  //       .transaction()

  //     transaction.feePayer = user2.publicKey
  //     transaction.recentBlockhash = (await connection.getLatestBlockhash()).blockhash
  //     console.log(await connection.simulateTransaction(transaction))
  //     const sig = await sendAndConfirmTransaction(connection, transaction, [user2])
  //     console.log({ sig })
  //     setTimeout(async () => {
  //       console.log("trying to get the balance of user wallet")
  //       const balInfo = await connection.getTokenAccountBalance(userAta)
  //       console.log("user token balance : ", balInfo.value.uiAmount)
  //       const globalStateValue = await program.account.globalState.fetch(globalState)
  //       console.log("globalStateValue:", globalStateValue)
  //     }, 1000);

  //   } catch (error) {
  //     console.log("error in withdraw transaction :", error)
  //   }
  // })

  // it("admin deposit ", async () => {
  //   const sig = await program.methods
  //     .adminDeposit(new BN(10 ** 12))
  //     .accounts({
  //       admin: user.publicKey
  //     })
  //     .signers([user])
  //     .rpc()
  // })

  // it("admin withdraw ", async () => {
  //   const sig = await program.methods
  //     .adminWithdraw(new BN(10 ** 12))
  //     .accounts({
  //       admin: user.publicKey
  //     })
  //     .signers([user])
  //     .rpc()
  // })
});
