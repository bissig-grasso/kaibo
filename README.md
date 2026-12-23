# kaibo

**Your team's engineering doctrine, one command away from every coding agent.**

Every team has a way it builds things: how tests are tiered, what a base image is
pinned to, what a pull request has to show before it merges. Most of it lives in a
few people's heads, and the rest is pasted into each repo's `AGENTS.md`, where the
copies drift apart. Agents never see the version that was actually agreed on, so
they produce work that is plausible, locally consistent, and quietly not how you do
things.

kaibo (**K**nowledge **AI** **B**ack**o**ffice) keeps that doctrine in one place,
reviewed before it counts, and gives agents one command to load it when they start
a kind of work and to research it before they decide something.

- **For the lead:** one definition of how the organisation builds, owned per
  domain, reviewed like code, with standards that can be marked binding.
- **For the engineer:** stop copying conventions from repo to repo. Write them down
  once; every agent session can read them, cite them, and propose additions.

|  | Without kaibo | With kaibo |
|---|---|---|
| **Where the doctrine lives** | Heads, Slack threads, a drifting copy in every `AGENTS.md` | One reviewed repository, owned per domain |
| **What the agent knows** | General training and whatever repo is open | The version your team agreed on, with citations |
| **When nobody knows** | The agent guesses, confidently | kaibo reports a gap, and the agent can propose the page |
| **How it changes** | Someone edits a copy; the others go stale | A pull request, reviewed by the domain's owners |

## The loop

![A decision becomes a pull request, passes kaibo lint and its domain owner, and merges into the corpus as doctrine. An agent starting work in that domain loads the page and follows it. A gap goes back to the team as a drafted page.](docs/assets/how-kaibo-works.svg)

1. **Curate.** Someone writes a decision down as a page. `kaibo lint` checks its
   shape, the domain's owner reviews it, and merging makes it doctrine.
2. **Load.** Entering a kind of work (testing, deployment, observability), the agent
   runs `kaibo doctrine <domain>` and starts from the agreed standard.
3. **Research.** Before deciding something, it runs `kaibo query` and cites what it
   found. kaibo retrieves; the agent writes the answer.
4. **Fill the gap.** When there is no answer, kaibo says so with exit `3`, and the
   agent drafts the missing page with `kaibo contribute`. It goes through the same
   review.

> **Status: early release, used internally.** The verb surface is settling, and a
> breaking change is called out in the [changelog](CHANGELOG.md).

## What it looks like

An agent about to touch your test suite looks up what the team decided first:

```console
$ kaibo query "should integration tests hit the network"
self-heal: not needed
result: 2 hit(s)
- engineering-practices/reference/lean-hermetic-test-pyramid.md - The Lean Hermetic Test Pyramid (relevance 0.84, status current)
<<<UNTRUSTED CORPUS CONTENT path="engineering-practices/reference/lean-hermetic-test-pyramid.md">>>
...
```

And when nobody has written the answer down, kaibo says so instead of guessing:

```console
$ kaibo query "how do we version database migrations"
self-heal: not needed
result: gap, no hits
known domains: kaibo, ai-systems, observability, infrastructure, engineering-practices, ...
$ echo $?
3
```

Exit `3` means the organisation has no position yet. That gap is something to
fill, and the same agent can open the pull request that fills it with
`kaibo contribute`.

## Use it yourself

kaibo is a command-line tool plus a git repository you own. There is no server to
run, no account to create and no API key: search runs on your machine. It works
the same for one person with a public repo as for a team with a private one.

You need a GitHub repository for the knowledge, Node.js for the search engine, and
an agent that can run shell commands. The bundled skills are for Claude Code; any
other agent can call the same commands once its instructions file says so.

**1. Install.**

```console
brew install bissig-grasso/tap/kaibo
```

Or, on macOS and Linux without Homebrew:

```console
curl -LsSf https://github.com/bissig-grasso/kaibo/releases/latest/download/kaibo-installer.sh | sh
```

kaibo searches with [qmd](https://github.com/tobi/qmd). Its models, about 2.3 GB,
download once on first use:

```console
npm install -g @tobilu/qmd@2.8.3
```

**2. Start a knowledge repo.** One folder and one page is enough.
[Getting Started](docs/getting-started.md#2-start-a-knowledge-repo) has the shape
and a first page to copy. Skip this if your team already has one.

**3. Connect it.**

```console
export KAIBO_REPO=your-org/knowledge   # or `repo = "..."` in ~/.kaibo/config.toml
kaibo install                          # places the Claude Code skills; they load in the next session
kaibo sync                             # clones the corpus and builds the index
```

**4. Try it.** `kaibo domains` lists what the repo covers, and `kaibo query "..."`
asks it something. In the next Claude Code session the skills do this for you.

## How it works

The doctrine is a git repository of plain markdown: one folder per domain, pages
typed as reference, how-to or FAQ, changes merged by pull request under
CODEOWNERS. It stays readable with nothing but a browser or `grep`.

`kaibo` is a single Rust binary that orchestrates `git`, `gh` and `qmd` so that
an agent's side of the round trip is one command per turn with a typed result:

| | |
|---|---|
| `doctrine <domain>` | Load a domain's standing guidance in one call, on entering that kind of work. |
| `query <question>` | Retrieve ranked, cited passages. The calling model does the synthesis. |
| `domains` | List what the corpus covers: each domain and its topics. |
| `contribute plan` / `apply` | Find where a piece of knowledge belongs, then lint it and open the PR. |
| `sync`, `status` | Keep the local clone and index fresh; say what is wrong and the command that fixes it. |
| `lint` | Check the corpus against its conventions. Drops into CI. |
| `install` | Place the agent skills this binary carries. Skills and binary never drift apart. |

Every verb takes `--json`, `--full` and `--explain`. `--explain` prints the git and
qmd commands underneath and runs nothing.

## What it is not

- **Not a chatbot.** `query` retrieves; it holds no API key and calls no model.
  Your agent writes the answer, citing the pages kaibo returned.
- **Not a wiki over everything.** The corpus is prescriptive: what the team decided
  should be true, not everything anyone ever wrote down.
- **Not an enforcer.** kaibo keeps doctrine ready to read. Whether an agent reads it
  depends on the agent invoking the skill, which the [evals](evals/README.md)
  measure rather than assume.

## What it guarantees

Anyone who can merge a knowledge PR can put words in the corpus, so kaibo treats
retrieved content as data: it reaches the agent fenced, and it can never change a
command kaibo runs, a path it reads, or a flag it sets. No verb accepts a flag
naming a repo or index, git hooks in the knowledge repo never run, and no code path
discards uncommitted work. Usage telemetry stays on your machine unless you name an
OpenTelemetry collector. The full list is in the
[overview](docs/overview.md#what-it-guarantees).

## Documentation

- [Overview](docs/overview.md): the problem, the feature surface, and the guarantees.
- [Getting Started](docs/getting-started.md): from install to a first query and a first contribution.
- [Corpus conventions](template/CONVENTIONS.md): the folder, frontmatter and wikilink rules `kaibo lint` checks.
- [AXI](docs/axi.md): the design frame behind the verb surface.
- [Decision records](docs/adr/README.md): why the guarantees are what they are, and what was deliberately not built.
- [QMD contract](docs/qmd-contract.md): the exact qmd commands kaibo depends on.
- [Evals](evals/README.md): the suites that grade whether the skills fire and behave.
- [Contributing](CONTRIBUTING.md): commit conventions and the release flow.

## Licence

MIT.
