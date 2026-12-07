# Encore

Fans fund an artist's next release — and when the streaming money comes in, a Soroban contract splits it automatically between the artist, the producers, and the fans who backed it.

## About

This repo is the Encore website — a dark, music-led home for on-chain music royalties on Stellar. It explains the funding-to-payout flow (fans fund a release, streams earn royalties, a contract splits the revenue in USDC), and includes an interactive royalty-split calculator and a demo funding view where you can back a release and watch its goal move.

<img src="assets/logo.svg" alt="Encore logo" width="200">

Built by Encore.

## What it does

- Interactive royalty-split calculator: monthly streams and an editable per-stream rate, plus editable artist / producers / backers percentages with a live running total — splits must total exactly 100% or the payouts are blocked with a clear message. Outputs total monthly revenue and each party's payout in USDC, as amounts and a visual split bar
- Demo funding view: three demo artist releases with funding goals in USDC, amounts raised, backer counts, and progress bars; a "back this release" control adds a backing amount (client-side only) and updates the raised total, backer count, and progress bar
- How-it-works walkthrough in four steps — fund, release, streams, split — with inline SVG icons
- Mechanism section explaining the split pattern (revenue in → contract splits by the agreed percentages → each party paid in USDC), with the real Stellar Asset Contract addresses for XLM and USDC (testnet and mainnet), each linked to Stellar Expert — the royalty-split contract itself is presented as a mechanism only, with no invented address
- FAQ covering how fans get paid, what happens if a release flops, whether the split can change, how streams are counted, wallets, and payout timing

The calculator figures and funding amounts are illustrative demos: no wallet is connected, no contract is deployed, and no funds move.

## Deploy

This site is a multi-file static site — no build step, no server.

### GitHub Pages (free)

1. On GitHub, open this repo → **Settings** → **Pages**.
2. Under **Build and deployment**, set **Source** to **Deploy from a branch**.
3. Choose branch **main** and folder **/ (root)**, then **Save**.
4. After a minute or two, the site is live at `https://silver257-web.github.io/encore/`.

### Vercel (free)

Import this repo at [vercel.com/new](https://vercel.com/new) — no framework preset or build command needed. Vercel gives it a live URL automatically.

### Netlify (free)

Drag the repo folder onto [app.netlify.com/drop](https://app.netlify.com/drop), or import the repo — no build command needed.

## Run it locally

```bash
git clone https://github.com/silver257-web/encore.git
cd encore
python3 -m http.server 8000
```

Then open http://localhost:8000 in your browser.

## Contracts (Rust)

The repo includes the Soroban contract source for the royalty splitter, in `contracts/` (crate `encore-royalty-splitter`, soroban-sdk 30.0.0). The contract records an admin and a payout token at `init`; the admin sets the split with `set_splits` (artist + producer + backer shares in basis points, totalling exactly 10,000); anyone can pay revenue in with `fund_release` (a real token transfer into the contract); and the admin calls `distribute` to split the pot by the stored shares and transfer each party's payout in the token — integer-division dust stays in the contract.

Run the tests:

```bash
cd contracts
cargo test
```

The contract is included as source only and is NOT yet deployed — there is no contract address in this repo.

## Environment

Copy `.env.example` to `.env` and fill in the values (the contract ID goes in after a deploy). `.env` is gitignored and never committed.

## Part of the Stellar Soroban set

- Soroban Playground
- Soroban Starter Studio
- Stellar App Directory
- Stellar Payments Demo
- Heirloom
- Stub
- Stronghold
- Raincover
- Encore (this repo)
- Mutual
