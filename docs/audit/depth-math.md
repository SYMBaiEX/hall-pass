# Proofs, numerical models and inference

Reviewed 15 December 2026. The review covered explanations, examples, tasks, answer keys, rubrics and programs in [CS11](../../curriculum/cs11.json), [CS12](../../curriculum/cs12.json) and [CS13](../../curriculum/cs13.json). Together these contain 25 lessons including 12 programs and four written assessments. Preparation includes Python, the logic of CS02, the algebra and calculus of CS03, and the algorithm work through CS05.

## CS11 · Arguments about programs

- Check the direction of the contrapositive, the domain of the polynomial claim and the witness 40. The counterexample produces 41². A finite probe of the odd sums demonstrates how to test a conjecture. A separate recurrence requires an induction and an explicit repair of an indexing error.
- The repeated-subtraction invariant has a separate decreasing measure. For half-open search, corrected the intermediate widths and tested the empty list, equality, absent targets, duplicates and a family of 1,024-element indexed sequences. A linear scan with correct output fails the probe budget. Only a general argument can establish asymptotic cost.
- The studio separates trace reconstruction from a written proof about an unfamiliar in-place transformation. The proof now distinguishes the number of processed entries from Python’s loop variable. It preserves the unread suffix, proves termination and gives actual prefix results. The model feedback locates the evidence for every rubric item.

## CS12 · Numerical decisions

- Defined the rectangular rank contract and checked pivot magnitudes immediately below, at and above the threshold. Nearly duplicate rows test the pivot *after* elimination. Projection checks include zero and negative components. Recomputed the normal-equation slope as 57/35.
- Corrected the cancellation example and clarified input conventions. The gradient checks include a mixed term and compare the exact result with central differences away from the worked point.
- Checked a singular fit, the coefficient order, residual sign convention and required report shape. A separate four-reading strip illustrates the comparison before the five-point transfer report. For the transfer data the mean absolute residual drops from 1.68 to about 0.171429. The rubric calls for a bounded recommendation and distinguishes interpolation from evidence on new data.

## CS13 · Inference and preregistration

- Reviewed assignment order and pairing, exact enumeration including ties, treatment of zero differences and interpolation of resample endpoints. A zero doubles both counts. Keeping it leaves the ratio unchanged. The paired pipeline explicitly refactors the two-vector API to accept differences.
- Six independent true nulls at 5% give a family error probability of 1 − 0.95⁶. Corrected the requested response format to match the numeric key. The power exercise changes the distribution and asks for a rejection probability under a specified alternative.
- The independent defense requires a reproducible design, data, analysis, revision and a limitation. Replaced a bootstrap interval without resampling data with the two extreme assignments among 64. Models label invented timings and illustrate how to report deviations before evaluation. Each of the four written assignments now maps model evidence to rubric items.

## Grading boundaries

[Behavioral regression tests](../../tests/depth.rs) run recursive search, a dot-product projection and an iterative expansion of sign assignments in the application grader. Near misses use an upper bound, a linear scan, a sign error, an overly small pivot threshold and a one-sided tail. All three alternative programs and the rank reference passed. All five near misses failed. The checks grade behavior on specified inputs. Learners review implementation restrictions and proof validity themselves. A checked rubric records the learner’s judgment. No automated check certifies the mathematical argument.
