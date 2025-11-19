use orca_whirlpools::{
    fetch_concentrated_liquidity_pool, set_whirlpools_config_address, WhirlpoolsConfigInput,
};
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;


const SOL_ADDRESS = Pubkey::from_str("So11111111111111111111111111111111111111112").unwrap();
const USDC_ADDRESS = Pubkey::from_str("EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v").unwrap();

fn find_current_bin_price() {
    // find the current bin price of the pool
    set_whirlpools_config_address(WhirlpoolsConfigInput::SolanaMainnetBeta).unwrap();
    let rpc = RpcClient::new("https://mainnet.helius-rpc.com/?api-key=c5909d42-95d5-4ab3-9974-32cdec3165c7".to_string());
    let tick_spacing = 64;
    let whirlpool = fetch_concentrated_liquidity_pool(&rpc, SOL_ADDRESS, USDC_ADDRESS, tick_spacing).await.unwrap();
    
    match whirlpool {
        PoolInfo::Initialized(pool) => {println!("Pool is has bin price:{:?}", pool.price); return pool.price},
        PoolInfo::Uninitialized(pool) => {println!("Pool is not initialized: {:?}", pool); return 0},
    }
}

fn main() {
    find_current_bin_price();
}
