# 🚀 Solana Crowdfunding Platform

A decentralized crowdfunding smart contract built on Solana using the Anchor framework. Think Kickstarter, but on-chain — creators can raise funds, and donors are guaranteed refunds if the goal isn't met.

---

## 📋 Overview

This program allows creators to:
- Launch fundraising campaigns with a goal and deadline
- Accept SOL donations locked in a secure vault (PDA)
- Withdraw funds only if the goal is reached after the deadline
- Guarantee refunds to donors if the campaign fails

---

## 🏗️ Architecture

```
Creator
  └── Campaign Account (PDA) → stores campaign metadata
        └── Vault Account (SystemAccount PDA) → holds SOL donations
              └── Contribution Accounts (PDA per donor) → tracks each donor's amount
```

### Data Structures

```rust
pub struct Campaign {
    pub creator: Pubkey,  // Who created this campaign
    pub goal: u64,        // Target amount in lamports
    pub raised: u64,      // Current amount raised
    pub deadline: i64,    // Unix timestamp when campaign ends
    pub claimed: bool,    // Whether funds have been withdrawn
}

pub struct Contribution {
    pub amount: u64,      // Amount contributed by a specific donor
}
```

### PDA Seeds

| Account | Seeds |
|---|---|
| Campaign | `["campaign", creator_pubkey]` |
| Vault | `["vault", campaign_pubkey]` |
| Contribution | `["contribution", campaign_pubkey, contributor_pubkey]` |

---

## ⚙️ Instructions

### 1. `create_campaign(goal, deadline)`
Sets up a new fundraising campaign.

- `goal` — target amount in lamports
- `deadline` — Unix timestamp when the campaign ends (must be in the future)

### 2. `contribute(amount)`
Donor sends SOL to the campaign vault.

- Transfers SOL from donor → vault PDA
- Updates `campaign.raised`
- Tracks per-donor contribution

### 3. `withdraw()`
Creator claims funds if the campaign succeeded.

Conditions:
- `raised >= goal`
- `current_time >= deadline`
- Caller must be the campaign creator
- Campaign must not be already claimed

### 4. `refund()`
Donor reclaims their contribution if the campaign failed.

Conditions:
- `raised < goal`
- `current_time >= deadline`

---

## 🛠️ Tech Stack

- **Blockchain**: Solana
- **Framework**: Anchor `^0.32.1`
- **Language**: Rust (program), TypeScript (tests)
- **Testing**: ts-mocha + Chai

---

## 🚀 Getting Started

### Prerequisites

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install Solana CLI
sh -c "$(curl -sSfL https://release.solana.com/stable/install)"

# Install Anchor
cargo install --git https://github.com/coral-xyz/anchor anchor-cli --locked

# Install Node dependencies
yarn install
```

### Build

```bash
anchor build
```

### Test (Local)

```bash
# Terminal 1 — start local validator
solana-test-validator --reset

# Terminal 2 — run tests
anchor test --skip-local-validator
```

---

## 🌐 Deploy to Devnet

### 1. Set Solana CLI to Devnet
```bash
solana config set --url devnet
solana config get  # verify
```

### 2. Fund Your Wallet
```bash
solana balance

# Airdrop SOL (repeat until you have ~5 SOL)
solana airdrop 2
solana airdrop 2
```

> If airdrop is rate-limited, use the web faucet at https://faucet.solana.com

### 3. Update `Anchor.toml`
```toml
[provider]
cluster = "Devnet"
wallet = "~/.config/solana/id.json"

[programs.devnet]
crowdfunding = "eiztgGugRBJYvxkFRFS8d9Gp2TtFrHAGymDCEctDaXe"
```

### 4. Build & Deploy
```bash
anchor build
anchor deploy
```

### 5. Verify on Explorer
```
https://explorer.solana.com/address/eiztgGugRBJYvxkFRFS8d9Gp2TtFrHAGymDCEctDaXe?cluster=devnet
```

---

## 🧪 Test Coverage

| # | Scenario | Expected |
|---|---|---|
| 1 | Create campaign (goal=2 SOL, deadline=5s) | ✅ Campaign created |
| 2 | Contributor1 donates 1.2 SOL | ✅ raised = 1.2 SOL |
| 3 | Contributor2 donates 1 SOL | ✅ raised = 2.2 SOL ≥ goal |
| 4 | Withdraw before deadline | ❌ Fails with `NotYet` |
| 5 | Wait for deadline, then withdraw | ✅ Funds sent to creator |
| 6 | Withdraw again (double withdrawal) | ❌ Fails with `CampaignClaimed` |

---

## 🔐 Security Notes

- Donations are held in a **separate vault PDA** (not the creator's wallet) — funds are locked until conditions are met
- Double withdrawal is prevented via the `claimed` flag
- Only the campaign creator can call `withdraw` (enforced via `has_one = creator`)

---

## 📁 Project Structure

```
crowdfunding/
├── programs/
│   └── crowdfunding/
│       └── src/
│           └── lib.rs          # Smart contract
├── tests/
│   └── crowdfunding.ts         # Anchor tests
├── Anchor.toml                 # Anchor config
├── Cargo.toml
└── package.json
```

---

## 🔗 Program ID

```
8qzsLvEjZ1mDbASSLnp4vqVuArNyGqbozgkAfM3pW999
```

---

## 📚 Resources

- [Anchor Documentation](https://www.anchor-lang.com/)