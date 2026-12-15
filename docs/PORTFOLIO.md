# Portfolio exercises

Use `"kind": "portfolio"` for a proof, lab report or project write-up where two strong responses may take different approaches. The learner writes locally and reviews the work against each criterion. No model, interpreter or network connection is required.

## Writing a prompt and rubric

Give the learner the problem, inputs and constraints in the lesson. Ask for evidence that someone else could inspect. For a proof that the first *n* positive odd numbers sum to *n* squared, allow a diagram-based explanation or induction. A suitable `options` array would be

```json
[
  "I stated the claim for every positive integer n.",
  "I explained why extending the square adds the next odd number.",
  "I justified the result for every allowed n, beyond the examples I checked."
]
```

Supply three to five distinct nonempty strings. The separator `~` is reserved. Differences in case or spacing do not make two criteria distinct. Use `task` for the assignment, `hint` for a way to begin and `feedback` for questions to ask during revision. Put one worked response of at least **120 words** in `solution`. Omit code fields and `compare_oracle`. The [portfolio tests](../tests/portfolio.rs) include two different approaches to the same proof.

## What the check measures

The default is **90 words** for a learner draft. Set `"min_words": 170` for a longer task and add `"max_words": 250` for a bounded brief. These optional portfolio-only integers apply inclusively, to the entire submission, including notes. Zero means the default minimum or no word ceiling. Explicit nonzero minimums must be at least 90 and any upper bound must accommodate both that minimum and a model of at least 120 words. Match the wording of the assignment. Keep advice such as “aim for” separate from hard limits. The workspace shows live counts. The app and catalog check the model against the same limits.

Both the model response and learner drafts have a maximum of 65,536 UTF-8 bytes. Separate at least three distinct paragraphs with blank lines. Each qualifying paragraph needs 12 words, including six distinct terms containing letters. A heading or short equation can sit between paragraphs. A single line break continues the same paragraph.

The check splits on whitespace and removes punctuation at word boundaries. It ignores punctuation-only tokens and counts repeated paragraphs once after lowercasing and normalizing spacing. The draft needs at least 18 distinct terms, and no one term can make up more than half the words. These rules catch simple repetition. They assume space-separated writing and can miss irrelevant prose.

## Reading a result

`grade::evaluate` reports structural readiness. A passing report leaves a separate step for the client to collect explicit rubric self-review before awarding credit. The checker cannot determine whether an argument is sound, measurements are authentic, a project runs or writing is original. It does not compare the response to the model essay.

The schema checks the basic shape, rubric size and minimum word and paragraph layout. Use the app or registry validator as well for UTF-8 length, normalized duplicates and repetition checks.
