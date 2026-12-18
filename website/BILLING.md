# Hall Pass Cloud activation

Unconfigured installs and the hosted preview accept signups without charging anyone. The Mac app, sample lesson and self-hosting stay free. Checkout belongs to one authenticated profile, including its sign-in method. A subscription covers online lessons, the hosted workspace, assessments, execution and sync. Local copies and queued edits remain on the device. Profile management, export of local data, billing and support remain available.

Use .99 endings for all paid plans. Store prices in integer cents and verify each amount before sending customers to Stripe.

## Stripe setup

1. Use a Stripe sandbox and an isolated Hall Pass database first. Repeat separately in the activated merchant account after verifying the sandbox. Never put a live key on a preview or send a sandbox checkout back to the live origin.
2. Create a Hall Pass Cloud product with one flat recurring price of USD 11.99 every month, quantity one. No price-level trial or quantity transform. Checkout collects a payment method and supplies a seven-day trial on a profile’s first subscription. A returning subscriber pays immediately.
3. Use a dedicated billing portal configuration with invoice history, payment method updates and immediate cancellation enabled. Disable subscription switching. Use the Hall Pass terms and privacy URLs. Enable trial reminders and failed-payment notices for Hall Pass in Stripe. Check the business name, statement descriptor, support contact, tax settings and payout eligibility on the intended merchant account.
4. Supply HP_STRIPE_KEY as a sensitive server-only variable with read access to prices and subscriptions, read/write access to customers and Checkout Sessions, and access to read the portal configuration and create portal sessions. Set HP_STRIPE_PRICE to the price ID and HP_STRIPE_PORTAL to the configuration ID. Set HP_ORIGIN to the exact origin. Use Vercel production scope only for live values. Keep the same price for existing subscriptions. Changing it requires migrating those subscriptions first.
5. Build the staged deployment. The build checks the offer and portal against Stripe. Keep the previous deployment until smoke tests pass. Do not remove all three variables as a way of stopping new sales after activation. It restores preview access and removes portal access.

## Release evidence

Run the website tests and the cloud client tests with isolated fixtures. With real sandbox credentials, use separate accounts to check the following before promotion.

- Sign up from /billing. Check the profile and estimated charge date. Try two tabs and abandon one checkout. Expect one open Checkout Session and no access until Stripe confirms a subscription.
- Complete the trial in Stripe test mode. Verify the amount, trial end, dashboard access and a round trip between browser and Mac. Another provider must see its own plan.
- Verify cancellation and failed payment, including when the browser already has queued offline work. Check the plan, change the payment method, resume sync and confirm that the original operations arrive once. A repeat checkout must have no trial.
- Check invoices, support and account deletion. Handle refunds in the Stripe dashboard for the matched customer and invoice. Review the subscription separately since refunding a payment does not necessarily end the subscription.
- In production, verify the intended merchant, customer portal, plan page and hosted Checkout summary before soliciting payments. Never use test cards on live Checkout.

The gateway reads the configured price’s subscriptions from Stripe on demand. The success URL cannot unlock access. Positive grants expire within 30 seconds or sooner at the end of the trial or billing period. Billing and deletion refresh the subscription directly. No webhook receiver or signing secret is needed for this pull model. Monitor Stripe errors, checkout completion and trial conversion before scaling traffic. The gateway logs operation names and status codes only. Never log billing URLs or credentials.
