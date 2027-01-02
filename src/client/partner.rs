//! Server-side helper for one-click task imports. Supply a TLS channel to
//! Aura and keep the login credential, poll secret and API key on the server.
use tonic::codegen::Bytes;
use tonic::metadata::AsciiMetadataValue;
use tonic::service::Interceptor;
use tonic::transport::Channel;
use tonic::{Request, Status};

use super::ct_rpc::aura_ct_rpc::aura_ct_rpc_client::AuraCtRpcClient;
pub use super::login_rpc::aura_login_rpc::ReferrerId;
use super::login_rpc::aura_login_rpc::{
    BeginLoginReq, LoginChallenge, PollLoginReq, aura_login_rpc_client::AuraLoginRpcClient,
};
use super::snipe_rpc::aura_snipe_rpc::aura_snipe_rpc_client::AuraSnipeRpcClient;
use super::types::{
    Connections, CreateApiKeyReq, CtImportReq, CtTaskId, EditConnectionReq, ListConnectionsReq,
    RevokeConnectionReq, RevokeSelfReq, SnipeImportReq, SnipeTaskId,
};
use super::utility_rpc::aura_utils_rpc::aura_utils_rpc_client::AuraUtilsRpcClient;
use crate::{UserCtxInterceptor, permissions::SUPPORTED};

#[derive(Clone)]
struct LoginAuth(AsciiMetadataValue);

impl Interceptor for LoginAuth {
    fn call(&mut self, mut request: Request<()>) -> Result<Request<()>, Status> {
        request.metadata_mut().insert("login-auth", self.0.clone());
        Ok(request)
    }
}

/// A scoped key issued through Telegram, login or delegation. Intentionally has no Debug or Display.
#[derive(Clone)]
pub struct ScopedKey(AsciiMetadataValue);

impl ScopedKey {
    pub fn from_secret(secret: &str) -> Result<Self, Status> {
        let address = secret
            .parse::<solana_address::Address>()
            .map_err(|_| Status::invalid_argument("Invalid API key"))?;
        Self::checked(address, || Bytes::copy_from_slice(secret.as_bytes()))
    }

    pub fn from_address(address: solana_address::Address) -> Result<Self, Status> {
        Self::checked(address, || Bytes::from(address.to_string()))
    }

    fn checked(
        address: solana_address::Address,
        encoded: impl FnOnce() -> Bytes,
    ) -> Result<Self, Status> {
        if !address.as_ref().starts_with(b"CELRTY01") {
            return Err(Status::invalid_argument("Expected a scoped credential"));
        }
        let mut value = AsciiMetadataValue::try_from(encoded())
            .map_err(|_| Status::invalid_argument("Invalid API key"))?;
        value.set_sensitive(true);
        Ok(Self(value))
    }

    /// For persistence in the partner's server-side credential store only.
    pub fn expose_secret(&self) -> &str {
        self.0.to_str().expect("validated base58 key")
    }
}

#[derive(Clone)]
struct KeyCtx;

impl UserCtxInterceptor for KeyCtx {
    type Payload = ScopedKey;

    fn intercept<T>(key: ScopedKey, req: &mut tonic::Request<T>) -> Result<(), Status> {
        req.metadata_mut().insert("auth", key.0);
        Ok(())
    }
}

#[derive(Clone)]
pub struct PartnerClient {
    channel: Channel,
    login: LoginAuth,
}

impl PartnerClient {
    /// Connect using a channel configured with the Aura TLS endpoint.
    pub fn new(channel: Channel, server_secret: &str) -> Result<Self, Status> {
        if !(32..=256).contains(&server_secret.len()) {
            return Err(Status::invalid_argument("Invalid login credential length"));
        }
        let mut secret: AsciiMetadataValue = server_secret
            .parse()
            .map_err(|_| Status::invalid_argument("Invalid login credential"))?;
        secret.set_sensitive(true);
        Ok(Self {
            channel,
            login: LoginAuth(secret),
        })
    }

    /// Keep poll_secret private. Share only the verification code, Telegram
    /// URL and expiration with the browser that initiated this connection.
    /// Format the numeric code with six decimal digits, including leading zeros.
    pub async fn begin(&self, permissions: u32) -> Result<LoginChallenge, Status> {
        self.begin_with_referrer(permissions, None).await
    }

    /// Supply the referrer's Telegram user ID or case-sensitive referral nickname.
    /// Only a first registration can be attributed. Keep the poll secret private.
    pub async fn begin_with_referrer(
        &self,
        permissions: u32,
        referrer_id: Option<ReferrerId>,
    ) -> Result<LoginChallenge, Status> {
        if permissions == 0 || permissions & !SUPPORTED != 0 {
            return Err(Status::invalid_argument("Unsupported permissions"));
        }
        AuraLoginRpcClient::with_interceptor(self.channel.clone(), self.login.clone())
            .begin_login(BeginLoginReq {
                permissions: Some(permissions),
                referrer_id,
            })
            .await
            .map(tonic::Response::into_inner)
    }

