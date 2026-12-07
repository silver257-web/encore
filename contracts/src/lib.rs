//! Encore Royalty Splitter — a Soroban contract that splits a release's
//! streaming revenue between the artist, the producer, and the fans who
//! backed it.
//!
//! Flow:
//! 1. `init` records the admin (the release owner) and the payout token
//!    (e.g. USDC). The token address is recorded at init because every
//!    payout is a real token transfer — the contract has to know which
//!    token to move.
//! 2. The admin calls `set_splits` with the artist's share, the producer's
//!    share, and a map of backer addresses to shares, all in basis points
//!    (1 bp = 0.01%; 10_000 bps = 100%). The total of ALL shares must be
//!    exactly 10_000 bps, or the call fails.
//! 3. Anyone can call `fund_release` to pay streaming revenue into the
//!    release pot (a real token transfer from the caller to the contract).
//! 4. The admin calls `distribute`, which splits the current pot by the
//!    stored shares and transfers each party's payout in the token.
//!    Each payout is `balance * share_bps / 10_000`; integer-division dust
//!    stays in the contract for the next distribution.
//!
//! `distribute` is admin-only: only the release owner triggers payouts, so
//! a payout can't be forced mid-month before the revenue for the period is
//! fully in. Funding is open to anyone (anyone can pay revenue in).
//!
//! Source only — this contract is NOT deployed anywhere, and no contract
//! address is claimed in this repo.

#![no_std]

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token, Address, Env, Map,
};

const TOTAL_BPS: u32 = 10_000;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Admin,
    Token,
    Artist,
    ArtistBps,
    Producer,
    ProducerBps,
    Backers,
}

/// The stored royalty split, returned by the `splits` view.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Splits {
    pub artist: Address,
    pub artist_bps: u32,
    pub producer: Address,
    pub producer_bps: u32,
    pub backers: Map<Address, u32>,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum SplitterError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    SplitsNotSet = 3,
    SharesNotTotal = 4,
    InvalidShare = 5,
    ZeroBalance = 6,
    InvalidAmount = 7,
}

#[contract]
pub struct RoyaltySplitter;

/// Emitted by `init`.
#[contractevent(topics = ["init"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SplitterInitialized {
    #[topic]
    pub admin: Address,
    #[topic]
    pub token: Address,
}

/// Emitted by `set_splits`.
#[contractevent(topics = ["splits_set"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SplitsSet {
    #[topic]
    pub admin: Address,
    pub artist_bps: u32,
    pub producer_bps: u32,
    pub backers: Map<Address, u32>,
}

/// Emitted by `fund_release`.
#[contractevent(topics = ["funded"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Funded {
    #[topic]
    pub from: Address,
    pub amount: i128,
}

/// Emitted by `distribute`.
#[contractevent(topics = ["distributed"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Distributed {
    pub total: i128,
    pub artist_amount: i128,
    pub producer_amount: i128,
}

fn get_admin(env: &Env) -> Result<Address, SplitterError> {
    env.storage()
        .instance()
        .get(&DataKey::Admin)
        .ok_or(SplitterError::NotInitialized)
}

fn get_token(env: &Env) -> Result<Address, SplitterError> {
    env.storage()
        .instance()
        .get(&DataKey::Token)
        .ok_or(SplitterError::NotInitialized)
}

fn get_splits(env: &Env) -> Result<Splits, SplitterError> {
    let artist: Option<Address> = env.storage().instance().get(&DataKey::Artist);
    let artist = match artist {
        Some(a) => a,
        None => return Err(SplitterError::SplitsNotSet),
    };
    let artist_bps: u32 = env
        .storage()
        .instance()
        .get(&DataKey::ArtistBps)
        .ok_or(SplitterError::SplitsNotSet)?;
    let producer: Address = env
        .storage()
        .instance()
        .get(&DataKey::Producer)
        .ok_or(SplitterError::SplitsNotSet)?;
    let producer_bps: u32 = env
        .storage()
        .instance()
        .get(&DataKey::ProducerBps)
        .ok_or(SplitterError::SplitsNotSet)?;
    let backers: Map<Address, u32> = env
        .storage()
        .instance()
        .get(&DataKey::Backers)
        .unwrap_or(Map::new(env));
    Ok(Splits {
        artist,
        artist_bps,
        producer,
        producer_bps,
        backers,
    })
}

