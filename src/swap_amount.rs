/// Shared by the generated client and server so stored orders and Telegram
/// drafts keep decoding after the sell variants gained an output selector.
#[doc(hidden)]
#[macro_export]
macro_rules! impl_swap_amount {
    ($swap:ident, $output:ident) => {
        #[derive(serde::Deserialize)]
        #[serde(untagged)]
        pub(crate) enum StoredSwapAmount {
            Current(CurrentAmount),
            Legacy(LegacySell),
        }

        #[derive(serde::Deserialize)]
        pub(crate) enum CurrentAmount {
            Buy(decisol::QuoteLamports),
            BuyPerc {
                amount: decisol::UD128,
            },
            SellPerc {
                amount: decisol::UD128,
                quote_output: Option<$output>,
            },
            SellOut {
                amount: u64,
                kind: decisol::QuoteLamportsKind,
                quote_output: Option<$output>,
            },
            SellInit {
                quote_output: Option<$output>,
            },
        }

        #[derive(serde::Deserialize)]
        pub(crate) enum LegacySell {
            SellOut(decisol::QuoteLamports),
            SellInit,
        }

        impl From<StoredSwapAmount> for $swap {
            fn from(stored: StoredSwapAmount) -> Self {
                match stored {
                    StoredSwapAmount::Current(current) => match current {
                        CurrentAmount::Buy(amount) => Self::Buy(amount),
                        CurrentAmount::BuyPerc { amount } => Self::BuyPerc { amount },
                        CurrentAmount::SellPerc { amount, quote_output } => Self::SellPerc { amount, quote_output },
                        CurrentAmount::SellOut {
                            amount,
                            kind,
                            quote_output,
                        } => Self::SellOut {
                            amount,
                            kind,
                            quote_output,
                        },
                        CurrentAmount::SellInit { quote_output } => Self::SellInit { quote_output },
                    },
                    StoredSwapAmount::Legacy(LegacySell::SellOut(value)) => Self::sell_out(value, None),
                    StoredSwapAmount::Legacy(LegacySell::SellInit) => Self::SellInit { quote_output: None },
                }
            }
        }

        impl $swap {
            pub fn sell_out(value: decisol::QuoteLamports, quote_output: Option<$output>) -> Self {
                Self::SellOut {
                    amount: decisol::Decisol::amount(&value),
                    kind: value.kind(),
                    quote_output,
                }
            }

            pub const fn quote_output(&self) -> Option<$output> {
                match self {
                    Self::SellPerc { quote_output, .. }
                    | Self::SellOut { quote_output, .. }
                    | Self::SellInit { quote_output } => *quote_output,
                    Self::Buy(_) | Self::BuyPerc { .. } => None,
                }
            }
        }
    };
}

#[cfg(all(test, feature = "api-types"))]
mod tests {
    use crate::types::{QuoteOutput, SwapAmount};
    use decisol::{QuoteLamportsKind, UD128};

    #[test]
    fn changing_sell_size_preserves_the_output_choice() {
        let output = Some(QuoteOutput::Known(QuoteLamportsKind::Usd1));
        let value = QuoteLamportsKind::Usdt.value(42_u64);
        let mut amount = SwapAmount::SellInit { quote_output: output };
        amount.set_fixed(value);
        assert_eq!(amount.quote_output(), output);
        assert!(matches!(
            amount,
            SwapAmount::SellOut {
                amount: 42,
                kind: QuoteLamportsKind::Usdt,
                ..
            }
        ));
        amount.set_percentage(UD128::ONE);
        assert_eq!(amount.quote_output(), output);
        assert!(matches!(amount, SwapAmount::SellPerc { amount, .. } if amount == UD128::ONE));
    }
}
