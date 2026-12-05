use coordinate::launch::aws::aws_app_at;
use coordinate::platform::location::DatabaseLocation;
use lambda_http::http::StatusCode;
use lambda_http::request::LambdaRequest;
use lambda_http::{Body, Request};
use tower::ServiceExt;

const TEMPLATE: &str = include_str!("../template.yaml");
const SCHEDULE_STARTS: &str = "Input: !Sub\n          - |\n";
const SCHEDULE_ENDS: &str = "          - Address:";
const HAND_OFF: &str = "a-long-random-hand-off-only-cloudfront-knows";
const WEB_ADDRESS: &str = "coordinate.app";

fn the_schedules_message_to_the_function() -> String {
    let after_start = &TEMPLATE
        [TEMPLATE.find(SCHEDULE_STARTS).expect("schedule input") + SCHEDULE_STARTS.len()..];
    after_start[..after_start
        .find(SCHEDULE_ENDS)
        .expect("end of schedule input")]
        .replace("${Address}", WEB_ADDRESS)
        .replace("${CloudfrontHandOff}", HAND_OFF)
        .replace("${AWS::AccountId}", "000000000000")
}

fn as_lambda_hands_it_over(message: &str) -> Request {
    let event: LambdaRequest = serde_json::from_str(message).expect("a Function URL event");
    let request: Request = event.into();
    request.map(|body| Body::from(body.to_vec()))
}

#[tokio::test]
async fn the_every_minute_schedule_reaches_the_page_that_sends_due_reminders() {
    let folder = tempfile::tempdir().expect("folder");
    let location = DatabaseLocation::LocalFile(folder.path().join("household.db"));
    let app = aws_app_at(&location, HAND_OFF)
        .await
        .expect("the AWS function starts");

    let answer = app
        .oneshot(as_lambda_hands_it_over(
            &the_schedules_message_to_the_function(),
        ))
        .await
        .expect("an answer");

    assert_eq!(answer.status(), StatusCode::NO_CONTENT);
}
