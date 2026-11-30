# Rewriting the Sandbox proposal: lifecycles and capabilities

Date: 2026-11-30
Status: design, checked by a reviewer and updated with the user's answers; awaiting approval

This is the design for rewriting the proposal in dapr/proposals#111. **The deliverable is text and one
illustration.**
It builds on two earlier designs:
- [the building block](2026-10-28-dapr-sandbox-building-block-design.md): the authority on what
  the PoC does;
- [sandbox providers](2026-10-30-sandbox-providers-design.md): the authority on where providers
  live, and on `sandbox.agentsandbox`. It is designed, not built or published.

## Intent

The user wants the Sandbox building block to be a true microVM orchestrator on Dapr actors, not
only a fast path for short commands. The use case that prompted this is a CI/CD runner for
Dagger. We read "through actions" as GitHub Actions and said so; the user did not correct it.

The fast and flexible profiles don't cover that use case. A GitHub runner is disposable, like
the fast profile, but needs outbound network and long jobs. A Dagger engine needs a persistent
disk: Dagger's docs say not to run engines on ephemeral machines, because each starts with an
empty cache.

Feedback that the rewrite must answer:
- **WhitWaldo (12 Nov, #111):** given the "scope and breadth", build it as an experiment in
  `dapr-sandbox`, then port it. The user agreed to lead, asked for a timeline, and said it is
  needed internally. No repository was visible on 30 Nov.
- **JeffreyJPZ (#111, dapr/dapr-agents#939):** could it also wrap an external orchestrator such
  as Agent Substrate? Offered a PoC. On 12 Nov the user replied that they weren't sure an
  integration was needed, because Dapr has its own actor manager. Jeffrey agreed that the two are
  similar, and said it may be less useful without a concrete need.
- **sicoyle (16 Nov, dapr-agents#939):** wants flexible support for different sandbox projects.
- **v1.20 plan (dapr/dapr#10939):** under consideration. Asks about Rust drivers with a Go
  runtime, and says the proposal needs "global workflow state".

## Goals

1. Replace the two profiles with two **lifecycles** plus optional **capabilities**.
2. Specify phase 1 (the GitHub runner) closely enough for maintainers to judge its feasibility.
   Outline phases 2 and 3, and list their open questions.
3. Keep every measured result and its caveats, and say exactly what it covers.
4. Give each phase its own gate, so a later phase never holds up an earlier one.
5. Answer the feedback above.

## Non-goals

- Implementing anything: no runtime, driver, SDK or controller code.
- Changing or rescheduling the provider design of 30 October.
- New benchmarks, or performance targets for phases 1–3.
- Committing the Dapr project to dates or to v1.20.
- **In the proposed product:**
  - a CI scheduler, GitHub webhooks or runner registration;
  - management of Dagger's cache;
  - multi-cluster;
  - live migration of VMs between hosts;
  - surviving the loss of a VM's host in phase 1.

## Anti-goals

- **Anything planned that reads as built.** Each feature is labelled *measured*, *built, not
  measured*, *designed* or *open question*.
- **A slower disposable path.** A component with no leases and a disposable lifecycle must do no
  state-store read or write per sandbox.
- **Dapr as a thin front for another orchestrator.** Dapr keeps sandbox IDs, access control and
  idle policy for every provider.
- **A specific VMM or product in the API or driver contract.** That includes Dagger and GitHub.
- **Changed behaviour for user-defined actors.**
- **Implying that a lease, or actor placement, is a safe disk lock.**

## Constraints

- Start from the proposal at the head of #111, because the copy in `proposal/` may be older.
- Follow the section order of `templates/proposal.md` in dapr/proposals.
- Numbers come only from `results/`. Third-party figures are attributed and linked, and never
  shown as a like-for-like comparison.
- Write the drafts in `proposal/`. Nothing is pushed, posted or edited on GitHub without the
  user's explicit go-ahead.

## Approaches

### Scope of the rewrite

| Option | Trade-off |
|---|---|
| A. Add Dagger as future work and Substrate as an alternative | Quick, but the design still can't run Dagger |
| **B. A small core plus optional capabilities, proven in phases** | Supports the vision in stages, but needs new lifecycle and contract design |
| C. A full microVM API (VMs, disks, networks) | The most flexible, but mostly unproven, overlaps Substrate most, and adds to the scope concern |

**The user picked B, with the runner first.** Sandbox stays as the API name.

### Keeping a job alive when its actor moves (my call)

This is one part of B. In the PoC, the actor and its VM end together:
- `HaltAll` and `HaltNonHosted` release the VM (`pkg/actors/targets/sandbox/factory.go`);
- only a call in progress delays idle cleanup, so a background process does not;
- a moved call is cancelled after the drain timeout, so a long job can't be one `Exec` call;
- `Reconcile` sends only the instances of active actors. After a daprd restart that list is
  empty, and the driver may release every VM past its 60 s grace period;
- in the Rust driver, every `Init` replaces the component's pool and destroys the old VMs, even
  when the configuration is unchanged.

| Option | Trade-off |
|---|---|
| 1. Rely on sticky actors (dapr/proposals#97) | Reduces moves, but #97 is an open proposal and deactivates sticky actors when a host's stream disconnects. Not enough alone. |
| 2. Save the VM and restore it on the new host | Open connections break, including the runner's connection to GitHub. Needs phase 3. |
| **3. Let a leased VM outlive its actor, and record where it runs** | Needs a record, fencing and host forwarding. Only components that enable leases pay for them. |

**Option 3.** The proposal cites #97 as related work that would make moves rarer, not as a
dependency.

## The design the proposal describes

### Core idea

> Dapr gives each isolated environment a stable ID and manages its lifecycle through actors.
> Providers supply the isolation.

MicroVMs are the main use, but the contract doesn't require one.

| Use case | Lifecycle | Capabilities | Status |
|---|---|---|---|
| Functions, short agent tasks | Disposable | None | Measured (warm pool) |
| GitHub runner | Disposable | Egress, jobs, leases | Designed, phase 1 |
| Dagger engine | Persistent | Egress, jobs, disk, endpoint | Outlined, phase 2 |
| Notebooks, long-lived agents | Persistent | Per-sandbox settings; disk (phase 2) or suspend (phase 3); egress if needed | Outlined, phases 2 and 3 |

The GitHub runner can already use a separately hosted Dagger engine in phase 1. Hosting the
engine in a sandbox is phase 2.

### Lifecycles

- **Disposable.** Without a lease, the VM is discarded on delete or when idle, and is lost when
  the actor moves, as in the PoC. With a lease, it is discarded on delete or when the lease ends.
  The idle timeout doesn't apply to it.
- **Persistent.** The sandbox exists until an explicit delete. Deactivating its actor never
  deletes it. Its compute may stop and start; what survives depends on its capabilities.

### Capabilities

The component's metadata declares what it needs. The provider reports what it supports through
`Features`. That RPC exists in the contract, but daprd's sandbox code doesn't read it today, so
this is new work. daprd refuses to load a component whose needs are not met, and the error names
each missing capability. A provider that reports nothing supports only the core.

| Capability | Adds | Phase |
|---|---|---|
| `egress` | Outbound network, denied unless allowed by rule | 1 |
| `jobs` | Background processes with status, output and cancel | 1 |
| `leases` | A disposable VM that outlives its actor for a limited time | 1 |
| `disk` | A disk that outlives the VM and has one writer at a time | 2 |
| `endpoint` | A private, authenticated address for a port in the sandbox | 2 |
| `suspend` | Saving and resuming memory and disk | 3 |

Phase 2 delivers the basic persistent lifecycle: explicit create and delete, plus per-sandbox
settings (image, resources). Phase 1 uses only the component's settings.

### Phase 1: jobs

A job is a process that the provider starts inside the VM, and it isn't tied to one call.

| Operation | Behaviour |
|---|---|
| Start | Takes a caller-chosen `jobId` and a command spec. Returns at once. It never creates a sandbox or changes its lease. The same `jobId` and spec return the same job; a different spec is a conflict. |
| Get | Returns running, exited (with its code) or cancelled. |
| Read output | Takes a byte offset and returns a bounded chunk and the next offset. The provider keeps a bounded buffer, and the response says if older output was dropped. |
| Cancel | Idempotent. Kills the process tree. |

- **One job per sandbox** in phase 1, and only while it is leased. `Exec` still works during
  the job.
- **The activation token is required** on every job, lease and `Exec` call to a leased sandbox,
  and on its delete.
- **Safe retries.** While the VM is alive, the provider recognises a repeated `jobId`. Once it is
  gone, the old token gets 410, because any new sandbox has a different token. Together, these
  stop a retried Start from running a job twice. The guarantee covers retries with the same
  token. It can't stop a caller from creating a new sandbox and starting the job there.
- **Spec comparison.** The provider compares a keyed hash, so neither the spec nor its secrets
  are stored in the actor state.
- **When the job ends,** the VM stays until delete or lease expiry, so the caller can collect
  the result. The caller is expected to delete it.

### Phase 1: leases and ownership

Three values that the proposal must keep distinct:
- **Activation token:** identifies the VM. It stays the same when the actor moves but the VM
  survives, so `expectedActivation` keeps working. A new VM gets a new token.
- **Generation:** identifies the actor owner. It goes up each time a new owner takes over.
- **Lease expiry:** how long the VM may live without renewal.

**The record.** Only leased and persistent sandboxes have one, in the host app's actor state
store. A component that enables neither never reads or writes one. It holds:
- the sandbox ID, activation token and generation;
- the creator's app ID and namespace;
- the instance ID and host locator;
- the lease expiry;
- a state: `acquiring`, `active`, `releasing` or `lost`.

Updates compare and swap on the record's ETag, and it never holds job specs, output or
credentials. A store without ETag support can't be used with leases.

**Creating a leased sandbox.** Only an explicit create, with a lease duration, can do this.
`Exec` and job calls never create one. Every sandbox on a component with `leases` enabled is
leased, so use a separate component when the lowest latency matters.
1. Write an `acquiring` record, only if none exists, with a new activation token, generation 1
   and the intended host.
2. Call `Acquire` with those values and the lease duration.
3. Write the instance ID, locator and expiry, and set the state to `active`.
4. Only then return the token. No job can start before this.

- **Retried create.** While the sandbox is active, the same creator gets the existing sandbox
  and its token back.
- **Failed create.** A new owner that finds an `acquiring` record marks it `lost` with a
  compare-and-swap. The caller then creates a sandbox with a new ID. If the old owner is still
  running, its write fails and it releases its VM. Any other leftover VM ends at its deadline.
- **IDs are not reused.** Phase 1 never creates a replacement VM under the same ID. Deleted,
  expired and lost sandboxes leave a record that returns 410 for a configurable time, at least
  `maxSandboxLifetime`. After that the ID could be created again, but the old token still fails.

**When an actor moves**
1. The old owner sees a lease and detaches without releasing the VM. It can't always be told
   (for example during a partition), so safety must not depend on this step.
2. The new owner reads the record, raises the generation with a compare-and-swap, and claims
   the instance on its host with the new generation.
3. The host stores the highest generation it has seen, before it replies. It rejects every
   state-changing call and job read from an older one.
4. The new owner accepts calls once the host confirms the claim.

**Reaching the VM** depends on where the provider runs it:
- **Host-bound** (microsandbox): the VM lives beside one daprd. The new owner forwards provider
  calls to that daprd over an internal, mTLS-authenticated route. It is limited to the same host
  app and namespace, and is not reachable through the public API. The locator includes an ID
  that is unique to the host pod, so a reused address can't be mistaken for the old host.
- **Cluster-reachable:** any owner can call the VM through its own provider. Generation checks
  still apply, and must be enforced on the provider's side, not only in one daprd's memory.

**Renewal and expiry**
- The caller renews through the actor, up to the component's `maxLeaseDuration`. This limits
  each extension, not the total job time. A separate `maxSandboxLifetime` limits the total.
- The provider confirms the new deadline first, then the record is updated, and only then does
  the caller get a success. A failed or late renewal can't shorten an existing deadline or
  extend it past `maxSandboxLifetime`, which the provider receives in `Acquire` and enforces.
- The provider measures the deadline on its own clock and enforces it even when daprd is down.
  It may kill the VM late, by a documented margin, but never early.
- **Safety never depends on comparing clocks.** The recorded expiry is used for reporting and
  cleanup. It never permits a replacement, so delayed messages and clock skew can't cause one.
- **A stopped driver.** The PoC starts VMs detached, so they may outlive the driver, and nothing
  enforces their deadlines until it restarts. Phase 1 needs either VMs that end with the driver
  or a separate watchdog. Which one is an open question; the gate tests the result.
- Expiry kills the VM and any running job, and calls that use the old token get 410
  `ERR_SANDBOX_LOST`.
- **`lost` means that Dapr can no longer use the sandbox.** It doesn't prove that the VM has
  stopped, and the API says whether that was confirmed.

**Init**
- When the configuration is unchanged, `Init` reattaches to the existing pool and leased VMs.
- When it has changed, new sandboxes use the new configuration. Leased VMs keep the old one
  until they end, and count towards `maxSandboxesPerHost`.

**Reconcile**
- It covers only instances on the calling host.
- It never releases an instance with an unexpired lease, even if the caller doesn't list it.
  After a daprd restart, leased VMs survive until they are claimed again.
- It never deletes a persistent sandbox. Those end only through an explicit delete.
- Removing a component stops new sandboxes but honours existing leases. Forced cleanup is a
  separate, explicit operation. An empty list never means "delete everything".

**What survives**

| Event | Leased sandbox |
|---|---|
| A host pod joins, or a pod other than the VM's host leaves | Survives |
| The actor's placement stream drops | Survives; calls may fail until it recovers |
| daprd restarts while the driver and its VMs keep running | Must survive. Calls that need this host fail until it returns |
| Planned removal of the VM's host | The host takes no new sandboxes and waits up to a drain limit. Jobs that outlast the limit fail |
| The driver stops or restarts | Lost. VMs must end with the driver or at their deadline. The PoC driver deletes leftover VMs when it starts |
| The VM's host crashes | Lost. The job isn't retried, and the sandbox is reported lost when that is confirmed or the lease expires |
| The state store is down | The VM runs until its deadline, but renewals and takeovers fail |

A network partition isn't proof that a host crashed. Until the recorded expiry plus the margin
passes, the owner reports the sandbox as *unreachable*, not *lost*. Whether a pod that keeps its
identity across a daprd container restart can serve as the host ID is for phase 1 to prove.

### Phase 1: the GitHub runner

A separate controller app, outside Dapr, handles GitHub:
1. It receives a queued job and asks GitHub for a one-job runner configuration.
2. It creates a leased sandbox and starts the runner as a job. It passes the configuration on
   stdin, never in Dapr's job arguments or environment, the record or logs. The official runner
   takes it from an argument or an environment variable, so a small wrapper inside the VM reads
   stdin and sets the variable for the runner. The runner then writes it to disk. Code in the VM
   may be able to read it, and the proposal says so.
3. It renews the lease and polls the job. If the sandbox is lost, it reports the failure. It
   does not retry the workflow, because steps may already have had side effects.
4. It collects the result and deletes the sandbox.

The example targets jobs that need no container engine inside the VM. `DAGGER_ENGINE` can point
to an existing engine, if the egress rules allow it.

### Phase 1: security

Today, any authenticated app in the namespace can run commands in, or delete, any sandbox of a
host app. That isn't acceptable for CI credentials, so these requirements gate phase 1:
- **Owner binding.** A leased sandbox belongs to the app ID and namespace that created it,
  taken from the verified mTLS identity and never from a request field. Only that app can use,
  renew or delete it. Sharing is future work.
- **mTLS.** It is required for leases and jobs. Without it, daprd refuses to load the component.
  A development-only opt-out must be explicit, log a warning and be refused on Kubernetes.
- **Egress.** Denied by default, with allow rules for destination and port. Enforcement is
  outside the guest. Metadata addresses, the host, cluster services and other sandboxes stay
  blocked unless a rule allows them. The rules also cover DNS, and a name that resolves to a
  blocked address must not bypass them.
- **Secrets.** They are kept out of Dapr's state, logs and traces. Code in the VM can still read
  a secret given to it, so the proposal must not claim otherwise. Templates and warm VMs contain
  no job secrets.
- **Reviews.** The existing ACL change and the new host-to-host route both need a security
  review. The privileged driver container stays a stated limitation.

Unleased sandboxes keep the PoC's access model during alpha. Owner binding for them is still
required before beta.

### Monitoring, and the overview visual

The user wants a visual like the one on https://ate.dev/, to show that sandboxes are easy to
monitor with Dapr.

**What exists today**
- Dapr's metadata API reports the number of active actors per type on each daprd. That includes
  sandbox types, but an active actor may not have a VM yet.
- Each `Exec` response includes its own timing.
- The generic component metrics cover loading the component.
- **Missing:** metrics for sandboxes themselves, and a way to list them. The Rust driver counts
  warm, live and filling VMs, but only for its logs and tests. The old Dapr dashboard
  (dapr/dashboard) is archived.

So the visual shows a *designed* view, and the proposal must not say that it works today.

**What phase 1 adds**
- **Metrics,** per host and component: sandboxes by state, warm, live and filling VMs, capacity,
  acquire path and latency, `Exec` latency, jobs by result, lease renewals and expiries, owner
  takeovers, and lost sandboxes. Sandbox IDs are never metric labels, because there can be too
  many.
- **Provider counts.** An optional stats RPC supplies the warm, filling and capacity figures.
  Without it, they show as unknown, never as zero.
- **A paginated list** for the grid, with ID, component, state, host, age and lease time left. It
  never includes commands, output, activation tokens or secrets.
  - Unleased sandboxes come from each host's memory, with no state-store calls. Leased ones are
    reconciled with their records.
  - The result says when it was collected and which hosts didn't answer. A missing host is never
    shown as having no sandboxes.
  - An app sees only the sandboxes it created. Seeing them all needs a separate operator
    permission. Unleased sandboxes don't record a creator today, so only operators can list
    them in phase 1.
- **A Grafana dashboard** for the metrics, next to Dapr's existing ones. The proposal doesn't
  promise a new web UI. The list API supports per-sandbox views like the one in the visual.

**The visual**
- **File:** `sandbox-overview.svg`, in the proposal's resources folder. It is static, readable on
  GitHub's light and dark themes, and has alt text.
- **Caption:** "Illustrative view of the proposed monitoring data. Not a screenshot, and not
  measured results."
- **An original design.** It uses the idea of a grid above host cards, but not ate.dev's artwork,
  layout details, colours, names or numbers. The proposal links to ate.dev as the inspiration.
- **Contents** (the user approved the sketch at the end of this document): a grid of
  sandboxes by state, then Dapr actor placement and routing, then host cards. Colour is never the only sign of a state. The numbers are made up, and must add up.
- **Dapr's model, not Substrate's.** One host runs many VMs and keeps its own warm pool. Each
  card shows live, warm and filling VMs against its sandbox capacity (which excludes warm VMs).
- **Phase 1 states only:** starting, running, leased, unreachable and releasing. "Leased" means
  running with an active lease, so each sandbox is counted once. Recently lost sandboxes are
  counted separately. Suspended sandboxes are phase 3, so they don't appear.
- **One sandbox whose actor has moved** while its VM stays on the original host, to show the main
  idea of phase 1.

### Phases 2 and 3: outline only

**Phase 2, the Dagger engine**
- **Identity.** A stable sandbox ID per engine. The caller decides which checks use which engine.
- **Disk.** The storage layer or provider must stop an old VM from writing before a new one
  attaches the disk. A generation stored in Dapr can't do that alone. If fencing can't be
  confirmed, the disk isn't attached elsewhere.
- **Endpoint.** The caller gets a private address and connects directly; traffic doesn't pass
  through actor calls. All connections in one Dagger session must reach the same engine. The
  endpoint needs authentication, for example Dagger's mutual TLS, because its plain `tcp://`
  address has none.
- **Idle policy.** Actor calls don't show that an endpoint is in use. The engine stays up until
  it is stopped explicitly, unless a provider can report activity reliably.
- **Feasibility.** The first step is a spike, because Dagger in microsandbox is untested. Dagger
  needs a privileged container. Microsandbox documents Docker in a sandbox on an ext4 disk.
  Dagger on Kata failed because of its virtio-fs storage (dagger/dagger#9319); a memory-backed
  volume worked around it.
- **Open:** disk types and placement, restart after a host crash, endpoint credentials and
  rotation, and upgrades.

**Phase 3, suspend and resume**
- It replaces the flexible profile's save and restore. Suspending keeps the sandbox ID and
  creates a new activation token on resume, unless the provider proves continuity.
- The existing caveats stay: open connections don't survive, and a restore on a different CPU
  type may fail. Falling back to a disk-only restore must be explicit, because it loses memory.
- **Open:** where snapshots are stored, encryption, retention, and atomic switch-over.

### Driver contract

The proposal shows these as proposed changes, not as the PoC's contract. Alpha allows breaking
changes. The message and RPC changes are additive, and the stricter `Init` and `Reconcile`
rules apply only to providers that support leases or persistence. Other providers keep working
unchanged.

| Change | Phase |
|---|---|
| Capability names returned by `Features` | 1 |
| `Acquire` gains a generation, lease duration and maximum lifetime | 1 |
| `Init` reattaches to existing VMs when the configuration is unchanged | 1 |
| `Claim` (take over with a newer generation) and `RenewLease` | 1 |
| `JobStart`, `JobGet`, `JobReadOutput`, `JobCancel` | 1 |
| A generation on every call to a leased sandbox, including `Release` | 1 |
| `Reconcile` protects leased and persistent instances | 1 |
| An optional stats RPC for pool counts and capacity | 1 |
| Per-sandbox settings, disk attach and detach, endpoint lookup, and an explicit persistent delete | 2 |
| `Suspend` and `Resume` | 3 |

- `Release` keeps its meaning: discard a disposable VM. Detaching from a leased VM makes no
  driver call. Persistent delete is separate, so `Release` can't destroy data.
- **Phase 1 doesn't wait for the provider refactor.** It is built in `dapr-sandbox`, on the PoC's
  gRPC contract plus the additions above, with contract tests for each capability. A provider
  must pass a capability's tests before its docs claim support.
- **The 30 October decisions still stand.** That refactor doesn't change the gRPC contract, and
  can be done in parallel. Before any phase moves into the runtime, the Go interface, the
  in-process providers and the conformance suite must be in components-contrib. The phase's
  interface additions and contract tests move there too. Pluggable drivers stay outside daprd.
- **The cost,** which the proposal states: some interface and test work is moved later, and phase
  1 is first proven with a single microVM driver.
- **`sandbox.agentsandbox` starts as core-only.** Its owner reference deletes a claim along with
  its host pod, which is right for unleased sandboxes. Leases on it need their own design.

### Providers, Substrate and languages

- **Providers.** Keep the decisions of 30 October: `type: sandbox.<provider>`, the Go interface
  in components-contrib, and pluggable drivers for those that need the host's hypervisor.
  `sandbox.agentsandbox` is the first contributed provider, and is *designed*, not built.
- **agent-sandbox and Agent Substrate are different projects.** The proposal says so explicitly.
- **Agent Substrate** is both an alternative and a possible provider.
  - **As an alternative:** choose it when you want its Kubernetes control plane directly. It
    doesn't give you Dapr's API, identities or self-hosted mode.
  - **As a provider (untested):** Dapr would keep the sandbox ID, access control and idle policy.
    Substrate would keep the physical placement and snapshots, and Dapr would store a reference.
  - **Questions any such provider must answer:** running commands, since its
    control API has no exec call; mapping release and delete without losing state; enforcing generations; and two idle policies. If
    Dapr couldn't keep its role, this would be a separate integration, not a provider.
  - The proposal says that a Substrate provider is possible if Dapr keeps that role. It doesn't
    ask for a PoC, plan one, or say that anyone has committed to one. No phase depends on it.
- **Languages.** Pluggable providers run outside daprd over gRPC, so the Rust driver adds no
  Rust to the runtime. Where the Rust driver is hosted and released is an open question.
- **Workflow state.** This design needs *actor* state for leased and persistent sandboxes. It
  doesn't use workflow state. The proposal doesn't guess what "global workflow state" meant;
  that is a question for Nelson.

### Evidence and gates

The existing results cover **disposable sandboxes without leases, served from the warm pool**,
with the conditions and failures already reported. They say nothing about leases, jobs, egress
or persistence. The gates run in `dapr-sandbox`, once a repository exists.

| Phase | Gate |
|---|---|
| **0. Move the PoC** | It builds and its tests pass in the new repository. The bare-metal benchmark still passes the proposal's existing gate. The security review of the ACL change is finished |
| **1. GitHub runner** | All of the tests below |
| **2. Dagger engine** | Dagger runs in the VM. Its cache survives a VM restart. A fault test shows that two VMs can't write to one disk. Endpoint authentication passes a security review |
| **3. Suspend and resume** | A sandbox resumes under the same ID with the state it promises, and a failed resume never silently starts empty |

**Phase 1 tests**, on multi-node Kubernetes with the microsandbox driver:
1. A real GitHub job longer than the idle timeout completes, and its VM is removed.
2. The same holds when the actor is moved during the job. The test confirms that the owner
   changed, and that the VM, activation token and process did not.
3. Retrying a start, including during the move, never runs the job twice. After the sandbox is
   lost, expired or deleted, and after its record is removed, a retry with the old token gets
   410 and creates nothing.
4. An old owner is cut off and then returns. The VM's host rejects its calls.
5. daprd restarts while the driver keeps running. The VM survives `Init` and `Reconcile` and can
   be claimed again. A changed configuration doesn't end it either.
6. The VM ends by its deadline, within the stated margin, with daprd stopped and separately with
   the driver killed or frozen. Delayed renewals can't extend it past its maximum lifetime.
7. The VM's host is killed. The job is reported as failed, isn't run again, and its record
   becomes `lost`. Failing daprd at each step of create starts no job and leaves no VM past its
   deadline.
8. Another app in the namespace can't use, renew or delete the sandbox. Blocked egress stays
   blocked, including through DNS.
9. A component without leases makes no state-store calls per sandbox, and the existing
   benchmark gate still passes, with the metrics enabled.
10. The metrics and the list match the real sandboxes through a create, an actor move, an expiry
    and a host failure. Hosts that don't answer are reported, and an app can't list another
    app's sandboxes.

Each phase can be proposed for the runtime once its gate passes, the provider work above is in
components-contrib, and maintainers approve it. The provider refactor keeps its own gates.
Phase 1 depends on phase 0. Phase 2 builds on phase 1's ownership rules, and phase 3 on phase 2's persistent lifecycle.

**Timeline.** The proposal gives the order and gates, not dates. The user owns the draft timeline
for Whit, because it depends on the repository, the people available and their internal need.

## Deliverables

1. **`proposal/20261029-BRCS-sandbox-building-block.md`:** the rewritten proposal, with the same
   filename as in #111. Remove the older `20261028` copy and fix references to it. Copy
   the benchmark resources from #111 unchanged, so that its links also work here. Add `sandbox-overview.svg` under
   `proposal/resources/20261029-BRCS-sandbox-building-block/`, and link it relative to the
   proposal, as #111 does for its charts. It follows the template:

   | Section | Change |
   |---|---|
   | Overview | The core idea, the status labels, and a summary of the phases |
   | Background | The use cases. Keep the actor rationale |
   | Related items | Add #97, dapr/dapr#10939 and dapr/dapr-agents#939 |
   | Expectations and alternatives | Scope per phase. Add agent-sandbox as a provider, OpenSandbox (per the 30 October design) and Substrate. Keep the others |
   | Design | Replace "Two profiles" with lifecycles and capabilities. Keep the PoC's hosting, API, acquire paths and driver details, labelled as the PoC. Add phase 1, including monitoring and the visual, then the outline of phases 2 and 3 |
   | Known limitations | Keep all that still apply, and name the phase that addresses each one |
   | Feature lifecycle | Incubate in `dapr-sandbox`, then move to the runtime phase by phase |
   | Acceptance criteria | Keep the existing gate, results and findings. Add the gates above |
   | Completion checklist | Group by phase. Tick only finished work |

2. **`proposal/issue.md`:** a short summary for #110. It covers the problem, the core idea, the
   status, the phases and a link to #111, with no second copy of the design.
3. **`proposal/proposal-pr.md`:** the new #111 description. `proposal/pr.md` describes the
   dapr/dapr PoC PR, so only update its reference to the old filename. Keep the headline
   results and caveats, and ask for feedback on the lifecycle, the contract, the host-to-host
   route and security.
4. **`proposal/replies.md`:** unposted drafts:
   - to Whit, on the repository, permissions and phases, with a placeholder for the timeline;
   - to Jeffrey, saying that a Substrate provider is possible and under which conditions. It
     stays consistent with the 12 November reply and doesn't ask for a PoC;
   - to sicoyle on #939, asking for time on a Dapr Agents call;
   - to Nelson on #10939, on Rust and what "global workflow state" means.

**Done when:**
- every goal above is met, and the text breaks none of the anti-goals;
- no number differs from the source results, and no result is applied beyond what it covers;
- every link resolves. Only the dated plans and designs, which are history, still mention the old
  filename;
- the proposal, issue and PR description agree on status, phases and terms;
- `git diff` shows changes only in the deliverables and references to them.

## Decided by the user

- Add a visual inspired by ate.dev, to show how sandboxes can be monitored with Dapr.
- Option B, with the runner first (2026-11-30).
- The vision is a microVM orchestrator on Dapr actors, with Dagger CI as a use case.
- The overview sketch, and phase 1 monitoring: metrics, a list API and a Grafana dashboard
  (2026-11-30).
- Phase 1 doesn't wait for the provider refactor. Providers move to components-contrib before
  the runtime port (2026-11-30).
- A Substrate provider is possible, but the proposal doesn't ask for a PoC (2026-11-30).
- They are willing to lead the work in `dapr-sandbox`.
- Decisions in the two earlier designs still stand, except that option B replaces the fast and
  flexible profiles with lifecycles and capabilities.

## Calls I made (the user can overrule)

- Leased VMs outlive their actor, with a record, generation checks and host forwarding. We don't
  depend on sticky actors.
- Leases are set per component and need an explicit create, so the unleased path stays free of
  state-store calls.
- Leased IDs never get a replacement VM in phase 1, and calls need the activation token. This
  avoids relying on clocks for safety.
- Phase 2 adds the basic persistent lifecycle and per-sandbox settings, so phase 3 depends on it.
- The ban on runner configuration in arguments and environment variables covers Dapr and the
  host, not the wrapper inside the VM.
- Phase 1 allows one job per sandbox, and never retries a lost job.
- Phase 1 requires mTLS and binds each leased sandbox to the app that created it.
- A driver restart or host crash loses the VM in phase 1.
- `sandbox.agentsandbox` starts without leases.
- The phase 1 runner has no container engine, and can use an external Dagger engine.
- Phases 2 and 3 are only outlined, to keep the proposal's scope reviewable.
- The proposal contains no dates.

## Left to the builder

- Wording, diagrams and examples. Include a sequence diagram of an actor move.
- Exact API routes, protobuf fields, metadata keys, error names and default limits. Follow the
  existing alpha API's conventions, and label all of them as proposed.
- The transport for the host-to-host route and the form of the host ID. Describe what each must
  guarantee, and leave the mechanism as a phase 1 question.
- The egress rule syntax and how it is enforced.
- How to shorten existing sections without dropping results, caveats or limitations.

## Approved sketch of the visual

A layout guide, with made-up numbers. The final SVG keeps its content and meaning.

```
SANDBOXES   24 total: 14 running · 6 leased · 2 starting · 1 unreachable · 1 releasing
            1 lost in the last hour

  ■ ■ ■ ◆ ■ ■ ◆ ■ ○ ■ ■ ◆        ■ running      ◆ leased
  ■ ◆ ■ ■ ○ ■ ◆* ■ ? ■ ◆ ×       ○ starting     ? unreachable
                                 × releasing
────────── Dapr actors: placement and routing ──────────

 sandbox-pool-0       sandbox-pool-1       sandbox-pool-2
 11/32 live           12/32 live           No response
 8 warm · 0 filling   6 warm · 2 filling   Last known: 1 live
 ◆* VM runs here  ◄── actor moved here

Illustrative view of the proposed monitoring data.
Not a screenshot, and not measured results.
```
