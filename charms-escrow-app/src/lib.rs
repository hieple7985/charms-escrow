use charms_sdk::data::{charm_values, check, App, Data, Transaction, UtxoId, B32, NFT};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::str::FromStr;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EscrowState {
    /// Seed UTXO used to derive app identity (sha256(seed_utxo.to_string()) == app.identity).
    pub seed_utxo: String,
    /// Buyer control UTXO: must be spent for `fund`, `release`, and `expire`.
    pub buyer_control_utxo: String,
    /// Seller control UTXO: must be spent for `refund`.
    pub seller_control_utxo: String,
    pub amount_sats: u64,
    pub expiry_height: u32,
    pub status: String, // "draft" | "funded" | "released" | "refunded" | "expired"
}

pub fn app_contract(app: &App, tx: &Transaction, x: &Data, w: &Data) -> bool {
    let empty = Data::empty();
    assert_eq!(x, &empty);

    check!(app.tag == NFT);

    let incoming = charm_values(app, tx.ins.iter().map(|(_, v)| v)).collect::<Vec<_>>();
    let outgoing = charm_values(app, tx.outs.iter()).collect::<Vec<_>>();

    if incoming.is_empty() {
        check!(mint_satisfied(app, tx, w, &outgoing));
        return true;
    }

    check!(incoming.len() == 1);
    check!(outgoing.len() == 1);

    let in_state: EscrowState = match incoming[0].value() {
        Ok(v) => v,
        Err(_) => return false,
    };
    let out_state: EscrowState = match outgoing[0].value() {
        Ok(v) => v,
        Err(_) => return false,
    };

    check!(transition_satisfied(tx, &in_state, &out_state));
    true
}

fn mint_satisfied(app: &App, tx: &Transaction, w: &Data, outgoing: &[&Data]) -> bool {
    check!(outgoing.len() == 1);

    let w_seed: Option<String> = w.value().ok();
    check!(w_seed.is_some());
    let w_seed = w_seed.unwrap();

    check!(hash(&w_seed) == app.identity);
    let w_utxo = UtxoId::from_str(&w_seed).unwrap();
    check!(tx.ins.iter().any(|(utxo_id, _)| utxo_id == &w_utxo));

    let out_state: EscrowState = match outgoing[0].value() {
        Ok(v) => v,
        Err(_) => return false,
    };

    check!(out_state.status == "draft");
    check!(out_state.seed_utxo == w_seed);
    check!(out_state.amount_sats > 0);
    true
}

fn transition_satisfied(tx: &Transaction, in_state: &EscrowState, out_state: &EscrowState) -> bool {
    // Immutable fields must not change.
    check!(in_state.seed_utxo == out_state.seed_utxo);
    check!(in_state.buyer_control_utxo == out_state.buyer_control_utxo);
    check!(in_state.seller_control_utxo == out_state.seller_control_utxo);
    check!(in_state.amount_sats == out_state.amount_sats);
    check!(in_state.expiry_height == out_state.expiry_height);

    match (in_state.status.as_str(), out_state.status.as_str()) {
        ("draft", "funded") => check!(buyer_controls(tx, &in_state.buyer_control_utxo)),
        ("funded", "released") => check!(buyer_controls(tx, &in_state.buyer_control_utxo)),
        ("funded", "refunded") => check!(seller_controls(tx, &in_state.seller_control_utxo)),
        ("draft", "expired") | ("funded", "expired") => {
            check!(buyer_controls(tx, &in_state.buyer_control_utxo))
        }
        _ => return false,
    }

    true
}

fn buyer_controls(tx: &Transaction, buyer_control_utxo: &str) -> bool {
    let utxo = UtxoId::from_str(buyer_control_utxo).unwrap();
    tx.ins.iter().any(|(utxo_id, _)| utxo_id == &utxo)
}

fn seller_controls(tx: &Transaction, seller_control_utxo: &str) -> bool {
    let utxo = UtxoId::from_str(seller_control_utxo).unwrap();
    tx.ins.iter().any(|(utxo_id, _)| utxo_id == &utxo)
}

