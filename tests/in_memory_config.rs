use rathole::run_with_config;
use tokio::sync::broadcast;
#[cfg(feature = "client")]
use tokio::time::{timeout, Duration};

#[cfg(feature = "client")]
#[tokio::test]
async fn in_memory_client_waits_for_shutdown() {
    let (tx, rx) = broadcast::channel(1);
    let config = r#"
        [client]
        remote_addr = "127.0.0.1:12345"
        services = {}
    "#;
    let client = run_with_config(config, rx);
    tokio::pin!(client);
    assert!(timeout(Duration::from_millis(20), &mut client)
        .await
        .is_err());
    tx.send(true).unwrap();
    timeout(Duration::from_secs(5), client)
        .await
        .unwrap()
        .unwrap();
}

#[tokio::test]
async fn in_memory_config_checks_services_and_rejects_ambiguous_mode() {
    let (tx, _) = broadcast::channel(1);
    let missing_token = r#"
        [server]
        bind_addr = "127.0.0.1:0"
        [server.services.demo]
        bind_addr = "127.0.0.1:0"
    "#;
    let err = run_with_config(missing_token, tx.subscribe())
        .await
        .unwrap_err();
    assert!(err
        .to_string()
        .contains("The token of service demo is not set"));

    let both = r#"
        [server]
        bind_addr = "127.0.0.1:0"
        services = {}
        [client]
        remote_addr = "127.0.0.1:12345"
        services = {}
    "#;
    assert!(run_with_config(both, tx.subscribe()).await.is_err());
}
