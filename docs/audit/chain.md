# Blockchain Engineering | curriculum audit

Reviewed December 15, 2026. The [local package](../../modules/1-org.hallpass.chain.json) moves from 1.0.0 to 1.0.1. I inspected all 105 original lessons, their exercises and their order, and revised each one. Twelve new Python lessons bring the total to 117 across seven courses and three guided projects. Original lesson and exercise IDs, exercise kinds and XP values are preserved. Newly added lessons require a first pass to count toward the expanded path. The 473-minute estimate uses the original planning convention of seven minutes per added Python lesson. It is an estimate, without learner timing data.

## Checks and limitations

- Recomputed all 31 numeric answers. Checked that each of the 43 selections contains its solution exactly once and that each of the nine sequences uses all its options once. Reviewed task meaning and the limits of the seven built-in labs against their controls and grading rules.
- Ran all 27 Python starters and 27 reference solutions with the bundled Python 3.15 interpreter, using the same helper order and sandbox policy as the local runner. Every starter executed and missed the target. All solutions matched the expected output. Each added exercise also rejected a deliberately incorrect implementation, described below. Output comparison is a learning check and cannot rule out hard-coded answers.
- Replaced alignment-dependent examples, clarified units and answer formats, and checked whether control increments could reach the demonstrated solutions. This was a content review. Native rendering, VoiceOver navigation and testing on another platform require separate checks.
- Used the [dated primary-source register](../../Courses/ledger-sources.md) and the pinned references carried in the package. This pass was offline. No new network observation or live activation check is implied. Source dates remain those of the original review. The receipt verifier double-hashes raw bytes. Only the nonce puzzle uses a single hash.

## Blockchain Foundations

The introductory replay supplies a loop scaffold and assumes basic Python indentation. The proof and nonce activities illustrate individual operations without running a node.

| Lesson ID | Finding and change |
| --- | --- |
| `foundations-digital-fingerprints` | The hash task asked for an observation and an edit in one response. It now specifies the edited text to submit and explains bit changes versus counted hex digits. |
| `foundations-reading-hexadecimal` | Added the decimal values of hex letters, the display prefix and a worked two-digit conversion. |
| `foundations-where-did-the-newline-go` | Supplied a text-to-byte mapping so no UTF-8 lookup is required. The hint now directs attention to length. |
| `foundations-who-approved-this` | Added a changed receipt and matching digest as a reason for authenticating the signer. |
| `foundations-restore-the-signed-receipt` | Specified capitalization and whitespace and added a reversible trailing-space experiment. |
| `foundations-authorization-versus-validity` | Defined a spendable output before discussing two authorizations for the same one. |
| `foundations-one-root-for-many-receipts` | Named leaves and siblings. Replaced a layout-dependent tree sketch with explicit pairs. |
| `foundations-prove-one-leaf` | Gave a parallel proof starting from the other child to explain proof direction. |
| `foundations-count-a-proof` | Replaced the arrow-counting hint with the numeric halving procedure. |
| `foundations-the-previous-header` | Defined blocks and parent links. Wrote the references in sentences to remove arrow-direction ambiguity. |
| `foundations-replay-from-a-checkpoint` | Explained what state is carried forward after rejection and defined a checkpoint in the replay context. |
| `foundations-replay-payments` | **Added.** Adds an executable transition rule. A mutant rejecting a valid zero balance failed. |
| `foundations-a-receipt-in-context` | Introduced branches, nodes and selected history before relying on the concept of a stale branch. |
| `foundations-why-nodes-disagree` | Explained who proposes and who checks a block. The sibling relationship no longer depends on diagram spacing. |
| `foundations-safety-and-liveness` | Defined quorum and equal voting weights before the communication split. |
| `foundations-quorum-overlap` | Added a smaller group-intersection example that learners can verify by hand. |
| `foundations-search-for-a-nonce` | Distinguished the one-hash toy input from the double-hashed header and specified the accepted unsigned integer range. |
| `foundations-estimate-the-cost` | Connected independent trials to expected work without promising a deadline. |
| `foundations-checkpoint-choose-a-history` | Explained the inverse relationship between numeric target and work. Labeled the scores as illustrative. |

