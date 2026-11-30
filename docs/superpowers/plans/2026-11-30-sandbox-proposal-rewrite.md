# Sandbox Proposal Rewrite Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Rewrite the #111 proposal around lifecycles and capabilities, and draft its visual, issue text, PR description and replies. Nothing is published.

**Architecture:** Start from the exact #111 text at a pinned commit and edit it section by section. The results section stays byte-identical. A check script outside the repo enforces that, along with links, terms and the visual's totals. The short drafts come last, from the finished proposal.

**Tech Stack:** Markdown, hand-written SVG, Python 3 standard library, `gh`, `xmllint`, `rsvg-convert`.

**Spec:** `docs/superpowers/specs/2026-11-30-sandbox-proposal-rewrite-design.md` (called "the spec" below). Also read `2026-10-30-sandbox-providers-design.md` in the same folder for the provider and OpenSandbox text.

## Global Constraints

- Base: `XavierGeerinck/dapr-proposals` at `5c9b28be8a97b515548b7eec9e1723269d312413`. The proposal's SHA-256 is `86812dff2edac9a8f4604bd2a38ba744bd47f2ed459b955241a559a4387e91bb`.
- Never push, post, comment, or edit anything on GitHub. `gh` is for reading only.
- Label each feature *measured*, *built, not measured*, *designed* or *open question*. Never describe planned work as built.
- Everything from `#### Versions measured` up to `## Completion Checklist` stays byte-identical to the base.
- Numbers come only from the base or `results/`. Third-party figures are attributed and linked, and never compared like for like.
- No dates or release targets for future work, and no performance targets for phases 1–3.
- The API and driver contract never name a VMM or product. Dagger and GitHub appear only as use cases.
- Label new routes, fields, metadata keys and errors as *proposed*.
- Say that `kubernetes-sigs/agent-sandbox` and Agent Substrate are different projects.
- A Substrate provider is "possible". Never ask for a PoC or imply that anyone has committed to one.
- Keep the template's section order. Write in plain language, in the base's style, and wrap new prose at about 100 columns.
- Every commit message ends with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- Never use bare `git stash`.

## Review Focus

1. **A maintainer takes planned work as done.** Every phase 1–3 section starts with a status label, and no planned checklist item is ticked (Tasks 4–6).
2. **A reader follows a link to a removed section.** Every anchor and relative link resolves, including old links to `#two-profiles` (check script).
3. **A reader applies the results to leases or jobs.** The scope note comes before the results, which are unchanged (Task 6, check script).
4. **A retry after a lost sandbox.** The text limits the "never runs twice" claim to retries with the same activation token (Task 4).
5. **The visual is seen without its caption, or in the other GitHub theme.** The SVG contains the disclaimer and its own background, and doesn't rely on colour alone (Task 2).

## Files

| File | Responsibility |
|---|---|
| `proposal/20261029-BRCS-sandbox-building-block.md` | The rewritten proposal. Replaces the `20261028` copy |
| `proposal/resources/20261029-BRCS-sandbox-building-block/` | The 8 files from #111, unchanged, plus `sandbox-overview.svg` |
| `proposal/issue.md` | The short text for #110 |
| `proposal/proposal-pr.md` | The new #111 description |
| `proposal/replies.md` | Four unposted replies |
| `proposal/pr.md`, `README.md` | Filename reference only; `README.md` also lists the new drafts |
| `$S/check.py`, `$S/base/` | The check script and pinned base. Never committed |

In every task, run this first, from the repo root:

```bash
S=/private/tmp/claude-501/-Users-xaviergeerinck--paradev-worktrees-dapr-microvm-go-through-pr-open-5bb56449/2ff9b6e3-00db-4d29-be0f-4a8081a3c976/scratchpad
N=20261029-BRCS-sandbox-building-block
```

---

### Task 1: Pinned base and check script

**Files:**
- Rename: `proposal/20261028-BRCS-sandbox-building-block.md` → `proposal/$N.md`
- Create: `proposal/resources/$N/` (8 files)
- Modify: `proposal/pr.md`, `proposal/issue.md`, `README.md` (filename only)
- Create, not committed: `$S/check.py`, `$S/base/`

