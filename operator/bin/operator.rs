use alloy_primitives::U256;
use alloy_sol_types::{sol, SolCall, SolValue};
use log::{debug, info};
use sp1_sdk::utils::setup_logger;
use std::time::Duration;
use tendermint_operator::{contract::ContractClient, util::TendermintRPCClient, TendermintProver};

sol! {
    contract SP1Tendermint {
        bytes32 public latestHeader;
        uint64 public latestHeight;

        function verifyTendermintProof(
            bytes calldata proof,
            bytes calldata publicValues
        ) public;
    }
}

/// An implementation of a Tendermint Light Client operator that will poll an onchain Tendermint
/// light client and generate a proof of the transition from the latest block in the contract to the
/// latest block on the chain. Then, submits the proof to the contract and updates the contract with
/// the latest block hash and height.
#[tokio::main]
async fn main_2() -> anyhow::Result<()> {
    dotenv::dotenv().ok();
    setup_logger();

    // Instantiate a contract client to interact with the deployed Solidity Tendermint contract.
    let contract_client = ContractClient::default();

    // Instantiate a Tendermint prover based on the environment variable.
    let tendermint_rpc_client = TendermintRPCClient::default();
    let prover = TendermintProver::new();

    loop {
        // Read the existing trusted header hash from the contract.
        let contract_latest_height = SP1Tendermint::latestHeightCall {}.abi_encode();
        let contract_latest_height = contract_client.read(contract_latest_height).await?;
        let contract_latest_height = U256::abi_decode(&contract_latest_height, true).unwrap();
        let trusted_block_height: u64 = contract_latest_height.try_into().unwrap();

        if trusted_block_height == 0 {
            panic!(
                "No trusted height found on the contract. Something is wrong with the contract."
            );
        }

        let chain_latest_block_height = tendermint_rpc_client.get_latest_block_height().await;
        let (trusted_light_block, target_light_block) = tendermint_rpc_client
            .get_light_blocks(trusted_block_height, chain_latest_block_height)
            .await;

        // Generate a proof of the transition from the trusted block to the target block.
        let proof_data =
            prover.generate_tendermint_proof(&trusted_light_block, &target_light_block);

        // Construct the on-chain call and relay the proof to the contract.
        let verify_tendermint_proof_call_data = SP1Tendermint::verifyTendermintProofCall {
            publicValues: proof_data.public_values.to_vec().into(),
            proof: proof_data.bytes().into(),
        }
        .abi_encode();
        contract_client
            .send(verify_tendermint_proof_call_data)
            .await?;

        info!(
            "Updated the latest block of Tendermint light client at address {} from block {} to block {}.",
            contract_client.contract, trusted_block_height, chain_latest_block_height
        );

        // Sleep for 60 seconds.
        debug!("sleeping for 60 seconds");
        tokio::time::sleep(Duration::from_secs(60)).await;
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {

    // if std::env::var("TENDERMINT_RPC_URL").is_err() {
        // panic!("TENDERMINT_RPC_URL environment variable is not set. Testnet : https://rpc-testnet5.composable-cosmos.composablenodes.tech/, Mainnet : https://rpc.composable-cosmos.composablenodes.tech/");
        std::env::set_var("TENDERMINT_RPC_URL", "https://rpc-testnet5.composable-cosmos.composablenodes.tech/");
    // }
    // if std::env::var("SP1_PROVER").is_err() {
        std::env::set_var("SP1_PROVER", "network");
    // }
    // if std::env::var("RUST_LOG").is_err() {
        std::env::set_var("RUST_LOG", "info");
    // }
    std::env::set_var("SP1_PRIVATE_KEY", "0x655f4ca58e26b0298afa39b4f065a9750e249f8903189719fb1d82c1df2f90e8");
    dotenv::dotenv().ok();
    setup_logger();

    let arg = std::env::args().nth(2).expect("Expected 2 arguments");
    let args: Vec<String> = std::env::args().collect();
    let trusted_block_height = args[1].parse::<u64>().unwrap();
    let chain_latest_block_height = args[2].parse::<u64>().unwrap();

    println!("trusted_block_height: {}", trusted_block_height);
    println!("chain_latest_block_height: {}", chain_latest_block_height);

    // return Ok(());

    // // Instantiate a contract client to interact with the deployed Solidity Tendermint contract.
    // let contract_client = ContractClient::default();

    // Instantiate a Tendermint prover based on the environment variable.
    let tendermint_rpc_client = TendermintRPCClient::default();
    let prover = TendermintProver::new();

    // Read the existing trusted header hash from the contract.
    // let contract_latest_height = SP1Tendermint::latestHeightCall {}.abi_encode();
    // let contract_latest_height = contract_client.read(contract_latest_height).await?;
    // let contract_latest_height = U256::abi_decode(&contract_latest_height, true).unwrap();
    // let trusted_block_height: u64 = contract_latest_height.try_into().unwrap();

    // let chain_latest_block_height = 0u64; 
    // let trusted_block_height = 0u64; 

    if chain_latest_block_height < trusted_block_height{
        panic!("Chain latest block height is less than trusted block height");
    }

    if trusted_block_height == 0 {
        panic!(
            "No trusted height found on the contract. Something is wrong with the contract."
        );
    }

    // let chain_latest_block_height = tendermint_rpc_client.get_latest_block_height().await;
    let (trusted_light_block, target_light_block) = tendermint_rpc_client
        .get_light_blocks(trusted_block_height, chain_latest_block_height)
        .await;

    // Generate a proof of the transition from the trusted block to the target block.
    let proof_data =
        prover.generate_tendermint_proof(&trusted_light_block, &target_light_block);

    

    // // Construct the on-chain call and relay the proof to the contract.
    let verify_tendermint_proof_call_data = SP1Tendermint::verifyTendermintProofCall {
        publicValues: proof_data.public_values.to_vec().into(),
        proof: proof_data.bytes().into(),
    };
    let publicValues = verify_tendermint_proof_call_data.publicValues;
    let proof = verify_tendermint_proof_call_data.proof;
    println!("publicValues: {:?}", publicValues);
    println!("proof: {:?}", proof);
    info!("proof____start{}proof____end", proof);
    info!("publicValues____start{}publicValues____end", publicValues);
    println!("Done!!!");
    Ok(())
}