## Bitcoin from the Inside

The checker assumes valid authorizations. It uses a small local map of outpoints and does not parse transaction wire bytes or implement a wallet.

| Lesson ID | Finding and change |
| --- | --- |
| `bitcoin-find-the-outpoint` | Expanded satoshi and txid and identified the scope of the output index. |
| `bitcoin-select-coins` | Added a change-making example and made selection without reuse explicit. |
| `bitcoin-pay-yourself-back` | Explained what reserving a fee does to change. |
| `bitcoin-check-a-spend` | **Added.** Checks duplicate labels, unknown coins, empty collections, conservation, negative amounts and input preservation. A duplicate-counting mutant failed. |
| `bitcoin-two-identifiers` | Defined coinbase before referring to witness commitments. Limited the comparison to transactions with witness data. |
| `bitcoin-weight-and-virtual-size` | Corrected a rounding error in feedback. At 3 sats per virtual byte, both ceilings yield 381. At 4 the methods differ by one. |
| `bitcoin-taproot-spending-paths` | Defined script and explained the role of the recovery condition. |
| `bitcoin-account-for-every-byte` | Labeled every byte width and the field order in text. |
| `bitcoin-a-target-is-an-integer` | Added positional conversion for two-digit targets so equality and neighboring candidates can be compared. |
| `bitcoin-beyond-the-nonce` | Specified a change in base coinbase input data. A witness-only edit could invalidate the original reasoning. |
| `bitcoin-confirmations-as-depth` | Defined tip, height and inclusive depth. |
| `bitcoin-replace-a-branch` | Made rollback order explicit with an example of a later spend of an earlier output. |
| `bitcoin-checkpoint-which-evidence-counts` | Defined mempool and linked best-chain evidence alongside the release record. |

## Build a Receipt Verifier

The code commits to classroom receipt bytes with double SHA-256. It assumes known sibling widths and a trusted root. The project does not enforce a particular Bitcoin block’s transaction count or canonical tree shape.

| Lesson ID | Finding and change |
| --- | --- |
| `chain-receipt-make-a-leaf` | Strengthened two short-prefix tests with full digest comparisons for empty and binary data. |
| `chain-receipt-keep-child-order` | Added full-width reversed-child and repeated-child checks. Explained the 64-byte parent input. |
| `chain-receipt-an-odd-last-leaf` | Added a second three-leaf fixture and a reversed-order control. Explained the one-root stopping rule. |
| `chain-receipt-reduce-a-tree` | **Added.** Exercises levels with 0, 1, 2, 3, 4 and 5 leaves, repeated inputs and list preservation. A mutant duplicating the first leaf failed. |
| `chain-receipt-walk-the-proof` | Specified how a sibling marker is interpreted. Added opposite directions and full-root equality and inequality checks. |
| `chain-receipt-compare-a-trusted-commitment` | Replaced a two-byte sample with a last-byte difference in two 32-byte roots. Added late invalid direction, empty path, left sibling and changed root. |

## Ethereum Execution & Finality

The fixed decoder assumes two static words. The fee calculator excludes blob accounting and the consensus trace omits proposer boost. The roadmap question asks about the cited December 2 record only.

