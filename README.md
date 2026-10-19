# Subxt Client (for benchmarking)
This is a small Rust client built using Subxt to interact with a Substrate-based chain. The main goal of this project is to measure different aspects of transaction performance. The code is not optimised for a production environment. For example, all variants of the Post-Quantum hashing algorithm are compiled in the node simultaneously, and the client does not perform all validation and sanitisation. The code is purely developed for experimentation and benchmarking.

Contact: Raman Singh, Raman.Singh@ieee.org or Raman.Singh@uws.ac.uk

## ⚡ Quickstart
This repo is part of a four-component experiment. First component is Polkadot-sdk, which is a modular blockchain development framework for building scalable, interoperable, and customizable Web3 networks powered by Substrate and Polkadot. We have modified this framework to add the Dilithium ML-DSA. The second component is Polkadot-sdk-solochain-template. It is a starter template in the Polkadot SDK for building an independent, standalone blockchain (solochain) with customizable runtime logic, networking, and consensus features. We have added ML-DSA to the solochain template, which is available as a repo: Polkadot-sdk-solochain-template (https://github.com/singhraman84/polkadot-sdk-solochain-template). The solochain template is used to run the Blockchain node using the modified Polkadot-sdk. 
The third component is the Subxt library, which is a Rust library for interacting with Substrate and Polkadot-based blockchains through type-safe APIs, enabling developers to query chain data and submit transactions programmatically. The signer of ML-DSA is added in addition to ecdsa and sr25519. The repo is available at (https://github.com/singhraman84/subxt). Finally, the fourth component is a custom client written to use the modified Subxt library and can interact with the node created by the modified solochain template. The custom Subxt client can be found at (https://github.com/singhraman84/subxt-myclient-dilithium). 

Subxt-myclient-dilithium ------------> Subxt -----------> polkadot-sdk-solochain-template (dilithium or dilithium-instant branch) ------------> Polkadot-sdk (branch = dilithium-ml-dsa-44/ml-dsa65/dilithium (for ml-dsa-87)


## Experiment Summary and How to Run

The main aim of the experiment is to investigate the usage of ML-DSA in the Substrate Blockchain. User accounts are created that can use available DSA algorithms, for example, sr25519, ecdsa, and ML-DSA. Initially, these accounts are created with no balance, and an amount is transferred from Alice's account. After that, each user account transfers a nominal amount back to Alice. All these transactions are signed using relevant DSA algorithms. 

## How to Run
**Step 1: Run the Blockchain node using the modified Solochain node**
Clone the polkadot-sdk-solochain-template repo and run the commands:

- **Clone the repo:**
https://github.com/singhraman84/polkadot-sdk-solochain-template

There are three branches but we will focus on two branches: the "dilithium" branch uses the normal Substrate block generation mechanism and generates a block every 6 seconds. The "dilithium-instant" branch is for benchmarking purposes. If you use this branch, the block generation will be instant, almost always one transaction per block. The block will be generated if there are any transactions or extrinsics to finalise. 

- **To use the instant block generation mode, switch to the "dilithium-instant" branch:**
git switch dilithium-instant 
or download specific branch:

git clone -b dilithium-instant --single-branch https://github.com/singhraman84/polkadot-sdk-solochain-template

Three variants of ML-DSA are integrated individually in Polkadot-sdk and hence to run a specific variant, the Cargo.toml file of cloned polkadot-sdk-solochain-template is required to update to reflect the specific polkadot-sdk branch. 

- **Build:**
cargo build --release

In case of build errors because of requirement of specific version of Rust, the build can be executed using a specific Rust version:

WASM_BUILD_TOOLCHAIN=1.98.1 \
WASM_BUILD_RUSTFLAGS="-C link-arg=--allow-undefined" \
FORCE_WASM_BUILD=1 \
cargo +1.98.1 build --release

- **Run the node:**
./target/release/solochain-template-node --dev

There is no need to clone polkadot-sdk because the solochain-template will access the required dependency from GitHub directly. 

**Step 2: Explore the running node data using Polkadot.js.org**
Open a web browser and browse the website: https://polkadot.js.org/apps. Now configure the custom endpoint to 127.0.0.1:9944, which will read the local node's metadata and display all statistics, including blocks, inside the browser for easy viewing and navigation. 

- Navigate to the Polkadot/Substrate Portal in your web browser.
- Click the Network Selector dropdown in the top-left corner.
- Scroll down to the Development section.
- Select Local Node (ws://127.0.0.1:9944) and click Switch.

Also, because we have made changes in sp-core, we will need to tell the UI how to decode them:

- In the top navigation bar, go to Settings > Developer.
- Paste your Solochain’s custom JSON types (as given below) into the text area and click Save & Apply.
  
```json
{
  "MultiSignature": {
    "_enum": {
      "Ed25519": "[u8;64]",
      "Sr25519": "[u8;64]",
      "Ecdsa": "[u8;65]",
      "Eth": "[u8;65]",
      "Dilithium": "DilithiumMultiSig",
      "Falcon512": "Falcon512MultiSig",
      "Falcon1024": "Falcon1024MultiSig"
    }
  },
  "DilithiumMultiSig": {
    "signature": "Vec<u8>",
    "public": "Vec<u8>"
  }
}
```

**Step 3: Run the experiments using the custom Subxt client**
Clone the Subxt-myclient-dilithium repo and run the commands. 

- **Clone the repo:**
git clone https://github.com/singhraman84/subxt-myclient-dilithium

Three files: solochain_metadata.scale, chain.rs and chain_readable.rs are running node-specific and should be replaced by newly created files for your specific running node.

- **Generate the running node-related metadata required to run the client**
Generate metadata (You should have subxt-cli installed):

_subxt metadata --url ws://127.0.0.1:9944 > solochain_metadata.scale_

- **Create the chain.rs and chain_readable.rs inside the /src folder. **

_subxt codegen --url ws://127.0.0.1:9944 > src/chain.rs_

_cp src/chain.rs src/chain_readable.rs_

_rustfmt src/chain_readable.rs_

- **Build:**
cargo build --release

In case of build errors because of requirement of specific version of Rust, the build can be executed using a specific Rust version:


WASM_BUILD_TOOLCHAIN=1.98.1 \
WASM_BUILD_RUSTFLAGS="-C link-arg=--allow-undefined" \
FORCE_WASM_BUILD=1 \
cargo +1.98.1 build --release



- **Run the client:**

cargo run --release -- mldsa44
cargo run --release -- mldsa65
cargo run --release -- mldsa87

This will use the modified subxt library (from my GitHub repo) and submit extrisnsics signed using ser25519, ECDSA, and Dilithium DSA and submit them to the running solochain. 

**Step 4: Explore the blocks and transactions in a web browser**
Again, visit the web browser that you configured in step 2. You should see the number of blocks generated, and on the right side, you will see a list of all transactions. Now, explore the transactions, specifically transfer-related ones, and note the account IDs which are associated with user accounts that used various DSAs, including Falcon. 

**Step 5: Further Investigation: client: "subxt-myclient-blockstat"**
Another client is being developed to investigate the throughput and block sizes for a batch of transactions. A number of transactions, for example, 1000 transactions, can be submitted to a running node (with the dilithium branch of polkadot-sdk-solochain-template. 
Repo of subxt-myclient-blockstat: https://github.com/singhraman84/subxt-myclient-blockstat  (branch = subxt-myclient-blockstat-dilithium)

Build and run instructions are available on this repo. 

