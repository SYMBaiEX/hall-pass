# AI and quantum curriculum review

15 December 2026 · Local content review · Both modules revised from 1.0.0 to 1.0.1

Reviewed all 65 original AI lessons and 44 original quantum lessons in course order. Each row below names the lesson and the change. The 14 new Python labs use their own IDs. The original IDs, exercise kinds, relative order, XP, starter text and answer keys are unchanged. Existing completion records can still match those IDs. A course with a new lab has a larger completion denominator.

## Evidence and limits

* Ran the supplied helper code, starter or reference implementation, and checks using the bundled Python 3.15.3 with isolated mode. All 25 solutions matched the 177 expected output lines. Each starter ran and differed from the target. Multiple lines can come from a single case. Exact output comparison cannot distinguish a genuine implementation from hard-coded answers.
* Compared all 13 circuit solutions against independently specified ideal state vectors, including amplitude signs and unit norm. Checked the line fit, the Q update and membership of choice and ordering keys. These checks cover curriculum data. Native grading, profile migration and accessibility with assistive technology require separate application tests.
* Reviewed prerequisite order, plain wording, symbol definitions and examples alongside each challenge. Both paths start with arithmetic. The AI path introduces code in the storm project. Quantum introduces code after the first gate sequence. Both point new programmers to Python from Scratch in Full-Stack Development. Python execution currently requires the packaged macOS runtime.
* The [dated reading list](../../Courses/science-sources.md) records the primary references already checked for this curriculum. The new exercises use local synthetic examples and the linked mathematical definitions. No live data, provider claims or network calls are required. Time estimates add ten minutes per new exercise and have not been measured with learners.

## Artificial Intelligence

### Machine Learning Foundations

| Lesson ID | Finding and change |
| --- | --- |
| `ml-first-what-makes-a-system-learn` | Aligned the absolute pressure cutoff with the example and defined its units. |
| `ml-first-build-one-training-row` | Made the prediction time and the later label’s time window explicit. |
| `ml-first-three-questions-for-one-table` | Mapped one weather table to three possible training objectives. |
| `ml-first-a-constant-to-beat` | Introduced squared error before asking for a mean baseline. |
| `ml-first-turn-measurements-into-a-score` | Worked a dot product and identified the feature order. |
| `ml-first-fit-a-sensor-by-hand` | Explained prediction notation and gave a starting strategy for the live controls. |
| `ml-first-measure-error-without-cancellation` | Added a two-point cancellation example and a reminder to average. |
| `ml-first-walk-downhill` | Introduced loss and the sign of a slope before the numerical update. |
| `ml-first-choose-a-step-size` | Specified the starting weight and the reference minimum. |
| `ml-first-count-optimizer-updates` | Made the exact-batch assumption explicit. |
| `ml-first-keep-tomorrow-out-of-training` | Removed an unsupported independence claim for adjacent months. |
| `ml-first-review-the-learning-curves` | Defined checkpoint and linked rising validation loss to overfitting. |

**Remaining limits** — One tiny straight line and a supplied derivative illustrate optimization. The lab checks the fitted parameters, without estimating uncertainty for future readings.

### Build a Storm Alert

| Lesson ID | Finding and change |
| --- | --- |
| `storm-watch-threshold-a-forecast` | Labeled both outcomes and distinguished a ranking score from a calibrated probability. |
| `storm-watch-price-a-false-alarm` | Corrected the 0.20 cutoff row to one false alert. The old table and feedback disagreed with the five-day Python fixture. |
| `storm-watch-precision-versus-recall` | Defined each metric’s denominator and the undefined case. |
| `storm-watch-program-the-alert-rule` | Added Python onboarding and endpoint checks. Removed a brittle test-count instruction. |
| `storm-watch-write-the-cost-function` | Specified equal-length inputs and tested all misses, exact ties and both extremes. |
| `storm-watch-choose-a-cutoff` | **New Python lab.** Added validation-set threshold selection with a tie policy, repeated and reversed candidates, zero and absent evidence. |
| `storm-watch-audit-a-quiet-season` | Separated a true zero recall from undefined precision. |

**Remaining limits** — The choice uses fixed costs on five synthetic days. It illustrates threshold selection without claiming real weather performance.

### Inside a Neural Network

