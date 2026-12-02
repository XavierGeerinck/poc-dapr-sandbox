*Draft of the new description for dapr/proposals#111, which is already open. Not posted. Proposed title: "Sandbox building block: isolated environments managed by Dapr actors". The file list and the links to the proposal match the new text only after the #111 branch is updated. Push the driver fix to the public PoC before updating the #111 branch or description.*

Refs #110

This PR adds a proposal for an alpha **Sandbox** building block. Dapr gives each isolated environment a stable ID and manages its lifecycle through actors. Providers supply the isolation. MicroVMs are the main use, but the contract doesn't require one.

In the proof of concept (PoC), a sandbox ID is an internal Dapr actor hosted by daprd, the way workflow actors are. Its VM comes from a pluggable `sandbox` component (driver) behind a gRPC contract that does not depend on any one VMM. The first exec or session start for an unknown ID gets a VM from a warm pool, restores one from a template snapshot, or boots one.

**What's in this PR** (13 files)
- `20261029-BRCS-sandbox-building-block.md`: the proposal, following `templates/proposal.md`.
- `resources/20261029-BRCS-sandbox-building-block/`:
  - the benchmark's report and rate-sweep chart for each of the four result sets (8 files);
  - `sandbox-management-plane.svg` and `sandbox-management-plane-dark.svg`, a sketch of how Dapr manages sandboxes, for GitHub's light and dark themes. It marks which parts are built in the PoC and which are only designed.
  - `sandbox-overview.svg` and `sandbox-overview-dark.svg`, an illustration of the proposed monitoring data, for GitHub's light and dark themes. It isn't a screenshot, and its numbers are made up.

**What changed in this revision**

The new features are only designed. The only new work that is built is the bug fix below.
- Two lifecycles (disposable and persistent) and optional capabilities replace the two profiles.
- There are four phases, each with its own [gate](https://github.com/XavierGeerinck/dapr-proposals/blob/sandbox-building-block/20261029-BRCS-sandbox-building-block.md#phase-gates):
  - Phase 0: move the PoC.
  - Phase 1: GitHub runner.
  - Phase 2: Dagger engine.
  - Phase 3: suspend and resume.
- Phase 1 is described in detail: leases, jobs, outbound network, security, monitoring and a GitHub runner example. Phases 2 and 3 are outlines.
- It adds proposed driver contract changes, a plan for providers, and the fixed bug below.
- The benchmark results haven't changed.

**Status**
- **Built:** the PoC, which has only disposable sandboxes without leases. The proposal says which parts are measured and which aren't.
- **Not built:** leases, jobs, egress (outbound network rules), the runner, the phase 1 security requirements and monitoring, and all of phases 2 and 3.
- **Gates:** none of the phase gates has been run. The PoC's benchmark results don't count as passing phase 0's gate, which has to be run in the PoC's repository in `dapr-sandbox`, once it's ready.

**Proof of concept**
- [XavierGeerinck/poc-dapr-sandbox](https://github.com/XavierGeerinck/poc-dapr-sandbox):
  - a microVM driver in Rust, on microsandbox;
  - the benchmark;
  - a self-hosted demo and kind deploy scripts (macOS through Lima, or natively on Linux with KVM);
  - raw results.
- [The Dapr branch `feat/sandbox-building-block`](https://github.com/XavierGeerinck/dapr/tree/feat/sandbox-building-block): 27 commits on `v1.19.0`. The results were measured on the first 15. The other 12 change error paths, not the measured fast path, and weren't re-measured.

**Fixed bug in the PoC: instance IDs could repeat after a driver restart**

This broke isolation between sandboxes of the same component: the driver accepted one sandbox's calls on another's instance. The microVM driver now adds a random part to its VM names and session IDs (**built, not measured**). The fix must pass phase 0's ID tests before others use the PoC.
- **Tested,** with the driver's in-memory backend. One test restarts the real driver process, after SIGTERM and after SIGKILL. In both runs, the unfixed driver gives new sandbox B the same ID as old sandbox A. In-memory VMs end with the process, so neither run has leftover VMs. The SIGKILL run doesn't show what happens when real VMs outlive the driver. With the fix, the IDs differ, an `Exec` with A's old ID isn't found, and a `Release` with it leaves B's instance alone. Other tests recreate parts of the driver in one process. On the unfixed driver, A's old ID ran an `Exec` on B's instance, and a `Release` with it removed that instance. They pass with the fix. Four of the driver's 11 live tests passed on real microVMs on macOS (arm64) with the new IDs. The other seven weren't run. None of the 11 restarts the driver process.
- **Not tested:** a driver restart with daprd or with real VMs, or stale session calls after one. The benchmark wasn't rerun with the fix. From reading the code, with the unfixed driver, a stale call or cleanup from A's actor could also reach B's VM in daprd. `expectedActivation` wouldn't catch this, because A's token still matches its actor.

[Known limitations](https://github.com/XavierGeerinck/dapr-proposals/blob/sandbox-building-block/20261029-BRCS-sandbox-building-block.md#known-limitations) has the details, and the PoC's other limitations.

**Headline result: kind on a bare-metal Linux host with KVM**

**Scope.** These results cover only disposable sandboxes without leases, served from the warm pool. They say nothing about leases, jobs, egress or persistence.

The benchmark measures a new sandbox ID's first command (`echo ok`), from the caller's sidecar receiving the request to it sending the response. Every call crosses pods. With a warm pool, the p99 was:

| Load | p99 | Requests |
|---|---|---|
| One after another | 16.44 ms | the 482 of 500 served from the pool; the other 18 were served by a restore |
| 20 new sandboxes/s per host pod (40/s in total) | 11.36 ms | 3600, all from the pool, 0 errors |

Caveats:
- One after another, the p99 over all 500 requests, including the restores, was 103.9 ms.
- The same deployment on kind inside a VM on macOS (nested virtualization) fails the benchmark gate. The proposal shows that result and explains why.
- Above about 20 new sandboxes/s per pod, warm-pool refill becomes the limit, not Dapr. The next rate tested was 40/s per pod, where 19.7% of requests fell back to a restore.

**Feedback wanted**
- Whether Sandbox belongs in Dapr as a building block.
- The hosting model: internal actors in the host app's daprd.
- The lifecycle: disposable and persistent sandboxes, and leases that would let a VM outlive its actor.
- The driver contract, including the proposed changes.
- The proposed host-to-host route for reaching a VM after its actor moves. It needs a security review.
- Security, including the cross-app access (ACL) change for sandbox actors under mTLS, which needs a security review.

Draft: I'll keep refining the text from review feedback.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
