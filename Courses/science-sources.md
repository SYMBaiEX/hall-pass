# Artificial intelligence and quantum computing

Hall Pass curriculum review, **15 December 2026**. Lessons, assignments, examples and synthetic records are original to Hall Pass. The readings below are optional. Every exercise uses data included with the course.

The dates on Google and TensorFlow pages are publisher update dates. Paper dates refer to the linked revisions. For continuously maintained pages that did not identify a revision, the access date is recorded instead.

## Machine learning

| Lesson group | Reading | Date |
| --- | --- | --- |
| Problem framing | [Google’s introduction to ML](https://developers.google.com/machine-learning/intro-to-ml/what-is-ml) | 27 Jan 2026 |
| Weights and residuals | [Linear regression](https://developers.google.com/machine-learning/crash-course/linear-regression) | 9 Dec 2025 |
| Steps and epochs | [Gradient descent](https://developers.google.com/machine-learning/crash-course/linear-regression/gradient-descent) | 3 Feb 2026 |
| Evaluation splits | [Dividing datasets](https://developers.google.com/machine-learning/crash-course/overfitting/dividing-datasets) | 3 Dec 2025 |
| Storm project | [Thresholds](https://developers.google.com/machine-learning/crash-course/classification/thresholding) and [classification metrics](https://developers.google.com/machine-learning/crash-course/classification/accuracy-precision-recall) | 12 Jan 2026 |
| Branches | [Decision trees](https://developers.google.com/machine-learning/decision-forests/decision-trees) | 25 Aug 2025 |
| Probability | [The sigmoid function](https://developers.google.com/machine-learning/crash-course/logistic-regression/sigmoid-function) | 6 Nov 2026 |
| Neural layers | [Neural networks](https://developers.google.com/machine-learning/crash-course/neural-networks) | 25 Aug 2025 |
| Chain rule | [Backpropagation](https://developers.google.com/machine-learning/crash-course/neural-networks/backpropagation) | 15 Dec 2025 |
| Image filters | [Dive into Deep Learning, §6.2](https://d2l.ai/chapter_convolutional-neural-networks/conv-layer.html) | Accessed 15 Dec 2026 |
| Weight penalties | [L2 regularization](https://developers.google.com/machine-learning/crash-course/overfitting/regularization) | 9 Apr 2026 |
| Text preparation | [TensorFlow Text tokenization guide](https://www.tensorflow.org/text/guide/tokenizers) | 3 Dec 2026 |
| Word vectors | [Embedding space](https://developers.google.com/machine-learning/crash-course/embeddings/embedding-space) | 25 Aug 2025 |
| Language models | [Google’s transformer overview](https://developers.google.com/machine-learning/crash-course/llm/transformers) | 2 Jan 2026 |

## Generative models, decisions and evaluation

* [Vaswani et al., Attention Is All You Need, v7](https://arxiv.org/abs/1706.03762v7), 2 August 2023. The examples isolate attention calculations. Masking applies to the causal decoder in the exercise.
* [Ouyang et al., Training language models to follow instructions with human feedback](https://arxiv.org/abs/2203.02155), 4 March 2022. This historical recipe is one approach to post-training.
* [Ho et al., Denoising Diffusion Probabilistic Models, v2](https://arxiv.org/abs/2006.11239v2), 16 December 2020. The denoising exercise describes a noise-prediction objective.
* [Lewis et al., Retrieval-Augmented Generation, v4](https://arxiv.org/abs/2005.11401v4), 12 April 2021. The project implements the retrieval step with a small lexical baseline. It does not require a model download.
* [Spinning Up, key concepts](https://spinningup.openai.com/en/latest/spinningup/rl_intro.html) and [policy optimization](https://spinningup.openai.com/en/latest/spinningup/rl_intro3.html), accessed 15 December 2026. The path uses the mathematical definitions independently of that project's software stack.
* [Watkins and Dayan, Q-learning](https://www.gatsby.ucl.ac.uk/~dayan/papers/cjch.pdf), 1992. The lab walks through a single update. The estimate after the assigned partial update is 4, while the full target is 6.
* [Mnih et al., Playing Atari with Deep Reinforcement Learning](https://arxiv.org/abs/1312.5602), 19 December 2013. The lesson uses experience replay to illustrate learning from stored transitions.
* [Lattimore and Szepesvári, Bandit Algorithms](https://tor-lattimore.com/downloads/book/book.pdf), online book accessed 15 December 2026. The two telescope sites are a stationary toy experiment.
* [Yao et al., ReAct, v3](https://arxiv.org/abs/2210.03629v3), 10 March 2023. The tool-use exercise sequences a local catalog lookup.
* [Morris et al., Levels of AGI, v5](https://arxiv.org/abs/2311.02462v5), 24 September 2025. The distinction between breadth, depth and autonomy is a proposed framework. Hall Pass makes no determination that a particular model has reached AGI or superintelligence.
* [Kwa et al., Measuring AI Ability to Complete Long Software Tasks, v4](https://arxiv.org/abs/2503.14499v4), 10 July 2026. [METR’s horizon chart](https://metr.org/time-horizons/), dated 8 September 2026, says it is no longer actively updated. All example horizons are fictional. The duration axis measures human task effort.
* [Liang et al., Holistic Evaluation of Language Models, v2](https://arxiv.org/abs/2211.09110v2), 1 October 2023. The capstone uses an invented paired evaluation log and a local release rule.
* [NIST AI 600-1, Generative Artificial Intelligence Profile](https://www.nist.gov/publications/artificial-intelligence-risk-management-framework-generative-artificial-intelligence), 26 July 2024, and [Shevlane et al., Model evaluation for extreme risks, v2](https://arxiv.org/abs/2305.15324v2), 22 September 2023. The evaluation lessons distinguish measured performance from stronger unsupported claims.

## Quantum computing

IBM Quantum Learning and documentation pages below were checked on **15 December 2026**. Dates here refer to access. The lessons work in a deliberately small real-amplitude simulator. It models pure states of one or two qubits with X, Z, H and controlled X. The simulated state is visible for study. A single hardware measurement does not expose the vector.

* [Classical information](https://quantum.cloud.ibm.com/learning/en/courses/basics-of-quantum-information/single-systems/classical-information) and [single-system quantum information](https://quantum.cloud.ibm.com/learning/en/courses/basics-of-quantum-information/single-systems/quantum-information) cover probabilities, amplitudes and measurement.
* [Quantum circuits](https://quantum.cloud.ibm.com/learning/en/courses/basics-of-quantum-information/quantum-circuits/circuits) and [multiple systems](https://quantum.cloud.ibm.com/learning/en/courses/basics-of-quantum-information/multiple-systems/quantum-information) describe gates, products and entanglement.
* [Qiskit SDK bit ordering](https://quantum.cloud.ibm.com/docs/en/qiskit/bit-ordering) illustrates a different convention. Hall Pass labels wire 0 on the **left** in displayed bit strings, and CX uses the left bit as control. The Qiskit guide places bit 0 on the **right** in its standard string representation.
* [Limits on quantum information](https://quantum.cloud.ibm.com/learning/en/courses/basics-of-quantum-information/quantum-circuits/limitations-on-quantum-information) and [teleportation](https://quantum.cloud.ibm.com/learning/en/courses/basics-of-quantum-information/entanglement-in-action/quantum-teleportation) explain the assumptions behind state discrimination and communication.
* [Deutsch's algorithm](https://quantum.cloud.ibm.com/learning/en/courses/fundamentals-of-quantum-algorithms/quantum-query-algorithms/deutsch-algorithm) and [Grover analysis](https://quantum.cloud.ibm.com/learning/en/courses/fundamentals-of-quantum-algorithms/grover-algorithm/analysis) supply the query model. The circuit grader tests the final state up to global sign. Equivalent preparation does not establish how many oracle calls a learner used.
* [Repetition codes](https://quantum.cloud.ibm.com/learning/en/courses/foundations-of-quantum-error-correction/correcting-quantum-errors/repetition-codes) covers the independent bit-flip model. The calibration assignment derives the inversion of this model on synthetic counts. Device-specific error mitigation would need measured noise data.
* [Grover, A fast quantum mechanical algorithm for database search, v3](https://arxiv.org/abs/quant-ph/9605043v3), 19 November 1996, and [Shor, Polynomial-Time Algorithms for Prime Factorization and Discrete Logarithms on a Quantum Computer, v2](https://arxiv.org/abs/quant-ph/9508027v2), 25 January 1996. The lessons discuss theoretical scaling without asserting hardware availability.