| Lesson ID | Finding and change |
| --- | --- |
| `ethereum-a-different-kind-of-ledger` | Separated value sent from fees for the account model. |
| `ethereum-put-messages-in-order` | Distinguished the sender sequence from the mining nonce. |
| `ethereum-decode-a-call` | Expanded ABI and described argument byte order and the selector. |
| `ethereum-decode-two-words` | **Added.** Checks unsigned 256-bit words, byte order and malformed lengths. A little-endian mutant failed. |
| `ethereum-trace-the-stack` | Explained stack order with a worked ADD that leaves a deeper value untouched. |
| `ethereum-what-survives-a-call` | Clarified that the second call reads the same contract. Defined the storage and memory reads. |
| `ethereum-a-failed-top-level-call` | Introduced gas as work before reasoning about the effects of a revert. |
| `ethereum-constrain-the-tip` | Illustrated a priority-limited tip alongside the original headroom-limited question. |
| `ethereum-limit-versus-consumption` | Clarified billed gas and the per-unit price. Specified a plain numeric response. |
| `ethereum-split-execution-fees` | **Added.** Tests both caps and bills both components. A mutant rejecting equality at the base fee failed. |
| `ethereum-why-blobs-have-a-separate-meter` | Defined rollup and blob and separated reading a claim from publishing data. |
| `ethereum-choose-a-head` | Introduced validators, head and justified starting point before the subtree comparison. |
| `ethereum-recognize-a-checkpoint` | Explained slots and epochs and how the two checkpoints differ. |
| `ethereum-checkpoint-testnet-or-mainnet` | Labeled networks and limited the question to a dated roadmap snapshot. |

## Solana Programming Model

The budget lab prices the documented formula using integers. It does not check all runtime caps or network-specific changes. Access examples assume distinct payers.

| Lesson ID | Finding and change |
| --- | --- |
| `solana-map-state-to-an-address` | Defined lamports and separated the owning program from the student key in the record. |
| `solana-who-controls-the-token` | Clarified that the example assumes a signing authority separate from the mint and program. |
| `solana-derive-an-address` | Expanded PDA and explained the bump and the seed namespace. |
| `solana-name-the-inputs` | Placed the instruction inside a transaction before choosing writable accounts. |
| `solana-nested-instructions` | Defined CPI and gave an example where ownership and writable privilege both matter. |
| `solana-all-or-nothing` | Named atomicity and separated the included transaction outcome from a simulation preview. |
| `solana-read-a-compute-budget` | Defined micro-lamports and gave an exact-multiple boundary before the fractional case. |
| `solana-combine-the-charges` | Isolated the per-signature charge from the one transaction-level priority charge. |
| `solana-quote-priority-fees` | **Added.** Tests integer ceiling division, exact multiples, zero and large integer inputs. A mutant rounding exact products up failed. |
| `solana-carry-the-expiry-bound` | Clarified slots, heights and evidence of earlier inclusion. |
| `solana-read-and-write-sets` | Explained lock sharing by changing a read into a write in the same workload. |
| `solana-build-a-parallel-batch` | Stated independent fee payers and made the absence of priority constraints explicit. |
| `solana-checkpoint-locate-the-bottleneck` | Gave a smaller attainable concurrency bound with distinct payers. |

## Inside a Solana Validator

The stake lab accepts already authenticated records. Quorum checks exclude skip and fallback votes. Deployment claims remain attributed to dated publisher records. The December 14 feature row alone cannot establish activation.

| Lesson ID | Finding and change |
| --- | --- |
| `chain-validator-a-packet-enters-firedancer` | Introduced client, validator, leader and ingress stages before the tile diagram. |
| `chain-validator-follow-a-buffer` | Explained a descriptor’s relationship to shared packet bytes. |
| `chain-validator-balance-the-stages` | Distinguished aggregate parallel capacity from the minimum capacity across serial stages. |
| `chain-validator-read-the-historical-prio-graph` | Defined the historical priority convention and positioned it before the release-specific scheduler. |
| `chain-validator-release-a-dependency` | Replaced ambiguous arrival language with explicit priorities and explained multiple predecessor constraints. |
| `chain-validator-date-the-design` | Added a direct citation to the tagged scheduler module list alongside the historical removal. |
| `chain-validator-trace-the-greedy-pass` | Specified the exact accesses and explained why an assignment must fit one worker. |
| `chain-validator-read-a-tentative-schedule` | Replaced a blank table glyph with explicit missing delivery evidence and linked the tagged release. |
| `chain-validator-the-block-assembly-boundary` | Defined bundle and sequencer and distinguished proposing work from executing it. |
| `chain-validator-feedback-matters` | Added an example of the risk of double-counting a predicted state change. |
| `chain-validator-ordering-and-parallelism` | Expanded FIFO and traced the visible effect of a conflicting write. |
| `chain-validator-read-simd-0326-precisely` | Introduced the voting and distribution components before the proposal status question. Supplied the full revision date. |
| `chain-validator-check-the-mainnet-record` | Linked both dated publisher records and clarified that the snapshot is documentary evidence. |
| `chain-validator-build-a-votor-certificate` | The former example used 62 percent, unreachable via five-point controls. The saved reference now uses 65 and 60. Other qualifying inputs still pass. |
| `chain-validator-votes-are-stake-weighted` | Added a smaller weighted example including duplicate-vote reasoning. |
| `chain-validator-collect-votes` | **Added.** Filters by block and round and counts one report per voter. A mutant mixing voting rounds failed. |
| `chain-validator-rotor-s-proposed-relay-layer` | Explained relays and distinct information. Added the dated Foundation status to the proposed design reference. |

