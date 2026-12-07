# Encore

Fans fund an artist's next release — and when the streaming money comes in, a Soroban contract splits it between the artist, the producers, and the fans who backed it. No label in the middle, no royalty statement to chase.

## About

Encore is a home for on-chain music royalties on Stellar. The idea is simple: fans put money into a release up front, streams earn royalties, and a contract divides the revenue in USDC by the agreed percentages. The site makes that concrete with two tools — a royalty-split calculator where you set the streams, the per-stream rate and each party's percentage and watch the payouts work out, and a demo funding view with three artist releases where you can back a release and see its goal move. The contract that does the splitting is the `encore-royalty-splitter`: the admin sets the split (artist, producer and backer shares in basis points, totalling exactly 10,000), anyone can pay revenue in with `fund_release`, and the admin calls `distribute` to pay each party its share. The contract is in this repo as source code; it has not been deployed, so there is no contract address yet.

<img src="frontend/assets/logo.svg" alt="Encore logo" width="200">

Built by Encore.

## What it does

- Royalty-split calculator: monthly streams and an editable per-stream rate, plus editable artist / producers / backers percentages with a live running total — splits must total exactly 100% or the payouts are blocked with a clear message. Outputs total monthly revenue and each party's payout in USDC, as amounts and a visual split bar
- Demo funding view: three demo artist releases with funding goals in USDC, amounts raised, backer counts, and progress bars; a "back this release" control adds a backing amount (client-side only) and updates the raised total, backer count, and progress bar
- Four-step how-it-works walkthrough — fund, release, streams, split — with inline SVG icons
- Mechanism section explaining the split pattern (revenue in → contract splits by the agreed percentages → each party paid in USDC), with the real XLM and USDC Stellar Asset Contract addresses (testnet and mainnet), each linked to Stellar Expert — the royalty-split contract itself has no address yet because it is not deployed
- FAQ covering how fans get paid, what happens if a release flops, whether the split can change, how streams are counted, wallets, and payout timing

The calculator figures and funding amounts are illustrative demos: no wallet is connected, no contract is deployed, and no funds move.

## Layout

- `frontend/` — the website: `index.html`, `css/style.css`, `js/main.js`, `assets/logo.svg`
- `contracts/` — the Soroban royalty-splitter contract (`encore-royalty-splitter`, soroban-sdk 30.0.0)
- `.env.example` — public config template; copy it to `.env` and never commit the real one
- `README.md` — this file

## Deploy

The whole site is static — no build step, no server — and the files a host needs are all in `frontend/`:

- **GitHub Pages:** the branch picker only offers the repo root or `/docs`, so use the Static HTML workflow instead — Pages → Build and deployment → GitHub Actions → Static HTML — and set the workflow's upload path to `frontend/`. The site then lives at `https://silver257-web.github.io/encore/`.
- **Vercel:** import the repo at [vercel.com/new](https://vercel.com/new) and set the Root Directory to `frontend/`. No framework preset or build command needed.
- **Netlify:** set the Publish directory to `frontend/`, or drag the `frontend/` folder onto [app.netlify.com/drop](https://app.netlify.com/drop).

## Run it locally

```bash
git clone https://github.com/silver257-web/encore.git
cd encore/frontend
python3 -m http.server 8000
```

Then open http://localhost:8000 in your browser.

## Contracts (Rust)

The repo includes the Soroban contract source for the royalty splitter, in `contracts/` (crate `encore-royalty-splitter`, soroban-sdk 30.0.0). The contract records an admin and a payout token at `init`; the admin sets the split with `set_splits` (artist + producer + backer shares in basis points, totalling exactly 10,000); anyone can pay revenue in with `fund_release` (a real token transfer into the contract); and the admin calls `distribute` to split the pot by the stored shares and transfer each party's payout in the token — integer-division dust stays in the contract.

Run the tests:

```bash
cd contracts
cargo test
stellar contract build    # WASM build (wasm32v1-none)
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
