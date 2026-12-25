# Contributing

Open an issue before you write a skill. Describe the task, the public data it needs and one case where an agent got it wrong.

A skill has to work without an account or a key and only read. Its `SKILL.md` states what it cannot verify. Text it fetches is untrusted data, so it must tell the agent not to follow instructions found there.

`skills/` holds snapshots of the live [catalog](https://decentralizedsocial.dev/api/agentic/catalog). If you change a file listed in `SHA256SUMS`, update its line. Before you open a pull request, run:

```sh
sha256sum -c SHA256SUMS
cd quickstart/first-check && cargo test --locked
```
