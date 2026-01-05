use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EscrowState {
    Draft,
    Funded,
    Released,
    Refunded,
    Expired,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Party {
    pub id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Escrow {
    pub escrow_id: String,
    pub buyer: Party,
    pub seller: Party,
    pub state: EscrowState,
    pub memo: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    Fund { amount_sats: u64 },
    Release,
    Refund,
    MarkExpired,
}

#[derive(Debug, Error)]
pub enum EscrowError {
    #[error("unauthorized: {0}")]
    Unauthorized(&'static str),
    #[error("invalid transition: {0:?} -> {1:?}")]
    InvalidTransition(EscrowState, ActionKind),
    #[error("invalid amount")]
    InvalidAmount,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionKind {
    Fund,
    Release,
    Refund,
    MarkExpired,
}

impl From<&Action> for ActionKind {
    fn from(value: &Action) -> Self {
        match value {
            Action::Fund { .. } => Self::Fund,
            Action::Release => Self::Release,
            Action::Refund => Self::Refund,
            Action::MarkExpired => Self::MarkExpired,
        }
    }
}

pub fn apply_action(escrow: &mut Escrow, actor: &Party, action: Action) -> Result<(), EscrowError> {
    match (&escrow.state, &action) {
        (EscrowState::Draft, Action::Fund { amount_sats }) => {
            if actor != &escrow.buyer {
                return Err(EscrowError::Unauthorized("only buyer can fund"));
            }
            if *amount_sats == 0 {
                return Err(EscrowError::InvalidAmount);
            }
            escrow.state = EscrowState::Funded;
            Ok(())
        }
        (EscrowState::Funded, Action::Release) => {
            if actor != &escrow.buyer {
                return Err(EscrowError::Unauthorized("only buyer can release"));
            }
            escrow.state = EscrowState::Released;
            Ok(())
        }
        (EscrowState::Funded, Action::Refund) => {
            if actor != &escrow.seller {
                return Err(EscrowError::Unauthorized("only seller can refund"));
            }
            escrow.state = EscrowState::Refunded;
            Ok(())
        }
        (EscrowState::Draft | EscrowState::Funded, Action::MarkExpired) => {
            escrow.state = EscrowState::Expired;
            Ok(())
        }
        (from, action) => Err(EscrowError::InvalidTransition(*from, ActionKind::from(action))),
    }
}