## Build a Batch Planner

The planner uses a finite arrival list and single-wave capacity. Historical graph constraints are studied separately from the tagged greedy scheduler. No production timing measurements are claimed.

| Lesson ID | Finding and change |
| --- | --- |
| `chain-waves-test-two-access-sets` | Added disjoint mixed sets, partial overlaps and an empty job. |
| `chain-waves-find-predecessors` | Clarified direct predecessors and tested disjoint keys, repeated writes and empty access sets. |
| `chain-waves-extract-a-strict-wave` | Tested the empty workload and a longer dependency chain. Explained why blocked jobs contribute keys. |
| `chain-waves-build-a-greedy-wave` | Replaced a weighted-cost example with the single-worker-per-job policy actually graded. Added spare capacity, one worker and empty input. |
| `chain-waves-finish-the-plan` | Stated the unlimited-worker assumption and a loop termination condition. Added mixed empty and recurring jobs across waves. |
| `chain-waves-checkpoint-compare-policies` | Explained barrier timing with an independent two-duration example. |
| `chain-waves-dispatch-readers` | **Added.** Returns to read and write sets after the writes-only planner. A mutant ignoring an earlier reader failed. |

## Token Extensions & Compressed State

The TLV stream omits real extension compatibility and padding. The rollup fixture permits one pending request. Proof verification itself is outside these exercises.

| Lesson ID | Finding and change |
| --- | --- |
| `chain-state-start-with-the-owner` | Linked mint configuration to account requirements and explained the reader’s first decision. |
| `chain-state-find-the-first-extension` | Explained zero-based offsets by tracing the last byte of the base. |
| `chain-state-inspect-the-tlv-bytes` | Added a multi-byte little-endian conversion and a labeled stream independent of column alignment. |
| `chain-state-write-a-framing-cursor` | Aligned the cursor example with the zero-based function. Added empty, short header and trailing-data cases. |
| `chain-state-read-tlv-stream` | **Added.** Combines the supplied cursor with full-stream parsing. A mutant reversing the type bytes failed. |
| `chain-state-a-different-storage-trade-off` | Defined indexer and the role of compact evidence in this design. |
| `chain-state-two-different-tree-queries` | Distinguished a proof of adjacency from an unauthenticated pair of endpoints. |
| `chain-state-measure-proof-overhead` | Added the pinned Light source and explained which queued-input alternative is outside the comparison. |
| `chain-state-follow-a-compressed-update` | Made the assumed fetch-then-request sequence explicit and connected consumption to the unspent output model. |
| `chain-state-delegate-an-account` | Labeled the live and base-layer views and linked a dated SDK revision. |
| `chain-state-trace-a-commit` | Separated a request, publication and confirmation in a text timeline. |
| `chain-state-return-control` | Separated committed state from restored write authority. |
| `chain-state-compare-session-views` | **Added.** Checks requested, published and live scores. A mutant publishing the newest unconfirmed score failed. |

## Sokoban & Manifest HyperTree

The slot reader follows existing links. Insertion, rotations and deletion of a balanced tree are outside its scope. The two layouts deliberately use different sentinel rules.

