import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { StakingContract } from "../target/types/staking_contract";
import keys from '../keys/admin.json'
import new_key from '../keys/new_admin.json'
import key2 from '../keys/user.json'
import { Connection, Keypair, LAMPORTS_PER_SOL, PublicKey, Transaction, sendAndConfirmTransaction } from "@solana/web3.js";
import { TOKEN_PROGRAM_ID, ASSOCIATED_TOKEN_PROGRAM_ID, createAssociatedTokenAccountInstruction, createMint, getAssociatedTokenAddress, getOrCreateAssociatedTokenAccount, mintTo, NATIVE_MINT } from "@solana/spl-token";
import { BN } from "bn.js";
import { bs58 } from "@coral-xyz/anchor/dist/cjs/utils/bytes";

// const connection = new Connection("https://api.devnet.solana.com")
const connection = new Connection("http://localhost:8899", "confirmed")
const GLOBAL_SEED = "GLOBAL_SEED"
const LOCK_SEED = "LOCK_SEED"
const DAY = 86400
const id = new BN(0)
// const stakeSeeds = ["a", "b", "c"]

export function sleep(ms: number) {
  return new Promise(resolve => setTimeout(resolve, ms));
}

describe("staking-contract", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  // custom setting 
  const user = Keypair.fromSecretKey(bs58.decode(keys.key))   // admin
  const new_admin = Keypair.fromSecretKey(bs58.decode(new_key.key))   // new admin
  // const user = Keypair.fromSecretKey(new Uint8Array(keys))
  const user2 = Keypair.fromSecretKey(new Uint8Array(key2))   // user
  let mint: PublicKey
  let tokenAta: PublicKey
  const tokenDecimal = 9
  const amount = new BN(1000000000).mul(new BN(10 ** tokenDecimal))
  const poolId = new PublicKey("5cvj5rEEocG5Wvh3oJuY6MoYj7gVZd8aoXSLZjDY6W4W") // actually it's token mint

  const stakeDay = 2
  console.log("Admin's wallet address is : ", user.publicKey.toBase58())

  const program = anchor.workspace.StakingContract as Program<StakingContract>;
  it("Airdrop to admin wallet", async () => {
    console.log(`Requesting airdrop to admin for 1SOL : ${user.publicKey.toBase58()}`)
    // 1 - Request Airdrop
    const signature = await connection.requestAirdrop(
      user.publicKey,
      10 ** 9
    );
    // 2 - Fetch the latest blockhash
    const { blockhash, lastValidBlockHeight } = await connection.getLatestBlockhash();
    // 3 - Confirm transaction success
    await connection.confirmTransaction({
      blockhash,
      lastValidBlockHeight,
      signature
    }, 'confirmed');
    console.log("admin wallet balance : ", (await connection.getBalance(user.publicKey)) / 10 ** 9, "SOL")
  })

  it("Mint token to admin wallet", async () => {
    console.log("Trying to create and mint token to admin's wallet")
    console.log("Here, contract uses this token as G-Bonk")
    console.log(await connection.getBalance(user.publicKey) / LAMPORTS_PER_SOL)
    //create mint
    try {
      mint = await createMint(connection, user, user.publicKey, user.publicKey, tokenDecimal)
      console.log('mint address: ' + mint.toBase58());

      tokenAta = (await getOrCreateAssociatedTokenAccount(connection, user, mint, user.publicKey)).address
      console.log('token account address: ' + tokenAta.toBase58());

      //minting 100 new tokens to the token address we just created
      await mintTo(connection, user, mint, tokenAta, user.publicKey, BigInt(amount.toString()))
      const tokenBalance = await connection.getTokenAccountBalance(tokenAta)
      tokenBalance.value.uiAmount
      console.log("tokenBalance in user:", tokenBalance.value.uiAmount)
      console.log('token successfully minted in main wallet');
    } catch (error) {
      console.log("Token creation error \n", error)
    }
  })

  it("Airdrop to user wallet", async () => {
    console.log("Created a user, address is ", user2.publicKey.toBase58())
    console.log(`Requesting airdrop for another user ${user.publicKey.toBase58()}`)
    // 1 - Request Airdrop
    const signature = await connection.requestAirdrop(
      user2.publicKey,
      10 ** 9
    );
    // 2 - Fetch the latest blockhash
    const { blockhash, lastValidBlockHeight } = await connection.getLatestBlockhash();
    // 3 - Confirm transaction success
    await connection.confirmTransaction({
      blockhash,
      lastValidBlockHeight,
      signature
    }, 'confirmed');
    console.log("user balance : ", (await connection.getBalance(user.publicKey)) / 10 ** 9, "SOL")
  })

  it("Mint token to user wallet", async () => {
    console.log("Trying to reate and mint token to user's wallet")
    console.log("Here, contract uses this token as LP token")
    console.log(await connection.getBalance(user2.publicKey) / LAMPORTS_PER_SOL)
    //create mint
    try {
      mint = await createMint(connection, user2, user2.publicKey, user2.publicKey, tokenDecimal)
      console.log('mint address: ' + mint.toBase58());

      tokenAta = (await getOrCreateAssociatedTokenAccount(connection, user2, mint, user2.publicKey)).address
      console.log('token account address: ' + tokenAta.toBase58());

      //minting 100 new tokens to the token address we just created
      await mintTo(connection, user2, mint, tokenAta, user2.publicKey, BigInt(amount.toString()))
      const tokenBalance = await connection.getTokenAccountBalance(tokenAta)
      tokenBalance.value.uiAmount
      console.log("tokenBalance in user:", tokenBalance.value.uiAmount)
      console.log('token successfully minted in user wallet');
    } catch (error) {
      console.log("Token creation error \n", error)
    }
  })

  it("Is initialized!", async () => {
    console.log("Admin initializes the smart contract")
    try {
      const [globalState] = PublicKey.findProgramAddressSync(
        [Buffer.from(GLOBAL_SEED)],
        program.programId
      )
      console.log("🚀 ~ it ~ globalState:", globalState.toBase58())

      const tx = await program.methods.initialize()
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

  it("Is Stake token!", async () => {
    console.log("Trying to stake 50% of all lp token")
    try {
      const [globalState] = PublicKey.findProgramAddressSync(
        [Buffer.from(GLOBAL_SEED)],
        program.programId
      )
      console.log("🚀 ~ globalState:", globalState)
      const stakeStates = await program.account.stakeState.all()
      console.log("🚀 ~ stakeStates:", stakeStates)
      const [stakeState] = PublicKey.findProgramAddressSync(
        [Buffer.from(LOCK_SEED), user2.publicKey.toBuffer()],
        program.programId
      )
      console.log("🚀 ~ it ~ stakeState:", stakeState.toBase58())


      const userAta = await getAssociatedTokenAddress(
        mint, user2.publicKey
      )

      const transaction = new Transaction()

      const vaultAta = await getAssociatedTokenAddress(mint, stakeState, true)

      console.log("VaultAta:", vaultAta.toBase58())
      if (await connection.getAccountInfo(vaultAta) == null) {
        console.log("User stake lp token for a first time")
        transaction.add(createAssociatedTokenAccountInstruction(
          user2.publicKey,
          vaultAta,
          stakeState,
          mint
        ))
      }

      const instruction = await program.methods
        .stake(new BN(10000))
        .accounts({
          owner: user2.publicKey,
          userAta,
          mint
        })
        .signers([user2])
        .instruction()

      transaction.add(instruction)
      transaction.feePayer = user2.publicKey
      transaction.recentBlockhash = (await connection.getLatestBlockhash()).blockhash
      console.log(await connection.simulateTransaction(transaction))
      const sig = await sendAndConfirmTransaction(connection, transaction, [user2])
      console.log({ sig })
      setTimeout(async () => {
        console.log("trying to get the token balance of user wallet")
        const balInfo = await connection.getTokenAccountBalance(userAta)
        console.log("user wallet token balance is : ", balInfo.value.uiAmount)

        const vaultBalInfo = await connection.getTokenAccountBalance(vaultAta)
        console.log("locked vault token balance is : ", vaultBalInfo.value.uiAmount)

        const globalStateValue = await program.account.globalState.fetch(globalState)
        console.log("Now globalStateValue :\n", globalStateValue)

        const stakeStateValue = await program.account.stakeState.fetch(stakeState)
        console.log("Newly create stake state value of user is :\n", stakeState)
      }, 1000);

    } catch (error) {
      console.log("error in stake transaction :", error)
    }
  })

  

  it("Is Withdraw token from vault by user!", async () => {
    await sleep(10000)
    console.log("Trying to withdraw lp token from vault (after stake period)")
    console.log("Here, this transaction fails, because stake period set to 2 days, but it is not expired")
    try {
      const [globalState] = PublicKey.findProgramAddressSync(
        [Buffer.from(GLOBAL_SEED)],
        program.programId
      )

      const [stakeState] = PublicKey.findProgramAddressSync(
        [Buffer.from(LOCK_SEED), user2.publicKey.toBuffer()],
        program.programId
      )

      console.log("stakeState:", stakeState.toBase58())

      const userAta = await getAssociatedTokenAddress(
        mint, user2.publicKey
      )

      const transaction = await program.methods
        .userWithdraw(new BN(100))
        .accounts({
          owner: user2.publicKey,
        })
        .signers([user2])
        .transaction()

      transaction.feePayer = user2.publicKey
      transaction.recentBlockhash = (await connection.getLatestBlockhash()).blockhash
      console.log(await connection.simulateTransaction(transaction))
      const sig = await sendAndConfirmTransaction(connection, transaction, [user2])
      console.log({ sig })
      setTimeout(async () => {
        console.log("trying to get the balance of user wallet")
        const balInfo = await connection.getTokenAccountBalance(userAta)
        console.log("user token balance : ", balInfo.value.uiAmount)
        const globalStateValue = await program.account.globalState.fetch(globalState)
        console.log("globalStateValue:", globalStateValue)
      }, 1000);

    } catch (error) {
      console.log("error in withdraw transaction :", error)
    }
  })

});
