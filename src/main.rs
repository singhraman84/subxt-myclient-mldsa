// ML-DSA experiments
//   connect -> create accounts from seed -> print key/sig sizes -> fund from Alice ->
//   [5] ledger latency  [6] keygen time  [7] pure signing time  [8] extrinsic size and weight

// The ML-DSA parameter set is decided by the subxt + polkadot-sdk branch this binary is built against,
// so every variant is run against its own node. The argument names the run and is CHECKED against the
// build before anything else happens, so results can never be labelled with the wrong variant.
//   ML-DSA-44: polkadot-sdk branch "dilithium-ml-dsa-44", subxt branch "dilithium-ml-dsa-44"
//   ML-DSA-65: polkadot-sdk branch "dilithium-ml-dsa-65", subxt branch "dilithium-ml-dsa-65"
//   ML-DSA-87: polkadot-sdk branch "dilithium",           subxt branch "master"



#![allow(unused_imports)]
#![allow(dead_code)]

mod helpers;
mod measuring_functions;

use std::env;
use std::error::Error;
use std::str::FromStr;
use subxt::config::Header;
use subxt::{OnlineClient, PolkadotConfig};
use subxt::backend::rpc::RpcClient;

use subxt::utils::AccountId32;
use subxt_signer::sr25519::Keypair as Sr25519Keypair;
use subxt_signer::ecdsa::Keypair as EcdsaKeypair;
use subxt_signer::dilithium::Keypair as DilithiumKeypair;
use subxt_signer::SecretUri;

use crate::helpers::*;
use crate::measuring_functions::*;

// 32-byte seed 
const SEED32: [u8; 32] = *b"99995678901234567890123456789999";

// For reference 1 coin = 1_000_000_000_000 units.
const FUND_AMOUNT: u128 = 10_000_000_000_000_000; // funding
const AMOUNT: u128 = 10_000;

const LEDGER_ITERS: usize = 1000;
const KEYGEN_ITERS: usize = 1000;
const SIGN_ITERS: usize = 1000;
const XT_ITERS: usize = 1000;