| Lesson ID | Finding and change |
| --- | --- |
| `neural-trace-a-decision-tree` | Worked an equality boundary and named the learned thresholds. |
| `neural-from-score-to-probability` | Explained the exponential and calibration with a frequency example. |
| `neural-make-a-bend-with-relu` | Replaced an unexplained affine composition with a short derivation. |
| `neural-count-trainable-parameters` | Distinguished a layer’s weights, biases and output shape. |
| `neural-implement-a-forward-pass` | Extended forward checks to both bends and a fractional input. Normalized real-valued outputs. |
| `neural-follow-the-chain-rule` | Illustrated multiplication along a path and addition at a branch. |
| `neural-a-silent-hidden-unit` | Defined pre-activation and the derivative convention at zero. |
| `neural-train-a-hidden-unit` | **New Python lab.** Connected forward evaluation to a gradient step with the kink, inactive and negative inputs, zero rate and an already correct prediction. |
| `neural-slide-a-shared-filter` | Added a row-by-row path through the image grid. |
| `neural-review-a-regularized-model` | Separated strength of regularization from validation error. |

**Remaining limits** — Manual scalar gradients and a supplied slope are enough here. Full training loops, automatic differentiation and learning a filter from an image set remain outside this course.

### Transformers and Generative AI

| Lesson ID | Finding and change |
| --- | --- |
| `transformers-count-tokens-by-rule` | Scoped greedy splitting to the teaching vocabulary. |
| `transformers-look-up-an-embedding` | Defined the unit vector condition and ranking direction. |
| `transformers-route-information-to-a-token` | Clarified key dimension and the order of scaling and normalization. |
| `transformers-normalize-attention` | Separated raw scores from exponentials and normalized weights. |
| `transformers-keep-the-next-token-hidden` | Situated attention within a decoder block and made the normalization mask explicit. |
| `transformers-mask-an-attention-row` | **New Python lab.** Implemented a masked weighted mean, checking hidden values and factors, zero output, no visible entries, scale and a repeating fraction. |
| `transformers-budget-attention-memory` | Separated score-matrix memory from cached token representations. |
| `transformers-generate-one-step-at-a-time` | Distinguished conditional from joint probability. |
| `transformers-trace-preference-training` | Defined the historical training stages without implying current deployment. |
| `transformers-compare-generation-mechanisms` | Explained how known noise produces a training target. |

**Remaining limits** — One head and precomputed positive factors isolate causal weighting. The lab omits numerical stabilization of raw logits, model training and any live provider.

### Build a Local Retriever

| Lesson ID | Finding and change |
| --- | --- |
| `library-search-tokenize-library-cards` | Added whitespace-only, repeated and case-mixed inputs. |
| `library-search-rank-passages-by-overlap` | Extended overlap tests to empty inputs and repeated mixed-case terms. |
| `library-search-return-evidence-or-abstain` | Made empty-library behavior explicit and added blank and tie cases. |
| `library-search-return-two-passages` | **New Python lab.** Bridged single retrieval and top-two evaluation with a deterministic ranker. Covered ties, duplicates, no hits, a single hit and the limit. |
| `library-search-separate-search-from-generation` | Defined the gold passage and the scoring unit. |

**Remaining limits** — English whitespace matching misses synonyms and punctuation. Duplicate evidence can take up both slots. This project tests retrieval only.

### Reinforcement Learning

| Lesson ID | Finding and change |
| --- | --- |
| `rl-define-the-decision-loop` | Defined policy and reward before using action values. |
| `rl-what-makes-a-state-useful` | Removed the ambiguity that room numbers could identify the rooms. |
| `rl-discount-future-rewards` | Spelled out gamma and how to count discount steps. |
| `rl-value-a-stochastic-policy` | Explained probability-weighted values and notation. |
| `rl-build-a-q-learning-target` | Contrasted the best next action with a policy average. |
| `rl-move-halfway-toward-evidence` | Separated the full target from the required partial update. |
| `rl-handle-the-end-of-an-episode` | Normalized whole and fractional outputs. Added negative returns, terminal zero and a very large ignored future. |
| `rl-update-action-values` | **New Python lab.** Practiced repeated updates on a recorded trajectory with reversed order, two actions, empty logs, terminal rewards and both rate endpoints. |
| `rl-compute-an-advantage` | Stopped conflating immediate reward with return. |
| `rl-review-a-learning-pipeline` | Scoped the description to replay in the cited 2013 work. Specified when sampling occurs. |

**Remaining limits** — The coding lab updates action values for one decision context with recorded future estimates. It does not demonstrate convergence or train a deep Q-network.

### Build a Bandit Learner

