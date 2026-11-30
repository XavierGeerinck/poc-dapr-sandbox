*Draft of the new text for dapr/proposals#110, which is already open. Not posted. Proposed title: "Sandbox building block: isolated environments managed by Dapr actors". The links to the proposal show the new text only after the #111 branch is updated.*

The full proposal is in [#111](https://github.com/dapr/proposals/pull/111).

## The problem

AI agents, functions and notebooks run untrusted code, and need one isolated environment per session. It must start fast, behave the same on a laptop and on Kubernetes, and not need a separate orchestration system. CI needs more. A GitHub runner needs outbound network and long jobs, and a Dagger engine needs a disk that outlives its VM.

## The core idea

Dapr gives each isolated environment a stable ID and manages its lifecycle through actors. Providers supply the isolation. MicroVMs are the main use, but the contract doesn't require one. In the design, a sandbox would be either **disposable** or **persistent**, and could have optional **capabilities**, such as outbound network, background jobs and leases. A lease would let a VM outlive its actor for a limited time.

## Status

- **Only this is built:** a proof of concept (PoC) of disposable sandboxes without leases, with a microVM driver.
- **Headline results:** they cover only disposable sandboxes without leases, served from the warm pool. On kind on bare-metal Linux with KVM, a new sandbox's first command (`echo ok`) had a p99 of **16.44 ms** one after another (482 of 500 requests; the other 18 needed a restore), and **11.36 ms** at 20 new sandboxes per second per host pod (all 3600 from the pool). This was timed at the caller's sidecar, across pods, before later error-path fixes, and wasn't re-measured.
- **Not built:** leases, jobs, outbound network rules, the runner, the phase 1 security requirements and monitoring, and phases 2 and 3. None of the phase gates has been run.
- **Known bug in the PoC:** after a clean driver restart, isolation between sandboxes of one component can break. A test that shut down and recreated the driver's service in one process, using its in-memory backend, showed this. It hasn't been tested with a real driver process restart, daprd or real VMs. A forced restart wasn't tested. It isn't fixed, and phase 0 must fix it before others use the PoC. See [Known limitations](https://github.com/XavierGeerinck/dapr-proposals/blob/sandbox-building-block/20261029-BRCS-sandbox-building-block.md#known-limitations).

## Phases

Each phase has its own gate, and a later phase never holds up an earlier one. See [Phase gates](https://github.com/XavierGeerinck/dapr-proposals/blob/sandbox-building-block/20261029-BRCS-sandbox-building-block.md#phase-gates).

0. **Move the PoC** to `dapr-sandbox` and fix the bug. The PoC is built. The fix is only designed.
1. **GitHub runner** (designed): leases, jobs, outbound network under rules, and monitoring.
2. **Dagger engine** (designed in outline): persistent sandboxes, disks and private endpoints.
3. **Suspend and resume** (designed in outline): saving and resuming memory and disk.

## Questions for maintainers

1. Does Sandbox belong in Dapr as a building block, and is this the right way to phase it?
2. Are the cross-app access change and phase 1's new host-to-host route acceptable, subject to their security reviews?
3. Where should pluggable drivers, including the Rust driver, be hosted and released?
4. Is a privileged driver container acceptable during alpha? No phase covers replacing it.
5. What does "global workflow state" mean in [dapr/dapr#10939](https://github.com/dapr/dapr/issues/10939)? This design needs actor state for leased and persistent sandboxes, but doesn't use workflow state.
6. Are any open questions missing? Phase 1's gate needs answers to those it depends on.