fn print_usage() {
    eprintln!("Usage: cargo run --release -- <mldsa44|mldsa65|mldsa87>");
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {

    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        print_usage();
        std::process::exit(1);
    }

    let choice = args[1].to_lowercase();
    let (tag, label) = match MLDSA_SETS.iter().find(|s| s.0 == choice) {
        Some(s) => (s.0, s.1), // e.g. ("mldsa44", "ML-DSA-44")
        None => {
            eprintln!("Unknown variant '{}'", args[1]);
            print_usage();
            std::process::exit(1);
        }
    };


    match detect_mldsa_build() {
        Some(built) if built == label => println!("Build check OK: this binary is {}", built),
        Some(built) => {
            eprintln!(
                "You asked for {} but this binary is built against {}. Build with the matching subxt / polkadot-sdk branch.",
                label, built
            );
            std::process::exit(1);
        }
        None => eprintln!("Warning: could not identify the ML-DSA set of this build, continuing as {}", label),
    }

    let ml = label.to_lowercase().replace('-', "_"); // e.g. "ml_dsa_44", used in csv file names
    let url = "ws://127.0.0.1:9944";

// 1. Connect to node, this snippet will check if a node is running and can be connected

    let rpc_client = RpcClient::from_url(url).await?;
    let api = OnlineClient::<PolkadotConfig>::from_rpc_client(rpc_client.clone()).await?;

    println!("✅ Connected to node");

// 2. Get latest block info: This will show that a Blockchain can be connected to get basic information like Block number and hash of the block

    let block = api.blocks().at_latest().await?;
    let header = block.header();

    println!("📦 Block number: {}", header.number);
    println!("🔗 Block hash: 0x{}", hex::encode(block.hash().as_ref()));

// 3. Generate an account using a seed using Sr25519, Ecdsa and ML-DSA

    let sr = Sr25519Keypair::from_secret_key(SEED32)?;
    let sr_sender = sr25519_account_id(&sr);

    let ec = EcdsaKeypair::from_secret_key(SEED32)?;
    let ec_sender = ecdsa_account_id(&ec);

    let dil = DilithiumKeypair::from_seed(SEED32);
    let dil_sender = dilithium_account_id(&dil);

    print_crypto_sizes(label, &sr, &ec, &dil, &sr_sender, &ec_sender, &dil_sender);

    println!("{}: {}", label, dil_sender);
    println!("Sr25519:   {}", sr_sender);
    println!("ECDSA:     {}", ec_sender);

// 4. Funding the accounts with some coins: For reference 1 coin = 1_000_000_000_000 units

    let alice = Sr25519Keypair::from_uri(&SecretUri::from_str("//Alice")?)?;
    let alice_account: AccountId32 = alice.public_key().into();

    println!("funding sr...");
    fund_account(&api, &alice, &sr_sender, FUND_AMOUNT).await?;
    println!("funding sr OK");

    println!("funding ecdsa...");
    fund_account(&api, &alice, &ec_sender, FUND_AMOUNT).await?;
    println!("funding ecdsa OK");

    println!("funding {}...", label);
    fund_account(&api, &alice, &dil_sender, FUND_AMOUNT).await?;
    println!("funding {} OK", label);

// Print free balance
    println!("Alice's free balance is...");
    free_balance(&api, "Alice", &alice_account).await?;
    println!("SR Sender's free balance is...");
    free_balance(&api, "SR Sender", &sr_sender).await?;
    println!("EC Sender's free balance is...");
    free_balance(&api, "EC Sender", &ec_sender).await?;
    println!("{} Account's free balance is...", label);
    free_balance(&api, &format!("{} Account", label), &dil_sender).await?;

 // 5. Performance evaluation measurement; Ledger Latency

    measure_ledger_latency(&api, &sr, &sr_sender, &alice_account, AMOUNT, LEDGER_ITERS, &format!("sr25519_{tag}_measure_transaction_latency.csv")).await?;

    measure_ledger_latency(&api, &ec, &ec_sender, &alice_account, AMOUNT, LEDGER_ITERS, &format!("ecdsa_{tag}_measure_transaction_latency.csv")).await?;

    measure_ledger_latency(&api, &dil, &dil_sender, &alice_account, AMOUNT, LEDGER_ITERS, &format!("{ml}_measure_transaction_latency.csv")).await?;


  // 6. Performance evaluation measurement; Key Generation from Seed to Key Pair Generation

    measure_keygen_seed_to_keypair("Sr25519", KEYGEN_ITERS, &format!("sr25519_{tag}_keygen.csv"), |i| {
        let mut seed = SEED32;
        seed[0] ^= i as u8;
        let kp = Sr25519Keypair::from_secret_key(seed)?;
        std::hint::black_box(kp);
        Ok(())
    })?;

    measure_keygen_seed_to_keypair("ECDSA", KEYGEN_ITERS, &format!("ecdsa_{tag}_keygen.csv"), |i| {
        let mut seed = SEED32;
        seed[0] ^= i as u8;
        let kp = EcdsaKeypair::from_secret_key(seed)?;
        std::hint::black_box(kp);
        Ok(())
    })?;

    measure_keygen_seed_to_keypair(label, KEYGEN_ITERS, &format!("{ml}_keygen.csv"), |i| {
        let mut seed = SEED32;
        seed[0] ^= i as u8;
        let kp = DilithiumKeypair::from_seed(seed);
        std::hint::black_box(kp);
        Ok(())
    })?;


  // 7. Performance evaluation measurement: Transaction Signing Latency

    measure_pure_signing_time(&sr, &sr_sender, SIGN_ITERS, &format!("sr25519_{tag}_sign_latency.csv"), "sr25519")?;
    measure_pure_signing_time(&ec, &ec_sender, SIGN_ITERS, &format!("ecdsa_{tag}_sign_latency.csv"), "ecdsa")?;
    measure_pure_signing_time(&dil, &dil_sender, SIGN_ITERS, &format!("{ml}_sign_latency.csv"), &ml)?;

  // 8. Performance evaluation measurement:   Transaction Size and Weight

    measure_extrinsic_size_and_weight(
        &api, &rpc_client, &sr, &sr_sender, &alice_account, AMOUNT,
        "sr25519", XT_ITERS, &format!("sr25519_{tag}_xt_size_weight.csv")
    ).await?;

    measure_extrinsic_size_and_weight(
        &api, &rpc_client, &ec, &ec_sender, &alice_account, AMOUNT,
        "ecdsa", XT_ITERS, &format!("ecdsa_{tag}_xt_size_weight.csv")
    ).await?;

    measure_extrinsic_size_and_weight(
        &api, &rpc_client, &dil, &dil_sender, &alice_account, AMOUNT,
        &ml, XT_ITERS, &format!("{ml}_xt_size_weight.csv")
    ).await?;

    Ok(())
}
