*Four draft replies, for the threads named below. None of them has been posted. Each one can be
posted before or after #110 and #111 are updated. Paste only the text below each "Reply" line.*

## To `WhitWaldo`

Where: https://github.com/dapr/proposals/pull/111

Fill in the timeline placeholder before posting.

Reply:

Hi `WhitWaldo`, following up on my ping: how is the repository coming along, and what do you need from me to set up permissions? I'm still willing to lead and help move the PR.

I'd suggest this order, with a gate for each phase:

0. Move the PoC. It builds, its tests and bare-metal benchmark pass, the ACL security review is done, and a known isolation bug after driver restarts is fixed.
1. GitHub runner. Its tests and security requirements are met, with their open questions answered.
2. Dagger engine. It runs in a VM, its cache survives restarts, two VMs can't write to one disk, and endpoint authentication passes security review.
3. Suspend and resume. Sandboxes keep their ID and promised state, and never silently start empty.

Only the PoC is built. Runtime moves also need components-contrib provider work and maintainer approval.

Timeline: [TIMELINE: Xavier to fill in]

## To `JeffreyJPZ`

Where: https://github.com/dapr/proposals/pull/111

Reply:

Hi `JeffreyJPZ`, coming back to your 12 November question about supporting both approaches: Dapr's own actors remain the main design. As I said then, I wasn't sure we needed a Substrate integration.

A Substrate provider is possible if Dapr keeps the sandbox IDs, access control and idle policy. Substrate would keep the physical placement and snapshots, and Dapr would store a reference. If Dapr couldn't keep that role, it would be a separate integration, not a provider. That includes using Dapr only as a thin wrapper.

This is untested. Any such provider would need to answer how to run commands, release and delete without losing state, reject late calls after an actor moves, and handle two idle policies.

No phase depends on this, and no PoC is planned. Thanks for raising it, and for keeping an eye on how this evolves!

## To `sicoyle`

Where: https://github.com/dapr/dapr-agents/issues/939

Reply:

Hi `sicoyle`, thanks for your comment about flexible sandbox support. I'm the author of the Sandbox building block proposal: https://github.com/dapr/proposals/pull/111

Provider choice is part of the design. Dapr would keep the sandbox IDs, access control and idle policy, and each component would choose its provider with `type: sandbox.<provider>`. The PoC has a microVM driver. `sandbox.agentsandbox`, based on kubernetes-sigs/agent-sandbox, is designed but not built. It would start with only the core features.

Agent Substrate is a different project from agent-sandbox. A Substrate provider is possible if Dapr keeps that role, but it's untested, and no phase depends on it.

Could I have some time on an upcoming Dapr Agents community call to discuss this and hear what Dapr Agents would need? It could fit well alongside `JeffreyJPZ`'s idea, if they'd like to join.

## To `nelson-parente`

Where: https://github.com/dapr/dapr/issues/10939

Reply:

Hi `nelson-parente`, thanks for including the Sandbox proposal in the items under consideration: https://github.com/dapr/proposals/pull/111. I have an answer on Rust and Go, and a question about state.

Rust and Go: the PoC's Rust driver is a pluggable component. It runs outside daprd and talks to it over gRPC, so it adds no Rust to the runtime. Pluggable providers don't have to be written in Go. Where the Rust driver would be hosted and released is still an open question.

State: the design needs actor state for leased and persistent sandboxes, which aren't built yet. It doesn't use workflow state. Other sandboxes make no state-store calls per sandbox, but their host app still needs an actor state store.

The plan says that the sandbox proposal needs "global workflow state". What did you mean by that, and which part of the proposal did you have in mind?
