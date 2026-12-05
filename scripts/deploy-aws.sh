#!/usr/bin/env sh
# why: one command builds hosted Coordinate for Sydney and puts it live, keeping the CloudFront hand-off secret and Stripe settings between deploys
set -eu
cd "$(dirname "$0")/.."
REGION="ap-southeast-2"
STACK="coordinate"
: "${TURSO_DATABASE_URL:?Set TURSO_DATABASE_URL to your Turso database in AWS Sydney}"
: "${TURSO_AUTH_TOKEN:?Set TURSO_AUTH_TOKEN to a Turso token for that database}"

for tool in aws sam cargo-lambda npm; do
  command -v "$tool" >/dev/null 2>&1 || { echo "Install $tool first (see docs/hosting-on-aws.md)"; exit 1; }
done

HAND_OFF=$(aws lambda get-function-configuration --region "$REGION" --function-name coordinate \
  --query 'Environment.Variables.COORDINATE_CLOUDFRONT_HAND_OFF' --output text 2>/dev/null || true)
if [ -z "$HAND_OFF" ] || [ "$HAND_OFF" = "None" ]; then
  HAND_OFF=$(openssl rand -hex 32)
fi

kept_setting() {
  value=$(aws lambda get-function-configuration --region "$REGION" --function-name coordinate \
    --query "Environment.Variables.$1" --output text 2>/dev/null || true)
  [ "$value" = "None" ] && value=""
  printf '%s' "$value"
}
STRIPE_SECRET_KEY=${STRIPE_SECRET_KEY:-$(kept_setting STRIPE_SECRET_KEY)}
STRIPE_WEBHOOK_SECRET=${STRIPE_WEBHOOK_SECRET:-$(kept_setting STRIPE_WEBHOOK_SECRET)}
STRIPE_MONTHLY_PRICE=${STRIPE_MONTHLY_PRICE:-$(kept_setting STRIPE_MONTHLY_PRICE)}
STRIPE_YEARLY_PRICE=${STRIPE_YEARLY_PRICE:-$(kept_setting STRIPE_YEARLY_PRICE)}
COORDINATE_SITE_ADDRESS=${COORDINATE_SITE_ADDRESS:-$(kept_setting COORDINATE_SITE_ADDRESS)}

(cd web && npm ci --silent && npx vite build)
cargo lambda build --release --arm64 --manifest-path aws/Cargo.toml --lambda-dir target/lambda

sam deploy --template-file aws/template.yaml --stack-name "$STACK" --region "$REGION" \
  --resolve-s3 --capabilities CAPABILITY_IAM --no-fail-on-empty-changeset \
  --parameter-overrides \
    "TursoDatabaseUrl=$TURSO_DATABASE_URL" \
    "TursoAuthToken=$TURSO_AUTH_TOKEN" \
    "CloudfrontHandOff=$HAND_OFF" \
    "DomainName=${COORDINATE_DOMAIN:-}" \
    "CertificateArn=${COORDINATE_CERTIFICATE_ARN:-}" \
    "StripeSecretKey=${STRIPE_SECRET_KEY:-}" \
    "StripeWebhookSecret=${STRIPE_WEBHOOK_SECRET:-}" \
    "StripeMonthlyPrice=${STRIPE_MONTHLY_PRICE:-}" \
    "StripeYearlyPrice=${STRIPE_YEARLY_PRICE:-}" \
    "SiteAddress=${COORDINATE_SITE_ADDRESS:-}"

aws cloudformation describe-stacks --region "$REGION" --stack-name "$STACK" \
  --query "Stacks[0].Outputs[?OutputKey=='WebAddress'].OutputValue" --output text
