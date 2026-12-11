use phi_core::App;
use phi_rpc::{ProjectFolder, RpcClient, RpcClientError, RpcDispatcher, RpcTcpServer};
use serde_json::json;

#[test]
fn invalid_rpc_params_do_not_change_the_game() {
    let mut app = App::new();
    let mut server = RpcTcpServer::start(RpcDispatcher::new(
        64,
        64,
        ProjectFolder::new(std::env::temp_dir()),
    ))
    .unwrap();
    let session = server.session().clone();
    let client = std::thread::spawn(move || {
        let mut client = RpcClient::connect(&session).unwrap();
        for (method, params, expected) in [
            (
                "playtest.step",
                json!({"frames": 20}),
                vec!["frames", "count"],
            ),
            (
                "playtest.step",
                json!({"count": 0}),
                vec!["count", "1", "3600"],
            ),
            (
                "playtest.step",
                json!({"count": 12000}),
                vec!["count", "1", "3600"],
            ),
            (
                "render.capture",
                json!({"path": "probe.png"}),
                vec!["path", "file_name"],
            ),
            ("scene.list", json!({"unlisted": 1}), vec!["unlisted"]),
        ] {
            let error = client.call(method, params).unwrap_err();
            let RpcClientError::Remote { code, message } = error else {
                panic!("Expected an RPC error: {error}");
            };
            assert_eq!(code, -32602, "{message}");
            for field in expected {
                assert!(message.contains(field), "Missing {field}: {message}");
            }
        }
        let result = client.call("playtest.step", json!({"count": 2})).unwrap();
        assert_eq!(result["stepped"], 2);
        assert_eq!(result["frame"], 2);
    });
    while !client.is_finished() {
        server.poll(&mut app);
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    client.join().unwrap();
}
