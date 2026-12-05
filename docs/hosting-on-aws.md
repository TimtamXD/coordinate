# Hosted Coordinate on AWS (Sydney)

The paid, hosted Coordinate runs as one AWS Lambda function in Sydney (`ap-southeast-2`) behind CloudFront, with a Turso database in AWS Sydney. People sign up at its web address; nobody needs GitHub or Vercel. Self-hosting and the Vercel button keep working as before.

## How a visit reaches Coordinate

1. CloudFront takes the visit at the web address. A small CloudFront Function writes down which address was opened (`x-coordinate-host`) and who opened it (`x-coordinate-visitor`, from CloudFront's own view of the visitor).
2. CloudFront adds a secret hand-off header (`x-coordinate-cloudfront`) and passes the visit to the function's address.
3. The function turns away any visit without the right hand-off, so nobody can skip CloudFront and pretend to be someone else. It then sets the address and visitor from CloudFront's notes and drops any `x-real-ip` or `x-forwarded-for` the visitor wrote.
4. Files under `/assets/` are cached by CloudFront; everything else goes to the function every time.

An EventBridge schedule calls `/api/reminders/send-due` every minute, with the same hand-off.

## First deploy

You need an AWS account, a Turso account, and these tools: `aws` (signed in), `sam`, `cargo-lambda`, `npm`, `openssl`.

1. In Turso, make a database in **AWS Sydney** and a token for it.
2. Run:

   ```sh
   TURSO_DATABASE_URL=libsql://… TURSO_AUTH_TOKEN=… scripts/deploy-aws.sh
   ```

   It prints the web address when it's done. Run the same command again to deploy a new version. The hand-off secret is made once and kept.
3. Own domain (optional): make a certificate for it in ACM in **us-east-1**, then add `COORDINATE_DOMAIN=coordinate.app COORDINATE_CERTIFICATE_ARN=arn:aws:acm:us-east-1:…` to the command and point the domain's CNAME at the `CloudfrontAddress` output.
4. Set an AWS Budgets alert (for example US$10 a month) so a surprise bill can't happen.

## How it's tested

- `server/tests/aws_hosting.rs`: visits without the hand-off are refused, AI apps are given the web address people use, and a visitor can't dodge sign-up limits by writing a made-up address.
- `aws/tests/reminder_schedule.rs`: the schedule's message in `aws/template.yaml` reaches the send-due page.
- Playwright project `aws`: every journey runs against the real function binary, driven through a stand-in for the Lambda runtime and CloudFront (`web/tests/deployments/aws/`).
