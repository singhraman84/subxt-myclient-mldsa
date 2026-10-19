// This file contains helper functions used in main.rs (ML-DSA experiments)
// Adapted from the Falcon helpers (courtesy of https://github.com/bsaviozz/subxt-dilithium).

use subxt::{OnlineClient, PolkadotConfig};
use subxt::ext::scale_value::Composite;
use subxt::ext::codec::Encode;
use subxt::utils::AccountId32;
use subxt::ext::futures::StreamExt;
use subxt::tx::Signer as SubxtSigner;

use subxt_signer::sr25519::Keypair as Sr25519Keypair;
use subxt_signer::ecdsa::Keypair as EcdsaKeypair;
use subxt_signer::dilithium::Keypair as DilithiumKeypair;
use sp_core::hashing::blake2_256;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use subxt::backend::rpc::rpc_params;
use serde_json::Value;
use subxt::backend::rpc::RpcClient;

use subxt::tx::TxStatus;


// This is the metadata file of the running node
#[subxt::subxt(runtime_metadata_path = "solochain_metadata.scale")]
pub mod polkadot_testnet {}



pub fn dest_multiaddress_id(dest: &AccountId32) -> subxt::dynamic::Value {
    let dest_bytes: &[u8] = dest.as_ref();
    subxt::dynamic::Value::variant(
        "Id",
        Composite::unnamed(vec![subxt::dynamic::Value::from_bytes(dest_bytes.to_vec())]),
    )
}

pub fn sr25519_account_id(sr: &Sr25519Keypair) -> AccountId32 {
    sr.public_key().into()
}

pub fn ecdsa_account_id(ec: &EcdsaKeypair) -> AccountId32 {
    let pk = ec.public_key();
    let pk33: &[u8] = pk.as_ref();
    blake2_256(pk33).into()
}

// AccountId32 of an ML-DSA keypair. 
pub fn dilithium_account_id(dil: &DilithiumKeypair) -> AccountId32 {
    <DilithiumKeypair as SubxtSigner<PolkadotConfig>>::account_id(dil)
}


// ML-DSA parameter sets, FIPS 204 sizes in bytes: (CLI name, label, signature, public key)
pub const MLDSA_SETS: [(&str, &str, usize, usize); 3] = [
    ("mldsa44", "ML-DSA-44", 2420, 1312),
    ("mldsa65", "ML-DSA-65", 3309, 1952),
    ("mldsa87", "ML-DSA-87", 4627, 2592),
];


// Signs a probe message through the Signer impl and compares the SCALE-encoded size of the resulting
// MultiSignature (1 variant byte + signature + public key) with the FIPS 204 sizes above.
pub fn detect_mldsa_build() -> Option<&'static str> {
    let probe = DilithiumKeypair::from_seed([7u8; 32]);
    let sig = <DilithiumKeypair as SubxtSigner<PolkadotConfig>>::sign(&probe, b"parameter-set-probe");
    let encoded_len = sig.encode().len() as i64;
    for (_, label, sig_len, pk_len) in MLDSA_SETS {
        // +-8 bytes of slack, in case the fork length-prefixes the byte arrays
        if (encoded_len - (1 + sig_len + pk_len) as i64).abs() <= 8 {
            return Some(label);
        }
    }
    None
}


pub fn summarize_us(mut xs: Vec<u128>) {
    xs.sort_unstable();
    let n = xs.len();
    let p = |q: f64| -> u128 {
        if n == 0 { return 0; }
        let idx = ((q * (n as f64 - 1.0)).round() as usize).min(n - 1);
        xs[idx]
    };
    let sum: u128 = xs.iter().copied().sum();
    let mean = if n == 0 { 0.0 } else { sum as f64 / n as f64 };

    println!("n={} mean_us={} p50_us={} p95_us={} p99_us={}",
        n, mean, p(0.50), p(0.95), p(0.99)
    );
}

// The function to fund the account (waits until the transfer is finalized)
pub async fn fund_account(
    api: &OnlineClient<PolkadotConfig>,
    from: &Sr25519Keypair,      // Alice
    to: &AccountId32,           // any scheme's derived AccountId32
    amount: u128,
) -> Result<(), Box<dyn std::error::Error>> {
    let tx = subxt::dynamic::tx(
        "Balances",
        "transfer_allow_death",
        vec![
            dest_multiaddress_id(to),
            subxt::dynamic::Value::u128(amount),
        ],
    );

    let signed = api.tx().create_signed(&tx, from, Default::default()).await?;
    let mut progress = signed.submit_and_watch().await?;

    while let Some(status) = progress.next().await {
        match status? {
            TxStatus::InFinalizedBlock(_) => break,
            TxStatus::Error { message }
            | TxStatus::Invalid { message }
            | TxStatus::Dropped { message } => return Err(message.into()),
            _ => {}
        }
    }
    Ok(())
}


