const TEMPLATE: &str = include_str!("../template.yaml");
const SENDS_TO_THE_FUNCTION: &str = "TargetOriginId: coordinate-function";
const PASSES_ON_VISITOR_DETAILS: &str =
    "OriginRequestPolicyId: b689b0a8-53d0-40ab-baf2-68738e2966ac";

#[test]
fn every_path_cloudfront_sends_to_the_function_passes_on_who_visited_and_which_address() {
    let paths_to_the_function = TEMPLATE.matches(SENDS_TO_THE_FUNCTION).count();

    let paths_passing_on_details = TEMPLATE.matches(PASSES_ON_VISITOR_DETAILS).count();

    assert_eq!(paths_passing_on_details, paths_to_the_function);
}
