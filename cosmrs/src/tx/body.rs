//! Transaction bodies.

use crate::{
    proto::{self, traits::MessageExt},
    Any, ErrorReport, Result,
};
use tendermint::{block, Time};

/// [`Body`] of a transaction that all signers sign over.
///
/// This type is known as `TxBody` in the Golang cosmos-sdk.
#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    /// `messages` is a list of messages to be executed. The required signers of
    /// those messages define the number and order of elements in `AuthInfo`'s
    /// signer_infos and Tx's signatures. Each required signer address is added to
    /// the list only the first time it occurs.
    ///
    /// By convention, the first required signer (usually from the first message)
    /// is referred to as the primary signer and pays the fee for the whole
    /// transaction.
    pub messages: Vec<Any>,

    /// `memo` is any arbitrary memo to be added to the transaction.
    pub memo: String,

    /// `timeout` is the block height after which this transaction will not
    /// be processed by the chain
    pub timeout_height: block::Height,

    /// `unordered` asks for the transaction to be executed regardless of the
    /// signers' sequence numbers, which must then be 0. It also requires a
    /// `timeout_timestamp`.
    ///
    /// Chains support this since Cosmos SDK v0.53, if they enable it.
    pub unordered: bool,

    /// `timeout_timestamp` is the block time after which this transaction will
    /// not be processed by the chain.
    ///
    /// Chains support this since Cosmos SDK v0.53.
    pub timeout_timestamp: Option<Time>,

    /// `extension_options` are arbitrary options that can be added by chains
    /// when the default options are not sufficient. If any of these are present
    /// and can't be handled, the transaction will be rejected
    pub extension_options: Vec<Any>,

    /// `extension_options` are arbitrary options that can be added by chains
    /// when the default options are not sufficient. If any of these are present
    /// and can't be handled, they will be ignored
    pub non_critical_extension_options: Vec<Any>,
}

impl Body {
    /// Create a new [`Body`] from the given messages, memo, and timeout height.
    pub fn new<I>(
        messages: I,
        memo: impl Into<String>,
        timeout_height: impl Into<block::Height>,
    ) -> Self
    where
        I: IntoIterator<Item = Any>,
    {
        Body {
            messages: messages.into_iter().collect(),
            memo: memo.into(),
            timeout_height: timeout_height.into(),
            unordered: false,
            timeout_timestamp: None,
            extension_options: Default::default(),
            non_critical_extension_options: Default::default(),
        }
    }

    /// Convert the body to a Protocol Buffers representation.
    pub fn into_proto(self) -> proto::cosmos::tx::v1beta1::TxBody {
        self.into()
    }

    /// Encode this type using Protocol Buffers.
    pub fn into_bytes(self) -> Result<Vec<u8>> {
        Ok(self.into_proto().to_bytes()?)
    }
}

impl Default for Body {
    fn default() -> Body {
        Self::new([], "", 0u8)
    }
}

impl From<Body> for proto::cosmos::tx::v1beta1::TxBody {
    fn from(body: Body) -> proto::cosmos::tx::v1beta1::TxBody {
        proto::cosmos::tx::v1beta1::TxBody {
            messages: body.messages,
            memo: body.memo,
            timeout_height: body.timeout_height.into(),
            unordered: body.unordered,
            timeout_timestamp: body.timeout_timestamp.map(Into::into),
            extension_options: body.extension_options,
            non_critical_extension_options: body.non_critical_extension_options,
        }
    }
}

impl TryFrom<proto::cosmos::tx::v1beta1::TxBody> for Body {
    type Error = ErrorReport;

    fn try_from(proto: proto::cosmos::tx::v1beta1::TxBody) -> Result<Body> {
        Ok(Body {
            messages: proto.messages,
            memo: proto.memo,
            timeout_height: proto.timeout_height.try_into()?,
            unordered: proto.unordered,
            timeout_timestamp: proto.timeout_timestamp.map(TryInto::try_into).transpose()?,
            extension_options: proto.extension_options,
            non_critical_extension_options: proto.non_critical_extension_options,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Body;
    use crate::{proto::cosmos::tx::v1beta1::TxBody, tx::BodyBuilder};
    use tendermint::Time;

    /// Signatures cover the encoded body, so nothing may get lost.
    #[test]
    fn unordered_round_trip() {
        let timeout = Time::from_unix_timestamp(1_700_000_000, 5).unwrap();
        let body = BodyBuilder::new().unordered(timeout).finish();
        assert!(body.unordered);
        assert_eq!(body.timeout_timestamp, Some(timeout));

        let proto: TxBody = body.clone().into();
        assert!(proto.unordered);
        assert_eq!(
            proto.timeout_timestamp.as_ref().unwrap().seconds,
            1_700_000_000
        );
        assert_eq!(Body::try_from(proto).unwrap(), body);
    }

    #[test]
    fn default_encoding_is_unchanged() {
        assert!(Body::default().into_bytes().unwrap().is_empty());
    }
}
