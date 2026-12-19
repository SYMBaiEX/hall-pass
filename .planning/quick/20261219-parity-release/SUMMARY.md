# Shared reader release

PR #135 merged as fafeed6. Mac 0.1.29 build 32 passed offline launch, signing, Apple notarization of both artifacts, Gatekeeper and feed signature checks. All five published digests matched and the public latest appcast matched the signed copy. The live dashboard and Guide assets matched revision d344cfbb33818d0d. Logged-out dashboard and workspace routes redirected to sign-in. Signed-in browser journeys used local fixtures.

The follow-up changes the shared study bar, profile header sizing and protected diagram rendering. Those changes are separate from 0.1.29. For diagram updates, see docs/APP-PARITY.md.
