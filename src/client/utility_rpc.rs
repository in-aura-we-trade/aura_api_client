//CODEGEN BELOW - DO NOT TOUCH ME
pub mod aura_utils_rpc {
    use proto_rs::proto_rpc;
    use crate::types::ClaimCashbackRequest;
    use crate::types::CloseEmptyTokenAccountsRequest;
    use crate::types::Connections;
    use crate::types::CreateApiKeyReq;
    use crate::types::CreateNoncesReq;
    use crate::types::CreateNoncesResp;
    use crate::types::CreatedApiKey;
    use crate::types::DexCu;
    use crate::types::DexCuResponse;
    use crate::types::DexCuStatsResponse;
    use crate::types::Done;
    use crate::types::EditConnectionReq;
    use crate::types::GetDexCu;
    use crate::types::GetDexCuStats;
    use crate::types::GetVersionReq;
    use crate::types::GetVersionResp;
    use crate::types::ListConnectionsReq;
    use crate::types::MakeWithdrawReq;
    use crate::types::MakeWithdrawResp;
    use crate::types::OpenTaRequest;
    use crate::types::RemoveWallet;
    use crate::types::RevokeConnectionReq;
    use crate::types::RevokeSelfReq;
    use crate::types::TxnProcessorsStats;
    use crate::types::TxnProcsStatReq;
    use crate::types::UnwrapWsolRequest;
    use crate::types::UpdateNoncesReq;
    use crate::types::UpdateNoncesResp;
    use crate::types::WrapWsolRequest;
    use decisol::Lamports;
    use solana_address::Address;
    use solana_keypair::Keypair;
    use solana_signature::Signature;

    use crate::UserCtxInterceptor;

    #[proto_rpc(rpc_package = "aura_utils_rpc", rpc_server = false, rpc_client = true, rpc_client_ctx = "UserCtxInterceptor")]
    pub trait AuraUtilsRpc {
        async fn get_version(
            &self,
            request: ::tonic::Request<GetVersionReq>,
        ) -> ::core::result::Result<::tonic::Response<GetVersionResp>, ::tonic::Status>;

        async fn revoke_self(
            &self,
            request: ::tonic::Request<RevokeSelfReq>,
        ) -> ::core::result::Result<::tonic::Response<Done>, ::tonic::Status>;

        async fn list_connections(
            &self,
            request: ::tonic::Request<ListConnectionsReq>,
        ) -> ::core::result::Result<::tonic::Response<Connections>, ::tonic::Status>;

        async fn edit_connection(
            &self,
            request: ::tonic::Request<EditConnectionReq>,
        ) -> ::core::result::Result<::tonic::Response<Done>, ::tonic::Status>;

        async fn revoke_connection(
            &self,
            request: ::tonic::Request<RevokeConnectionReq>,
        ) -> ::core::result::Result<::tonic::Response<Done>, ::tonic::Status>;

        async fn create_api_key(
            &self,
            request: ::tonic::Request<CreateApiKeyReq>,
        ) -> ::core::result::Result<::tonic::Response<CreatedApiKey>, ::tonic::Status>;

        async fn txn_procs_stat(
            &self,
            request: ::tonic::Request<TxnProcsStatReq>,
        ) -> ::core::result::Result<::tonic::Response<TxnProcessorsStats>, ::tonic::Status>;

        async fn switch_wallet(
            &self,
            request: ::tonic::Request<Address>,
        ) -> ::core::result::Result<::tonic::Response<Done>, ::tonic::Status>;

        async fn remove_wallet(
            &self,
            request: ::tonic::Request<RemoveWallet>,
        ) -> ::core::result::Result<::tonic::Response<Done>, ::tonic::Status>;

        async fn add_wallet(
            &self,
            request: ::tonic::Request<Keypair>,
        ) -> ::core::result::Result<::tonic::Response<Lamports>, ::tonic::Status>;

        async fn wrap_wsol(
            &self,
            request: ::tonic::Request<WrapWsolRequest>,
        ) -> ::core::result::Result<::tonic::Response<Signature>, ::tonic::Status>;

        async fn unwrap_wsol(
            &self,
            request: ::tonic::Request<UnwrapWsolRequest>,
        ) -> ::core::result::Result<::tonic::Response<Signature>, ::tonic::Status>;

        async fn open_ta(
            &self,
            request: ::tonic::Request<OpenTaRequest>,
        ) -> ::core::result::Result<::tonic::Response<Signature>, ::tonic::Status>;

        async fn close_empty_token_accounts(
            &self,
            request: ::tonic::Request<CloseEmptyTokenAccountsRequest>,
        ) -> ::core::result::Result<::tonic::Response<Lamports>, ::tonic::Status>;

        async fn claim_cashback(
            &self,
            request: ::tonic::Request<ClaimCashbackRequest>,
        ) -> ::core::result::Result<::tonic::Response<Signature>, ::tonic::Status>;

        async fn open_util_accs(
            &self,
            request: ::tonic::Request<Address>,
        ) -> ::core::result::Result<::tonic::Response<Signature>, ::tonic::Status>;

        async fn make_withdraw(
            &self,
            request: ::tonic::Request<MakeWithdrawReq>,
        ) -> ::core::result::Result<::tonic::Response<MakeWithdrawResp>, ::tonic::Status>;

        async fn create_nonces(
            &self,
            request: ::tonic::Request<CreateNoncesReq>,
        ) -> ::core::result::Result<::tonic::Response<CreateNoncesResp>, ::tonic::Status>;

        async fn update_nonces(
            &self,
            request: ::tonic::Request<UpdateNoncesReq>,
        ) -> ::core::result::Result<::tonic::Response<UpdateNoncesResp>, ::tonic::Status>;

        async fn dex_cu_set(
            &self,
            request: ::tonic::Request<DexCu>,
        ) -> ::core::result::Result<::tonic::Response<Done>, ::tonic::Status>;

        async fn dex_cu_get(
            &self,
            request: ::tonic::Request<GetDexCu>,
        ) -> ::core::result::Result<::tonic::Response<DexCuResponse>, ::tonic::Status>;

        async fn dex_cu_stats_get(
            &self,
            request: ::tonic::Request<GetDexCuStats>,
        ) -> ::core::result::Result<::tonic::Response<DexCuStatsResponse>, ::tonic::Status>;

    }

}