**Interfaces:**
- Produces: `python3 $S/check.py [--final]`. It prints `OK` and exits 0, or prints one line per problem and exits 1. Without `--final`, it checks the results section, resources, links and old filename. `--final` adds the term, heading, SVG and draft checks.

- [ ] **Step 1: Download the base and verify it**

```bash
SHA=5c9b28be8a97b515548b7eec9e1723269d312413; R=XavierGeerinck/dapr-proposals
mkdir -p $S/base/resources
gh api "repos/$R/contents/$N.md?ref=$SHA" -H "Accept: application/vnd.github.raw" > $S/base/p.md
for f in $(gh api "repos/$R/contents/resources/$N?ref=$SHA" --jq '.[].name'); do
  gh api "repos/$R/contents/resources/$N/$f?ref=$SHA" -H "Accept: application/vnd.github.raw" > "$S/base/resources/$f"
done
shasum -a 256 $S/base/p.md; ls $S/base/resources | wc -l
```

Expected: the SHA-256 from Global Constraints, and `8`. If either differs, stop and report it.

- [ ] **Step 2: Write `$S/check.py`**

```python
import pathlib, re, subprocess, sys

S = pathlib.Path(__file__).resolve().parent
N = "20261029-BRCS-sandbox-building-block"
P = pathlib.Path("proposal")
RES = P / "resources" / N
final = "--final" in sys.argv
bad = []
text = (P / f"{N}.md").read_text()
base = (S / "base/p.md").read_text()


def results(t):
    return t[t.index("#### Versions measured"):t.index("## Completion Checklist")]


def without_code(t):
    return re.sub(r"^```.*?^```", "", t, flags=re.M | re.S)


def anchors(t):
    out, seen = set(), {}
    for h in re.findall(r"^#+ (.+)$", without_code(t), re.M):
        a = re.sub(r"[^\w\- ]", "", h.strip().lower()).replace(" ", "-")
        n = seen.get(a, 0)
        seen[a] = n + 1
        out.add(a if n == 0 else f"{a}-{n}")
    return out


if results(text) != results(base):
    bad.append("the results section differs from the base")
for f in (S / "base/resources").iterdir():
    if not (RES / f.name).exists() or (RES / f.name).read_bytes() != f.read_bytes():
        bad.append(f"resource missing or changed: {f.name}")

docs = [P / f"{N}.md", P / "pr.md", P / "issue.md", pathlib.Path("README.md")]
docs += [p for p in (P / "proposal-pr.md", P / "replies.md") if p.exists()]
for d in docs:
    t = d.read_text()
    for link in re.findall(r"\]\(([^)\s]+)\)", without_code(t)):
        if re.match(r"(https?|mailto):", link):
            continue
        path, _, frag = link.partition("#")
        target = d if not path else d.parent / path
        if not target.exists():
            bad.append(f"{d}: broken link {link}")
        elif frag and frag not in anchors(target.read_text()):
            bad.append(f"{d}: broken anchor {link}")
    if "20261028-BRCS" in t:
        bad.append(f"{d}: old filename")

if final:
    rest = text.replace(results(text), "")
    for term in ("fast profile", "flexible profile", "two profiles"):
        if term in rest.lower():
            bad.append(f"old term in the proposal: {term}")
    heads = set(re.findall(r"^#+ (.+)$", without_code(text), re.M))
    for h in ("Lifecycles", "Capabilities", "Phase 1: jobs", "Phase 1: leases and ownership",
              "Phase 1: the GitHub runner", "Phase 1: security", "Phase 1: monitoring",
              "Phases 2 and 3: outline", "Proposed driver contract changes",
              "Providers and languages", "Phase gates"):
        if h not in heads:
            bad.append(f"missing heading: {h}")
    if f"resources/{N}/sandbox-overview.svg" not in text:
        bad.append("the proposal doesn't show the visual")
    svg = RES / "sandbox-overview.svg"
    if not svg.exists():
        bad.append("sandbox-overview.svg is missing")
    else:
        v = svg.read_text()
        if subprocess.run(["xmllint", "--noout", str(svg)]).returncode:
            bad.append("the SVG is not valid XML")
        want = {"running": 14, "leased": 6, "starting": 2, "unreachable": 1, "releasing": 1}
        for state, n in want.items():
            got = len(re.findall(f'data-state="{state}"', v))
            if got != n:
                bad.append(f"SVG: {got} {state} cells, expected {n}")
        for s in ("<title", "<desc", "Not a screenshot, and not measured results."):
            if s not in v:
                bad.append(f"SVG is missing: {s}")
        if re.search(r"suspend|<script|<image|@import|(?:href|src)=[\"']https?:", v, re.I):
            bad.append("SVG has a suspended state, a script, or external content")
    for f in ("proposal-pr.md", "replies.md"):
        if not (P / f).exists():
            bad.append(f"missing draft: {f}")

print("\n".join(bad) or "OK")
sys.exit(bool(bad))
```