pub async fn free_balance(
    api: &OnlineClient<PolkadotConfig>,
    label: &str,
    account: &AccountId32,
) -> Result<(), Box<dyn std::error::Error>> {
    const PAS_UNITS: u128 = 10_000_000_000;

    let storage = api.storage().at_latest().await?;

    let addr = polkadot_testnet::storage()
        .system()
        .account();

    let account_info = storage
        .fetch(&addr, (account.clone(),))
        .await?;

    let info = account_info.decode()?;

    println!(
        "{} Free Balance: {} ({} PAS)",
        label,
        info.data.free,
        info.data.free as f64 / PAS_UNITS as f64
    );

    Ok(())
}


// CSV files
pub fn csv_open_append_keygen(path: &str) -> Result<std::fs::File, Box<dyn std::error::Error>> {
    let exists = Path::new(path).exists();
    let mut f = OpenOptions::new().create(true).append(true).open(path)?;
    if !exists {
        writeln!(f, "iter,keygen_us")?;
    }
    Ok(f)
}

pub fn csv_open_append_sign(path: &str) -> Result<std::fs::File, Box<dyn std::error::Error>> {
    let exists = Path::new(path).exists();
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;

    if !exists {
        writeln!(f, "iter,sign_us")?;
    }

    Ok(f)
}

pub fn csv_open_append(path: &str) -> Result<std::fs::File, Box<dyn std::error::Error>> {
    let exists = Path::new(path).exists();
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;

    if !exists {
        writeln!(
            f,
            "iter,included_us,finalized_us,all_included_us,all_finalized_us"
        )?;
    }

    Ok(f)
}

// Function to print crypto sizes
pub fn print_crypto_sizes(
    label: &str,
    sr: &Sr25519Keypair,
    ec: &EcdsaKeypair,
    dil: &DilithiumKeypair,
    sr_sender: &AccountId32,
    ec_sender: &AccountId32,
    dil_sender: &AccountId32,
) {
    let msg: &[u8] = b"keysize-check";

    let sr_pub = sr.public_key();
    let ec_pub = ec.public_key();

    let sr_sig = sr.sign(msg);
    let ec_sig = ec.sign(msg);

    println!("KEY / SIG SIZE (bytes)");

    println!(
        "Sr25519:  pub={}  sig={}  account_id={}",
        AsRef::<[u8]>::as_ref(&sr_pub).len(),
        AsRef::<[u8]>::as_ref(&sr_sig).len(),
        <AccountId32 as AsRef<[u8]>>::as_ref(sr_sender).len(),
    );

    println!(
        "ECDSA:    pub={}  sig={}  account_id={}",
        AsRef::<[u8]>::as_ref(&ec_pub).len(),
        AsRef::<[u8]>::as_ref(&ec_sig).len(),
        <AccountId32 as AsRef<[u8]>>::as_ref(ec_sender).len(),
    );

    let dil_sig = <DilithiumKeypair as SubxtSigner<PolkadotConfig>>::sign(dil, msg);
    println!(
        "{}: encoded MultiSignature={}  account_id={}",
        label,
        dil_sig.encode().len(),
        <AccountId32 as AsRef<[u8]>>::as_ref(dil_sender).len(),
    );
    if let Some((_, _, sig_len, pk_len)) = MLDSA_SETS.iter().find(|s| s.1 == label) {
        println!(
            "{}: FIPS 204 sizes: sig={}  pub={}  (1 + sig + pub = {})",
            label, sig_len, pk_len, 1 + sig_len + pk_len
        );
    }
}

pub async fn account_nonce(
    api: &OnlineClient<PolkadotConfig>,
    account: &AccountId32,
) -> Result<u32, Box<dyn std::error::Error>> {
    let storage = api.storage().at_latest().await?;
    let addr = polkadot_testnet::storage().system().account();

    let account_info = storage.fetch(&addr, (account.clone(),)).await?;
    let info = account_info.decode()?;

    Ok(info.nonce)
}

pub async fn payment_query_info_ref_time(
    rpc_client: &RpcClient,
    extrinsic_bytes: &[u8],
) -> Result<u64, Box<dyn std::error::Error>> {
    let hex_xt = format!("0x{}", hex::encode(extrinsic_bytes));

    let v: Value = rpc_client
        .request("payment_queryInfo", rpc_params![hex_xt, Value::Null])
        .await?;

    let w = v.get("weight").ok_or("payment_queryInfo: missing weight")?;
    let rt = w
        .get("refTime")
        .or_else(|| w.get("ref_time"))
        .ok_or("payment_queryInfo: missing refTime/ref_time")?;

    let ref_time = if let Some(u) = rt.as_u64() {
        u
    } else if let Some(s) = rt.as_str() {
        s.parse::<u64>()?
    } else {
        return Err("payment_queryInfo: ref_time not u64/string".into());
    };

    Ok(ref_time)
}
