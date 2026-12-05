use super::*;
use coordinate::launch::aws::aws_app_at;

pub const CLOUDFRONT_HAND_OFF: &str = "a-long-random-hand-off-only-cloudfront-knows";
pub const FUNCTION_ADDRESS: &str = "abc123.lambda-url.ap-southeast-2.on.aws";
pub const HOSTED_WEB_ADDRESS: &str = "coordinate.app";
pub const SYDNEY_HOME: &str = "203.0.113.10";
pub const MELBOURNE_HOME: &str = "198.51.100.20";

impl CloudDatabase {
    pub async fn function_starts_on_aws(&self) -> Router {
        aws_app_at(&self.location, CLOUDFRONT_HAND_OFF)
            .await
            .expect("the AWS function starts")
    }
}

impl Visit {
    pub fn straight_to_the_function(self) -> Visit {
        self.with_header("host", FUNCTION_ADDRESS)
            .with_header("x-forwarded-proto", "https")
    }

    pub fn through_cloudfront_from(self, visitor: &str) -> Visit {
        self.straight_to_the_function()
            .with_header("x-coordinate-cloudfront", CLOUDFRONT_HAND_OFF)
            .with_header("x-coordinate-host", HOSTED_WEB_ADDRESS)
            .with_header("x-coordinate-visitor", visitor)
    }
}