- [ ] **Step 3: Run `python3 $S/check.py` to see it fail**

Expected: `FileNotFoundError` for `proposal/20261029-BRCS-sandbox-building-block.md`.

- [ ] **Step 4: Put the base in place and update the filename references**

```bash
git mv proposal/20261028-BRCS-sandbox-building-block.md proposal/$N.md
cp $S/base/p.md proposal/$N.md
mkdir -p proposal/resources/$N && cp $S/base/resources/* proposal/resources/$N/
python3 - <<'EOF'
import pathlib
for f in ("README.md", "proposal/pr.md", "proposal/issue.md"):
    p = pathlib.Path(f)
    p.write_text(p.read_text().replace("20261028-BRCS", "20261029-BRCS"))
EOF
```

Leave the dated plans and designs alone. They are history.

- [ ] **Step 5: Run `python3 $S/check.py`**

Expected: `OK`.

- [ ] **Step 6: Commit**

```bash
git add proposal README.md
git commit -m "proposal: start the rewrite from the published #111 text" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 2: The overview visual

**Files:**
- Create: `proposal/resources/$N/sandbox-overview.svg`

**Interfaces:**
- Produces: the SVG. Each grid cell is one element with `data-state` set to `running`, `leased`, `starting`, `unreachable` or `releasing`. The legend must not use `data-state`. Task 5 embeds the file.

- [ ] **Step 1: Run `python3 $S/check.py --final`**

Expected: FAIL, including `sandbox-overview.svg is missing`. Headings, terms and drafts from later tasks also fail.

- [ ] **Step 2: Draw the SVG from the spec's "The visual" and "Approved sketch of the visual"**

- Use the sketch's exact numbers, order and labels. There are 24 cells in 2 rows of 12. "1 lost in the last hour" is text, not a cell.
- The `◆*` cell and the `sandbox-pool-0` card share a "VM runs here" marker. An arrow labelled "actor moved here" points to `sandbox-pool-1`.
- `sandbox-pool-2` has a dashed border and reads "No response" and "Last known: 1 live". Show no warm or filling counts for it.
- Each state has its own shape or symbol as well as a colour, and the legend explains them.
- Include the full disclaimer as visible text: "Illustrative view of the proposed monitoring data. Not a screenshot, and not measured results."
- Use a `viewBox` about 960 wide, an opaque background and system fonts. Text is at least 12 units high with at least 4.5:1 contrast. Add `role="img"`, `<title>` and `<desc>`. Use no scripts, animation or external content.
- Make the design original. Don't reuse ate.dev's palette, card styling, pill-shaped router, names or numbers.

- [ ] **Step 3: Render it and look at it**

```bash
rsvg-convert -w 960 proposal/resources/$N/sandbox-overview.svg -o $S/overview.png
rsvg-convert -w 480 proposal/resources/$N/sandbox-overview.svg -o $S/overview-small.png
```

Open both PNGs with the Read tool. Nothing may overlap or be cut off. At 960, all text is readable and the states can be told apart by shape alone. At 480, the title, states and host cards are still recognisable. Fix and render again until this holds.

- [ ] **Step 4: Run `python3 $S/check.py --final | grep -i svg`**

Expected: no output.

- [ ] **Step 5: Commit**

```bash
git add proposal/resources
git commit -m "proposal: add the illustrative sandbox overview" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 3: Overview to trade-offs

**Files:**
- Modify: `proposal/$N.md`, from the title to just before `## Implementation Details`

