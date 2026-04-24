use anchor_lang::prelude::*;
//  this is where we define every account that we will be using in our program, and the data that they will be storing.
#[derive(InitSpace)] //auto calculate the space needed for this account, and add 8 bytes for the discriminator
#[account(discriminator = 1)] // this is the discriminator, it is used to identify the account type, and it is stored in the first 8 bytes of the account data
  pub struct Escrow {
  pub seed: u64,
  pub maker: Pubkey,
  pub mint_a: Pubkey,
  pub mint_b: Pubkey,
  pub receive: u64,
  pub bump: u8,
}