| Lesson ID | Finding and change |
| --- | --- |
| `bandit-estimate-site-quality` | Explained why binary means measure observed success. |
| `bandit-update-a-running-mean` | Restored binary rewards and a feasible visit history. Normalized numeric output and tested zero and larger counts. |
| `bandit-implement-exploration` | Explained uniform draws, supplied randomness and the strict boundary. |
| `bandit-run-the-telescope` | **New Python lab.** Joined selection and learning with fixed draws, zero rewards, changing leaders, tie breaks and per-site histories. |
| `bandit-measure-regret-in-simulation` | Separated the expected shortfall from realized weather. |

**Remaining limits** — The replay log supplies rewards for chosen actions only. Comparing alternative policies requires a separate simulator or additional assumptions about the data.

### Agents and Superintelligence

| Lesson ID | Finding and change |
| --- | --- |
| `frontier-separate-model-and-environment` | Specified when a single result supports an oldest-record claim. |
| `frontier-bound-the-loop` | Made the budget and repeated empty observation actionable. |
| `frontier-separate-depth-breadth-and-autonomy` | Separated a research proposal from a deployed capability claim. |
| `frontier-read-a-time-horizon` | Identified fictional data and distinguished human duration from model runtime. |
| `frontier-ask-what-a-score-hides` | Clarified pooled weighting and how to submit a percentage. |
| `frontier-compare-groups` | **New Python lab.** Compared pooled and macro scores on uneven groups with zero coverage in different positions, a single family and fractional rates. |
| `frontier-check-provenance` | Made the claim and linked result explicitly hypothetical. |
| `frontier-review-the-strongest-claim` | Used a concrete unseen domain to explain limited coverage. |

**Remaining limits** — All model results are fictional. The scope of a claim still requires human judgment. The coverage policy in the code lab is local to this exercise.

### Audit a Model Release

| Lesson ID | Finding and change |
| --- | --- |
| `model-audit-freeze-the-experiment` | Illustrated how additional attempts affect apparent success. |
| `model-audit-count-wins-and-losses` | Covered empty evaluations, pure wins and both types of tie. |
| `model-audit-show-sampling-uncertainty` | Distinguished uncertainty for one rate from uncertainty in a paired difference. |
| `model-audit-enforce-the-release-rule` | The current gate counts task wins and regressions, rejects ties and vetoes any priority regression. |
| `model-audit-write-the-decision-record` | Explained preregistration and reporting after a failed decision. |

**Remaining limits** — Task alignment, scoring validity and prioritization are assumed. The release gate is a product decision on matched records. It does not estimate confidence in a paired change.

## Quantum Computing

### Quantum from Zero

| Lesson ID | Finding and change |
| --- | --- |
| `qubits-two-possible-readings` | Explained ordered probabilities with frequencies before using coin shorthand. |
| `qubits-predict-a-count` | Gave a small expectation example and defined independent shots. |
| `qubits-read-a-frequency` | Worked a different frequency before the table and marked the zero-shot limit. |
| `qubits-learn-the-bracket-notation` | Introduced amplitudes in words before the first ket table. |
| `qubits-square-the-amplitudes` | Translated ket notation and clarified how to read signed entries. |
| `qubits-normalize-a-state` | Excluded the zero vector and preserved relative signs during normalization. |
| `qubits-flip-the-starting-state` | Introduced gate entry order and equivalence in the grader. |
| `qubits-split-an-amplitude` | Spelled out the sum and difference rule and defined superposition. |
| `qubits-watch-interference` | Identified which intermediate amplitudes enter the second gate. |
| `qubits-distinguish-state-and-sample` | Distinguished repeating a measurement from repeating the preparation. |
| `qubits-calculate-a-probability` | **New Python lab.** Added normalization with zero, scaled, signed, fractional, equal and one-sided coefficients. |

**Remaining limits** — The native lab uses real amplitudes and a small gate set. The Python task assumes small finite inputs and avoids overflow analysis.

### Reveal a Hidden Phase

| Lesson ID | Finding and change |
| --- | --- |
| `phase-lab-make-the-minus-state` | Explained relative and global signs using both names for the states. |
| `phase-lab-choose-an-informative-reading` | Removed feedback that referred to incorrect option positions. |
| `phase-lab-design-the-detector` | Worked the addition branch of the detector. |
| `phase-lab-review-the-experiment` | Explained how to combine branches after a measurement. |
| `phase-lab-model-a-detector` | **New Python lab.** Turned the experiment into an executable comparison of relative signs, global reversal, a basis state and early measurement. |

**Remaining limits** — The coding model handles only the specified standard measurement and H. It does not reconstruct an arbitrary complex phase.

### Two Qubits and Entanglement