    /// Poll at three-second intervals. An API key is returned only once.
    pub async fn poll(&self, challenge: &LoginChallenge) -> Result<Option<ScopedKey>, Status> {
        let req = PollLoginReq {
            id: challenge.id,
            poll_secret: challenge.poll_secret,
        };
        let result = AuraLoginRpcClient::with_interceptor(self.channel.clone(), self.login.clone())
            .poll_login(req)
            .await?
            .into_inner();
        result.session.map(ScopedKey::from_address).transpose()
    }

    /// Requires MANAGE_KEYS. Page numbers start at zero.
    pub async fn list_connections(
        &self,
        manager: &ScopedKey,
        request: ListConnectionsReq,
    ) -> Result<Connections, Status> {
        AuraUtilsRpcClient::<_, KeyCtx>::new(self.channel.clone())
            .list_connections(manager.clone(), request)
            .await
            .map(tonic::Response::into_inner)
    }

    /// The returned secret is available only once. Its expiry is the manager's.
    pub async fn create_api_key(
        &self,
        manager: &ScopedKey,
        permissions: u32,
    ) -> Result<ScopedKey, Status> {
        let issued = AuraUtilsRpcClient::<_, KeyCtx>::new(self.channel.clone())
            .create_api_key(manager.clone(), CreateApiKeyReq { permissions })
            .await?
            .into_inner();
        ScopedKey::from_address(issued.key)
    }

    /// Pass the last observed permission mask as the expected value.
    pub async fn edit_connection(
        &self,
        manager: &ScopedKey,
        request: EditConnectionReq,
    ) -> Result<(), Status> {
        AuraUtilsRpcClient::<_, KeyCtx>::new(self.channel.clone())
            .edit_connection(manager.clone(), request)
            .await?;
        Ok(())
    }

    /// Revoke another eligible connection by its public ID.
    pub async fn revoke_connection(
        &self,
        manager: &ScopedKey,
        id: solana_address::Address,
    ) -> Result<(), Status> {
        AuraUtilsRpcClient::<_, KeyCtx>::new(self.channel.clone())
            .revoke_connection(manager.clone(), RevokeConnectionReq { id })
            .await?;
        Ok(())
    }

    /// Disconnect this API key. The server confirms deletion before returning.
    pub async fn revoke_self(&self, key: &ScopedKey) -> Result<(), Status> {
        AuraUtilsRpcClient::<_, KeyCtx>::new(self.channel.clone())
            .revoke_self(key.clone(), RevokeSelfReq {})
            .await?;
        Ok(())
    }

    pub async fn import_copy_trade(
        &self,
        key: &ScopedKey,
        request: CtImportReq,
    ) -> Result<CtTaskId, Status> {
        AuraCtRpcClient::<_, KeyCtx>::new(self.channel.clone())
            .ct_import(key.clone(), request)
            .await
            .map(tonic::Response::into_inner)
    }

    pub async fn import_snipe(
        &self,
        key: &ScopedKey,
        request: SnipeImportReq,
    ) -> Result<SnipeTaskId, Status> {
        AuraSnipeRpcClient::<_, KeyCtx>::new(self.channel.clone())
            .snipe_import(key.clone(), request)
            .await
            .map(tonic::Response::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn login_accepts_an_optional_id_or_nickname() {
        use proto_rs::ProtoEncode;
        let mut request = BeginLoginReq {
            permissions: Some(1),
            referrer_id: None,
        };
        assert_eq!(request.encode_to_vec(), [8, 1]);
        request.referrer_id = Some(ReferrerId::Id(150));
        assert_eq!(request.encode_to_vec(), [8, 1, 26, 3, 8, 150, 1]);
        request.referrer_id = Some(ReferrerId::Nickname("Bob".into()));
        assert_eq!(request.encode_to_vec(), [8, 1, 26, 5, 18, 3, b'B', b'o', b'b']);
    }

    #[test]
    fn imports_use_only_the_scoped_key_and_login_uses_only_the_site_credential() {
        let mut bytes = [1; 32];
        let root = solana_address::Address::from(bytes).to_string();
        assert!(ScopedKey::from_secret(&root).is_err());
        bytes[..8].copy_from_slice(b"CELRTY01");
        let token = solana_address::Address::from(bytes).to_string();
        let key = ScopedKey::from_secret(&token).unwrap();
        assert_eq!(key.expose_secret(), token);
        let issued = ScopedKey::from_address(solana_address::Address::from(bytes)).unwrap();
        assert_eq!(issued.expose_secret(), token);
        assert!(issued.0.is_sensitive());
        let mut req = Request::new(());
        KeyCtx::intercept(key, &mut req).unwrap();
        assert!(req.metadata().get("auth").unwrap().is_sensitive());
        assert!(req.metadata().get("login-auth").is_none());
        let req = LoginAuth("server-only".parse().unwrap())
            .call(Request::new(()))
            .unwrap();
        assert_eq!(req.metadata().get("login-auth").unwrap(), "server-only");
        assert!(req.metadata().get("auth").is_none());
        assert!(req.metadata().get("origin").is_none());
    }
}
