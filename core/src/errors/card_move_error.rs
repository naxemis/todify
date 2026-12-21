#[derive(Debug, PartialEq, Eq)]
pub enum CardMoveError {
    SourceColumnNotFound,
    TargetColumnNotFound,
    CardNotFound,
    InvalidCardPlace,
    CardIdLimitReached,
    CardPlaceLimitReached,
}
