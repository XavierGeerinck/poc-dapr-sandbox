//! IDs across a driver restart. Each test recreates the service, pool or
//! backend in this process; no process is restarted and no VM is booted.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use dapr_sandbox_microvm::backend::fake::FakeBackend;
use dapr_sandbox_microvm::backend::{ExecSpec, VmBackend};
use dapr_sandbox_microvm::config::Config;
use dapr_sandbox_microvm::pool::{Pool, PoolOptions};
use dapr_sandbox_microvm::proto::sandbox_server::Sandbox;
use dapr_sandbox_microvm::proto::*;
use dapr_sandbox_microvm::service::{COMPONENT_HEADER, SandboxService};
use tonic::{Code, Request};

const COMPONENT: &str = "comp-a";

fn req<T>(msg: T) -> Request<T> {
    let mut r = Request::new(msg);
    r.metadata_mut()
        .insert(COMPONENT_HEADER, COMPONENT.parse().unwrap());
    r
}

fn service(state_dir: &Path) -> SandboxService {
    let backend: Arc<dyn VmBackend> = Arc::new(FakeBackend::new());
    SandboxService::with_state_dir(backend, PoolOptions::default(), state_dir)
}

async fn wait_ready(svc: &SandboxService) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !svc.pool(COMPONENT).unwrap().ready().0 {
        assert!(Instant::now() < deadline, "pool not ready");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

async fn acquire(svc: &SandboxService, sandbox: &str) -> String {
    svc.acquire(req(SandboxAcquireRequest {
        sandbox_id: sandbox.into(),
        activation_id: format!("activation-{sandbox}"),
    }))
    .await
    .unwrap()
    .into_inner()
    .instance_id
}

fn exec(instance_id: &str) -> Request<SandboxExecRequest> {
    req(SandboxExecRequest {
        instance_id: instance_id.into(),
        spec: Some(SandboxExecSpec {
            command: "true".into(),
            ..Default::default()
        }),
    })
}

/// Sandbox A gets a VM, the service stops cleanly, and a new one restores the
/// component without `Init`. Sandbox B then gets a VM. Returns the new service
/// and the instance IDs of A and B.
async fn restart_between_a_and_b(state_dir: &Path) -> (SandboxService, String, String) {
    let svc = service(state_dir);
    let properties = HashMap::from([
        ("image".to_string(), "img".to_string()),
        ("warmPoolSize".to_string(), "1".to_string()),
    ]);
    svc.init(req(SandboxInitRequest {
        metadata: Some(MetadataRequest { properties }),
    }))
    .await
    .unwrap();
    wait_ready(&svc).await;
    let a = acquire(&svc, "A").await;
    svc.shutdown().await;
    drop(svc);

    let svc = service(state_dir);
    assert_eq!(svc.restore_persisted(), 1);
    wait_ready(&svc).await;
    let b = acquire(&svc, "B").await;
    (svc, a, b)
}

#[tokio::test]
async fn stale_exec_after_restart_is_not_found() {
    let dir = tempfile::tempdir().unwrap();
    let (svc, a, _b) = restart_between_a_and_b(dir.path()).await;
    let res = svc.exec(exec(&a)).await;
    assert_eq!(
        res.err().map(|e| e.code()),
        Some(Code::NotFound),
        "A's stale exec reached B's VM"
    );
    svc.shutdown().await;
}

#[tokio::test]
async fn stale_release_after_restart_keeps_the_new_vm() {
    let dir = tempfile::tempdir().unwrap();
    let (svc, a, b) = restart_between_a_and_b(dir.path()).await;
    // Whatever Release answers for an ID it doesn't know, B must survive.
    let _ = svc
        .release(req(SandboxReleaseRequest { instance_id: a }))
        .await;
    let res = svc.exec(exec(&b)).await;
    assert!(res.is_ok(), "A's stale release removed B's VM: {res:?}");
    svc.shutdown().await;
}

/// Hands out `n` VMs from a new pool on a new backend, so it finds no
/// leftovers, as after a clean shutdown.
async fn ids_of_new_pool(n: usize) -> Vec<String> {
    let properties = HashMap::from([
        ("image".to_string(), "img".to_string()),
        ("warmPoolSize".to_string(), "0".to_string()),
        ("maxSandboxesPerHost".to_string(), "0".to_string()),
    ]);
    let cfg = Config::from_properties(&properties).unwrap();
    let pool = Pool::new(COMPONENT, cfg, Arc::new(FakeBackend::new()));
    pool.start();
    let mut ids = Vec::new();
    for _ in 0..n {
        ids.push(pool.acquire().await.unwrap().instance_id);
    }
    pool.shutdown().await;
    ids
}

#[tokio::test]
async fn instance_ids_never_repeat_across_restarts() {
    let mut seen = HashSet::new();
    for _ in 0..3 {
        for id in ids_of_new_pool(50).await {
            assert!(seen.insert(id.clone()), "{id} was handed out twice");
        }
    }
}

#[tokio::test]
async fn session_ids_never_repeat_across_restarts() {
    let mut seen = HashSet::new();
    for _ in 0..3 {
        let backend = FakeBackend::new();
        backend.add_vm("vm".to_string());
        for _ in 0..5 {
            let spec = ExecSpec {
                command: "cat".into(),
                ..Default::default()
            };
            let id = backend.session_start("vm", spec).await.unwrap();
            assert!(seen.insert(id.clone()), "session {id} was used twice");
        }
    }
}
