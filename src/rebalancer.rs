use orca_whirlpools::{
    open_full_range_position_instructions, 
    set_whirlpools_config_address, 
    fetch_positions_for_owner,
    fetch_whirlpool,
    IncreaseLiquidityParam, 
    WhirlpoolsConfigInput,
    PositionOrBundle
};
use orca_whirlpools_core::decrease_liquidity_quote;
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signature::Signer;
use solana_sdk::signer::keypair::Keypair;
use orca_tx_sender::{
    build_and_send_transaction,
    set_rpc, 
    get_rpc_client
};
use std::str::FromStr;
use orca_whirlpools::{
    fetch_whirlpool, set_whirlpools_config_address, WhirlpoolsConfigInput,
};
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;


const SOL_ADDRESS = Pubkey::from_str("So11111111111111111111111111111111111111112").unwrap();
const USDC_ADDRESS = Pubkey::from_str("EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v").unwrap();

struct Rebalancer {
    wallet: Keypair,
    threshold_ratio: f64,
    threshold_compound: f64,
    percent_range: f64,
    whirlpool_address: Pubkey
}

impl Rebalancer {

    pub fn new(wallet: Keypair, threshold_ratio: f64, threshold_compound: f64, percent_range: f64, whirlpool_address: Pubkey, rpc_url: String) -> Self {
        set_rpc(rpc_url).await?;
        set_whirlpools_config_address(WhirlpoolsConfigInput::SolanaMainnetBeta).unwrap();
        self {wallet, threshold_ratio, threshold_compound, percent_range, whirlpool_address}
    }

    pub fn create_initial_position(&self, USDC_value: f64) {
        // create a new position with USDC_value USDC and the same value of SOL.
        let rpc = get_rpc_client()?;
        let current_bin_price = self.find_current_bin_price();
        let lower_price = current_bin_price * (1 - self.percent_range / 2);
        let upper_price = current_bin_price * (1 + self.percent_range / 2);
        let param = IncreaseLiquidityParam::TokenA(USDC_value/2);
        let result = open_position_instructions(
            rpc,
            whirlpool_address,
            lower_price,
            upper_price,
            param: IncreaseLiquidityParam,
            Some(100),
            Some(self.wallet.pubkey()),
        ).await?;

        let mut signers: Vec<&dyn Signer> = vec![&self.wallet];
        signers.extend(result.additional_signers.iter().map(|kp| kp as &dyn Signer));
        println!("Signers: {:?}", signers);

        println!("Quote token mac B: {:?}", result.quote.token_max_b);
        println!("Initialization cost: {:?}", result.initialization_cost);
        println!("Position mint: {:?}", result.position_mint);
        
        let signature = build_and_send_transaction(
            result.instructions,
            &signers,
            Some(CommitmentLevel::Confirmed),
            None, // No address lookup tables
        ).await?;
        
        println!("Transaction sent: {}", signature);
        Ok(())
    }

    pub async fn find_ratio_of_position(&self) -> Result<(u64, u64), Box<dyn std::error::Error>> {
        // find the ratio of the position
        let rpc = get_rpc_client()?;
        let owner_address = self.wallet.pubkey();

        // Fetch all positions for the owner
        let positions = fetch_positions_for_owner(&rpc, owner_address).await?;
        
        // Find the position that matches the whirlpool address
        let matching_position = positions
            .into_iter()
            .find_map(|pos_or_bundle| {
                match pos_or_bundle {
                    PositionOrBundle::Position(position) => {
                        if position.whirlpool == self.whirlpool_address {
                            Some(position)
                        } else {
                            None
                        }
                    }
                    PositionOrBundle::Bundle(_) => None, // Skip bundles for now
                }
            });

        match matching_position {
            Some(position) => {
                // Fetch the whirlpool state to get current sqrt_price
                let whirlpool = fetch_whirlpool(&rpc, &self.whirlpool_address).await?;
                
                // Calculate token amounts using decrease_liquidity_quote
                let quote = decrease_liquidity_quote(
                    position.liquidity,
                    0, // slippage tolerance in basis points
                    whirlpool.sqrt_price,
                    position.tick_lower_index,
                    position.tick_upper_index,
                )?;

                println!("Token A amount: {}", quote.token_est_a);
                println!("Token B amount: {}", quote.token_est_b);
                
                Ok((quote.token_est_a, quote.token_est_b))
            }
            None => {
                Err(format!(
                    "No position found for whirlpool address: {}", 
                    self.whirlpool_address
                ).into())
            }
        }
    }
    
    pub fn rebalance_position(&self) {
        // rebalance the position to 50-50 using jupiter swap
    }

    pub fn compound_position(&self) {
        // compound the position once yeild is available for harvesting
        //implement later
    }

    pub fn find_current_bin_price(&self) {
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
}

#[tokio::main]
async fn main() -> Result<()> {
    let rebalancer = Rebalancer::new(wallet, threshold_ratio, threshold_compound, percent_range, whirlpool_address, rpc_url).await?;
    rebalancer.find_current_bin_price().await?;
    Ok(())
}