| Lesson ID | Finding and change |
| --- | --- |
| `chain-trees-choose-a-source-revision` | Displayed both tag and branch revision references. Clarified that the short names are hash prefixes. |
| `chain-trees-store-links-as-indices` | Defined sentinel and explained why a relative reference survives moving the array. |
| `chain-trees-trace-the-free-list` | Explained the distinct roles of the fresh frontier and reuse stack. |
| `chain-trees-traverse-by-key` | Supplied the comparison and search termination rule. |
| `chain-trees-search-slots` | **Added.** Traverses one-based links and checks reachability and cycles. A mutant returning array positions failed. |
| `chain-trees-read-the-interface` | Defined predecessor and successor and the roles of the interleaved records. |
| `chain-trees-find-the-absent-node` | Gave the decimal sentinel range and explained why offset zero remains usable. |
| `chain-trees-budget-a-market-account` | Clarified the difference between useful payloads and total allocated bytes. |
| `chain-trees-grow-the-shared-pool` | Distinguished allocated bytes and relative offsets from absolute positions. |
| `chain-trees-iterate-without-scanning-memory` | Added a smaller key-to-offset comparison before asking for the full traversal. |

## Build a Market Snapshot Reader

The synthetic payload stores a precomputed next offset. A deployed market reader needs its actual typed payload, program version, comparison logic and account checks.

| Lesson ID | Finding and change |
| --- | --- |
| `chain-reader-locate-a-payload` | Replaced an unrelated stride example with the actual teaching layout. Added negative, exact-end, short-tail and sentinel bounds. |
| `chain-reader-decode-the-fixture` | Added a nonzero starting offset, maximum unsigned value and high-bit quantity. Specified the synthetic link field. |
| `chain-reader-walk-the-price-levels` | Added a two-node cycle, missing tail and unreachable node. Used valid offsets in the diagram. |
| `chain-reader-summarize-a-snapshot` | Added repeated zero prices and zero quantity. Clarified the sorted input and the final aggregation result. |
| `chain-reader-read-linked-snapshot` | **Added.** Connects byte layout, state traversal, descending order and aggregation. A mutant rejecting equal prices failed. |

## Follow-up on short lessons

December 15, 2026. The inventory flagged seven lessons in Blockchain Engineering, one in [Vibe Coding](../../modules/5-org.hallpass.vibe-coding.json) and one in [Agentic Engineering](../../modules/6-org.hallpass.agentic-engineering.json). This pass addressed each flag in context.

| Lesson | Disposition |
| --- | --- |
| `foundations-count-a-proof` | Traced one leaf through an eight-leaf tree. Each sibling hash covers a larger subtree while occupying the same number of bytes. |
| `foundations-checkpoint-choose-a-history` | Named the shared history and the two checks needed for branch selection. |
| `bitcoin-account-for-every-byte` | Explained why adding transactions leaves the header width fixed and showed how one byte appears as two hex characters. Checked the [Bitcoin block header reference](https://developer.bitcoin.org/reference/block_chain.html). |
| `bitcoin-a-target-is-an-integer` | Specified that the one-byte example supplies an already decoded target. |
| `ethereum-choose-a-head` | Located the first fork-choice decision at the common parent of A and B. |
| `solana-nested-instructions` | Distinguished write access from ownership and signing. The question identifies the conflicting permissions on account R. |
| `chain-state-write-a-framing-cursor` | Traced header and payload offsets. Removing a trailing byte leaves a complete record, while removing one more truncates it. |
| `preview-scope` | Showed the difference between the four seats predicted after booking and the six seats still available to a second staff member during preview. |
| `judge` | Made the disagreement measurable. Both graders report one pass in two, yet disagree on every draft. |

Reparsed all three JSON files and compared the edits against the original lesson objects. Only explanations, examples and question wording changed. Inputs, outputs, grading rules, tests, options, solutions, XP and IDs stayed fixed. This pass did not run the app or repeat the earlier runtime tests.
