//CODEGEN BELOW - DO NOT TOUCH ME
pub mod aura_login_rpc {
    use proto_rs::{proto_message, proto_rpc};
    use solana_address::Address;

    #[proto_rpc(rpc_package = "aura_login_rpc", rpc_server = false, rpc_client = true)]
    pub trait AuraLoginRpc {
        async fn begin_login(
            &self,
            request: ::tonic::Request<BeginLoginReq>,
        ) -> ::core::result::Result<::tonic::Response<LoginChallenge>, ::tonic::Status>;

        async fn poll_login(
            &self,
            request: ::tonic::Request<PollLoginReq>,
        ) -> ::core::result::Result<::tonic::Response<LoginResult>, ::tonic::Status>;

    }

    #[proto_message]
    pub struct BeginLoginReq {
        pub permissions: ::core::option::Option<u32>,
        #[proto(tag = 3)]
        pub referrer_id: ::core::option::Option<ReferrerId>,
    }

    #[proto_message]
    pub struct LoginChallenge {
        pub id: [u8; 24],
        pub poll_secret: [u8; 32],
        pub code: u32,
        pub telegram_url: ::proto_rs::alloc::string::String,
        pub expires_in_seconds: u32,
    }

    #[proto_message]
    pub struct LoginResult {
        pub session: ::core::option::Option<Address>,
    }

    #[proto_message]
    pub struct PollLoginReq {
        pub id: [u8; 24],
        pub poll_secret: [u8; 32],
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    #[proto_message]
    pub enum ReferrerId {
        Id(
            u64,
        ),
        Nickname(
            ::proto_rs::alloc::string::String,
        ),
    }

}