fn hash(data: &str) -> B32 {
    let hash = Sha256::digest(data);
    B32(hash.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn utxo(s: &str) -> UtxoId {
        UtxoId::from_str(s).unwrap()
    }

    fn dummy_tx_with_ins(utxos: &[&str]) -> Transaction {
        Transaction {
            ins: utxos
                .iter()
                .map(|u| (utxo(u), BTreeMap::new()))
                .collect::<Vec<_>>(),
            refs: vec![],
            outs: vec![],
            coin_ins: None,
            coin_outs: None,
            prev_txs: BTreeMap::new(),
            app_public_inputs: BTreeMap::new(),
        }
    }

    #[test]
    fn transition_fund_requires_buyer_control_utxo() {
        let other_utxo = "2222222222222222222222222222222222222222222222222222222222222222:0";
        let in_state = EscrowState {
            seed_utxo: "00".repeat(32) + ":0",
            buyer_control_utxo: "11".repeat(32) + ":0",
            seller_control_utxo: "22".repeat(32) + ":0",
            amount_sats: 1000,
            expiry_height: 999,
            status: "draft".to_string(),
        };
        let out_state = EscrowState {
            status: "funded".to_string(),
            ..in_state.clone()
        };

        let tx_bad = dummy_tx_with_ins(&[other_utxo]);
        assert!(!transition_satisfied(&tx_bad, &in_state, &out_state));

        let buyer = in_state.buyer_control_utxo.clone();
        let tx_ok = dummy_tx_with_ins(&[buyer.as_str()]);
        assert!(transition_satisfied(&tx_ok, &in_state, &out_state));
    }

    #[test]
    fn transition_release_requires_buyer_control_utxo() {
        let in_state = EscrowState {
            seed_utxo: "00".repeat(32) + ":0",
            buyer_control_utxo: "11".repeat(32) + ":0",
            seller_control_utxo: "22".repeat(32) + ":0",
            amount_sats: 1000,
            expiry_height: 999,
            status: "funded".to_string(),
        };
        let out_state = EscrowState {
            status: "released".to_string(),
            ..in_state.clone()
        };

        let buyer = in_state.buyer_control_utxo.clone();
        let tx_ok = dummy_tx_with_ins(&[buyer.as_str()]);
        assert!(transition_satisfied(&tx_ok, &in_state, &out_state));
    }

    #[test]
    fn transition_refund_requires_seller_control_utxo() {
        let in_state = EscrowState {
            seed_utxo: "00".repeat(32) + ":0",
            buyer_control_utxo: "11".repeat(32) + ":0",
            seller_control_utxo: "22".repeat(32) + ":0",
            amount_sats: 1000,
            expiry_height: 999,
            status: "funded".to_string(),
        };
        let out_state = EscrowState {
            status: "refunded".to_string(),
            ..in_state.clone()
        };

        let seller = in_state.seller_control_utxo.clone();
        let tx_ok = dummy_tx_with_ins(&[seller.as_str()]);
        assert!(transition_satisfied(&tx_ok, &in_state, &out_state));
    }

    #[test]
    fn transition_expire_allows_from_draft_or_funded_by_buyer() {
        for s in ["draft", "funded"] {
            let in_state = EscrowState {
                seed_utxo: "00".repeat(32) + ":0",
                buyer_control_utxo: "11".repeat(32) + ":0",
                seller_control_utxo: "22".repeat(32) + ":0",
                amount_sats: 1000,
                expiry_height: 999,
                status: s.to_string(),
            };
            let out_state = EscrowState {
                status: "expired".to_string(),
                ..in_state.clone()
            };

            let buyer = in_state.buyer_control_utxo.clone();
            let tx_ok = dummy_tx_with_ins(&[buyer.as_str()]);
            assert!(transition_satisfied(&tx_ok, &in_state, &out_state));
        }
    }

    #[test]
    fn transition_rejects_field_mutation() {
        let in_state = EscrowState {
            seed_utxo: "00".repeat(32) + ":0",
            buyer_control_utxo: "11".repeat(32) + ":0",
            seller_control_utxo: "22".repeat(32) + ":0",
            amount_sats: 1000,
            expiry_height: 999,
            status: "draft".to_string(),
        };
        let out_state = EscrowState {
            amount_sats: 2000,
            status: "funded".to_string(),
            ..in_state.clone()
        };
        let buyer = in_state.buyer_control_utxo.clone();
        let tx_ok = dummy_tx_with_ins(&[buyer.as_str()]);
        assert!(!transition_satisfied(&tx_ok, &in_state, &out_state));
    }
}
