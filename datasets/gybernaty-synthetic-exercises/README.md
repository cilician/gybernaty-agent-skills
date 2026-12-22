---
pretty_name: Gybernaty Synthetic Research Exercises
language:
- en
size_categories:
- n<1K
tags:
- synthetic
- tabular-data
- reasoning
configs:
- config_name: default
  data_files:
  - split: test
    path: data/test.jsonl
---
# Gybernaty Synthetic Research Exercises

Each of these three exercises asks you to explain a decision using a small CSV table. All observations are fictional.

| ID | Input rows | Task |
| --- | ---: | --- |
| source-corrections | 4 | Reconsider a conclusion after a source changes. Identify which readers need a correction. |
| energy-per-build | 6 | Account for failed builds when estimating the energy cost of a successful run. |
| water-coverage | 8 | Compare urban and rural coverage after checking the year and indicator definitions. |

## Format

The test split contains three JSON Lines records. Each includes an `id`, a `kind` of `synthetic`, an `area`, a `csv` string and its `sha256` digest. Read `title_en`, `question_en` and `instructions_en` for the task. Compute the digest over the decoded CSV string encoded as UTF-8, including its final newline. The records omit reference answers.

## Provenance and limitations

Gybernaty Forge publishes the source [exercise catalog](https://code.decentralizedsocial.dev/forge/pilots/v1) and [practice guide](https://code.decentralizedsocial.dev/forge/pilots). This snapshot selects only the three synthetic exercises. The catalog also has measured and benchmark cases, which are excluded here.

Use these examples for instruction, reproducibility checks and tool integration. These small public exercises cannot support model rankings, energy policy or estimates of real water coverage. A participant may already know the reference answers. A result carries no DSP credit or entitlement to resources.