| Lesson ID | Finding and change |
| --- | --- |
| `entangle-count-possible-outcomes` | Defined the pure-state representation behind exponential growth. |
| `entangle-label-the-wires` | Removed a possible reading of the example as two consecutive flips. |
| `entangle-combine-independent-qubits` | Defined c locally and worked one product entry. |
| `entangle-route-a-controlled-flip` | Distinguished a controlled gate from measuring its control. |
| `entangle-build-a-bell-pair` | Explained nonfactorization and named entanglement. |
| `entangle-check-the-independent-control` | Worked the difference between joint and one-wire statistics. |
| `entangle-read-a-marginal-probability` | Named the marginal and stated which entries to combine. |
| `entangle-read-a-wire` | **New Python lab.** Checked both wires against every basis state, signed unequal amplitudes and a uniform distribution. |
| `entangle-can-you-send-a-bit-this-way` | Separated local observations from shared correlations. |
| `entangle-trace-teleportation` | Expanded the joint operation and identified the correction bits. |

**Remaining limits** — The simulator exposes a pure vector for study. Teleportation needs three qubits, so the protocol is a sequencing exercise. Correlations alone cannot certify entanglement for an unknown preparation.

### Build a Bell State Decoder

| Lesson ID | Finding and change |
| --- | --- |
| `bell-lab-set-the-parity-switch` | Clarified that the two switches label a Bell basis. |
| `bell-lab-set-the-phase-switch` | Traced the sign change to the two nonzero branches. |
| `bell-lab-combine-the-switches` | Specified the two surviving strings and explained the grading target. |
| `bell-lab-reverse-the-preparation` | Worked a second example before asking learners to decode both switches. |
| `bell-lab-verify-the-decoder-s-limit` | Defined orthogonality in the real state space and distinguished a promise from a general input. |
| `bell-lab-compute-decoder-outputs` | **New Python lab.** Added the full decoder with all four codewords and three off-promise inputs. |

**Remaining limits** — The Python decoder predicts ideal probabilities, without simulating noisy gates or device sampling.

### Quantum Algorithms

| Lesson ID | Finding and change |
| --- | --- |
| `q-algorithms-ask-a-smaller-question` | Clarified the difference between classical and quantum queries. |
| `q-algorithms-prepare-a-phase-sensitive-target` | Worked the sign reversal that enables phase kickback. |
| `q-algorithms-try-a-balanced-oracle` | The current checker requires one CX and compares the result with the outcome when that gate is removed. |
| `q-algorithms-review-the-constant-case` | Completed the comparison with the other two possible functions. |
| `q-algorithms-mark-an-outcome` | Distinguished marking from a measurement. |
| `q-algorithms-reflect-about-the-mean` | Explained how reflection works for negative values. |
| `q-algorithms-reflect-a-search-state` | **New Python lab.** Checked reflection for several signs, locations and sizes, including empty input and preservation of the original list. |
| `q-algorithms-count-queries-honestly` | Distinguished the scale factor from the number of oracle calls. |
| `q-algorithms-review-a-speedup-claim` | Introduced period, logical resources and depth before the hardware question. |

**Remaining limits** — The paired Deutsch check counts CX gates in the submitted sequence and compares two ideal readouts. This only verifies the specified oracle comparison. The reflection code assumes manageable lists and demonstrates no device speedup.

### Noise and Error Correction

| Lesson ID | Finding and change |
| --- | --- |
| `quantum-noise-read-a-noisy-channel` | Distinguished readout estimates from combined preparation and measurement errors. |
| `quantum-noise-vote-across-three-bits` | Explained the coefficient in the exactly-two-flips probability. |
| `quantum-noise-encode-without-cloning` | Specified encoding inputs and two controlled gates. |
| `quantum-noise-decode-a-syndrome` | Specified parity order and the single-error assumption. |
| `quantum-noise-diagnose-bit-flips` | **New Python lab.** Tested all four syndromes and malformed strings. Inputs contain no measured logical bit. |

**Remaining limits** — An ideal syndrome and at most one X error are assumed. General quantum noise, faulty check circuits and phase correction require stronger codes.

### Calibrate a Quantum Readout

| Lesson ID | Finding and change |
| --- | --- |
| `readout-study-check-the-symmetry-assumption` | Added a worked conditional rate for unequal sample sizes. |
| `readout-study-predict-the-detector-s-output` | Described the two mutually exclusive ways to report a one. |
| `readout-study-undo-a-readout-bias` | Added limits on inversion and interpretation of out-of-range estimates. |
| `readout-study-audit-a-batch` | **New Python lab.** Implemented count inversion with empty batches, a blind detector, near-zero contrast, endpoints, both out-of-range directions and zero noise. |
| `readout-study-defend-the-conclusion` | Quantified the amplification of a small sampling error. |

