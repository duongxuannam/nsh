use crate::model::{Account, MessageBody, MessageEnvelope};
use crate::provider::{MailProvider, ProviderError};

pub mod model;
pub mod provider;
pub mod seed;

pub struct Engine {
    provider: Box<dyn MailProvider>,
}

impl Engine {
    pub fn new(provider: Box<dyn MailProvider>) -> Self {
        Self { provider }
    }

    pub fn accounts(&self) -> Result<Vec<Account>, ProviderError> {
        self.provider.accounts()
    }

    pub fn list_messages(&self, account_id: &str) -> Result<Vec<MessageEnvelope>, ProviderError> {
        self.provider.list_messages(account_id)
    }

    pub fn get_message(
        &self,
        account_id: &str,
        message_id: &str,
    ) -> Result<MessageBody, ProviderError> {
        self.provider.get_message(account_id, message_id)
    }
}