**Interfaces:**
- Consumes: the spec's "Core idea", "Providers, Substrate and languages" and "Evidence and gates".
- Produces: the status labels and phase names that later tasks use: "Phase 0: move the PoC", "Phase 1: GitHub runner", "Phase 2: Dagger engine", "Phase 3: suspend and resume".

- [ ] **Step 1: Rewrite the header and Overview**

- Title: `# Sandbox building block: isolated environments managed by Dapr actors`. Set `Updated: 2026-11-30`. Keep the author, flags, discussion and PoC links, and the note about paths.
- Start with the spec's two-sentence core idea, word for word. Define the four status labels, then add the use-case table with its Status column.
- Keep the base's affected areas and measured results. Say directly beside the numbers that they cover only disposable sandboxes without leases, served from the warm pool. Add a four-line phase summary.

- [ ] **Step 2: Update Background and Related items**

- Keep the actor rationale and the existing text on current options. Add the GitHub runner and Dagger engine, saying why one is disposable and the other persistent. Link Dagger's self-hosting page (`https://github.com/dagger/dagger/blob/main/docs/current_docs/self-hosting/index.mdx`) and GitHub's runner reference (`https://docs.github.com/en/actions/reference/runners/self-hosted-runners`).
- Add dapr/proposals#97, dapr/dapr#10939 and dapr/dapr-agents#939 as full links. Say that #97 would make moves rarer but is not a dependency, because it deactivates sticky actors when a host's stream disconnects.

- [ ] **Step 3: Rewrite the scope, alternatives and trade-offs**

- **Scope:** group it by phase. Out of scope: the spec's "In the proposed product" list, plus every item in the base's future-work list that no phase covers.
- **Alternatives:** keep all five. Change `kubernetes-sigs/agent-sandbox` to say that it is also the first planned components-contrib provider (*designed*). Add Agent Substrate, as in the spec, and OpenSandbox, as in the 30 October design's "Intent". Use no OpenSandbox performance figures. Say that agent-sandbox and Substrate are different projects.
- **Trade-offs:** keep those that still apply. Add the leased path's state-store calls, host forwarding, the wait for provider confirmation, and the later move of interface and test work to components-contrib.

- [ ] **Step 4: Check and commit**

Run `python3 $S/check.py`. Expected: `OK`. Link to existing headings only; later tasks add links to the new ones.

```bash
git add proposal/$N.md
git commit -m "proposal: reframe the scope around lifecycles and phases" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 4: Lifecycles, jobs, leases and the driver contract

**Files:**
- Modify: `proposal/$N.md`, from `### Design` to just before `### Feature lifecycle outline`

**Interfaces:**
- Consumes: the phase names and status labels from Task 3.
- Produces these `####` headings, spelled exactly like this: `Lifecycles`, `Capabilities`, `Phase 1: jobs`, `Phase 1: leases and ownership`, `Proposed driver contract changes`. The terms *activation token*, *generation*, *lease expiry* and *record* have the spec's meanings.

- [ ] **Step 1: Label the existing design as the PoC**

Under `### Design`, say that the sections from "User-facing shape" to "Operational requirements" describe the PoC (*built*), except where they are marked as proposed. Use *measured* only for what the results cover. Remove "fast profile" without changing the behaviour described. Keep the API, hosting, acquire paths, lost sandboxes, full hosts, driver, patches and operational requirements.

Add the PoC facts that phase 1 relies on, from the spec's "Keeping a job alive when its actor moves": halting releases the VM, background processes don't delay idle cleanup, `Reconcile` is empty after a daprd restart, every `Init` replaces the pool, and VMs are started detached. Check each one against `driver/src/` or the Dapr branch before writing it.

- [ ] **Step 2: Replace `#### Two profiles` with `#### Lifecycles` and `#### Capabilities`**

Place both after `#### Operational requirements`, before `#### Known limitations`. Cover the spec's sections of the same names, including the capability table. Say that daprd doesn't read `Features` today. Point old `#two-profiles` links to `#lifecycles`.

- [ ] **Step 3: Add `#### Phase 1: jobs` and `#### Phase 1: leases and ownership` after Capabilities**

