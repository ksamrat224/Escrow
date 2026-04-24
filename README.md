# Anchor Escrow with LiteSVM

This project is a Solana Anchor escrow program with a Rust integration test suite powered by LiteSVM.

It demonstrates:

- How to build an escrow flow with PDAs and ATAs
- How to swap two SPL token mints safely
- How to test the full flow locally without a validator

## What the Program Does

The program supports three instructions:

- make: Maker creates an escrow and deposits token A into a vault ATA owned by the escrow PDA
- take: Taker sends token B to maker, receives token A from vault, and closes escrow
- refund: Maker cancels escrow, withdraws token A back, and closes escrow

## Core Program Details

Program name: anchor_escrow  
Program ID (localnet config): 8grF973ZHsxYS9MaGQ3GEbChU3i1C4vtxVq9cms9VbBB

The escrow account stores:

- seed: unique u64 chosen by maker
- maker: maker public key
- mint_a: mint deposited by maker
- mint_b: mint expected from taker
- receive: amount of mint_b maker wants
- bump: PDA bump for escrow signer

Escrow PDA seeds:

- "escrow"
- maker pubkey
- seed (little-endian bytes)

Vault ATA:

- mint: mint_a
- authority: escrow PDA

## Instruction Flow

### 1) make

Maker initializes escrow account and vault ATA, then deposits mint_a tokens into vault via transfer_checked.

Validation highlights:

- receive > 0
- amount > 0

State updates:

- escrow account is initialized and populated
- vault receives amount of mint_a

### 2) take

Taker fulfills the offer:

- transfers escrow.receive of mint_b from taker ATA to maker ATA
- escrow PDA signs transfer of all mint_a from vault to taker ATA
- vault is closed
- escrow account is closed to maker

Validation highlights:

- escrow has_one maker
- escrow has_one mint_a
- escrow has_one mint_b
- PDA seeds and bump must match

### 3) refund

Maker cancels before taker accepts:

- escrow PDA signs transfer of all mint_a from vault back to maker ATA
- vault is closed
- escrow account is closed to maker

Validation highlights:

- escrow has_one maker
- escrow has_one mint_a
- PDA seeds and bump must match

## Project Structure

- programs/anchor_escrow/src/lib.rs: program entrypoints and instruction routing
- programs/anchor_escrow/src/instructions/make.rs: escrow creation and deposit
- programs/anchor_escrow/src/instructions/take.rs: swap execution and close flow
- programs/anchor_escrow/src/instructions/refund.rs: cancellation flow
- programs/anchor_escrow/src/state.rs: Escrow account state
- programs/anchor_escrow/src/errors.rs: custom error codes
- tests/anchor-litesvm-tests.rs: end-to-end LiteSVM test

## Testing with LiteSVM

The test in tests/anchor-litesvm-tests.rs covers the full happy path:

1. Loads compiled program .so into LiteSVM
2. Creates funded maker and taker accounts
3. Creates two mints and associated token accounts
4. Mints test balances
5. Sends make instruction
6. Verifies escrow + vault balances
7. Sends take instruction
8. Verifies escrow and vault are closed
9. Verifies final token balances for maker and taker

## How to Run

Prerequisites:

- Rust toolchain
- Solana CLI / Agave CLI
- Anchor CLI (this repo is pinned to 1.0.1)

Build program:

```bash
anchor build
```

Run Rust integration tests:

```bash
cargo test
```

## Notes

- The program uses token_interface and associated_token constraints, so it works through interface accounts rather than hardcoding one token implementation in account types.
- The current test file validates make plus take. Refund exists in program logic and can be covered by adding a second test case.
