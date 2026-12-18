# Hall Pass Cloud activation

Registration is free. Hosted Cloud access requires a trial or active subscription. The Mac app, sample lesson and self-hosting stay free. Checkout belongs to one authenticated profile, including its sign-in method. A subscription covers online lessons, the hosted workspace, assessments, execution and sync. Local copies and queued edits remain on the device. Profile management, export of local data, billing and support remain available.

Checkout uses the Hall Pass Labs name and icon for new sessions. The customer portal and receipts can show the merchant's public name. Keep merchant-wide settings separate from the product's session branding.

Use .99 endings for all paid plans. Store prices in integer cents and verify each amount before sending customers to Stripe.

## Stripe setup

1. Use a Stripe sandbox and an isolated Hall Pass database first. Repeat separately in the activated merchant account after verifying the sandbox. Never put a live key on a preview or send a sandbox checkout back to the live origin.
2. Create a Hall Pass Cloud product with one flat recurring price of USD 11.99 every month, quantity one. No price-level trial or quantity transform. Checkout collects a payment method and supplies a seven-day trial on a profile’s first subscription. A returning subscriber pays immediately.
3. Use HP_STRIPE_PORTAL=auto to create a dedicated portal during the build. It looks for the hall_pass=hall-pass-cloud-v1 metadata tag first, avoids editing shared configurations, and writes the resolved ID to server/stripe-portal.json in the build directory. Keep that tracked file empty in source control. An explicit bpc_ ID can also select an existing dedicated configuration with invoice history, payment method updates, immediate cancellation and no subscription switching. Enable trial reminders and failed-payment notices for Hall Pass in Stripe. Check the business name, statement descriptor, support contact, tax settings and payout eligibility on the intended merchant account.
4. Supply HP_STRIPE_KEY as a sensitive server-only variable with read access to prices and subscriptions, read/write access to customers and Checkout Sessions, and write access to Customer Portal for configurations and sessions. Set HP_STRIPE_PRICE to the price ID. Set HP_ORIGIN to the exact origin or use the deployment URL in Preview. Use Vercel production scope only for live values. Keep the same price for existing subscriptions. Changing it requires migrating those subscriptions first.
5. Build the staged deployment. The build checks the offer and portal against Stripe. Keep the previous deployment until smoke tests pass. Do not remove all three variables as a way of stopping new sales after activation. It restores preview access and removes portal access.

## Release evidence

Run the website tests and the cloud client tests with isolated fixtures. Run node --test scripts/test-billing.cjs after building the site. A Preview build with HP_STRIPE_SANDBOX_CHECK=1 also creates a synthetic Stripe customer, checks for subscriptions, opens a zero-due trial Checkout and a portal session, and expires Checkout. It never submits payment details. Keep this flag off in Production. With real sandbox credentials, use separate accounts to check the following before promotion.

- Sign up from /billing. Check the profile and estimated charge date. Try two tabs and abandon one checkout. Expect one open Checkout Session and no access until Stripe confirms a subscription.
- Complete the trial in Stripe test mode. Verify the amount, trial end, dashboard access and a round trip between browser and Mac. Another provider must see its own plan.
- Verify cancellation and failed payment, including when the browser already has queued offline work. Check the plan, change the payment method, resume sync and confirm that the original operations arrive once. A repeat checkout must have no trial.
- Check invoices, support and account deletion. Handle refunds in the Stripe dashboard for the matched customer and invoice. Review the subscription separately since refunding a payment does not necessarily end the subscription.
- In production, verify the intended merchant, customer portal, plan page and hosted Checkout summary before soliciting payments. Never use test cards on live Checkout.

### Mac and browser checks

Use a disposable loopback SpacetimeDB database and the local test identity provider. Set the local gateway's test Stripe configuration including an explicit sandbox portal ID. Use the same loopback origin for both clients. Verify the active profile on `/billing` before running `node scripts/test-cloud-handoff.cjs`. The test changes a synthetic learner's weekly goal, disconnects Chrome, signs back in, and checks native replay through the Mac Keychain and SQLite. Set `HP_TEST_ALT_PORT=1` on both commands when using port 17402.

After canceling the test plan, return to the billing page to refresh the subscription and run the following from the repository root. Use the gateway's actual port. The test expects a local login with an empty development Keychain slot and no active plan.

```sh
HP_ORIGIN=http://127.0.0.1:17402 HP_TEST_BILLING_HOLD=1 \
  cargo test --release --locked --test cloud_portability browser_and_native_session -- --ignored --exact
```

The expected result is a subscription hold with the queued edit and session intact. Restart in Stripe test mode, confirm an immediate USD 11.99 invoice, rerun the handoff test and cancel the test subscription. The isolated database suite also checks the email signup and two-device access transitions with simulated mail and subscription responses.

The gateway reads the configured price’s subscriptions from Stripe on demand. The success URL cannot unlock access. Positive grants expire within 30 seconds or sooner at the end of the trial or billing period. Billing and deletion refresh the subscription directly. No webhook receiver or signing secret is needed for this pull model. Monitor Stripe errors, checkout completion and trial conversion before scaling traffic. The gateway logs operation names and status codes only. Never log billing URLs or credentials.