Start each one with `**Status: designed.**`. Cover every rule in the spec's sections of the same names, including Init, Reconcile and "What survives". Keep the four job operations and "What survives" as tables. These must be explicit:
- The activation token is required. "Never runs twice" covers only retries with the same token. A caller can still create a new sandbox and start the job there.
- Only an explicit create makes a leased sandbox. Phase 1 never creates a replacement VM under the same ID, and the recorded expiry never permits one.
- The provider confirms a renewal first, then the record is updated, and then the caller gets a success.
- `lost` doesn't prove that the VM has stopped.
- *Open question:* how VMs end on time when the driver stops, how hosts are identified, and the host-to-host transport.

- [ ] **Step 4: Add a Mermaid `sequenceDiagram` of an actor move to the leases section**

Participants: Caller, Old owner, New owner, State store, VM host. Show, in order:
1. The job runs at generation 1.
2. Placement moves the actor. The old owner detaches, with a note that safety doesn't depend on this.
3. The new owner reads the record, raises the generation to 2 with a compare-and-swap, and sends `Claim` with generation 2.
4. The VM host stores 2, then confirms.
5. The caller's `JobGet` with the same activation token succeeds through the new owner.
6. A late generation 1 call from the old owner is rejected.

- [ ] **Step 5: Add `#### Proposed driver contract changes` after the leases section**

Start with `**Status: designed.**`. Include the spec's change table and its points on compatibility, `Release`, contract tests, the move to components-contrib, its cost, and `sandbox.agentsandbox` as core-only.

- [ ] **Step 6: Check and commit**

Run `python3 $S/check.py`. Expected: `OK`. Then compare the jobs, leases and contract text with the spec, rule by rule, and fix anything missing or contradictory.

```bash
git add proposal/$N.md
git commit -m "proposal: add lifecycles, jobs, leases and contract changes" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 5: Runner, security, monitoring, later phases and providers

**Files:**
- Modify: `proposal/$N.md`, from after `#### Proposed driver contract changes` to just before `### Feature lifecycle outline`

**Interfaces:**
- Consumes: Task 4's headings and terms, and Task 2's SVG.
- Produces these `####` headings, in this order, before `#### Known limitations`: `Phase 1: the GitHub runner`, `Phase 1: security`, `Phase 1: monitoring`, `Phases 2 and 3: outline`, `Providers and languages`.

- [ ] **Step 1: Write the runner and security sections, each starting with `**Status: designed.**`**

Cover everything in the spec's sections of the same names. Show the runner's steps as a numbered list. Say that the controller is a separate app outside Dapr, that the wrapper inside the VM passes the configuration to the runner in an environment variable, and that code in the VM may be able to read it. Don't include a real or realistic credential.

- [ ] **Step 2: Write the monitoring section and embed the visual**

Start with `**Status: designed.**`. Cover the spec's "What exists today" and "What phase 1 adds". Then embed the visual:

```markdown
![Illustrative overview of 24 sandboxes by state on three hosts. One actor has moved from sandbox-pool-0 to sandbox-pool-1 while its VM keeps running on sandbox-pool-0. sandbox-pool-2 is not responding.](resources/20261029-BRCS-sandbox-building-block/sandbox-overview.svg)

*Illustrative view of the proposed monitoring data. Not a screenshot, and not measured results. Inspired by the overview on [ate.dev](https://ate.dev/).*
```

Below it, explain the moved actor, why "leased" and "running" don't overlap, and that a host that doesn't answer isn't shown as empty.

- [ ] **Step 3: Write `#### Phases 2 and 3: outline`**

Start with `**Status: designed in outline only.**`. Keep the spec's open items, labelled *open question*. Say that Dagger in microsandbox is untested and that phase 2 starts with a spike. Link microsandbox's Docker guide (`https://github.com/superradcompany/microsandbox/blob/main/docs/how-to/docker/docker-in-sandbox.mdx`) and dagger/dagger#9319. Say that phase 3 depends on phase 2's persistent lifecycle.

- [ ] **Step 4: Write `#### Providers and languages`**

