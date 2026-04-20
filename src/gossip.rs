
use solana_gossip::{contact_info::Protocol, gossip_service::discover};
use solana_sdk::{pubkey::Pubkey, signature::Keypair};
use solana_streamer::socket::SocketAddrSpace;
use std::{
    net::{SocketAddr, ToSocketAddrs},
    time::Duration,
};

const DEVNET_ENTRYPOINT: &str = "entrypoint1.devnet.anza.xyz:8001";

pub struct ValidatorIdentity {
    pub pubkey: Pubkey,
    pub tpu_addr: SocketAddr,
}

pub async fn crawl_cluster() -> anyhow::Result<Vec<ValidatorIdentity>> {
    let validators = tokio::task::spawn_blocking(|| -> anyhow::Result<_> {
        let identity = Keypair::new();
        let entrypoint: SocketAddr = DEVNET_ENTRYPOINT
            .to_socket_addrs()?
            .next()
            .ok_or_else(|| anyhow::anyhow!("DNS lookup failed"))?;

        tracing::info!("entrypoint resolved to {entrypoint}");

        // Fetch the cluster's current shred version before joining gossip.
        let shred_version = solana_net_utils::get_cluster_shred_version(&entrypoint)
            .map_err(|e| anyhow::anyhow!("shred version fetch failed: {e}"))?;
        tracing::info!("cluster shred version: {shred_version}");

        #[allow(deprecated)]
        let (_all, validators) = discover(
            Some(identity),
            Some(&entrypoint),
            None,
            Duration::from_secs(30),
            None,
            None,
            None,
            shred_version,                 
            SocketAddrSpace::Unspecified,
        )
        .map_err(|e| anyhow::anyhow!("gossip discover failed: {e}"))?;

        tracing::info!("discovered {} validators", validators.len());

        let out: Vec<ValidatorIdentity> = validators
            .into_iter()
            .filter_map(|ci| {
                let tpu_addr = ci.tpu(Protocol::QUIC).ok()?;
                Some(ValidatorIdentity {
                    pubkey: *ci.pubkey(),
                    tpu_addr,
                })
            })
            .collect();

        Ok(out)
    })
    .await??;

    Ok(validators)
}