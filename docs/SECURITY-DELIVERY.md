# Hall Pass distribution controls

## Release authority

For this solo deployment Austin Hamilton is the proposed release owner. Confirm actual access in each service before broad distribution. Never copy private credentials into an issue, test fixture or support message.

| Authority | Intended scope | Recovery check |
| --- | --- | --- |
| Apple Developer ID and update signing | Sign and notarize Mac releases on the release machine | Verify the final app signature, Gatekeeper result and signed update feed. Confirm recovery custody separately. |
| Google and GitHub application owners | Maintain callback origins and replace provider credentials | Rehearse both browser and Mac sign-in following provider changes. |
| Vercel portal | Serve the canonical site using a dedicated delegated database identity | Replace the grant and deployment together. Check signed-in operations and retire the previous grant. |
| SpacetimeDB publisher | Publish the module, administer grants and supervise recovery | Keep publisher access out of Vercel and all clients. Require a separate recovery copy and deletion evidence before restoring. |

The [runbook](RELEASE-OPERATIONS.md) covers grant rotation and rollback. The [data map](CLOUD-PRIVACY.md) records what the gateway and devices hold. These controls cannot prove who currently holds a provider account or a recovery method.

## Promotion checks

The production build runs [target checks](../website/server/targets.js) before generating customer files. Production requires the direct identity configuration, the canonical origin, both provider configurations and the intended Maincloud database. The optional runner requires a separate token and a TLS origin when configured. The gateway rechecks service origins for each database or runner request and rejects redirects. Plain HTTP is limited to local development on 127.0.0.1 with an explicit port. A preview cannot select the production database by its configured name.

[The private route list](../website/server/private.json) is shared by the portal and the [archive builder](../website/server/bundle.py). Add a protected page there and add its authenticated rewrite to [vercel.json](../website/vercel.json). Place public marketing pages in the static build. The dashboard uses a separate private index. Static and private files cannot share protected paths. A marketing screenshot may also appear in the private media archive under the same filename.

During packaging, [delivery checks](../website/server/delivery.py) require public output to stay in `public/`, require portal rewrites and reject unclassified workspace files. They compare private file digests against the public output to catch renamed copies. The public homepage and the private dashboard may have the same filename and must have different contents. Rebuild the full candidate when changing the route list.

Web and Mac checks reject signing material, source maps, unexpected archives and literal matches to available server secrets. Web builds flag secret environment variable names even in the absence of those values. Some Mac documentation and release scripts name these variables, so Mac checks distinguish variable names from actual values. The checker reads the supplied artifacts and process environment only. It never retrieves credentials from a keychain or service. Relative Mac links must resolve inside the bundle.

## Repeatable checks

Run from the repository root with the project dependencies installed.

```sh
npm test --prefix website
python3 -B scripts/test-security.py
python3 -B scripts/check-security.py --web website
python3 -B scripts/check-security.py --mac "/Applications/Hall Pass.app"
```

The web archive build enforces the checks on hosted builds and in the test suite. CI exercises synthetic failure cases. The Mac packaging script checks the staged app before signing. Treat any failure as a reason to stop promotion, remove the offending file or correct configuration and rebuild. If a credential was already distributed, revoke it through the owning service and verify its replacement before resuming.

Digest checks recognize unchanged copies. Literal comparisons cannot establish absence of transformed or unavailable secrets. Web deployment checks inspect generated files and the repository routing contract. Confirm actual deployment behavior and access ownership separately.