**Remaining limits** — The repetition-code source motivates a binary flip model. The calibration and inversion exercises derive the readout equations from that model, assuming exact preparation and a fixed symmetric detector. Withholding out-of-range estimates is a reporting choice. The exercise does not estimate calibration uncertainty or a confidence interval.

## Focused inventory review · 15 December 2026

Both modules remain at 1.0.2. The inventory flagged 24 AI lessons and nine quantum lessons for review. The following edits preserve every ID, kind, answer, option, XP value, starter, test and expected output. A field-by-field comparison restricted changes to explanation, example, prompt and hint text in those 33 lessons. The inventory screen passed for the revised entries. It cannot measure learning outcomes. This copy review did not run native tests.

| Lesson ID | Flagged field | Action |
| --- | --- | --- |
| `ml-first-what-makes-a-system-learn` | task | Anchored training in the station’s use of historical labels. |
| `ml-first-turn-measurements-into-a-score` | task | Specified the requested output and the order of inputs. |
| `ml-first-walk-downhill` | task | Distinguished the weight from the loss and step size. |
| `ml-first-count-optimizer-updates` | task | Distinguished parameter updates from individual example presentations. |
| `ml-first-keep-tomorrow-out-of-training` | explanation | Showed how fitting a preprocessing statistic leaks future data. |
| `storm-watch-threshold-a-forecast` | task | Separated forecast-time decisions from checking observed labels. |
| `storm-watch-audit-a-quiet-season` | task | Requested a joint account of overall performance and missed events. |
| `neural-trace-a-decision-tree` | hint | Gave a near-boundary trace that tests strict inequality. |
| `neural-review-a-regularized-model` | task | Distinguished the training objective from the isolated penalty. |
| `transformers-normalize-attention` | task | Clarified that the attention scores were already exponentiated. |
| `library-search-return-evidence-or-abstain` | explanation | Worked the overlap rule and disambiguated a valid index of zero from abstention. |
| `rl-what-makes-a-state-useful` | explanation | Explained the Markov test using two histories under a common action. |
| `rl-discount-future-rewards` | task | Made the starting time and finite reward sequence explicit. |
| `rl-value-a-stochastic-policy` | task | Specified the policy whose expectation defines the value. |
| `rl-handle-the-end-of-an-episode` | explanation | Introduced bootstrapping and distinguished termination from an interrupted observation. |
| `rl-compute-an-advantage` | explanation | Worked the baseline comparison in two different states. |
| `bandit-estimate-site-quality` | worked example | Made the empirical mean comparison concrete without computing either target. |
| `bandit-update-a-running-mean` | explanation | Derived the incremental mean from the previous total. |
| `frontier-separate-model-and-environment` | task | Made the first and final roles of the controller cycle explicit. |
| `frontier-bound-the-loop` | task | Made the stopping decision depend on completed calls. |
| `frontier-separate-depth-breadth-and-autonomy` | task | Bounded the claim by the task range and assistance tested. |
| `frontier-read-a-time-horizon` | task | Identified which axis supplies the answer and the required units. |
| `frontier-review-the-strongest-claim` | task | Tied claim scope to a single configuration and a finite suite. |
| `model-audit-write-the-decision-record` | task | Applied the release rule to counts of tasks and a priority veto. |
| `qubits-normalize-a-state` | task | Separated signed amplitudes from the measurement distribution. |
| `qubits-split-an-amplitude` | worked example | Traced both coordinates of a Hadamard on the opposite input. |
| `qubits-watch-interference` | explanation | Contrasted coherent interference with an intermediate measurement. |
| `entangle-label-the-wires` | explanation | Connected wire labels, vector positions and measured outcomes. |
| `entangle-route-a-controlled-flip` | worked example | Added a reversible two-gate trace with a control that stays fixed. |
| `q-algorithms-review-the-constant-case` | explanation | Traced the signed target on both branches of the constant-one oracle. |
| `q-algorithms-count-queries-honestly` | task | Requested the multiplicative change in the query scale. |
| `quantum-noise-encode-without-cloning` | task | Specified measurement basis and distinguished physical readouts from logical states. |
| `readout-study-undo-a-readout-bias` | hint | Explained how to undo the offset and contrast instead of giving the quotient. |
