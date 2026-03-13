# cash_deposit_sdk

A small Rust SDK for the Cash Banking API (generated from OpenAPI).

Quickstart

- Add `cash_deposit_sdk` as a dependency (path during dev):

  ```toml
  [dependencies]
  cash_deposit_sdk = { path = "./cash_deposit_sdk" }
  ```

- Example usage (blocking):

```rust
use cash_deposit_sdk::{CashDepositClient, models::PaymentRequest};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = CashDepositClient::new("https://api.example.com")?;
    let req = PaymentRequest {
        SourceAccountNumber: "12345678".to_string(),
        SourceAccountName: "Alice".to_string(),
        SourceSortCode: "12-34-56".to_string(),
        DestinationAccountNumber: "87654321".to_string(),
        DestinationSortCode: "65-43-21".to_string(),
        DestinationAccountName: "Bob".to_string(),
        Amount: None,
        PaymentReference: "BARCODE123".to_string(),
        EndToEndTransactionID: "TX-00001".to_string(),
        SiteCode: "SITE001".to_string(),
        SiteAddress: "1 Example St".to_string(),
        PostCode: "EX1 2PL".to_string(),
    };

    let resp = client.make_payment(&req)?;
    println!("OrderId: {}", resp.OrderId);
    Ok(())
}
```
