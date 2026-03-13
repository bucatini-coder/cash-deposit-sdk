use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PaymentRequest {
    pub SourceAccountNumber: String,
    pub SourceAccountName: String,
    pub SourceSortCode: String,
    pub DestinationAccountNumber: String,
    pub DestinationSortCode: String,
    pub DestinationAccountName: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub Amount: Option<f64>,
    pub PaymentReference: String,
    pub EndToEndTransactionID: String,
    pub SiteCode: String,
    pub SiteAddress: String,
    pub PostCode: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PaymentResponse {
    pub OrderId: String,
    pub CreationDateTime: String,
    pub Status: PaymentStatus,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "PascalCase")]
pub enum PaymentStatus {
    Accepted,
    Rejected,
    Completed,
}