- Describe a core provider using the 30 October design's "What a provider supplies". Say that capabilities add requirements. Include its three ways to deliver a provider, each with its current status. Only the microsandbox driver is built; `sandbox.agentsandbox` is *designed*.
- Cover Substrate as a possible provider (untested), with its conditions and questions. Say why Rust drivers add no Rust to daprd. Where the Rust driver is hosted and released is an *open question*.
- Say that leased and persistent sandboxes need actor state, not workflow state. Don't mention "global workflow state" here.

- [ ] **Step 5: Update `#### Known limitations`**

Keep every limitation from the base that still applies to the PoC. End each with `Addressed in phase N.` or `Not addressed by these phases.`, based on the spec. If a phase only covers part of one, say which part: for example, phase 1 adds owner binding only for leased sandboxes. Add the `Init` behaviour and VMs outliving the driver, both addressed in phase 1.

- [ ] **Step 6: Check and commit**

Run `python3 $S/check.py`. Expected: `OK`. Compare the new sections with the spec, rule by rule. Then run `grep -n -i substrate proposal/$N.md` and confirm that no match asks for a PoC or suggests that someone has committed to one.

```bash
git add proposal/$N.md
git commit -m "proposal: add the runner, security, monitoring and later phases" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 6: Feature lifecycle, gates and checklist

**Files:**
- Modify: `proposal/$N.md`: `### Feature lifecycle outline`, the start of `### Acceptance Criteria`, and `## Completion Checklist`

**Interfaces:**
- Consumes: the phase names from Task 3.
- Produces: `#### Phase gates`, between `### Acceptance Criteria` and `#### Versions measured`.

- [ ] **Step 1: Update the feature lifecycle**

Describe incubation in `dapr-sandbox` once a repository exists, then moving to the runtime one phase at a time. Each move needs its gate to pass, the provider work to be in components-contrib, and maintainer approval. Keep the base's compatibility guarantees, ACL note, feature-flag note and "Before beta" list, including owner binding for unleased sandboxes. Say that they describe the PoC, and add what changes for leased components. Include no dates.

- [ ] **Step 2: Add `#### Phase gates`**

Include the spec's four-row gate table, all 10 phase 1 tests in order, and the phase dependencies. End with: "The results below cover only disposable sandboxes without leases, served from the warm pool, under the conditions stated with them. Other paths and failures are reported for comparison. They say nothing about leases, jobs, egress or persistence."

- [ ] **Step 3: Regroup the checklist by phase**

Keep every item, ticked exactly as in the base, under "Phase 0: PoC and move", "Phase 1", "Phase 2", "Phase 3", or "Before beta, and other work". There is one exception: split the unticked "Phase 2: the flexible profile" item into persistent lifecycle and settings (phase 2) and suspend and resume (phase 3). Add an unticked item for each piece of work in the spec's phase 0–3 gates and contract table, and for the provider refactor. Move the metrics item to phase 1. Put owner binding for leased sandboxes in phase 1, and for unleased ones in "Before beta".

Compare the ticked items:

```bash
diff <(sed -n '/^## Completion Checklist/,$p' $S/base/p.md | grep '^- \[x\]' | sort) \
     <(sed -n '/^## Completion Checklist/,$p' proposal/$N.md | grep '^- \[x\]' | sort) && echo SAME
```

Expected: `SAME`.

- [ ] **Step 4: Check and commit**

Run `python3 $S/check.py --final`. Expected: exactly two lines, `missing draft: proposal-pr.md` and `missing draft: replies.md`.

```bash
git add proposal/$N.md
git commit -m "proposal: add phase gates and group the checklist by phase" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 7: Issue text, PR description and replies

**Files:**
- Modify: `proposal/issue.md`, `README.md`
- Create: `proposal/proposal-pr.md`, `proposal/replies.md`

**Interfaces:**
- Consumes: the finished proposal's title, phase names, labels and headline results.

Start each draft with an italic line that says where it would go and that it hasn't been posted. Use `https://` links for anything outside this repo, because relative links won't work on GitHub. Write people's handles in backticks so that nobody is notified by accident.

- [ ] **Step 1: Rewrite `proposal/issue.md` for #110, in at most 60 lines**

Cover the problem, core idea, status, four phases and questions for maintainers, with a link to #111. Leave out the API, protocol and design details. Include only the two headline p99 results, with their scope.

