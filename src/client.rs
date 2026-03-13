use crate::models::{PaymentRequest, PaymentResponse};
use reqwest::blocking::Client as HttpClient;
use reqwest::header::{HeaderMap, HeaderValue, CONTENT_TYPE, USER_AGENT};
use thiserror::Error;
use url::Url;

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Reqwest(#[from] reqwest::Error),
    #[error("URL parse error: {0}")]
    UrlParse(#[from] url::ParseError),
    #[error("Unexpected HTTP status: {0}")]
    HttpStatus(reqwest::StatusCode),
}

#[derive(Clone, Debug)]
pub struct CashDepositClient {
    base_url: Url,
    client: HttpClient,
    pub api_key: Option<String>,
}

impl CashDepositClient {
    pub fn new(base_url: impl AsRef<str>) -> Result<Self, Error> {
        let base = Url::parse(base_url.as_ref())?;
        let client = HttpClient::builder().build()?;
        Ok(Self {
            base_url: base,
            client,
            api_key: None,
        })
    }

    pub fn with_api_key(mut self, key: impl Into<String>) -> Self {
        self.api_key = Some(key.into());
        self
    }

    pub fn make_payment(&self, req: &PaymentRequest) -> Result<PaymentResponse, Error> {
        let mut url = self.base_url.clone();
        url.set_path("/MakePayment");

        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        headers.insert(USER_AGENT, HeaderValue::from_static("cash_deposit_sdk/0.1"));
        if let Some(k) = &self.api_key {
            headers.insert("x-api-key", HeaderValue::from_str(k).unwrap_or_else(|_| HeaderValue::from_static("")));
        }

        let resp = self
            .client
            .post(url)
            .headers(headers)
            .json(req)
            .send()?;

        if !resp.status().is_success() {
            return Err(Error::HttpStatus(resp.status()));
        }

        let body = resp.json::<PaymentResponse>()?;
        Ok(body)
    }

    pub fn get_payment_status(&self, order_id: &str) -> Result<PaymentResponse, Error> {
        let mut url = self.base_url.clone();
        url.set_path("/GetPaymentStatus");
        url.query_pairs_mut().append_pair("OrderId", order_id);

        let mut headers = HeaderMap::new();
        headers.insert(USER_AGENT, HeaderValue::from_static("cash_deposit_sdk/0.1"));
        if let Some(k) = &self.api_key {
            headers.insert("x-api-key", HeaderValue::from_str(k).unwrap_or_else(|_| HeaderValue::from_static("")));
        }

        let resp = self.client.get(url).headers(headers).send()?;

        if !resp.status().is_success() {
            return Err(Error::HttpStatus(resp.status()));
        }

        let body = resp.json::<PaymentResponse>()?;
        Ok(body)
    }
}
