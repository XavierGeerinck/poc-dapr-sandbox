# Sandbox providers the Dapr way: components-contrib and agent-sandbox

Builds on [the building-block design](2026-10-28-dapr-sandbox-building-block-design.md).
That design and its PoC stay the authority for the API, the actor hosting, and the microsandbox
driver. This document changes where the component interface lives and adds a second provider.

## Intent

The proposal says the Sandbox building block is "Dapr-native". Today the PoC doesn't look like
any other building block:

- The component interface lives in dapr/dapr (`pkg/components/sandbox`).
- That interface is written in terms of the pluggable-component protobuf types.
- There is no provider in components-contrib.
- There are no conformance tests.

Every other building block works differently:

- the Go interface, the providers and the conformance tests live in `dapr/components-contrib`;
- dapr/dapr holds the registry, the pluggable gRPC wrapper and the API;
- a user picks a provider by writing a component with `type: <block>.<provider>`.

The user wants the sandbox building block used the same way, with providers contributed to
components-contrib the usual way. The first contributed provider is `sandbox.agentsandbox`, on
top of [kubernetes-sigs/agent-sandbox](https://github.com/kubernetes-sigs/agent-sandbox). It
proves that a third-party sandbox system integrates easily. Its latency, measured next to
microsandbox's, is the second result.

OpenSandbox (alibaba/OpenSandbox) was considered first and dropped. Its lifecycle server
duplicates what Dapr's actors already do. The part Dapr would need from it, warm pods plus an
exec agent, is what agent-sandbox offers on its own, as Kubernetes CRDs with no extra server.

"Cross-cluster" in the user's sense means across the whole Kubernetes cluster, through actors:
sandbox IDs spread over any number of host pods by placement. The PoC already works this way, and
this change must keep it. Multi-cluster (several Kubernetes clusters) stays out of scope.

## What a provider supplies

Dapr's actors own sandbox IDs, which host pod owns which sandbox, routing, idle cleanup, access
control and the API. A provider supplies only three things:

- a warm, isolated environment;
- a way to run commands in it;
- a way to delete and list its own sandboxes.

This is the yardstick for every provider, and the proposal states it.

## Goals

1. **The interface follows the components-contrib pattern.**
   - The `Sandbox` interface lives in `components-contrib/sandbox`, with plain Go
     request/response types (no dapr/dapr protobuf types; contrib must not import dapr/dapr).
   - It keeps the operations of today's contract: Init, Close, Ready, Acquire, Exec,
     SessionStart, SessionSend, SessionClose, Release and Reconcile.
   - It keeps the current semantics: instance IDs, acquire path POOL/RESTORE/BOOT, the 4 MiB
     output cap with `truncated`, timeouts, and the errors that map to lost / host full /
     invalid request.
2. **dapr/dapr does what it does for other blocks:**
   - a sandbox registry like `pkg/components/conversation/registry.go`;
   - a pluggable wrapper that adapts the gRPC driver contract
     (`dapr.proto.components.v1.Sandbox`, unchanged) to the contrib interface, like
     `pkg/components/state/pluggable.go`;
   - one `cmd/daprd/components/sandbox_<provider>.go` registration per provider.

   The actor target, the host, the API, the ACL change and the error mapping consume the
   contrib interface.
3. **`sandbox.process` moves to components-contrib** as a dev/test provider, like
   `state.in-memory` or `conversation.echo`. Its opt-in rules stay: the build tag, and
   `allowNoIsolation: "true"`.
4. **A new `sandbox.agentsandbox` provider in components-contrib.**
   - **Kubernetes only.** It takes the host pod's identity from `POD_NAME` and `NAMESPACE`,
     which the sidecar injector already sets on daprd
     (`pkg/injector/patcher/sidecar_container.go`). Init fails with a clear error without them.
   - **Acquire** creates a `SandboxClaim` (`extensions.agents.x-k8s.io/v1beta1`) in the host
     pod's namespace, with `warmPoolRef` set from the component's metadata. It waits until the
     claim is ready, reads the pod address from `status.sandbox.podIPs`, and connects to the
     in-sandbox daemon `sandboxd` over gRPC (port 9090 by default). It authenticates with a
     bearer token that the component reads through a `secretKeyRef`.
   - **Exec** uses sandboxd's `ProcessService.Execute`. **Sessions** use `Start` (a stream),
     `WriteStdin` and `SendSignal`.
   - **Release** deletes the claim. agent-sandbox makes the claim the owner of its Sandbox, so
     the Sandbox and its pod go with it.
   - **Each claim carries:**
     - labels for the component, the host pod and the instance ID;
     - an owner reference to the host pod.
   - **Reconcile** lists only claims labelled with this component *and this host pod*, and
     deletes those not in the live set, keeping the 60 s grace from ruling R9. So:
     - one host pod never deletes another's sandboxes;
     - the `Reconcile` with an empty live set that the host sends when it removes a component
       (`pkg/runtime/sandboxhost/host.go:172`) only clears that pod's own sandboxes;
     - a host pod that crashes or is deleted takes its claims with it, through Kubernetes
       garbage collection of the owner reference.
   - **Permissions.** daprd runs as the app's service account. That account needs a Role in its
     namespace: `sandboxclaims` create/get/list/watch/delete, and `pods` get (to read its own
     pod's UID for the owner reference). The PoC's deploy manifests ship this Role, and the
     component docs list it.
   - **`acquirePath`** is POOL when the claim adopted a warm sandbox and BOOT when the
     controller had to create one.
5. **A `sandbox` conformance suite** in `components-contrib/tests/conformance/sandbox`, in that
   framework's style. It runs against `sandbox.process` and `sandbox.agentsandbox`. Each
   component has its `metadata.yaml`, as contrib requires.
6. **The microsandbox path keeps working, with the same numbers.**
   - The Rust driver and the gRPC contract don't change.
   - Re-run the bare-metal kind gate for microsandbox after the refactor: path (a) sequential
     plus rate 20, on thebeast. It must still pass, and the numbers are reported next to the
     old ones.
7. **agent-sandbox latency on the same footing.**
   - The same Dapr branch, the same bench, the same kind cluster on thebeast, the same
     python:3.12-slim workload.
   - agent-sandbox v1.0.2 (`sandbox-with-extensions.yaml`) installed in that cluster.
   - **A `SandboxTemplate`:**
     - python:3.12-slim, with the static `sandboxd` binary copied in by an init container and
       run as the entrypoint;
     - a network policy that allows ingress only from the host app's pods, on the sandboxd
       port, and no egress. The proposal says pool sandboxes have no network, and this matches
       it.
   - **A `SandboxWarmPool`** in the host app's namespace, sized like microsandbox's warm pool
     for the same runs.
   - **Measure** path (a) sequential, rate 20, the sweep, and path (b) for exec reuse.
   - **Check the network policy is enforced:** from inside a sandbox, reaching the host's
     daprd and another sandbox's sandboxd must fail.
   - **Stretch:** repeat path (a) under gVisor (a `gvisor` RuntimeClass) if runsc installs
     cleanly in the kind nodes. If it doesn't, say so.
   - Results go in `results/kind-linux-agentsandbox/`.
8. **The proposal and docs say how providers work.** That means:
   - a "Providers" section with the yardstick above and three ways to deliver a provider:
     - in components-contrib, on top of a cluster API (agent-sandbox, built here);
     - pluggable, for drivers that need the host's hypervisor (microsandbox, built);
     - in components-contrib, on top of a sandbox service's API (OpenSandbox's server, E2B,
       Daytona). Future work, not built.
   - how to add a provider: the interface, the conformance suite, registration;
   - agent-sandbox as the worked example:
     - its lines of code;
     - a table of which operations map natively, which are emulated and which are unsupported;
     - the numbers, with an isolation caveat (containers versus microVMs, and gVisor if run).
   - agent-sandbox and OpenSandbox in the alternatives. For OpenSandbox, its published numbers
     with their source, and why its server duplicates the actors.
   - an update to `docs/poc-known-gaps.md`.

## Non-goals

- Several Kubernetes clusters (placement across clusters, dapr/dapr#9128).
- An OpenSandbox provider in any form, and providers for hosted services (E2B, Daytona, Azure
  Container Apps sessions).
- agent-sandbox's Sandbox Router and Gateway mode, its file APIs, PTY, and snapshot-based warm
  pools.
- A provider-side buffer of pre-claimed sandboxes to hide claim latency. It's future work if the
  numbers call for it.
- Kata for agent-sandbox; gVisor beyond the stretch run.
- Changes to the Rust microsandbox driver, the gRPC contract, or the public Sandbox API.
- SDK changes.

## Anti-goals

- Dapr becoming a thin front for agent-sandbox. Dapr's actors keep owning sandbox IDs, routing
  and idle cleanup. The provider doesn't use claim expiry (`lifecycle.shutdownTime`) for idle
  cleanup.
- One host pod's Reconcile or shutdown deleting another host pod's sandboxes.
- Breaking the microsandbox path, or quietly changing its measured numbers.
- agent-sandbox numbers shown without the isolation difference.
- A conformance suite that only passes because it asserts nothing provider-specific behaviour
  could break.

## Constraints

**Bases and toolchain**
- dapr stays on `v1.19.0`.
- components-contrib is forked at the tag that dapr `v1.19.0`'s go.mod uses (`v1.19.0`).
- dapr's go.mod points at the fork with a `replace`.
- agent-sandbox v1.0.2. The facts about agent-sandbox in this document were read from its main
  branch at commit 90677db (2026-10-29); check them against the v1.0.2 tag.
- Go 1.26.10 (`GOTOOLCHAIN=go1.26.10`); protoc 34.1.

**Dependencies**
- Don't import `sigs.k8s.io/agent-sandbox`. Its module requires `k8s.io/*` v0.37.1 and gRPC
  v1.84.0, while contrib and dapr are on `k8s.io/client-go` v0.32.3 and gRPC v1.83.2. Importing it
  would force those upgrades on both.
- Use client-go's dynamic client with unstructured objects for the CRDs.
- Copy `packages/sandboxd/spec/process/v1/process.proto` (Apache-2.0) into contrib, keeping its
  license header and noting the source commit, and generate the Go stubs there.

**Repos and branches**
- The PoC repo branch.
- `upstream/dapr` on `feat/sandbox-building-block`.
- A new components-contrib checkout beside it, on branch `feat/sandbox-building-block`.

**Commits**
- Every commit message ends with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- No history rewrite of branches that are already public.

**Safety, carried over from the PoC**
- Never use kube contexts `aks-scrydon-ops`, `aks-scrydon-prod` or `klina-aks`.
- Every kubectl/helm call uses `<repo>/.kube/kind-sandbox.yaml` with context `kind-sandbox`.
- Never write `~/.kube/config`, on the Mac or on thebeast.
- Leave ollama on thebeast and the user's Dapr 1.18.1 install alone.
- Never use bare `git stash`.

**Publishing**
- Forking components-contrib and pushing anything is the user's decision, asked for at the end.
- Numbers come only from `results/` (spec anti-goal: no unmeasured figures).

## Decided by the user

- Providers ship the Dapr way, `type: sandbox.<provider>`, in components-contrib.
- The point is how easily other sandbox systems integrate. Latency is the second result.
- Cross-cluster means cluster-wide through actors; multi-cluster is out.
- agent-sandbox, not OpenSandbox, is the provider built and measured (2026-10-30). OpenSandbox
  goes in the alternatives.
- The provider is real and kept, not a throwaway spike, and its numbers go in the proposal.

## Calls I made (the user can overrule)

- The provider is Kubernetes-only and identifies its host pod by `POD_NAME`/`NAMESPACE`.
- Reconcile is scoped per host pod. An owner reference to the host pod cleans up after a crash.
  The cost is one more permission (`pods` get).
- Sandboxes get no network by default (only daprd may reach sandboxd), matching the proposal.
- If kind's network plugin doesn't enforce NetworkPolicy, that's recorded in the results and
  the known gaps, and the plugin is not swapped. Keeping the cluster identical to the
  microsandbox runs comes first.
- sandboxd's token protects it as a second layer: the template passes `--auth-token-sha256`,
  and the component gets the token through a `secretKeyRef`.
- The warm pool is agent-sandbox's own `SandboxWarmPool`. The provider keeps no pool of its own,
  as contrib components stay thin.
- Metadata keys that daprd interprets (for example `idleTimeout`) stay in dapr/dapr. Keys a
  provider interprets (warm pool name, port, token, image and so on) become that provider's
  metadata.
- Unsupported operations:
  - contrib defines one error for them;
  - the pluggable wrapper maps gRPC `Unimplemented` to it;
  - the API returns it as the existing 500 `ERR_SANDBOX_EXEC` with its message, so the public
    API doesn't change.
- The microsandbox re-run is limited to path (a) sequential plus rate 20, enough to show no
  regression.
- gVisor is a stretch run only.

## Left to the builder

- How sessions map onto `Start`, `WriteStdin` and `SendSignal`. If they don't map cleanly,
  return the unsupported error and document it rather than fake it.
- Whether Exec uses `Execute` or reads a `Start` stream. Either way, honour the 4 MiB cap with
  `truncated`. gRPC's default 4 MiB receive limit must be raised, or the output streamed, so
  that large output is truncated rather than failing the call.
- How to tell POOL from BOOT from the claim's or the Sandbox's status.
- How to wait for the claim to be ready (watch or poll) and which condition to use.
- Where the sandboxd image comes from: a published v1.0.2 image if there is one, otherwise built
  from the v1.0.2 tag and loaded into kind.
- The warm pool size and the Role manifests.
- The conformance suite's exact test list, following the framework's conventions.
- How to install runsc in the kind nodes for the stretch run.