- [ ] **Step 2: Write `proposal/proposal-pr.md`, the new #111 description**

- Keep `Refs #110`, the PoC links, the headline results table and every caveat from the current description. Read it with `gh pr view 111 -R dapr/proposals --json body --jq .body`. Update the list of files to include the visual.
- Add a short "What changed in this revision" section and the results' scope.
- Ask for feedback on whether Sandbox belongs in Dapr as a building block, the hosting model, the lifecycle, the driver contract, the host-to-host route, and security, including the cross-app ACL change.
- End with `🤖 Generated with [Claude Code](https://claude.com/claude-code)`.

- [ ] **Step 3: Write `proposal/replies.md`, with four replies of at most 150 words each, in first person as Xavier**

| To | Where | Must say |
|---|---|---|
| WhitWaldo | dapr/proposals#111 | Asks about the repository and permissions, gives the phase order and gates, and has the placeholder `[TIMELINE: Xavier to fill in]`. Takes into account the ping posted on 30 November |
| JeffreyJPZ | dapr/proposals#111 | Refers to the 12 November exchange. Dapr's own actors remain the main design; a Substrate provider is possible if Dapr keeps IDs, access control and idle policy. No request for a PoC |
| sicoyle | dapr/dapr-agents#939 | Thanks them, describes provider choice, says that `sandbox.agentsandbox` is designed but not built, and asks for time on a Dapr Agents call |
| nelson-parente | dapr/dapr#10939 | Rust drivers run outside daprd. The design needs actor state, not workflow state. Asks what "global workflow state" meant |

Use they/them for everyone. Don't say that the rewrite has been published.

- [ ] **Step 4: Update the `README.md` list of drafts**

List the proposal, the #110 text (`issue.md`), the #111 description (`proposal-pr.md`), the replies, the dapr/dapr PoC PR description (`pr.md`) and the microsandbox issue. Change nothing else.

- [ ] **Step 5: Check and commit**

```bash
python3 $S/check.py --final
wc -l proposal/issue.md
grep -nE '(^|[^`/A-Za-z0-9])@[A-Za-z]' proposal/issue.md proposal/proposal-pr.md proposal/replies.md
```

Expected: `OK`, at most 60 lines, and no `grep` matches.

```bash
git add proposal README.md
git commit -m "proposal: draft the issue text, PR description and replies" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 8: Final check

**Files:**
- Modify: only deliverables in which this task finds a problem

- [ ] **Step 1: Read everything against the spec**

Read the proposal from start to finish, then each draft. Go through the spec's Goals, Anti-goals and "Done when". Check that the status, phases, terms and numbers agree everywhere. Fix every problem.

- [ ] **Step 2: Check the external links**

```bash
grep -hoE 'https?://[^] )>"`]+' proposal/$N.md proposal/issue.md proposal/proposal-pr.md proposal/replies.md | sed 's/[.,;:]*$//' | sort -u |
while read -r u; do echo "$(curl -s -o /dev/null -L -m 20 -w '%{http_code}' "$u") $u"; done | grep -v '^200'
```

Expected: no output. Open any other result in another way, and fix the link if it's really broken. Report any link you couldn't confirm.

- [ ] **Step 3: Check that the Mermaid diagram renders**

Extract the diagram to `$S/move.mmd`, run `npx -y @mermaid-js/mermaid-cli -i $S/move.mmd -o $S/move.png`, and open the PNG with the Read tool. Compare it with the six steps in Task 4. If the tool can't run, report that the rendering wasn't checked.

- [ ] **Step 4: Check the final state**

```bash
python3 $S/check.py --final
git diff --check c2224dd..HEAD -- . ":(exclude)proposal/resources"
git diff --stat c2224dd..HEAD
git status --short
```

Expected: `OK`, and no whitespace errors. The only changed files are this plan and those in the Files table, and there are no uncommitted changes other than fixes from this task.

- [ ] **Step 5: Commit any fixes, then hand over**

If this task changed anything, commit it as `proposal: fixes from the final check`, with the co-author line. Run Step 4 again; `git status --short` must now be empty. Then give the user the files to review, anything that couldn't be checked, and a reminder to fill in the timeline. **Don't push or post anything.**