#[contractimpl]
impl RoyaltySplitter {
    /// One-time setup: record the admin (release owner) and the payout
    /// token. The admin must authorize the call.
    pub fn init(env: Env, admin: Address, token: Address) -> Result<(), SplitterError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(SplitterError::AlreadyInitialized);
        }
        admin.require_auth();
        let storage = env.storage().instance();
        storage.set(&DataKey::Admin, &admin);
        storage.set(&DataKey::Token, &token);
        SplitterInitialized {
            admin,
            token,
        }
        .publish(&env);
        Ok(())
    }

    /// Set (or replace) the royalty split. Admin only. The artist and
    /// producer shares plus every backer share must total exactly 10_000
    /// bps (100%), or the call fails. A single share of 0 bps is allowed
    /// for the artist/producer only via a 0 entry; backer shares must be
    /// greater than 0.
    pub fn set_splits(
        env: Env,
        artist: Address,
        artist_bps: u32,
        producer: Address,
        producer_bps: u32,
        backers: Map<Address, u32>,
    ) -> Result<(), SplitterError> {
        let admin = get_admin(&env)?;
        admin.require_auth();
        if artist_bps > TOTAL_BPS || producer_bps > TOTAL_BPS {
            return Err(SplitterError::InvalidShare);
        }
        let mut total: u64 = artist_bps as u64 + producer_bps as u64;
        for (_, share) in backers.iter() {
            if share == 0 || share > TOTAL_BPS {
                return Err(SplitterError::InvalidShare);
            }
            total += share as u64;
        }
        if total != TOTAL_BPS as u64 {
            return Err(SplitterError::SharesNotTotal);
        }
        let storage = env.storage().instance();
        storage.set(&DataKey::Artist, &artist);
        storage.set(&DataKey::ArtistBps, &artist_bps);
        storage.set(&DataKey::Producer, &producer);
        storage.set(&DataKey::ProducerBps, &producer_bps);
        storage.set(&DataKey::Backers, &backers);
        SplitsSet {
            admin,
            artist_bps,
            producer_bps,
            backers,
        }
        .publish(&env);
        Ok(())
    }

    /// Pay streaming revenue into the release pot. Anyone may call it; the
    /// amount is transferred in the payout token from the caller to the
    /// contract, and the caller must authorize the transfer.
    pub fn fund_release(env: Env, from: Address, amount: i128) -> Result<(), SplitterError> {
        let _ = get_admin(&env)?;
        if amount <= 0 {
            return Err(SplitterError::InvalidAmount);
        }
        from.require_auth();
        let token_addr = get_token(&env)?;
        let token_client = token::Client::new(&env, &token_addr);
        let contract_address = env.current_contract_address();
        token_client.transfer(&from, &contract_address, &amount);
        Funded { from, amount }.publish(&env);
        Ok(())
    }

    /// Split the current pot by the stored shares and pay each party in
    /// the payout token. Admin only. Fails if no splits are set or the
    /// pot is empty. Each payout is `balance * share_bps / 10_000`;
    /// integer-division dust stays in the contract.
    pub fn distribute(env: Env) -> Result<(), SplitterError> {
        let admin = get_admin(&env)?;
        admin.require_auth();
        let splits = get_splits(&env)?;
        let token_addr = get_token(&env)?;
        let token_client = token::Client::new(&env, &token_addr);
        let contract_address = env.current_contract_address();
        let balance = token_client.balance(&contract_address);
        if balance <= 0 {
            return Err(SplitterError::ZeroBalance);
        }
        let artist_amount = balance * splits.artist_bps as i128 / TOTAL_BPS as i128;
        if artist_amount > 0 {
            token_client.transfer(&contract_address, &splits.artist, &artist_amount);
        }
        let producer_amount = balance * splits.producer_bps as i128 / TOTAL_BPS as i128;
        if producer_amount > 0 {
            token_client.transfer(&contract_address, &splits.producer, &producer_amount);
        }
        let mut backers_total: i128 = 0;
        for (backer, share) in splits.backers.iter() {
            let amount = balance * share as i128 / TOTAL_BPS as i128;
            if amount > 0 {
                token_client.transfer(&contract_address, &backer, &amount);
                backers_total += amount;
            }
        }
        let total = artist_amount + producer_amount + backers_total;
        Distributed {
            total,
            artist_amount,
            producer_amount,
        }
        .publish(&env);
        Ok(())
    }

    // -- Views --

    pub fn admin(env: Env) -> Result<Address, SplitterError> {
        get_admin(&env)
    }

    pub fn token(env: Env) -> Result<Address, SplitterError> {
        get_token(&env)
    }

    /// The stored royalty split. Fails if `set_splits` has not been called.
    pub fn splits(env: Env) -> Result<Splits, SplitterError> {
        get_splits(&env)
    }

    /// Current release pot: the contract's balance in the payout token.
    pub fn balance(env: Env) -> Result<i128, SplitterError> {
        let token_addr = get_token(&env)?;
        let token_client = token::Client::new(&env, &token_addr);
        Ok(token_client.balance(&env.current_contract_address()))
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::{Address as _, MockAuth, MockAuthInvoke};
    use soroban_sdk::{Env, IntoVal, Map};

    fn setup(env: &Env) -> (Address, RoyaltySplitterClient<'_>, Address, Address) {
        env.mock_all_auths();
        let contract_id = env.register(RoyaltySplitter, ());
        let client = RoyaltySplitterClient::new(env, &contract_id);
        let admin = Address::generate(env);
        let token_id = env.register_stellar_asset_contract_v2(admin.clone()).address();
        client.init(&admin, &token_id);
        (contract_id, client, admin, token_id)
    }

    fn backers_map(env: &Env, entries: &[(Address, u32)]) -> Map<Address, u32> {
        let mut map = Map::new(env);
        for (addr, share) in entries {
            map.set(addr.clone(), *share);
        }
        map
    }

    #[test]
    fn init_stores_admin_and_token() {
        let env = Env::default();
        let (_, client, admin, token_id) = setup(&env);
        assert_eq!(client.admin(), admin);
        assert_eq!(client.token(), token_id);
    }

    #[test]
    fn init_twice_fails() {
        let env = Env::default();
        let (_, client, admin, token_id) = setup(&env);
        assert_eq!(
            client.try_init(&admin, &token_id),
            Err(Ok(SplitterError::AlreadyInitialized))
        );
    }

    #[test]
    fn set_splits_stores_splits_when_total_is_10000() {
        let env = Env::default();
        let (_, client, _, _) = setup(&env);
        let artist = Address::generate(&env);
        let producer = Address::generate(&env);
        let backer1 = Address::generate(&env);
        let backer2 = Address::generate(&env);
        let backers = backers_map(&env, &[(backer1.clone(), 1500), (backer2.clone(), 1000)]);
        client.set_splits(&artist, &5500, &producer, &2000, &backers);
        let stored = client.splits();
        assert_eq!(stored.artist, artist);
        assert_eq!(stored.artist_bps, 5500);
        assert_eq!(stored.producer, producer);
        assert_eq!(stored.producer_bps, 2000);
        assert_eq!(stored.backers.get(backer1), Some(1500));
        assert_eq!(stored.backers.get(backer2), Some(1000));
        assert_eq!(stored.backers.len(), 2);
    }

    #[test]
    fn set_splits_fails_when_total_is_9999() {
        let env = Env::default();
        let (_, client, _, _) = setup(&env);
        let artist = Address::generate(&env);
        let producer = Address::generate(&env);
        let backer = Address::generate(&env);
        let backers = backers_map(&env, &[(backer, 2499)]);
        // 5500 + 2000 + 2499 = 9999
        assert_eq!(
            client.try_set_splits(&artist, &5500, &producer, &2000, &backers),
            Err(Ok(SplitterError::SharesNotTotal))
        );
    }

    #[test]
    fn set_splits_fails_when_total_is_10001() {
        let env = Env::default();
        let (_, client, _, _) = setup(&env);
        let artist = Address::generate(&env);
        let producer = Address::generate(&env);
        let backer = Address::generate(&env);
        let backers = backers_map(&env, &[(backer, 2501)]);
        // 5500 + 2000 + 2501 = 10001
        assert_eq!(
            client.try_set_splits(&artist, &5500, &producer, &2000, &backers),
            Err(Ok(SplitterError::SharesNotTotal))
        );
    }

    #[test]
    fn non_admin_cannot_set_splits() {
        let env = Env::default();
        let contract_id = env.register(RoyaltySplitter, ());
        let client = RoyaltySplitterClient::new(&env, &contract_id);
        let admin = Address::generate(&env);
        let token_id = env.register_stellar_asset_contract_v2(admin.clone()).address();
        // Init with only the admin's auth mocked, so the next call has no
        // admin authorization at all and require_auth must fail.
        client
            .mock_auths(&[MockAuth {
                address: &admin,
                invoke: &MockAuthInvoke {
                    contract: &contract_id,
                    fn_name: "init",
                    args: soroban_sdk::vec![
                        &env,
                        admin.clone().into_val(&env),
                        token_id.clone().into_val(&env)
                    ],
                    sub_invokes: &[],
                },
            }])
            .init(&admin, &token_id);
        let artist = Address::generate(&env);
        let producer = Address::generate(&env);
        let backers = Map::new(&env);
        assert!(client
            .try_set_splits(&artist, &8000, &producer, &2000, &backers)
            .is_err());
    }

    #[test]
    fn fund_release_increases_balance() {
        let env = Env::default();
        let (contract_id, client, admin, token_id) = setup(&env);
        let sac_client = token::StellarAssetClient::new(&env, &token_id);
        let funder = Address::generate(&env);
        sac_client.mint(&funder, &500_000);
        assert_eq!(client.balance(), 0);
        client.fund_release(&funder, &500_000);
        assert_eq!(client.balance(), 500_000);
        assert_eq!(
            token::Client::new(&env, &token_id).balance(&contract_id),
            500_000
        );
        // The admin is unused here except to silence the warning-free setup.
        let _ = admin;
    }

    #[test]
    fn distribute_splits_known_amount_correctly() {
        let env = Env::default();
        let (contract_id, client, admin, token_id) = setup(&env);
        let sac_client = token::StellarAssetClient::new(&env, &token_id);
        let token_client = token::Client::new(&env, &token_id);
        let artist = Address::generate(&env);
        let producer = Address::generate(&env);
        let backer1 = Address::generate(&env);
        let backer2 = Address::generate(&env);
        // 55% artist, 20% producer, 15% + 10% backers = 100%.
        let backers = backers_map(&env, &[(backer1.clone(), 1500), (backer2.clone(), 1000)]);
        client.set_splits(&artist, &5500, &producer, &2000, &backers);
        let funder = Address::generate(&env);
        sac_client.mint(&funder, &1_000_000);
        client.fund_release(&funder, &1_000_000);
        assert_eq!(client.balance(), 1_000_000);
        client.distribute();
        assert_eq!(token_client.balance(&artist), 550_000);
        assert_eq!(token_client.balance(&producer), 200_000);
        assert_eq!(token_client.balance(&backer1), 150_000);
        assert_eq!(token_client.balance(&backer2), 100_000);
        assert_eq!(token_client.balance(&contract_id), 0);
        assert_eq!(client.balance(), 0);
        let _ = admin;
    }

    #[test]
    fn distribute_with_dust_leaves_remainder_in_contract() {
        let env = Env::default();
        let (contract_id, client, _, token_id) = setup(&env);
        let sac_client = token::StellarAssetClient::new(&env, &token_id);
        let token_client = token::Client::new(&env, &token_id);
        let artist = Address::generate(&env);
        let producer = Address::generate(&env);
        let backer = Address::generate(&env);
        // 1/3-style split that does not divide evenly: 3333 + 3333 + 3334.
        let backers = backers_map(&env, &[(backer.clone(), 3334)]);
        client.set_splits(&artist, &3333, &producer, &3333, &backers);
        let funder = Address::generate(&env);
        sac_client.mint(&funder, &100);
        client.fund_release(&funder, &100);
        client.distribute();
        // 100 * 3333 / 10000 = 33 each; backer 100 * 3334 / 10000 = 33.
        // 33 + 33 + 33 = 99, so 1 unit of dust stays in the contract.
        assert_eq!(token_client.balance(&artist), 33);
        assert_eq!(token_client.balance(&producer), 33);
        assert_eq!(token_client.balance(&backer), 33);
        assert_eq!(token_client.balance(&contract_id), 1);
    }

    #[test]
    fn distribute_with_no_splits_fails() {
        let env = Env::default();
        let (contract_id, client, _, token_id) = setup(&env);
        let sac_client = token::StellarAssetClient::new(&env, &token_id);
        let funder = Address::generate(&env);
        sac_client.mint(&funder, &1_000);
        client.fund_release(&funder, &1_000);
        assert_eq!(
            client.try_distribute(),
            Err(Ok(SplitterError::SplitsNotSet))
        );
        let _ = contract_id;
    }

    #[test]
    fn distribute_with_zero_balance_fails() {
        let env = Env::default();
        let (_, client, _, _) = setup(&env);
        let artist = Address::generate(&env);
        let producer = Address::generate(&env);
        let backers = Map::new(&env);
        client.set_splits(&artist, &8000, &producer, &2000, &backers);
        assert_eq!(
            client.try_distribute(),
            Err(Ok(SplitterError::ZeroBalance))
        );
    }

    #[test]
    fn second_distribute_after_pot_empty_fails() {
        let env = Env::default();
        let (_, client, _, token_id) = setup(&env);
        let sac_client = token::StellarAssetClient::new(&env, &token_id);
        let artist = Address::generate(&env);
        let producer = Address::generate(&env);
        let backers = Map::new(&env);
        client.set_splits(&artist, &8000, &producer, &2000, &backers);
        let funder = Address::generate(&env);
        sac_client.mint(&funder, &1_000_000);
        client.fund_release(&funder, &1_000_000);
        client.distribute();
        assert_eq!(client.balance(), 0);
        assert_eq!(
            client.try_distribute(),
            Err(Ok(SplitterError::ZeroBalance))
        );
    }
}
