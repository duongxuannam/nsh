use crate::model::{Account, MessageBody, MessageEnvelope};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProviderError {
    AccountNotFound(String),
    MessageNotFound {
        account_id: String,
        message_id: String,
    },
    Network(String),
}

impl fmt::Display for ProviderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AccountNotFound(id) => write!(f, "account not found: {id}"),
            Self::MessageNotFound {
                account_id,
                message_id,
            } => {
                write!(
                    f,
                    "message '{message_id}' not found in account '{account_id}'"
                )
            }
            Self::Network(msg) => write!(f, "network error: {msg}"),
        }
    }
}

impl std::error::Error for ProviderError {}

pub trait MailProvider {
    fn accounts(&self) -> Result<Vec<Account>, ProviderError>;
    fn list_messages(&self, account_id: &str) -> Result<Vec<MessageEnvelope>, ProviderError>;
    fn get_message(&self, account_id: &str, message_id: &str)
    -> Result<MessageBody, ProviderError>;
}
