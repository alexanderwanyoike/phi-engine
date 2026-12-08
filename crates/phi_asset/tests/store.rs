use phi_asset::{AssetServer, MemoryReader};

#[test]
fn second_load_of_a_path_returns_the_same_handle() {
    let mut server = AssetServer::new(MemoryReader::default());
    let first = server.load::<Vec<u8>>("assets/images/test.png").unwrap();
    let second = server.load::<Vec<u8>>("assets/images/test.png").unwrap();
    assert_eq!(first, second);
}
